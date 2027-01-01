//! Lean の脱糖との差分検査用の書き出し。比較は BenitoiteFormal の scripts/check-formal.sh が行う。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
/// プログラムの網羅性の交換の文書の版。範囲変数の宣言の欄を足した版 9（`exchange.rs` は lib の試験の構成にも読み込まれるので、使う側のここに置く）。
const COVERAGE_PROGRAM_VERSION: u32 = 9;

#[path = "desugar_export/alias_ranges.rs"]
mod alias_ranges;
#[path = "desugar_export/batch3.rs"]
mod batch3;
#[path = "desugar_export/batch5.rs"]
mod batch5;
#[path = "golden/differential.rs"]
mod differential;
#[path = "desugar_export/exchange.rs"]
mod exchange;
#[path = "random_programs/generator.rs"]
pub mod generator;
#[cfg(feature = "formal-exchange")]
#[path = "desugar_export/interval.rs"]
mod interval;
#[path = "desugar_export/method_proof_steps.rs"]
mod method_proof_steps;
#[path = "desugar_export/named.rs"]
mod named;
#[path = "desugar_export/program.rs"]
mod program;
#[path = "desugar_export/range_budget.rs"]
mod range_budget;
#[path = "desugar_export/range_sources.rs"]
mod range_sources;
#[path = "desugar_export/refinement_forms.rs"]
mod refinement_forms;
#[path = "desugar_export/result_annotations.rs"]
mod result_annotations;
#[path = "desugar_export/scope_tables.rs"]
mod scope_tables;

#[path = "operation_dictionaries/mod.rs"]
mod operation_dictionaries;

use benitoite_core::pipeline::{self, CheckOptions};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn proof_limit_project(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("benitoite-{name}-{}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn exports_pattern_constants_for_type_predicates() {
    let dir = export_directory("pattern-constant-type");
    let path = dir.join("main.bnt");
    fs::write(
        &path,
        r#"
const base: String = "[0-9]"
const digits: String = base + "+"
type ConstantDigits = refinement(s: String) where String.matches(text: s, pattern: digits)
record Holder
  value: ConstantDigits
end record
function main() -> Unit
  ()
end function
"#,
    )
    .unwrap();
    let checked = benitoite_cli::cli::filesystem::check_path(
        &path,
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    )
    .unwrap();
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let p = checked.program.unwrap();
    let core = pipeline::desugar_checked(&p).unwrap();
    let (input, coverage) =
        program::typed_input("golden", "pattern-constant-type", &p, &core).unwrap();
    let rows = input["patternConstants"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["value"], "[0-9]+");
    assert!(rows[0]["inner"]["constName"]["name"].is_string());
    let stdlib = exchange::complete_stdlib().unwrap();
    let (parts, _) = program::catalog_parts(&p, &core, &stdlib, input, coverage).unwrap();
    let aliases = parts.corpus["aliases"].as_array().unwrap();
    assert_eq!(
        aliases
            .iter()
            .filter(|alias| serde_json::to_string(alias).unwrap().contains("\"[0-9]+\""))
            .count(),
        1,
        "{aliases:?}"
    );
}

#[test]
fn exports_pattern_constants_in_value_arguments_and_declaration_types() {
    let dir = export_directory("pattern-constant-positions");
    let path = dir.join("main.bnt");
    fs::write(
        &path,
        r#"
const digits: String = "[0-9]"
const plus: String = digits + "+"
const tagged: String = "v${digits}"
type Pattern = refinement(p: String) where String.isPattern(p)
type Of(p: Pattern) = refinement(s: String) where String.matches(text: s, pattern: p)
type CheckedPattern(p: refinement(s: String) where String.matches(text: s, pattern: plus)) = refinement(s: String) where String.matches(text: s, pattern: plus)
function functionType(x: refinement(s: String) where String.matches(text: s, pattern: plus)) -> refinement(s: String) where String.matches(text: s, pattern: plus)
  return x
end function
function lambdaType() -> Unit
  bind f <- lambda(x: refinement(s: String) where String.matches(text: s, pattern: tagged)) -> (refinement(s: String) where String.matches(text: s, pattern: tagged))
    return x
  end lambda
  bind _ <- f(x: "v1")
  ()
end function
effect Probe
  function ask(x: refinement(s: String) where String.matches(text: s, pattern: tagged)) -> refinement(s: String) where String.matches(text: s, pattern: tagged)
end effect
trait ProbeTrait[T]
  function check(value: T, x: refinement(s: String) where String.matches(text: s, pattern: tagged)) -> refinement(s: String) where String.matches(text: s, pattern: tagged)
end trait
function aliasValueArgument(x: Of("[0-9]+")) -> refinement(s: String) where String.matches(text: s, pattern: "[0-9]+")
  return x
end function
function aliasValueArgumentChecked(x: CheckedPattern("[0-9]+")) -> refinement(s: String) where String.matches(text: s, pattern: plus)
  return x
end function
function keep(pattern: Pattern, text: refinement(s: String) where String.matches(text: s, pattern: pattern)) -> Unit
  ()
end function
function main() -> Unit
  ()
end function
"#,
    )
    .unwrap();
    let checked = benitoite_cli::cli::filesystem::check_path(
        &path,
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    )
    .unwrap();
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let p = checked.program.unwrap();
    let core = pipeline::desugar_checked(&p).unwrap();
    let (input, coverage) = program::typed_input("golden", "pattern-constant-positions", &p, &core)
        .expect("pattern constant export");
    let rows = input["patternConstants"].as_array().unwrap();
    for value in ["[0-9]+", "v[0-9]"] {
        assert!(
            rows.iter().any(|row| row["value"] == value),
            "missing pattern constant {value}: {rows:?}"
        );
    }
    let stdlib = exchange::complete_stdlib().unwrap();
    program::catalog_parts(&p, &core, &stdlib, input, coverage)
        .expect("pattern constant catalog export");
}

// 型検査の上限が正しくても、本体の所属や属性を交換で取り違えると比較は別の上限を使う。
#[test]
fn exported_selected_proof_steps_by_body() {
    let dir = proof_limit_project("export-body-limits");
    fs::create_dir_all(dir.join("dep")).unwrap();
    fs::write(
        dir.join("package.bnt"),
        "dependency Dep\npath \"dep\"\nend dependency\nlimits\nproof-steps \"17000\"\nend limits\n",
    )
    .unwrap();
    fs::write(
        dir.join("dep/package.bnt"),
        format!(
            "language \"{}\"\npackage Dep\nend package\nlimits\nproof-steps \"23000\"\nend limits\n",
            env!("CARGO_PKG_VERSION")
        ),
    )
    .unwrap();
    fs::write(
        dir.join("dep/Lib.bnt"),
        r#"public function same() -> Unit
end function
trait Check[T]
  function check(value: T) -> Unit
end trait
implement Check[Unit]
  function check(value: Unit) -> Unit
  end function
end implement
"#,
    )
    .unwrap();
    fs::write(
        dir.join("main.bnt"),
        r#"import Dep.Lib
record Box
  n: Integer
end record
trait Check[T]
  function check(value: T) -> Unit
end trait
implement Check[Unit]
  @proofSteps(9100)
  function check(value: Unit) -> Unit
  end function
end implement
@proofSteps(9000)
function same() -> Unit
end function
function main() -> Unit
  Lib.same()
end function
"#,
    )
    .unwrap();
    let checked = benitoite_cli::cli::filesystem::check_path(
        &dir,
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    )
    .unwrap();
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let p = checked.program.unwrap();
    let core = pipeline::desugar_checked(&p).unwrap();
    let (input, coverage) = program::typed_input("golden", "proof-steps", &p, &core).unwrap();
    for class in input["classes"].as_array().unwrap() {
        for method in class["methods"].as_array().unwrap() {
            assert_eq!(method["header"]["proofSteps"], Value::Null);
        }
    }
    let stdlib = exchange::complete_stdlib().unwrap();
    let (parts, _) = program::catalog_parts(&p, &core, &stdlib, input, coverage).unwrap();
    let mut expected = std::collections::BTreeMap::from([
        (("root", "main"), (None, 17_000)),
        (("root", "same"), (Some(9_000), 9_000)),
        (("root", "check"), (Some(9_100), 9_100)),
        (("package:Dep", "same"), (None, 23_000)),
        (("package:Dep", "check"), (None, 23_000)),
    ]);
    let (mut supers, mut accessors) = (0, 0);
    for row in parts.corpus["definitions"].as_array().unwrap() {
        let scope = &row["scope"];
        if let Some(accessor) = scope.get("accessor") {
            assert!(accessor.get("effectiveProofSteps").is_none());
            accessors += 1;
        } else {
            let inside = scope.get("inScope").expect("in-scope body");
            let surface = &inside["surface"];
            let effective = surface
                .get("effectiveProofSteps")
                .expect("effectiveProofSteps missing");
            assert!(inside["core"].get("effectiveProofSteps").is_none());
            assert_eq!(inside["core"]["header"]["proofSteps"], Value::Null);
            if !surface["implementation"].is_null() && surface["method"].is_null() {
                assert_eq!(effective, &Value::Null);
                assert_eq!(surface["header"]["proofSteps"], Value::Null);
                supers += 1;
            } else {
                let name = row["name"].as_str().unwrap().rsplit_once(" (").unwrap().0;
                let symbol = name.rsplit('.').next().unwrap();
                let owner = surface["package"].as_str().unwrap();
                let (attribute, selected) = expected
                    .remove(&(owner, symbol))
                    .unwrap_or_else(|| panic!("unexpected body {name} in {owner}"));
                assert_eq!(surface["header"]["proofSteps"], json!(attribute), "{row}");
                assert_eq!(effective, &json!(selected), "{row}");
            }
        }
    }
    assert!(expected.is_empty(), "{expected:?}");
    assert_eq!((supers, accessors), (2, 1));
    let identity = exchange::catalog::identity().unwrap();
    let [corpus, builtins, stdlib] = program::headers(&identity, &Default::default());
    assert_eq!(
        (
            corpus["version"].as_u64(),
            builtins["version"].as_u64(),
            stdlib["version"].as_u64()
        ),
        (Some(29), Some(10), Some(10))
    );
    fs::remove_dir_all(dir).unwrap();
}

// 属性が所属先の値に勝つ場合、上限が等しくても設定表を使った証拠にはならない。
#[test]
fn exported_selected_proof_steps_by_body_rejects_config_free_typecheck() {
    use benitoite_cli::cli::filesystem::RealFs;
    use benitoite_core::{base::IdGen, modules::load_program, pipeline::CheckedProgram};

    let dir = proof_limit_project("export-without-limit-table");
    fs::write(
        dir.join("package.bnt"),
        "limits\nproof-steps \"17000\"\nend limits\n",
    )
    .unwrap();
    fs::write(
        dir.join("main.bnt"),
        "@proofSteps(9000)\nfunction main() -> Unit\nend function\n",
    )
    .unwrap();
    let entry = benitoite_cli::cli::filesystem::entry_spec(&dir).unwrap();
    let mut ids = IdGen::new();
    let load = load_program(&entry, benitoite_core::prelude::STDLIB, &RealFs, &mut ids);
    assert!(
        load.diagnostics.iter().all(|d| !d.is_error()),
        "{:?}",
        load.diagnostics
    );
    let resolved =
        benitoite_core::resolve::resolve(&load.modules, &load.asts, &load.sources, &mut ids);
    assert!(
        resolved.diagnostics.iter().all(|d| !d.is_error()),
        "{:?}",
        resolved.diagnostics
    );
    let (types, diagnostics) = benitoite_core::typeck::typecheck(
        &load.modules,
        &load.asts,
        &load.sources,
        &resolved,
        true,
    );
    assert!(diagnostics.iter().all(|d| !d.is_error()), "{diagnostics:?}");
    let main = types.main.as_ref().unwrap().binding;
    assert_eq!(types.selected_body_proof_steps(main).unwrap().value, 9_000);
    let p = CheckedProgram {
        modules: load.modules,
        asts: load.asts,
        comments: load.comments,
        resolved,
        types,
    };
    let core = pipeline::desugar_checked(&p).unwrap();
    let error = Some("corpus export requires typechecking with the proof limit table");
    assert_eq!(
        program::typed_input("golden", "without-limit-table", &p, &core)
            .err()
            .as_deref(),
        error
    );
    assert_eq!(exchange::definitions(&p, &core).err().as_deref(), error);
    fs::remove_dir_all(dir).unwrap();
}

// 関門: Lean の独立した JSON の字面を交換の境界で照合する。
#[test]
fn export_refinement_predicates_match_lean_json() {
    exchange::refined::predicates_match_lean_json();
}

// 関門: 閉じ方が除く層と、不具合で写せない層を区別する。
#[test]
fn export_refinement_variables_follow_lean_closing() {
    exchange::refined::variables_follow_lean_closing();
}

#[test]
fn export_refinement_mapping_failure_stops() {
    exchange::refined::mapping_failure_stops();
}

#[test]
fn export_refinement_unwritable_constructor_stops() {
    exchange::refined::unwritable_constructor_stops();
}

// 関門: 通常解析とSurfaceの元位置・全対象演算を独立交換へ渡す。
// 既存六入口は区間解析の識別表を読まない。実pipelineと共有の書き出しを使う。
#[cfg(feature = "formal-exchange")]
#[test]
fn export_interval_identity() {
    interval::export_interval_identity();
}

// 関門: 元 AST の全定義と未発見・未解析を、交換の対象外と区別して保存する。
// 既存六入口の範囲判定だけでは全体上限後の定義や空モジュールを検査できない。
#[cfg(feature = "formal-exchange")]
#[test]
fn export_interval_manifest() {
    interval::export_interval_manifest();
}

// 関門: 少数入力を全 corpus と同じ書き出しへ渡し、元入力の名前と受理・拒否の対応を保つ。
#[test]
fn export_connection_examples() {
    use benitoite_core::diag::DiagCode;

    let output = export_directory("connection-examples");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut stream = CorpusStream::new(&output, "connection-");
    let options = CheckOptions {
        require_main: false,
        deny_warnings: false,
    };
    let files: [(&str, &[u8], Option<DiagCode>); 5] = [
        (
            "connection-proof.bnt",
            include_bytes!("desugar_export/connection-proof.bnt"),
            None,
        ),
        (
            "connection-proof-rejected.bnt",
            include_bytes!("desugar_export/connection-proof-rejected.bnt"),
            Some(DiagCode::E0474),
        ),
        (
            "connection-dependent.bnt",
            include_bytes!("desugar_export/connection-dependent.bnt"),
            None,
        ),
        (
            "connection-return-u64.bnt",
            include_bytes!("desugar_export/connection-return-u64.bnt"),
            None,
        ),
        (
            "connection-at.bnt",
            include_bytes!("desugar_export/at-entry/based.bnt"),
            None,
        ),
    ];
    for (name, source, expected) in files {
        let checked = pipeline::check_files(&[(name, source)], options);
        assert_eq!(
            checked.program.is_some(),
            expected.is_none(),
            "{name}: {:?}",
            checked.diagnostics
        );
        assert_eq!(
            checked
                .diagnostics
                .iter()
                .map(|d| d.code)
                .collect::<Vec<_>>(),
            expected.map(Some).into_iter().collect::<Vec<_>>(),
            "{name}: {:?}",
            checked.diagnostics
        );
        if expected.is_some() {
            let span = checked.diagnostics[0].primary.as_ref().unwrap().span;
            assert_eq!(Some(span.file), checked.entry);
            let src = checked.sources.get(span.file).unwrap();
            let start = src.line_col(span.start);
            let end = src.line_col(span.end);
            assert_eq!(
                (start.line, start.column, end.line, end.column),
                (2, 10, 2, 11)
            );
        }
        stream.export("golden", name, checked, &stdlib);
    }
    let name = "connection-external";
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/external/resource");
    let checked = benitoite_cli::cli::filesystem::check_path(&path, options).unwrap();
    assert!(
        checked.program.is_some(),
        "{name}: {:?}",
        checked.diagnostics
    );
    assert_eq!(checked.error_count(), 0);
    stream.export("golden", name, checked, &stdlib);
    stream.finish(&output, "connection");

    let corpus: Value =
        serde_json::from_slice(&fs::read(output.join("connection-corpus.json")).unwrap()).unwrap();
    let rows = corpus["inputs"].as_array().unwrap();
    assert_eq!(rows.len(), files.len() + 1);
    for (row, expected) in rows
        .iter()
        .zip(files.map(|(name, _, _)| name).into_iter().chain([name]))
    {
        assert_eq!(row["group"], "golden");
        assert_eq!(row["name"], expected);
    }
    assert_eq!(rows[0]["excluded"], json!([]));
    let proof = rows[0]["definitions"].as_array().unwrap();
    assert_eq!(proof.len(), 1);
    // Lean の再生はこの書き出しに手書きの証明書を渡す。元の入力では証明書表を空に保つ。
    assert_eq!(rows[0]["logicCertificates"], json!([]));
    let surface = &proof[0]["scope"]["inScope"]["surface"];
    assert_eq!(
        surface["header"]["params"],
        json!([{"refined": {
            "base": {"base": {"name": "Integer"}},
            "predicate": {"lt": {"left": {"integer": {"value": 0}}, "right": {"var": {"index": 0}}}}
        }}])
    );
    assert_eq!(
        surface["header"]["ret"],
        json!({"refined": {
            "base": {"base": {"name": "Integer"}},
            "predicate": {"le": {"left": {"integer": {"value": 0}}, "right": {"var": {"index": 0}}}}
        }})
    );
    assert_eq!(
        surface["body"]["last"]["expr"]["returnE"]["inner"],
        json!({"local":{"index":0}})
    );
    assert_eq!(rows[1]["excluded"], json!(["Some(E0474)"]));
    assert_eq!(rows[1]["definitions"], json!([]));
    assert_eq!(rows[5]["excluded"], json!([]));
    assert_eq!(rows[5]["externals"].as_array().unwrap().len(), 7);
}

// 関門: 照合済みの名目 ID・資源の同一性・借用と所有を、同じ corpus の宣言と呼出しに保つ。
// 製品の ABI 検査だけでは、交換時の ID の混同、使用経路の欠落、通常の app への変換を検出できない。
#[test]
fn exports_external_declarations_and_calls() {
    let dir = export_directory("external-exchange");
    let path = dir.join("main.bnt");
    let component = include_bytes!("../testdata/external/resource/x.wasm");
    fs::write(dir.join("x.wasm"), component).unwrap();
    fs::write(dir.join("y.wasm"), component).unwrap();
    fs::write(
        &path,
        r#"
@external("wasm", "x.wasm", "bnt:test/counter@0.1.0#cell")
type Cell
@external("wasm", "x.wasm", "bnt:test/counter@0.1.0#cell")
type OtherName
@external("wasm", "y.wasm", "bnt:test/counter@0.1.0#cell")
type OtherComponent
@external("wasm", "x.wasm", "bnt:test/second@0.1.0#cell")
type OtherResource
type Alias = Cell
@external("wasm", "x.wasm", "bnt:test/counter@0.1.0#[static]cell.make")
function make(start: Integer) -> Option[Cell] uses State
@external("wasm", "x.wasm", "bnt:test/counter@0.1.0#[method]cell.get")
function get(self: Alias) -> Integer uses State
@external("wasm", "x.wasm", "bnt:test/counter@0.1.0#[static]cell.count")
function count() -> refinement(x: Integer) where 0 <= x
function probe(c: Cell) -> Integer uses State
  return get(c)
end function
function reference() -> function(self: Alias) -> Integer uses State
  return get
end function
"#,
    )
    .unwrap();
    let checked = benitoite_cli::cli::filesystem::check_path(
        &path,
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    )
    .unwrap();
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut stream = CorpusStream::new(&dir, "external-");
    stream.export("golden", "external", checked, &stdlib);
    stream.finish(&dir, "external");
    let corpus: Value =
        serde_json::from_slice(&fs::read(dir.join("external-corpus.json")).unwrap()).unwrap();
    assert_eq!(corpus["version"], 29);
    let input = &corpus["inputs"][0];
    assert_eq!(input["excluded"], json!([]));
    let rows = input["externals"].as_array().unwrap();
    assert_eq!(rows.len(), 7);
    let [cell, alias, other, distinct] = [0, 1, 2, 3].map(|i| &rows[i]["type"]);
    assert_eq!(
        [cell, alias, other, distinct].map(|r| (
            &r["displayName"],
            &r["component"],
            &r["resource"]
        )),
        [
            (&json!("Cell"), &json!(0), &json!(0)),
            (&json!("OtherName"), &json!(0), &json!(0)),
            (&json!("OtherComponent"), &json!(1), &json!(0)),
            (&json!("OtherResource"), &json!(0), &json!(1)),
        ]
    );
    assert_eq!(
        [cell, alias, other, distinct]
            .map(|r| r["id"].as_u64().unwrap())
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        4
    );
    assert!(
        [cell, alias, other, distinct]
            .iter()
            .all(|r| r["arity"] == 0)
    );
    let type_id = &cell["id"];
    let handle = json!({"external":{"id":type_id,"args":[]}});
    let [make, get, count] = [4, 5, 6].map(|i| &rows[i]["function"]);
    assert_eq!(
        [make, get, count].map(|row| (&row["displayName"], &row["id"], &row["component"])),
        [
            (&json!("make"), &json!(0), &json!(0)),
            (&json!("get"), &json!(1), &json!(0)),
            (&json!("count"), &json!(2), &json!(0)),
        ]
    );
    let option = &make["header"]["ret"]["data"];
    assert_eq!(option["args"], json!([handle]));
    // Some のキーには、stdlib の同じ参照表が Option の構成子として解決する番号を用いる。
    let stdlib: Value =
        serde_json::from_slice(&fs::read(dir.join("external-stdlib.json")).unwrap()).unwrap();
    let refs = stdlib["inputs"][0]["standardRefs"].as_array().unwrap();
    let some = refs
        .iter()
        .find(|r| r["kind"] == "constructor" && r["keys"][1] == "Option.Some")
        .expect("standard Some reference");
    assert_eq!(
        make["uses"],
        json!([{"position":"result","path":[{"field":{"constructor":some["keys"][0],"index":0}}],
            "mode":"own","typeId":{"mk":{"declaration":type_id}}}])
    );
    assert_eq!(get["header"]["params"], json!([handle]));
    assert_eq!(
        get["uses"],
        json!([{"position":{"argument":{"index":0}},"path":[],"mode":"borrow",
            "typeId":{"mk":{"declaration":type_id}}}])
    );
    let state = json!([{"name":{"value":"State","ix":{"fixed":"top"}}}]);
    assert_eq!(make["header"]["eff"], state);
    assert_eq!(get["header"]["eff"], state);
    assert_eq!(count["header"]["eff"], json!([]));
    assert_eq!(count["uses"], json!([]));
    assert_eq!(
        count["header"]["ret"],
        json!({"refined":{"base":{"base":{"name":"Integer"}},
            "predicate":{"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}}}})
    );
    let definitions = input["definitions"].as_array().unwrap();
    assert_eq!(definitions.len(), 2);
    let probe = &definitions[0]["scope"]["inScope"];
    let external = json!({"id":1,"tys":[]});
    let call = &probe["surface"]["body"]["last"]["expr"]["returnE"]["inner"]["call"];
    assert_eq!(call["callee"]["externalName"], external);
    assert_eq!(call["positions"], json!([0]));
    assert!(contains_json(
        &probe["core"]["body"],
        &json!({"externalCall":{"id":1,"tys":[],"args":[{"var":{"index":0}}]}})
    ));
    let reference = &definitions[1]["scope"]["inScope"];
    assert_eq!(
        reference["surface"]["body"]["last"]["expr"]["returnE"]["inner"]["externalName"],
        external
    );
    assert!(contains_json(
        &reference["core"]["body"],
        &json!({"externalRef":external})
    ));
}

// 外部 ABI を照合した一つの宣言から、深い使用経路・名目型・呼出しを
// 区間、網羅性、脱糖へ渡す。転送のソースは VM で実行せずに検査する。
#[test]
fn exports_deep_external_paths() {
    let dir = export_directory("external-deep");
    let path = dir.join("main.bnt");
    let component = wat::parse_str(include_str!("desugar_export/external-deep.wat")).unwrap();
    fs::write(dir.join("x.wasm"), &component).unwrap();
    fs::write(dir.join("y.wasm"), &component).unwrap();
    let source = include_str!("desugar_export/external-deep.bnt");
    let options = CheckOptions {
        require_main: false,
        deny_warnings: false,
    };
    fs::write(&path, source).unwrap();
    let checked = benitoite_cli::cli::filesystem::check_path(&path, options).unwrap();
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut stream = CorpusStream::new(&dir, "deep-");
    stream.export("golden", "external-deep", checked, &stdlib);
    stream.finish(&dir, "deep");
    let read = |name: &str| -> Value {
        serde_json::from_slice(&fs::read(dir.join(name)).unwrap()).unwrap()
    };
    let corpus = read("deep-corpus.json");
    let input = &corpus["inputs"][0];
    assert_eq!(input["excluded"], json!([]));
    let rows = input["externals"].as_array().unwrap();
    assert_eq!(rows.len(), 6);
    let [cell, same, other, component] = [0, 1, 2, 3].map(|i| &rows[i]["type"]);
    assert_eq!(cell["component"], same["component"]);
    assert_eq!(cell["resource"], same["resource"]);
    assert_ne!(cell["id"], same["id"]);
    assert_eq!(cell["component"], other["component"]);
    assert_ne!(cell["resource"], other["resource"]);
    assert_ne!(cell["component"], component["component"]);
    let id = &cell["id"];
    let ty = json!({"external":{"id":id,"args":[]}});
    let transfer = &rows[4]["function"];
    assert_eq!(transfer["displayName"], "transfer");
    assert!(contains_json(&transfer["header"]["params"][0], &ty));
    assert_eq!(transfer["header"]["ret"], transfer["header"]["params"][0]);

    let stdlib = read("deep-stdlib.json");
    let references = stdlib["inputs"][0]["standardRefs"].as_array().unwrap();
    let con = |qualified: &str| {
        &references
            .iter()
            .find(|r| r["kind"] == "constructor" && r["keys"][1] == qualified)
            .unwrap()["keys"][0]
    };
    let envelope = input["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["fields"][0][0] == "cell")
        .unwrap();
    let steps = json!(["element",
        {"field":{"constructor":con("Option.Some"),"index":0}},
        {"field":{"constructor":con("Result.Ok"),"index":0}},
        {"field":{"constructor":envelope["constructor"],"index":0}}]);
    let type_id = json!({"mk":{"declaration":id}});
    assert_eq!(
        transfer["uses"],
        json!([
            {"position":{"argument":{"index":0}},"path":steps,"mode":"borrow","typeId":type_id},
            {"position":"result","path":steps,"mode":"own","typeId":type_id}
        ])
    );
    let definitions = input["definitions"].as_array().unwrap();
    let probe = &definitions
        .iter()
        .find(|d| d["name"].as_str().unwrap().starts_with("probe ("))
        .unwrap()["scope"]["inScope"];
    let external = json!({"id":transfer["id"],"tys":[]});
    assert!(contains_json(
        &probe["surface"]["body"],
        &json!({"externalName":external})
    ));
    assert!(contains_json(
        &probe["core"]["body"],
        &json!({"externalCall":{"id":transfer["id"],"tys":[],"args":[{"var":{"index":1}}]}})
    ));
    let coverage = read("deep-coverage.json");
    let matches = coverage["inputs"][0]["matches"].as_array().unwrap();
    assert_eq!(matches.len(), 1);
    assert_eq!(
        matches[0]["scrutineeTy"],
        json!({"list":{"elem":{"data":{"name":"Option","args":[
            {"data":{"name":"Result","args":[
                {"data":{"name":envelope["data"],"args":[ty]}},
                {"base":{"name":"String"}}
            ]}}
        ]}}}})
    );

    #[cfg(feature = "formal-exchange")]
    {
        let material = read("deep-interval/interval-material.json");
        let interval = material["inputs"][0]["modules"][0]["definitions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["name"] == ".probe")
            .unwrap();
        assert_eq!(interval["params"], transfer["header"]["params"]);
        assert_eq!(interval["type"], transfer["header"]["ret"]);
        assert!(contains_json(
            &interval["body"],
            &json!({"externalName":external})
        ));
    }

    for (replacement, expected) in [
        ("OtherResource", benitoite_core::diag::DiagCode::E1008),
        ("OtherComponent", benitoite_core::diag::DiagCode::E1008),
    ] {
        fs::write(
            &path,
            source
                .replace(
                    "transfer(x: Batch[Alias])",
                    &format!("transfer(x: Batch[{replacement}])"),
                )
                .replace(
                    "probe(x: Batch[Cell])",
                    &format!("probe(x: Batch[{replacement}])"),
                )
                .replace("case _ -> x", "case _ -> transfer(x)"),
        )
        .unwrap();
        let result = benitoite_cli::cli::filesystem::check_path(&path, options).unwrap();
        assert_eq!(result.error_count(), 1, "{:?}", result.diagnostics);
        assert!(result.program.is_none());
        assert!(result.diagnostics.iter().any(|d| d.code == Some(expected)));
    }
    fs::write(
        &path,
        source
            .replace("probe(x: Batch[Cell])", "probe(x: Batch[SameResource])")
            .replace("case _ -> x", "case _ -> []"),
    )
    .unwrap();
    let result = benitoite_cli::cli::filesystem::check_path(&path, options).unwrap();
    assert_eq!(result.error_count(), 1, "{:?}", result.diagnostics);
    assert!(result.program.is_none());
    assert!(result.diagnostics.iter().any(|d| {
        d.code == Some(benitoite_core::diag::DiagCode::E0401)
            && d.notes
                .iter()
                .any(|note| note.contains("argument 1 must match the parameter type"))
    }));
    fs::write(path, source).unwrap();
}

// 関門: 新しい数の脱糖と宣言表が Lean の独立した規則へ実際に渡せることを守る。
// VM の実行だけでは、交換形式のビット欠落や対象外への誤った除外を捕まえられない。
// 既存の書き出しを使い、全 corpus の発見・無作為の生成・本番の差し込み口を増やさない。
#[test]
fn export_width_smoke() {
    let start = Instant::now();
    let output = export_directory("width-smoke").join("width-smoke");
    fs::create_dir_all(&output).unwrap();
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut named = named::Export::for_exchange();
    let groups = [
        (
            "signed",
            vec![
                ("Integer8", "-128s8"),
                ("Integer16", "-32768s16"),
                ("Integer32", "-2147483648s32"),
            ],
        ),
        (
            "unsigned",
            vec![
                ("UnsignedInteger16", "65535u16"),
                ("UnsignedInteger32", "4294967295u32"),
                ("UnsignedInteger64", "18446744073709551615u64"),
            ],
        ),
        ("float", vec![("Float32", "1.000000059604644775390625f32")]),
    ];
    for (group, widths) in groups {
        let mut source = String::new();
        for (index, (ty, literal)) in widths.iter().enumerate() {
            source.push_str(&format!(
                "const edge{index}: {ty} = {literal}\n\
                 function literal{index}() -> {ty}\n return {literal}\nend function\n\
                 function constant{index}() -> {ty}\n return edge{index}\nend function\n"
            ));
            let operation = if *ty == "Float32" {
                "((x + y) * (x - y)) / y".to_owned()
            } else {
                "((x + y) * (x - y)) div y mod y".to_owned()
            };
            let standard = if *ty == "Float32" {
                "Float32.squareRoot(x + y)".to_owned()
            } else {
                format!("{ty}.minimum(a: x, b: y)")
            };
            source.push_str(&format!(
                "function arithmetic{index}(x: {ty}, y: {ty}) -> {ty}\n\
                 return {operation}\nend function\n\
                 function standard{index}(x: {ty}, y: {ty}) -> {ty}\n\
                 return {standard}\nend function\n"
            ));
        }
        if group == "float" {
            source.push_str("function negativeZero() -> Float32\n return -0.0f32\nend function\n");
        }
        if group == "unsigned" {
            source.push_str("function upperHalf() -> UnsignedInteger64\n return 9223372036854775808u64\nend function\n");
        }
        let name = format!("width-{group}.bnt");
        fs::write(output.join(&name), &source).unwrap();
        let checked = pipeline::check_text(
            &name,
            source.as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{name}: {:?}",
            checked.diagnostics
        );
        named.push("golden", &name, checked.program.as_ref().unwrap(), &stdlib);
        let input = named.inputs.last().unwrap();
        assert_eq!(input["excluded"], json!([]));
        let definitions = input["definitions"].as_array().unwrap();
        assert_eq!(
            definitions.len(),
            widths.len() * 4 + usize::from(group != "signed")
        );
        for definition in definitions {
            assert!(
                definition["scope"].get("inScope").is_some(),
                "{name}: {definition}"
            );
        }
        // 型ごとに演算と標準関数を対象内に保ち、型の追加だけの空の確認にしない。
        for (ty, _) in widths {
            let standard = if ty == "Float32" {
                "squareRoot"
            } else {
                "minimum"
            };
            assert!(
                contains_json(&input["definitions"], &json!({"base":{"name":ty}})),
                "{name}: {ty}"
            );
            assert!(
                named.tables.last().unwrap()["prims"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|p| p["name"] == format!("{ty}.{standard}")),
                "{name}: {ty}.{standard}"
            );
        }
    }
    named.write_to(&output, "");
    fs::rename(output.join("stdlib.json"), output.join("stdlib-decls.json")).unwrap();
    // メモリ上の表だけでなく、Lean が読むファイルにも境界値とビットが残ることを確かめる。
    let corpus: Value =
        serde_json::from_slice(&fs::read(output.join("corpus.json")).unwrap()).unwrap();
    for expected in [
        json!({"integer8":{"value":-128}}),
        json!({"integer16":{"value":-32768}}),
        json!({"integer32":{"value":-2147483648_i64}}),
        json!({"unsignedInteger16":{"value":65535}}),
        json!({"unsignedInteger32":{"value":4294967295_u64}}),
        json!({"unsignedInteger64":{"value":9223372036854775808_u64}}),
        json!({"unsignedInteger64":{"value":u64::MAX}}),
        json!({"float32":{"bits":0x3f800000_u32}}),
        json!({"float32":{"bits":0x80000000_u32}}),
    ] {
        assert!(
            contains_json(&corpus["inputs"], &expected),
            "missing {expected}"
        );
    }
    eprintln!(
        "width export: 3 inputs; {:.3}s; {}",
        start.elapsed().as_secs_f64(),
        output.display()
    );
}

fn contains_json(value: &Value, expected: &Value) -> bool {
    value == expected
        || match value {
            Value::Array(values) => values.iter().any(|v| contains_json(v, expected)),
            Value::Object(values) => values.values().any(|v| contains_json(v, expected)),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => false,
        }
}

fn sidecar(stem: &Path, suffix: &str) -> PathBuf {
    let mut p = stem.as_os_str().to_os_string();
    p.push(format!(".{suffix}"));
    PathBuf::from(p)
}

// golden.rs の discover_scripts と同じ規則。bench の入力は含めない。
fn discover(root: &Path) -> Vec<PathBuf> {
    let mut pending = vec![root.to_owned()];
    let mut inputs = Vec::new();
    while let Some(dir) = pending.pop() {
        let mut entries: Vec<_> = fs::read_dir(&dir).unwrap().map(Result::unwrap).collect();
        entries.sort_by_key(fs::DirEntry::file_name);
        for entry in entries {
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if name.ends_with(".files") || name.ends_with(".formatted") {
                    continue;
                }
                if sidecar(&path, "mode").is_file() {
                    inputs.push(path);
                } else {
                    pending.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "bnt") {
                inputs.push(path);
            }
        }
    }
    inputs.sort();
    inputs
}

fn export(
    group: &str,
    name: &str,
    checked: pipeline::CheckResult,
    builtin_inputs: Option<(&mut Vec<Value>, &mut Vec<Value>, &pipeline::CheckedProgram)>,
    coverage_inputs: &mut Vec<Value>,
) -> Value {
    // 検査が失敗した入力も、処理系の不具合を単なる除外に隠さない。
    assert!(
        checked
            .diagnostics
            .iter()
            .all(|d| d.kind != benitoite_core::diag::ReportKind::Internal),
        "{name}: internal check error: {:?}",
        checked.diagnostics
    );
    let Some(program) = checked.program else {
        assert!(
            checked.error_count() > 0,
            "{name}: no checked program without an error"
        );
        let errors = checked.diagnostics.iter().filter(|d| d.is_error());
        let first = errors.clone().next().expect("rejection diagnostic");
        let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let location = first.primary.as_ref().map(|label| {
            let span = label.span;
            let source = Path::new(checked.sources.get(span.file).expect("diagnostic source").name());
            let source = source.strip_prefix(crate_root).unwrap_or(source);
            json!({"source":source, "start":span.start.0, "end":span.end.0, "path":null, "index":null})
        });
        let diagnostic = json!({"code":first.code.map(|code| code.info().id), "location":location});
        let errors: Vec<_> = errors.map(|d| format!("{:?}", d.code)).collect();
        return excluded_input(group, name, errors, Some(diagnostic));
    };
    let core = pipeline::desugar_checked(&program).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    let (mut input, mut coverage) =
        program::typed_input(group, name, &program, &core).expect("typed exchange input");
    if let Some((inputs, declarations, stdlib)) = builtin_inputs {
        let (parts, coverage) = program::catalog_parts(&program, &core, stdlib, input, coverage)
            .expect("catalog exchange parts");
        inputs.push(parts.builtins);
        declarations.push(parts.stdlib);
        coverage_inputs.push(coverage);
        return parts.corpus;
    }
    exchange::attach_metadata(
        &program,
        &mut input,
        &exchange::complete_stdlib().expect("checked standard library"),
        &mut coverage,
    )
    .expect("exchange metadata");
    coverage_inputs.push(coverage);
    input
}

// 書き出し先の検査は短い入力と全 corpus で揃え、リンク経由の逸脱も拒否する。
fn export_directory(purpose: &str) -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let output = std::env::var_os("BENITOITE_DESUGAR_DIFF_DIR").map_or_else(
        || repo.join(format!("target/{purpose}/export-{}", std::process::id())),
        PathBuf::from,
    );
    let output = if output.is_relative() {
        repo.join(output)
    } else {
        output
    };
    assert!(
        output.starts_with(&repo)
            && !output
                .components()
                .any(|c| c == std::path::Component::ParentDir),
        "output must stay inside this repository"
    );
    // 存在する親を先に調べ、リポジトリの外を指すリンクの先に作らない。
    let ancestor = output.ancestors().find(|p| p.exists()).unwrap();
    assert!(
        ancestor.canonicalize().unwrap().starts_with(&repo),
        "output ancestor must stay inside this repository"
    );
    fs::create_dir_all(&output).unwrap();
    output
}

// 関門: 本体後の既知不良を型付け比較へ渡さず、診断コードを交換に残す。
// checked_args の診断テストだけでは、追加拒否を受理の不一致として送る退行を捕まえられない。
// 既存の通常解析・交換の入口を使い、Lean の規則や本番 API を追加しない。
#[test]
fn export_known_scope_failures_as_excluded() {
    let cases = [
        (
            "old-pattern",
            "S.CheckedPath",
            "S.ScopeError",
            "S.checkPath(pattern: \"relative/**\", path: p)",
            "E0459",
        ),
        (
            "old-target",
            "S.CheckedPath",
            "S.ScopeError",
            "S.checkPath(pattern: \"/data/**\", path: \"relative\")",
            "E0460",
        ),
        (
            "old-mapped-host",
            "S.CheckedHost",
            "S.ScopeError",
            "S.checkHost(pattern: \"::/0\", host: \"::ffff:127.0.0.1\")",
            "E0460",
        ),
        (
            "old-mapped-endpoint",
            "S.CheckedEndpoint",
            "S.ScopeError",
            "S.checkEndpoint(hostPattern: \"::ffff:0.0.0.0/96\", host: \"::ffff:127.0.0.1\", minimumPort: 0, maximumPort: 65535, port: 80)",
            "E0460",
        ),
        (
            "old-ports",
            "S.CheckedEndpoint",
            "S.ScopeError",
            "S.checkEndpoint(hostPattern: \"api.example.com\", host: p, minimumPort: 443, maximumPort: 80, port: 80)",
            "E0461",
        ),
        (
            "old-outside",
            "S.CheckedPath",
            "S.ScopeError",
            "S.checkPath(pattern: \"/data/**\", path: \"/outside\")",
            "E0462",
        ),
        (
            "new-pattern",
            "S.PathIn",
            "S.ScopeError",
            "S.checkPathIn(pattern: \"relative/**\", path: p)",
            "E0459",
        ),
        (
            "new-target",
            "S.PathIn",
            "S.ScopeError",
            "S.checkPathIn(pattern: \"/data/**\", path: \"relative\")",
            "E0460",
        ),
        (
            "new-ports",
            "Http.RequestIn",
            "Http.RequestCheckError",
            "Http.checkRequestIn(hostPattern: \"api.example.com\", minimumPort: 443, maximumPort: 80, request: r)",
            "E0461",
        ),
        (
            "new-outside",
            "S.PathIn",
            "S.ScopeError",
            "S.checkPathIn(pattern: \"/data/**\", path: \"/outside\")",
            "E0462",
        ),
    ];
    for (name, ty, error, call, code) in cases {
        let source = format!(
            "import Benitoite.Unofficial.Scope as S\nimport Benitoite.Unofficial.Network.Http\nfunction f(p: String, r: Http.ClientRequest) -> Result[{ty}, {error}]\n return {call}\nend function\n"
        );
        let checked = pipeline::check_text(
            name,
            source.as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        let mut coverage = vec![];
        let input = export("known-scope-failure", name, checked, None, &mut coverage);
        assert_eq!(
            input["excluded"],
            json!([format!("Some({code})")]),
            "{name}"
        );
        assert_eq!(input["definitions"], json!([]), "{name}");
        assert!(coverage.is_empty(), "{name}");
    }
}

// 表層の注釈の位置を同じ走査で集計し、短い corpus にも検査に必要な項目を残す。
fn export_annotations(inputs: &[Value]) -> std::collections::BTreeMap<String, [usize; 2]> {
    program::annotations(inputs).expect("exchange annotations")
}

/// corpus の入力の行が持つ欄。Lean の読者は、除外の行の `rustDiagnostic` を取り除いてから、
/// 行の欄の集合がこの一覧と等しいことを求める（設計書 07-04「Exchange format versions」）。
// Copied from BenitoiteFormal: Benitoite/Exchange/Version.lean, validateSyntaxFieldsWith.
const INPUT_FIELDS: [&str; 21] = [
    "dataTypes",
    "group",
    "name",
    "excluded",
    "definitions",
    "constants",
    "candidates",
    "ops",
    "effects",
    "primOps",
    "classes",
    "impls",
    "scopeAcceptance",
    "aliases",
    "records",
    "testers",
    "externals",
    "logicCertificates",
    "patternConstants",
    "issuerEffects",
    "handlerObservations",
];

/// 除外の行の空の雛形。欄の集合は、受理の行の書き出しが持つ欄と同じ Lean の読者の一覧である。
/// 書き出しの経路ごとに欄を並べると、経路の一つで欄が欠けても書き出しの時点では見えず、
/// Lean の読者が corpus 全体を断るまで分からないためである（設計書 07-04「Exchange format versions」）。
fn empty_input(group: &str, name: &str) -> Value {
    let mut row = serde_json::Map::new();
    for field in INPUT_FIELDS {
        row.insert(field.to_owned(), json!([]));
    }
    row.insert("group".to_owned(), json!(group));
    row.insert("name".to_owned(), json!(name));
    row.insert(
        "scopeAcceptance".to_owned(),
        exchange::scope_export::acceptance(&Value::Null),
    );
    Value::Object(row)
}

/// 検査で除外した入力の行。除外の行を作る全ての経路（拒否の診断と入口の失敗）がこれを使う。
/// `rustDiagnostic` は、拒否の診断で除外した行だけが持つ。
fn excluded_input(
    group: &str,
    name: &str,
    excluded: Vec<String>,
    diagnostic: Option<Value>,
) -> Value {
    assert!(
        !excluded.is_empty(),
        "{name}: excluded input without a reason"
    );
    let mut row = empty_input(group, name);
    row["excluded"] = json!(excluded);
    if let Some(diagnostic) = diagnostic {
        row["rustDiagnostic"] = diagnostic;
    }
    row
}

/// corpus の入力の行を書き出したときの最上位の欄と値。交換の直列化が補う欄を含めるため、
/// 最上位だけを写した行を同じ直列化に通して読み直す。深い入れ子の行を丸ごと読み直さないためであり、
/// 受理の行は欄の名前だけを照らすので値を写さない。直列化は最上位の行に、値でなく欄の組で欄を補う。
fn written_input_row(input: &Value) -> Value {
    let object = input.as_object().expect("input row object");
    let excluded = object
        .get("excluded")
        .and_then(Value::as_array)
        .is_some_and(|reasons| !reasons.is_empty());
    let shallow: serde_json::Map<String, Value> = object
        .iter()
        .map(|(key, value)| {
            let value = if excluded || matches!(key.as_str(), "group" | "name" | "excluded") {
                value.clone()
            } else {
                Value::Null
            };
            (key.clone(), value)
        })
        .collect();
    serde_json::from_slice(
        &exchange::to_vec(exchange::Document::Corpus, &Value::Object(shallow))
            .expect("exchange input"),
    )
    .expect("written exchange input")
}

/// 書き出した corpus の入力の行の欄の集合を、Lean の読者の欄の一覧と照らす。
/// 除外の行に限り `rustDiagnostic` を許し、除外の行の宣言と表の欄は空でなければならない。
/// 空でない欄を上書きして隠さず、誤りとする。
fn check_written_input_fields(written: &Value) -> Result<(), String> {
    let row = written.as_object().ok_or("input row is not an object")?;
    let name = row.get("name").cloned().unwrap_or(Value::Null);
    let excluded = !row
        .get("excluded")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{name}: input row without excluded"))?
        .is_empty();
    let mut fields: std::collections::BTreeSet<&str> = row.keys().map(String::as_str).collect();
    if excluded {
        fields.remove("rustDiagnostic");
    }
    let expected: std::collections::BTreeSet<&str> = INPUT_FIELDS.into_iter().collect();
    if fields != expected {
        let missing: Vec<_> = expected.difference(&fields).collect();
        let extra: Vec<_> = fields.difference(&expected).collect();
        return Err(format!(
            "{name}: input fields differ from the reader: missing {missing:?}, extra {extra:?}"
        ));
    }
    if excluded {
        for field in INPUT_FIELDS {
            if matches!(field, "group" | "name" | "excluded" | "scopeAcceptance") {
                continue;
            }
            if row.get(field) != Some(&json!([])) {
                return Err(format!("{name}: excluded input with a non-empty {field}"));
            }
        }
    }
    Ok(())
}

// corpus と各表は同じ入力順で直ちに書き、注釈と分類の件数だけを保持する。
struct CorpusStream {
    #[cfg(feature = "formal-exchange")]
    intervals: interval::manifest::Export,
    inputs: exchange::InputStream,
    builtins: exchange::InputStream,
    declarations: exchange::InputStream,
    coverage: exchange::InputStream,
    annotations: std::collections::BTreeMap<String, [usize; 2]>,
    counts: [usize; 3],
}

impl CorpusStream {
    fn new(output: &Path, prefix: &str) -> Self {
        Self {
            #[cfg(feature = "formal-exchange")]
            intervals: interval::manifest::Export::new(&output.join(format!("{prefix}interval"))),
            inputs: exchange::InputStream::new(
                output,
                &format!("{prefix}corpus"),
                exchange::Document::Corpus,
            ),
            builtins: exchange::InputStream::new(
                output,
                &format!("{prefix}builtins"),
                exchange::Document::Table,
            ),
            declarations: exchange::InputStream::new(
                output,
                &format!("{prefix}stdlib"),
                exchange::Document::Stdlib,
            ),
            coverage: exchange::InputStream::new(
                output,
                &format!("{prefix}coverage"),
                exchange::Document::Coverage,
            ),
            annotations: export_annotations(&[]),
            counts: [0; 3],
        }
    }

    fn push(
        &mut self,
        input: Value,
        tables: Vec<Value>,
        declarations: Vec<Value>,
        coverage: Vec<Value>,
    ) {
        // 除外入力も読者が先に読むため、通常の変換を通らない入口の失敗も検査する。
        assert_eq!(
            input["scopeAcceptance"]
                .as_object()
                .expect("scopeAcceptance object")
                .keys()
                .map(String::as_str)
                .collect::<std::collections::BTreeSet<_>>(),
            ["patterns", "hosts", "limits"].into_iter().collect(),
            "{}: scopeAcceptance fields",
            input["name"]
        );
        let empty_acceptance = exchange::scope_export::acceptance(&Value::Null);
        assert_eq!(
            input["scopeAcceptance"]["limits"], empty_acceptance["limits"],
            "{}: scopeAcceptance limits",
            input["name"]
        );
        let class =
            if !input["excluded"].as_array().unwrap().is_empty() {
                assert_eq!(
                    input["scopeAcceptance"], empty_acceptance,
                    "{}: excluded scopeAcceptance",
                    input["name"]
                );
                2
            } else if input["definitions"].as_array().unwrap().iter().any(|d| {
                d["scope"].get("inScope").is_some() || d["scope"].get("accessor").is_some()
            }) {
                0
            } else {
                1
            };
        if class == 2 {
            // 除外の行は空の雛形（`excluded_input`）から作る。欄をここで補ったり上書きしたりすると、
            // 雛形を通らない経路の欠けや、空でない値を隠すので、書いた行の欄を下で照らすだけにする。
            assert!(tables.is_empty() && declarations.is_empty() && coverage.is_empty());
            self.builtins
                .push(&json!({"group":input["group"],"name":input["name"],
                "primitives":[],"effects":[],"dataDecls":[]}));
            self.declarations
                .push(&json!({"group":input["group"],"name":input["name"],
                "functions":[],"impls":[],"standardRefs":[]}));
            self.coverage
                .push(&json!({"group":input["group"],"name":input["name"],
                "matches":[],"bindings":[]}));
        } else {
            assert_eq!(
                (tables.len(), declarations.len(), coverage.len()),
                (1, 1, 1)
            );
        }
        // 書き出す形（交換の直列化で補う欄を含む）の最上位の欄を、Lean の読者の欄の一覧と照らす。
        check_written_input_fields(&written_input_row(&input))
            .unwrap_or_else(|error| panic!("{error}"));
        self.counts[class] += 1;
        for (kind, counts) in export_annotations(std::slice::from_ref(&input)) {
            let total = self.annotations.entry(kind).or_default();
            total[0] += counts[0];
            total[1] += counts[1];
        }
        self.inputs.push(&input);
        for table in tables {
            self.builtins.push(&table);
        }
        for declaration in declarations {
            self.declarations.push(&declaration);
        }
        for item in coverage {
            self.coverage.push(&item);
        }
    }

    fn export(
        &mut self,
        group: &str,
        name: &str,
        checked: pipeline::CheckResult,
        stdlib: &pipeline::CheckedProgram,
    ) {
        let mut tables = vec![];
        #[cfg(feature = "formal-exchange")]
        self.intervals.push(group, name, &checked, stdlib);
        let mut declarations = vec![];
        let mut coverage = vec![];
        let input = export(
            group,
            name,
            checked,
            Some((&mut tables, &mut declarations, stdlib)),
            &mut coverage,
        );
        self.push(input, tables, declarations, coverage);
    }

    fn finish(self, output: &Path, stem: &str) {
        #[cfg(feature = "formal-exchange")]
        self.intervals.finish();
        let identity = exchange::catalog::identity().expect("standard catalog identity");
        let [corpus, builtins, stdlib] = program::headers(&identity, &self.annotations);
        self.inputs
            .finish(&output.join(format!("{stem}-corpus.json")), corpus);
        self.builtins
            .finish(&output.join(format!("{stem}-builtins.json")), builtins);
        self.declarations
            .finish(&output.join(format!("{stem}-stdlib.json")), stdlib);
        self.coverage.finish(
            &output.join(format!("{stem}-coverage.json")),
            json!({"version":COVERAGE_PROGRAM_VERSION}),
        );
    }
}

// 関門: Rust が単純な Refinement.check を消去した形と Lean の脱糖の差を固定する。
#[test]
fn exports_refinement_check_core_exchange() {
    let name = "refinement-check-core.bnt";
    let checked = pipeline::check_text(
        name,
        exchange::REFINEMENT_CHECK_CORE_SOURCE.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let mut export = named::Export::for_exchange();
    export.push(
        "golden",
        name,
        checked.program.as_ref().unwrap(),
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    let output = export_directory("refinement-check-core").join("refinement-check-core");
    fs::create_dir_all(&output).unwrap();
    export.write(&output);
}

/// 入口の失敗が指すディレクトリを、リポジトリの根からの相対パスに直す。書き出した機械や作業木の場所で
/// corpus のバイト列が変わらないようにするためである（固定の入力表 `routing-manifest.json` と同じ形）。
fn repository_relative_entry_error(
    error: benitoite_cli::cli::filesystem::EntryError,
    relative: &Path,
) -> benitoite_cli::cli::filesystem::EntryError {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    let repo = crate_dir.join("../..").canonicalize().unwrap();
    let dir = crate_dir.strip_prefix(&repo).unwrap().join(relative);
    match error {
        benitoite_cli::cli::filesystem::EntryError::NoMainFile { .. } => {
            benitoite_cli::cli::filesystem::EntryError::NoMainFile { dir }
        }
        // 根を指定しない入口の誤りだけを扱う。根を指定した誤りはここへ来ない。
        other @ (benitoite_cli::cli::filesystem::EntryError::RootNotDirectory { .. }
        | benitoite_cli::cli::filesystem::EntryError::RootWithDirectory { .. }
        | benitoite_cli::cli::filesystem::EntryError::EntryOutsideRoot { .. }
        | benitoite_cli::cli::filesystem::EntryError::EntryInPackage { .. }
        | benitoite_cli::cli::filesystem::EntryError::ConfigEntry { .. }) => other,
    }
}

const FMT_HEADER: &str = "testdata/fmt/header.bnt";

fn check_golden_for_export(
    path: &Path,
    relative: &Path,
    options: CheckOptions,
) -> Result<pipeline::CheckResult, benitoite_cli::cli::filesystem::EntryError> {
    let mut entry = benitoite_cli::cli::filesystem::entry_spec(path)?;
    if relative == Path::new(FMT_HEADER) {
        // 整形ケースと別に、従来の検査が読んだ先頭の依存を調べる。比較キーと位置を保つため、
        // 指定・読み込み先・表示名・根は変えない（設計書 07-04「Tools and locations」）。
        entry.form = benitoite_core::modules::EntryForm::Project;
    }
    Ok(pipeline::check_with_externals(
        &entry,
        &benitoite_cli::cli::filesystem::RealFs,
        options,
        &benitoite_wasmhost::external::WasmChecker,
    ))
}

// 型検査が正しい上限を選んでも、書き出しで属性が失われれば Lean は同じ上限を使えない。
// 全件と同じ書き出しで、属性のある本体と既定値を使う本体を区別して確かめる。
#[test]
fn export_function_proof_steps_golden() {
    let relative = Path::new("testdata/types/function-proof-steps-accepted.bnt");
    let name = relative.to_str().unwrap();
    let checked = check_golden_for_export(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join(relative),
        relative,
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    )
    .unwrap();
    let stdlib = exchange::complete_stdlib().unwrap();
    let save_exchange = std::env::var_os("BENITOITE_SAVE_FUNCTION_PROOF_STEPS_GOLDEN").is_some();
    let output = if save_exchange {
        export_directory("function-proof-steps-golden")
    } else {
        proof_limit_project("function-proof-steps-golden")
    };
    let mut stream = CorpusStream::new(&output, "function-proof-steps-");
    stream.export("golden", name, checked, &stdlib);
    assert_eq!(stream.counts, [1, 0, 0]);
    stream.finish(&output, "function-proof-steps");
    let corpus: Value =
        serde_json::from_slice(&fs::read(output.join("function-proof-steps-corpus.json")).unwrap())
            .unwrap();
    let [input] = corpus["inputs"].as_array().unwrap().as_slice() else {
        panic!("expected one corpus input");
    };
    assert_eq!(input["name"], name);
    let mut limits = std::collections::BTreeMap::from([
        ("increment", (json!(9000), json!(9000))),
        ("main", (Value::Null, json!(100_000))),
    ]);
    for row in input["definitions"].as_array().unwrap() {
        let (name, _) = row["name"].as_str().unwrap().rsplit_once(" (").unwrap();
        let symbol = name.rsplit('.').next().unwrap();
        let (attribute, effective) = limits.remove(symbol).unwrap();
        let surface = &row["scope"]["inScope"]["surface"];
        assert_eq!(surface["header"].get("proofSteps"), Some(&attribute));
        assert_eq!(surface.get("effectiveProofSteps"), Some(&effective));
    }
    assert!(limits.is_empty(), "{limits:?}");
    if !save_exchange {
        fs::remove_dir_all(output).unwrap();
    }
}

// 関門: main.bnt のない入力の除外の文字列を、固定の入力表と同じリポジトリの根からの相対パスで書く。
// 全件の書き出しは長い試験なので、同じ補助を固定の入力表の NoMainFile の全行に当てて確かめる。
// 書き出した機械の作業木の絶対パスが入ると、書き出しのバイト列が機械ごとに変わる。
#[test]
fn entry_failures_use_repository_relative_directories() {
    let routing: Value =
        serde_json::from_str(include_str!("desugar_export/routing-manifest.json")).unwrap();
    let mut checked = 0;
    for entry in routing.as_array().unwrap() {
        let [reason] = entry["excluded"].as_array().unwrap().as_slice() else {
            continue;
        };
        if !reason.as_str().unwrap().starts_with("entry: NoMainFile ") {
            continue;
        }
        let relative = Path::new(entry["name"].as_str().unwrap());
        let error = benitoite_cli::cli::filesystem::check_path(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join(relative),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        )
        .err()
        .unwrap();
        assert_eq!(
            json!(format!(
                "entry: {:?}",
                repository_relative_entry_error(error, relative)
            )),
            *reason,
            "{relative:?}"
        );
        checked += 1;
    }
    assert_eq!(checked, 3);
}

// 関門: testdata に足した入力が固定の入力表に載っていることを、全件の書き出しより先に確かめる。
// 全比較の program-desugar は入力表から期待する件数を数えるため、入力表の取りこぼしは全件を
// 走らせるまで見えない。discover は書き出しと同じ規則で testdata を歩く。入力表の (group, name) の
// 重複と、golden・random 以外の群も拒む。生成入力（random 群）は testdata と比べないが、群の名前は
// 確かめる。
#[test]
fn routing_manifest_matches_discovered_testdata() {
    let routing: Value =
        serde_json::from_str(include_str!("desugar_export/routing-manifest.json")).unwrap();
    let rows = routing.as_array().unwrap();
    let mut counts = std::collections::BTreeMap::new();
    let mut unknown_groups = Vec::new();
    for row in rows {
        let group = row["group"].as_str().unwrap();
        let name = row["name"].as_str().unwrap();
        *counts
            .entry((group.to_owned(), name.to_owned()))
            .or_insert(0usize) += 1;
        if group != "golden" && group != "random" {
            unknown_groups.push(format!("{group}:{name}"));
        }
    }
    let duplicates: Vec<_> = counts
        .iter()
        .filter(|(_, count)| **count > 1)
        .map(|((group, name), _)| format!("{group}:{name}"))
        .collect();
    assert!(
        duplicates.is_empty(),
        "routing-manifest.json has duplicate (group, name) rows: {duplicates:?}"
    );
    assert!(
        unknown_groups.is_empty(),
        "routing-manifest.json has unknown groups: {unknown_groups:?}"
    );
    let manifest: std::collections::BTreeSet<String> = rows
        .iter()
        .filter(|row| row["group"] == "golden")
        .map(|row| {
            format!(
                "{}:{}",
                row["group"].as_str().unwrap(),
                row["name"].as_str().unwrap()
            )
        })
        .collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
    let discovered: std::collections::BTreeSet<String> = discover(&root)
        .into_iter()
        .map(|path| {
            let relative = path.strip_prefix(env!("CARGO_MANIFEST_DIR")).unwrap();
            format!("golden:{}", relative.display())
        })
        .collect();
    let missing: Vec<_> = discovered.difference(&manifest).cloned().collect();
    let extra: Vec<_> = manifest.difference(&discovered).cloned().collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "routing-manifest.json and discovered testdata differ: \
         missing from manifest: {missing:?}; extra in manifest: {extra:?}"
    );
}

// 関門: 公開の脱糖が、独立して証明した Lean の脱糖に対応するという契約を守る。
// 変数の移動、引数の評価順、末尾位置、構成子・演算子の選択の退行を検出する。
// 既存の IR 型検査と VM/参照実行器の比較は、型の付く誤った脱糖を検出できない。
// 本番の API と serde の導出を足さず、公開の AST と各段の出力だけを読む。
// 入力ごとの宣言表を Lean で変換し、prim・構成子の書き出し漏れを検出する。
// 型保存の差分比較だけでは、型検査のための宣言表の欠けや opaque の型引数を検出できない。
// 型検査が受理した表層の照合を Lean の独立した網羅性判定と比較する。
// 既存の手順単独の比較は、実際の型検査が使う型・宣言との対応を検査しない。
#[test]
#[ignore = "formal: BenitoiteFormal の scripts/check-formal.sh が走らせる"]
fn export_desugar_corpus() {
    let start = Instant::now();
    let output = export_directory("desugar-diff");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut named_stream = CorpusStream::new(&output, "named-programs-");
    for path in discover(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("testdata")
            .as_path(),
    ) {
        let relative = path.strip_prefix(env!("CARGO_MANIFEST_DIR")).unwrap();
        let stem = if path.is_dir() {
            path.clone()
        } else {
            path.with_extension("")
        };
        let mode = fs::read_to_string(sidecar(&stem, "mode")).unwrap();
        let options = CheckOptions {
            require_main: mode.trim() != "test",
            deny_warnings: false,
        };
        match check_golden_for_export(&path, relative, options) {
            Ok(checked) => {
                named_stream.export("golden", &relative.display().to_string(), checked, &stdlib)
            }
            Err(error) => {
                let reason = format!(
                    "entry: {:?}",
                    repository_relative_entry_error(error, relative)
                );
                #[cfg(feature = "formal-exchange")]
                named_stream.intervals.unavailable(
                    "golden",
                    &relative.display().to_string(),
                    json!([reason]),
                );
                named_stream.push(
                    excluded_input(
                        "golden",
                        &relative.display().to_string(),
                        vec![reason],
                        None,
                    ),
                    vec![],
                    vec![],
                    vec![],
                );
            }
        }
    }
    for seed in 0..1000 {
        export_generated_input(seed, &output, &mut named_stream, &stdlib);
    }
    let [exported, outside, excluded] = named_stream.counts;
    let total = named_stream.inputs.count;
    assert_eq!(exported + outside + excluded, total);
    assert!(exported > 0, "empty comparison corpus");
    eprintln!(
        "desugar annotations [positions, different from R]: {:?}",
        named_stream.annotations
    );
    named_stream.finish(&output, "named-programs");
    eprintln!(
        "desugar export: {exported} exported, {outside} out of scope, {excluded} excluded (check error); {} inputs; {:.3}s; {}",
        total,
        start.elapsed().as_secs_f64(),
        output.display()
    );
}

// 整形の成功と書き出し用の検査の拒否は別の契約である（設計書 07-04「Tools and locations」）。
#[test]
fn export_fmt_header_preserves_rejection() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FMT_HEADER);
    let checked = check_golden_for_export(
        &path,
        Path::new(FMT_HEADER),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    )
    .unwrap();
    let row = export("golden", FMT_HEADER, checked, None, &mut Vec::new());
    assert_eq!(row["name"], FMT_HEADER);
    assert_eq!(row["excluded"], json!(["Some(E0908)", "Some(E0910)"]));
    assert_eq!(
        row["rustDiagnostic"],
        json!({"code":"E0908","location":{
            "source":FMT_HEADER,"start":39,"end":46,"path":null,"index":null
        }})
    );
}

fn export_generated_input(
    seed: u64,
    output: &Path,
    stream: &mut CorpusStream,
    stdlib: &pipeline::CheckedProgram,
) {
    let generated = generator::generate_formal(seed);
    let name = format!("random-{seed}.bnt");
    // 反例の再現用。生成器の後の変更にも依存しない。
    fs::write(output.join(&name), &generated.source).unwrap();
    let checked = pipeline::check_text(
        &name,
        generated.source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(
        checked.error_count(),
        0,
        "{name}: generated program failed check: {:?}",
        checked.diagnostics
    );
    assert!(named::contracts_well_formed(
        checked.program.as_ref().unwrap()
    ));
    stream.export("random", &name, checked, stdlib);
}

// 全件と同じ入口で、生成範囲の両端から 32 入力を局所検査する。
#[test]
#[ignore = "formal: 生成入力の P1 の局所試行"]
fn export_desugar_corpus_p1_sample() {
    let output = export_directory("p1-generator-sample");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut stream = CorpusStream::new(&output, "named-programs-");
    for seed in (0..16).chain(984..1000) {
        export_generated_input(seed, &output, &mut stream, &stdlib);
    }
    assert_eq!(stream.counts, [32, 0, 0]);
    stream.finish(&output, "named-programs");
}

// 全件と同じ書き出しで、拒否の符号と一次位置を CLI の診断および固定の期待と照合する。
#[test]
fn export_rejection_diagnostics_match_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = export_directory("rejection-diagnostics");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut stream = CorpusStream::new(&output, "rejection-diagnostics-");
    let cases = [
        (
            "testdata/lexical/unterminated_string.bnt",
            "testdata/lexical/unterminated_string.bnt",
            "E0108",
            67,
            78,
        ),
        (
            "testdata/types/refinement-width-implicit-rejected.bnt",
            "testdata/types/refinement-width-implicit-rejected.bnt",
            "E0401",
            56,
            61,
        ),
        (
            "testdata/packages/dependency-root-overlap",
            "testdata/packages/dependency-root-overlap/main.bnt",
            "E0922",
            66,
            69,
        ),
    ];
    for (name, source, code, start, end) in cases {
        let cli = std::process::Command::new(env!("CARGO_BIN_EXE_benitoite"))
            .current_dir(root)
            .args(["check", "--diagnostics=json", name])
            .output()
            .expect("check diagnostic");
        assert_eq!(cli.status.code(), Some(2), "{name}: {cli:?}");
        let diagnostic = String::from_utf8(cli.stderr)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .find(|row| row["severity"] == "error")
            .expect("first CLI error");
        assert_eq!(diagnostic["code"], code, "{name}");
        assert_eq!(diagnostic["primary"]["file"], source, "{name}");
        assert_eq!(diagnostic["primary"]["start"]["offset"], start, "{name}");
        assert_eq!(diagnostic["primary"]["end"]["offset"], end, "{name}");

        let checked = benitoite_cli::cli::filesystem::check_path(
            &root.join(name),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        )
        .unwrap();
        stream.export("golden", name, checked, &stdlib);
    }
    stream.finish(&output, "rejection-diagnostics");
    let corpus: Value = serde_json::from_slice(
        &fs::read(output.join("rejection-diagnostics-corpus.json")).unwrap(),
    )
    .unwrap();
    let rows = corpus["inputs"].as_array().unwrap();
    assert_eq!(rows.len(), cases.len());
    for (row, (name, source, code, start, end)) in rows.iter().zip(cases) {
        assert_eq!(row["name"], name);
        assert_eq!(
            row["rustDiagnostic"],
            json!({"code": code, "location": {
                "source": source, "start": start, "end": end, "path": null, "index": null
            }}),
            "{name}"
        );
    }
}

// 関門: 書き出した corpus の行は、受理の行も、診断で除外した行も、入口の失敗で除外した行も、
// Lean の読者の欄の一覧と同じ欄を持つ。除外の行の欄が一つ欠けても、Lean の読者は corpus 全体を断り、
// 全件の比較を走らせるまで分からない。除外の三つの経路を全件の書き出しと同じ入口で通す。
#[test]
fn written_input_rows_have_the_reader_fields() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = export_directory("input-fields");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut stream = CorpusStream::new(&output, "input-fields-");
    let names = [
        "testdata/eval/adt_recursive.bnt",
        "testdata/lexical/unterminated_string.bnt",
    ];
    for name in names {
        let checked = benitoite_cli::cli::filesystem::check_path(
            &root.join(name),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        )
        .unwrap();
        stream.export("golden", name, checked, &stdlib);
    }
    let entry = "testdata/missing-entry";
    let reason = format!(
        "entry: {:?}",
        benitoite_cli::cli::filesystem::EntryError::NoMainFile {
            dir: PathBuf::from("crates/benitoite-cli").join(entry)
        }
    );
    stream.push(
        excluded_input("golden", entry, vec![reason], None),
        vec![],
        vec![],
        vec![],
    );
    assert_eq!(stream.counts[2], 2);
    stream.finish(&output, "input-fields");
    let corpus: Value =
        serde_json::from_slice(&fs::read(output.join("input-fields-corpus.json")).unwrap())
            .unwrap();
    let rows = corpus["inputs"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    for row in rows {
        check_written_input_fields(row).unwrap();
    }
    assert_eq!(rows[0]["excluded"], json!([]));
    assert!(rows[0].get("rustDiagnostic").is_none());
    assert_eq!(rows[1]["excluded"][0], "Some(E0108)");
    assert_eq!(rows[1]["rustDiagnostic"]["code"], "E0108");
    assert_eq!(rows[2]["name"], entry);
    assert!(rows[2].get("rustDiagnostic").is_none());
    for row in &rows[1..] {
        assert_eq!(row["patternConstants"], json!([]), "{}", row["name"]);
    }
    // 負例: 欄の欠け、除外の行の空でない欄、受理の行の拒否の診断を断る。
    let mut missing = rows[1].clone();
    missing.as_object_mut().unwrap().remove("patternConstants");
    let error = check_written_input_fields(&missing).unwrap_err();
    assert!(error.contains("missing [\"patternConstants\"]"), "{error}");
    let mut filled = rows[2].clone();
    filled["patternConstants"] = json!([{"value":{"integer":{"value":1}}}]);
    let error = check_written_input_fields(&filled).unwrap_err();
    assert!(error.contains("non-empty patternConstants"), "{error}");
    let mut diagnosed = rows[0].clone();
    diagnosed["rustDiagnostic"] = rows[1]["rustDiagnostic"].clone();
    let error = check_written_input_fields(&diagnosed).unwrap_err();
    assert!(error.contains("extra [\"rustDiagnostic\"]"), "{error}");
}

// 関門: 独立した非空の入力で、脱糖・型検査・網羅性を同じ出力へ接続する。
// 全件と識別子を分け、六つの正式入口で同じ契約を検査する。
#[test]
fn export_independent_program_exchange() {
    let output = export_directory("independent-program");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut independent = CorpusStream::new(&output, "independent-program-");
    // 呼び出しを含まない本体も、名前を保持して比較する（設計書 07-04「Tools and locations」）。
    let checked = pipeline::check_text(
        "independent-program",
        b"function identity(x: Integer) -> Integer\n return match x with\n case _ -> x\n end match\nend function\n",
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    independent.export("golden", "independent-program", checked, &stdlib);
    independent.finish(&output, "independent-program");
}

// 関門: 範囲で量化した実装を含むプログラムを交換へ書き出す（設計書 07-04「Exchange format versions」）。
// 実装の行の rparams、表層の辞書の implRanges、核の辞書の ranges、メソッドの本体の rangeParams を
// 確かめる。書き出した組は、形式化の実入口の例（RangedImplEntryExamples）の入力の写しと
// バイトで一致しなければならない。写しは formal-shared に置き、形式化の検査の shared の単位が
// 形式化の側の文書との一致を照合する（設計書 07-04「Tools and locations」）。書き出しが変わったら、
// 形式化の側の文書を書き出し直し、その写しを formal-shared に置き直す。
#[test]
fn export_ranged_implementations() {
    let output = export_directory("ranged-impl");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut stream = CorpusStream::new(&output, "ranged-impl-");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/traits");
    let names = [
        "ranged-impl-accept",
        "ranged-impl-contravariant",
        "ranged-impl-run",
        "ranged-impl-dict-argument",
        "ranged-impl-run-range-value",
        "ranged-impl-builtin-type-argument",
    ];
    for name in names {
        let source = fs::read(root.join(format!("{name}.bnt"))).unwrap();
        let checked = pipeline::check_text(
            name,
            &source,
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{name}: {:?}",
            checked.diagnostics
        );
        stream.export("golden", name, checked, &stdlib);
    }
    stream.finish(&output, "ranged-impl");
    let corpus: Value =
        serde_json::from_slice(&fs::read(output.join("ranged-impl-corpus.json")).unwrap()).unwrap();
    let inputs = corpus["inputs"].as_array().expect("corpus inputs");
    assert_eq!(inputs.len(), names.len());
    let text = serde_json::to_string(&corpus).unwrap();
    for input in inputs {
        let name = input["name"].as_str().unwrap();
        assert!(
            input["excluded"].as_array().unwrap().is_empty(),
            "{name}: {}",
            input["excluded"]
        );
        let impls = input["impls"].as_array().expect("implementation rows");
        let ranged: Vec<_> = impls
            .iter()
            .filter(|i| i.get("rparams").is_some())
            .collect();
        assert!(!ranged.is_empty(), "{name}: no ranged implementation row");
        for row in &ranged {
            assert_eq!(row["rparams"], json!(["path"]), "{name}: {row}");
            assert_eq!(row["tparams"], json!([]), "{name}: {row}");
        }
        // 範囲パラメータを持たない実装の行は rparams を書かない（table 10 と corpus 21 の形を保つ）。
        assert!(
            impls
                .iter()
                .filter(|i| i.get("rparams").is_none())
                .all(|i| i.as_object().unwrap().len() == 5),
            "{name}: {impls:?}"
        );
        // メソッドの本体は、実装の範囲パラメータを範囲の文脈に持つ。
        let bodies: Vec<_> = input["definitions"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|d| d["scope"]["inScope"]["surface"].as_object())
            .filter(|s| s["implementation"].is_string() && !s["method"].is_null())
            .collect();
        assert!(
            bodies
                .iter()
                .any(|s| s["header"]["rangeParams"] == json!(["path"])),
            "{name}: no method body with the implementation range"
        );
    }
    for key in ["\"implRanges\"", "\"ranges\""] {
        assert!(text.contains(key), "missing {key} in the exported corpus");
    }
    let copies: [(&str, &[u8]); 3] = [
        (
            "corpus",
            include_bytes!("../formal-shared/Benitoite/Exchange/ranged-impl/corpus.json"),
        ),
        (
            "builtins",
            include_bytes!("../formal-shared/Benitoite/Exchange/ranged-impl/builtins.json"),
        ),
        (
            "stdlib",
            include_bytes!("../formal-shared/Benitoite/Exchange/ranged-impl/stdlib.json"),
        ),
    ];
    for (role, copy) in copies {
        let exported = fs::read(output.join(format!("ranged-impl-{role}.json"))).unwrap();
        assert!(
            exported == copy,
            "ranged-impl-{role}.json differs from the formal-shared copy of the Lean example input"
        );
    }
}

// 関門: 交換形式は Return 直下の ConstRef だけを計算へ置き換える。
// 脱糖の形が変わって値の位置に残った参照を、誤った展開や単なる不一致にしない。
// 型検査済みの入力では現在この形は現れないので、公開のコア出力を変えて境界を検査する。
#[test]
fn export_rejects_constref_in_value_position() {
    use benitoite_core::ir::core_ir::{CompKind, ValKind, VarId};
    let checked = pipeline::check_text(
        "constant-position.bnt",
        b"const fixed: Integer = 7 + 2\nfunction sample() -> Integer\n return fixed\nend function\n",
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.unwrap();
    let mut core = pipeline::desugar_checked(&program).unwrap();
    let (definitions, _, _) = exchange::definitions(&program, &core).expect("exchange definitions");
    let definition = definitions
        .iter()
        .find(|d| d["name"].as_str().unwrap().starts_with("sample ("))
        .unwrap();
    assert!(definition["scope"].get("inScope").is_some());
    let sample = core.defs.iter_mut().find(|d| d.name == "sample").unwrap();
    let CompKind::Return(value) = &sample.body.kind else {
        panic!("sample constant reference is not Return");
    };
    let original = value.clone();
    sample.body.kind = CompKind::Escape(value.clone());
    let (definitions, _, _) = exchange::definitions(&program, &core).expect("exchange definitions");
    let definition = definitions
        .iter()
        .find(|d| d["name"].as_str().unwrap().starts_with("sample ("))
        .unwrap();
    assert_eq!(
        definition["scope"],
        json!({"outOfScope":{"elements":["constant reference outside Return"]}})
    );
    // この理由以外のコアの書き出し漏れは、対象外へ戻して隠さない。
    let sample = core.defs.iter_mut().find(|d| d.name == "sample").unwrap();
    let mut unbound = original;
    unbound.kind = ValKind::Var(VarId(u32::MAX));
    sample.body.kind = CompKind::Return(unbound);
    let (definitions, _, _) = exchange::definitions(&program, &core).expect("exchange definitions");
    let definition = definitions
        .iter()
        .find(|d| d["name"].as_str().unwrap().starts_with("sample ("))
        .unwrap();
    assert_eq!(
        definition["scope"]["inScope"]["core"]["body"]["ret"]["value"],
        json!({"unsupported":{"name":"unbound core variable"}})
    );
}

// 関門: Decimal の仮数を交換形式へ精度を失わず整数として書く契約を守る。
// arbitrary_precision を外すと json! が大きい i128 を拒む退行と、Float への丸めを捕まえる。
// 既存の生成例の受理の検査は最終のバイト列を読まず、この契約には届かない。
#[test]
fn export_preserves_decimal_mantissas_as_exact_json_integers() {
    let checked = pipeline::check_text(
        "decimal-mantissas.bnt",
        b"function sample() -> List[Decimal]\n  return [79228162514264337593543950335m, -79228162514264337593543950335m, 1.25m]\nend function\nfunction main() -> Unit\nend function\n",
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let input = export(
        "decimal",
        "decimal-mantissas.bnt",
        checked,
        None,
        &mut Vec::new(),
    );
    let sample = input["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|definition| definition["name"].as_str().unwrap().starts_with("sample ("))
        .unwrap();
    assert!(sample["scope"].get("inScope").is_some());
    let bytes = exchange::to_vec(exchange::Document::Corpus, sample).unwrap();
    let written = String::from_utf8(bytes).unwrap();
    for decimal in [
        r#""decimal":{"mantissa":79228162514264337593543950335,"scale":0}"#,
        r#""decimal":{"mantissa":-79228162514264337593543950335,"scale":0}"#,
        r#""decimal":{"mantissa":125,"scale":2}"#,
    ] {
        assert!(written.contains(decimal), "missing {decimal}: {written}");
    }
    assert!(
        written.contains(r#""negDecimal":{"mantissa":79228162514264337593543950335,"scale":0}"#)
    );
    assert!(!written.contains(r#""mantissa":""#));
}

// 関門: 最終バイト列で UInt64 の文字列を保つ。IP 用の整数変換が Float64 に
// 及ぶ退行は、材料の Value と Float32 だけの既存テストでは検出できない。
#[test]
fn export_preserves_float64_bits_and_numeric_strings() {
    let checked = pipeline::check_text(
        "float64-bits.bnt",
        b"function sample() -> List[Float]\n  return [1.0, -1.0, -0.0]\nend function\nfunction text() -> String\n  return \"18446744073709551615\"\nend function\nfunction main() -> Unit\nend function\n",
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let input = export(
        "float64",
        "float64-bits.bnt",
        checked,
        None,
        &mut Vec::new(),
    );
    let bytes = exchange::to_vec(exchange::Document::Corpus, &input).unwrap();
    let written: Value = serde_json::from_slice(&bytes).unwrap();
    for expected in [
        json!({"float":{"bits":"4607182418800017408"}}),
        json!({"float":{"bits":"13830554455654793216"}}),
        json!({"float":{"bits":"9223372036854775808"}}),
        json!({"negFloat":{"bits":"13830554455654793216"}}),
        json!({"negFloat":{"bits":"9223372036854775808"}}),
        json!({"string":{"value":"18446744073709551615"}}),
    ] {
        assert!(contains_json(&written, &expected), "missing {expected}");
    }
}

// 関門: ガード内の handle が自分の継続を再開する生成例は、検査と書き出しの対象に残す。
// 生成器が拒否される入力を作る退行と、書き出しがこの形を対象外にする退行を捕まえる。
// CLI の実行テストでは書き出しの対象範囲を確かめられず、専用の差し込み口は不要。
#[test]
fn export_accepts_generated_guard_local_handler() {
    let generated = generator::generate_formal(0);
    let checked = pipeline::check_text(
        "guard-scope.bnt",
        generated.source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let mut exports = named::Export::new();
    exports.push(
        "random",
        "guard-scope.bnt",
        checked.program.as_ref().unwrap(),
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    let input = exports.inputs.pop().unwrap();
    let definitions = input["definitions"].as_array().unwrap();
    let definition = definitions
        .iter()
        .find(|d| {
            d["name"]
                .as_str()
                .unwrap()
                .starts_with("formalPatternGuardLocal (")
        })
        .unwrap();
    assert!(definition["scope"].get("inScope").is_some(), "{definition}");
}

// spec: 01-02 Placeholders for partial application
// 関門: 新しい生成例を公開の書き出しで inScope に保つ。CLI のゴールデンは
// 差分検査の対象外への退行を捕まえない。既存の生成器と export を使い、差し込み口は不要。
#[test]
fn export_accepts_generated_placeholder_escapes() {
    let generated = generator::generate_formal(0);
    let checked = pipeline::check_text(
        "placeholder-escapes.bnt",
        generated.source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let mut exports = named::Export::new();
    exports.push(
        "random",
        "placeholder-escapes.bnt",
        checked.program.as_ref().unwrap(),
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    let input = exports.inputs.pop().unwrap();
    let definitions = input["definitions"].as_array().unwrap();
    for name in ["formalPlaceholderReturn", "formalPlaceholderTry"] {
        let definition = definitions
            .iter()
            .find(|d| {
                d["name"]
                    .as_str()
                    .unwrap()
                    .starts_with(&format!("{name} ("))
            })
            .unwrap();
        assert!(definition["scope"].get("inScope").is_some(), "{definition}");
    }
}

// 型注釈の出力だけを、独立した新形式の表層・期待コアへ渡す。
// 宣言とラムダの新形式への接続は、契約の出どころを確定した後に行う。
#[test]
fn export_named_types_smoke() {
    let output = export_directory("named-types");
    let source = "type Callback[T] = function(value: T) -> T\nfunction identity(callback: Callback[Integer]) -> Callback[Integer]\n return callback\nend function";
    let checked = pipeline::check_text(
        "named-types.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let p = checked.program.unwrap();
    let scheme = p
        .types
        .decl_types
        .iter()
        .find(|(id, _)| p.resolved.bindings.get(*id).unwrap().name == "identity")
        .unwrap()
        .1;
    let ty = exchange::named_type(&p, &scheme.params[0]);
    let integer = json!({"base":{"name":"Integer"}});
    let expected = json!({"fn":{"names":["value"],"params":[integer],"ret":integer,"eff":[]}});
    assert_eq!(ty, expected);
    assert_eq!(exchange::named_type(&p, &scheme.ret), expected);
    let header = |ty: Value| json!({"tparams":[],"neffs":0,"effParams":[],"names":["callback"],"params":[ty],"ret":ty,"eff":[]});
    let surface = json!({"package":"root","header":header(ty.clone()),"dictParams":[],"body":{"last":{"expr":{"returnE":{"ret":ty,"inner":{"local":{"index":0}}}}}},"implementation":null,"method":null,"supers":[],"effectiveProofSteps":null});
    // この期待コアは脱糖の出力を使わず、独立した型と変数の規則から書く。
    let core = json!({"header":header(expected),"body":{"ret":{"value":{"var":{"index":0}}}},"lambdaEffects":[],"supers":[]});
    // 固定した Lean 入力の版と、Rust の現在の書き出しの版を独立に保つ
    // （設計書 07-04「Correspondence with 01-12」）。
    let input = named::input(
        "named-types",
        vec![json!({"name":"identity (fn:1)","annotations":{},
            "scope":{"inScope":{"surface":surface,"core":core}}})],
    );
    named::write_tables(&output, "named-types", &p, &input);
}

// 関門: 旧 identity/make と、非 Top の通常ソースの純粋 API・File 操作を同じ交換へ渡す。
// 必須入力・採用四上限・解析したパターン・候補原子の欠落は、Top だけの旧例では捕まらない。
// 標準 Result の成功腕の交換名も守り、本番の差し込み口は増やさない。
#[test]
fn export_named_declarations_smoke() {
    let output = export_directory("named-declarations");
    let source = include_bytes!("desugar_export/named-declarations.bnt");
    fs::write(output.join("named-declarations.bnt"), source).unwrap();
    let checked = pipeline::check_text(
        "named-declarations.bnt",
        source,
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let p = checked.program.unwrap();
    let core = pipeline::desugar_checked(&p).unwrap();
    let definitions = exchange::named_definitions(&p, &core);
    assert_eq!(definitions.len(), 5);
    let identity = &definitions
        .iter()
        .find(|d| d["name"].as_str().unwrap().starts_with("identity ("))
        .unwrap()["scope"]["inScope"];
    assert_eq!(identity["surface"]["header"]["names"], json!(["actual"]));
    assert_eq!(identity["core"]["header"]["names"], json!(["actual"]));
    let make = &definitions
        .iter()
        .find(|d| d["name"].as_str().unwrap().starts_with("make ("))
        .unwrap()["scope"]["inScope"];
    let integer = json!({"base":{"name":"Integer"}});
    assert_eq!(
        make["surface"]["header"]["ret"],
        json!({"fn":{"names":["value"],"params":[integer],"ret":integer,"eff":[]}})
    );
    assert!(contains_json(&make["surface"]["body"], &json!(["value"])));
    assert_eq!(
        make["core"]["body"],
        json!({"ret":{"value":{"lam":{"names":["value"],"params":[integer],"body":{"ret":{"value":{"var":{"index":1}}}}}}}})
    );
    let mut input = named::input("named-declarations", definitions);
    let table = exchange::attach_metadata(
        &p,
        &mut input,
        &exchange::complete_stdlib().expect("checked standard library"),
        &mut Value::Null,
    )
    .expect("exchange metadata");
    let result = table["dataDecls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["typeName"] == "Result")
        .unwrap();
    assert_eq!(result["ctors"][0]["name"], "Ok");
    assert_eq!(
        input["scopeAcceptance"]["limits"],
        json!({"body":{"operations":16384,"items":512},"whole":{"operations":65536,"items":2048}})
    );
    assert!(contains_json(
        &input["scopeAcceptance"]["patterns"],
        &json!({"text":"/data/**","range":{"path":{"tree":["data"]}}})
    ));
    assert!(contains_json(
        &input["definitions"],
        &json!({"fixed":{"path":{"tree":["data"]}}})
    ));
    assert!(contains_json(
        &input["scopeAcceptance"]["hosts"],
        &json!({"text":"*.Example.com","pattern":{"name":{"one":["example","com"]}}})
    ));
    assert!(!contains_json(&input["candidates"], &json!({"rvar":0})));
    assert!(contains_json(
        &input["candidates"],
        &json!({"name":{"value":"IO.File.Read","ix":{"fixed":{"path":{"tree":["data"]}}}}})
    ));

    named::write_tables(&output, "named-declarations", &p, &input);
}

// 関門: 実ソースの辞書の全呼び出しを版16/8の五形式へ渡す。
// 対象外と空の比較は失敗にし、独立したLeanの六入口が結果を照合する。
#[test]
fn export_batch2_op() {
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/formal-batch2-op");
    fs::create_dir_all(&output).unwrap();
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut export = named::Export::for_exchange();
    for &(name, declarations, expression, expected) in operation_dictionaries::CASES {
        let source = operation_dictionaries::source(declarations, expression, expected)
            + "\nfunction coverage(value: Integer) -> Integer\n return match value with case _ -> 0 end match\nend function\n";
        let checked = pipeline::check_text(
            name,
            source.as_bytes(),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{name}: {:?}",
            checked.diagnostics
        );
        let program = checked.program.as_ref().unwrap();
        export.push("golden", name, program, &stdlib);
        let input = export.inputs.last().unwrap();
        assert_eq!(input["excluded"], json!([]));
        let definitions = input["definitions"].as_array().unwrap();
        assert!(definitions.len() >= 2, "{name}: empty comparison");
        for definition in definitions {
            assert!(
                definition["scope"].get("inScope").is_some(),
                "{name}: {definition}"
            );
        }
        fs::write(output.join(format!("{name}.bnt")), source).unwrap();
    }
    write_batch2(&output, export);
}

// 全域の束縛とサロゲート前後の範囲を、実ソースから六入口へ接続する。
#[test]
fn export_batch2_character() {
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/formal-batch2-character");
    fs::create_dir_all(&output).unwrap();
    let source = include_str!("../testdata/patterns/p1-character-domain.bnt");
    let checked = pipeline::check_text(
        "character-domain",
        source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let mut export = named::Export::for_exchange();
    export.push(
        "golden",
        "character-domain",
        checked.program.as_ref().unwrap(),
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    assert_eq!(export.inputs[0]["excluded"], json!([]));
    let definitions = export.inputs[0]["definitions"].as_array().unwrap();
    assert_eq!(definitions.len(), 4);
    assert_eq!(
        definitions
            .iter()
            .map(|definition| definition["name"]
                .as_str()
                .unwrap()
                .split_once(" (")
                .unwrap()
                .0)
            .collect::<Vec<_>>(),
        vec![
            "classify",
            "correlatedBoolean",
            "correlatedCharacter",
            "main"
        ]
    );
    write_batch2(&output, export);
    // 独立の文字全域の入力と同じ形を、本番の判定 API で書き出す。
    let ty = benitoite_core::types::Ty::Con(
        benitoite_core::types::TyCon::Builtin(
            benitoite_core::types::builtin::BuiltinTypeId::CHARACTER,
        ),
        vec![],
        benitoite_core::types::builtin::RangeIndex::TOP,
    );
    write_batch2_coverage(&output, &ty, json!({"kind":"character","args":[]}));
    fs::write(output.join("character-domain.bnt"), source).unwrap();
}

fn write_batch2(output: &Path, export: named::Export) {
    export.write_to(output, "");
    fs::rename(
        output.join("coverage.json"),
        output.join("coverage-program.json"),
    )
    .unwrap();
    let ty = benitoite_core::types::Ty::Con(
        benitoite_core::types::TyCon::Builtin(
            benitoite_core::types::builtin::BuiltinTypeId::INTEGER,
        ),
        vec![],
        benitoite_core::types::builtin::RangeIndex::TOP,
    );
    write_batch2_coverage(output, &ty, json!({"kind":"integer","args":[]}));
}

fn write_batch2_coverage(output: &Path, ty: &benitoite_core::types::Ty, ty_json: Value) {
    // 単独の網羅性とプログラム内の網羅性は異なる交換形式である。
    use benitoite_core::typeck::patterns::{
        ArmPats, CoverageView, MatchIssue, Pat, check_binding, check_match,
    };
    use benitoite_core::types::AdtTable;
    let table = AdtTable::default();
    let view = CoverageView::new();
    let pattern = if ty
        == &benitoite_core::types::Ty::Con(
            benitoite_core::types::TyCon::Builtin(
                benitoite_core::types::builtin::BuiltinTypeId::CHARACTER,
            ),
            vec![],
            benitoite_core::types::builtin::RangeIndex::TOP,
        ) {
        Pat::CharacterRange('\0', '\u{10ffff}')
    } else {
        Pat::Wild
    };
    let pattern_json = if matches!(pattern, Pat::CharacterRange(..)) {
        json!({"kind":"characterRange","lo":0,"hi":0x10ffff})
    } else {
        json!({"kind":"wild"})
    };
    let checked = check_match(
        ty,
        &[ArmPats {
            alts: vec![pattern.clone()],
            guarded: false,
        }],
        &table,
        &view,
    )
    .unwrap();
    let binding = check_binding(ty, &pattern, &table, &view).unwrap();
    let mut uncovered = None;
    let mut unreachable = Vec::new();
    for issue in checked.issues {
        match issue {
            MatchIssue::NonExhaustive { witness, .. } => uncovered = Some(witness),
            MatchIssue::Unreachable {
                arm,
                alt,
                covered_by,
            } => unreachable.push(json!({"arm":arm,"alt":alt,"coveredBy":covered_by})),
        }
    }
    let cases = [
        json!({"name":"batch2-result-coverage","decls":[],"package":"root","coverageView":[],
        "ty":ty_json,"arms":[{"guarded":false,"alts":[pattern_json.clone()]}],
        "pattern":pattern_json,"expected":{"exhaustive":uncovered.is_none(),"uncovered":uncovered,"unreachable":unreachable},
        "irrefutable":binding.witness.is_none(),"irrefutableWitness":binding.witness}),
    ];
    fs::write(
        output.join("coverage.json"),
        exchange::to_vec(
            exchange::Document::Coverage,
            &json!({"version":8,"seedXor":0,"randomCases":0,
        "boundaryCases":cases.len(),"kinds":{},"cases":cases}),
        )
        .unwrap(),
    )
    .unwrap();
}

// 関門: Fail の型・節・署名由来の Q を実ソースから独立の Lean 検査へ渡す。
// VM の成功だけでは交換の欠落を検出できず、既存の書き出しを用いる。
#[test]
fn export_batch2_failure() {
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/formal-batch2-failure");
    fs::create_dir_all(&output).unwrap();
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut export = named::Export::for_exchange();
    let mut coverage_type = None;
    for (name, source) in [
        (
            "failure-polymorphic",
            r#"import Benitoite.Unofficial.Failure
function raiseValue[T, E](error: E) -> T uses Failure.Fail[E]
  return Failure.raise(error)
end function
function capture[T, E, effect Rest](body: function() -> T uses Failure.Fail[E], Rest) -> Result[T, E] uses Rest
  return Failure.toResult(body: body)
end function
function nested(value: Integer) -> Result[Integer, String]
  return Failure.toResult(body: lambda() return Failure.fromResult(Result.Ok(value)) end lambda)
end function
function coverage(value: function(input: Integer) -> Integer uses Failure.Fail[String]) -> Integer
  return match value with case _ -> 0 end match
end function
"#,
        ),
        (
            "failure-handlers",
            r#"import Benitoite.Unofficial.Failure
function translated() -> Integer uses Failure.Fail[Integer]
  return handle Failure.raise("inner") with
    case Failure.raise(error) -> Failure.raise(String.characterCount(error))
  end handle
end function
function capture[E](body: function() -> Integer uses Failure.Fail[E]) -> Result[Integer, E]
  return handle Result.Ok(body()) with
    case Failure.raise(error) -> Result.Error(error)
  end handle
end function
function latent(body: function() -> Integer uses Failure.Fail[String]) -> function() -> Integer uses Failure.Fail[String]
  return body
end function
function nestedType(body: function() -> Integer uses Failure.Fail[function() -> String uses Failure.Fail[Integer]]) -> Integer uses Failure.Fail[function() -> String uses Failure.Fail[Integer]]
  return body()
end function
"#,
        ),
        (
            "failure-values",
            r#"import Benitoite.Unofficial.Failure
trait Attempt[T]
  function attempt[effect Rest](value: T, body: function() -> Integer uses Failure.Fail[String], Rest) -> Result[Integer, String] uses Rest
end trait
implement Attempt[Integer]
  function attempt[effect Rest](value: Integer, body: function() -> Integer uses Failure.Fail[String], Rest) -> Result[Integer, String] uses Rest
    return Failure.toResult(body: body)
  end function
end implement
function throughMethod[effect Rest](body: function() -> Integer uses Failure.Fail[String], Rest) -> Result[Integer, String] uses Rest
  return Attempt.attempt(value: 0, body: body)
end function
function partial(error: String) -> Integer uses Failure.Fail[String]
  bind fail: function(error: String) -> Integer uses Failure.Fail[String] <- Failure.raise(error: _)
  return error |> fail
end function
function pipe(error: String) -> Integer uses Failure.Fail[String]
  return error |> Failure.raise
end function
"#,
        ),
        (
            "failure-nofail",
            r#"import Benitoite.Unofficial.Failure
function capture[effect Rest](body: function() -> Integer uses Failure.Fail[String], Rest) -> Result[Integer, String] uses Rest
  return Failure.toResult(body: body)
end function
"#,
        ),
    ] {
        let checked = pipeline::check_text(
            name,
            source.as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{name}: {:?}",
            checked.diagnostics
        );
        let program = checked.program.as_ref().unwrap();
        if name == "failure-polymorphic" {
            let ty = program
                .types
                .decl_types
                .iter()
                .find(|(id, _)| program.resolved.bindings.get(*id).unwrap().name == "coverage")
                .unwrap()
                .1
                .params[0]
                .clone();
            let encoded = exchange::named_type(program, &ty);
            let integer = json!({"kind":"integer","args":[]});
            let function = &encoded["fn"];
            assert_eq!(function["names"], json!(["input"]));
            coverage_type = Some((
                ty,
                json!({"kind":"function","names":function["names"],
                "params":[integer],"ret":integer,"eff":function["eff"]}),
            ));
        }
        export.push("golden", name, program, &stdlib);
        let input = export.inputs.last().unwrap();
        assert_eq!(input["excluded"], json!([]));
        assert!(!input["definitions"].as_array().unwrap().is_empty());
        for definition in input["definitions"].as_array().unwrap() {
            assert!(
                definition["scope"].get("inScope").is_some(),
                "{name}: {definition}"
            );
        }
        fs::write(output.join(format!("{name}.bnt")), source).unwrap();
        if name == "failure-nofail" {
            let rejected_source = source.replace("uses Failure.Fail[String], Rest", "uses Rest");
            let rejected = pipeline::check_text(
                "failure-nofail-rejected",
                rejected_source.as_bytes(),
                CheckOptions {
                    require_main: false,
                    deny_warnings: false,
                },
            );
            assert_eq!(rejected.error_count(), 1, "{:?}", rejected.diagnostics);
            assert_eq!(
                rejected.diagnostics[0].code,
                Some(benitoite_core::diag::DiagCode::E0515)
            );
            fs::write(output.join("failure-nofail-rejected.bnt"), rejected_source).unwrap();
        }
    }
    write_batch2(&output, export);
    let (ty, ty_json) = coverage_type.unwrap();
    write_batch2_coverage(&output, &ty, ty_json);
}

// 関門: 署名と表の書き出しを、独立した期待値と照合する。
#[test]
fn export_scope_tables_smoke() {
    scope_tables::scope_tables_smoke();
}

fn checked_program(name: &str, source: &str) -> pipeline::CheckedProgram {
    pipeline::check_text(
        name,
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    )
    .program
    .unwrap_or_else(|| panic!("program not checked"))
}

// 型検査と脱糖だけでは、交換で定数の篩が失われても検出できない
// （設計書 01-12「Elaborated surface syntax and surface typing」）。
#[test]
fn export_refined_constant_with_matching_core_type() {
    let program = checked_program(
        "refined-constant.bnt",
        include_str!("desugar_export/refined-constant.bnt"),
    );
    let core = pipeline::desugar_checked(&program).unwrap();
    let position = |name| core.consts.iter().position(|d| d.name == name).unwrap();
    let threshold = position("threshold");
    let label = position("label");
    let key = format!("const:{}", core.consts[threshold].binding.0);
    let (_, constants, _) = exchange::definitions(&program, &core).expect("exchange definitions");
    let constant = constants
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == key)
        .expect("refined constant");
    assert_eq!(
        constant["ty"],
        json!({"refined":{"base":{"base":{"name":"Integer"}},
            "predicate":{"lt":{"left":{"integer":{"value":1}},"right":{"var":{"index":0}}}}}})
    );

    let mut wrong_binding = core.clone();
    wrong_binding.consts[threshold].binding = core.consts[label].binding;
    wrong_binding.consts[label].binding = core.consts[threshold].binding;
    let mut wrong_type = core.clone();
    wrong_type.consts[threshold].ty = core.consts[label].ty.clone();
    for (case, invalid) in [
        ("swapped constant bindings", wrong_binding),
        ("changed core type", wrong_type),
    ] {
        let error = exchange::definitions(&program, &invalid).err().expect(case);
        assert!(
            error.starts_with("constant type differs for "),
            "{case}: {error}"
        );
    }
}

#[test]
fn constant_proof_steps_follow_the_declaration_through_export() {
    use benitoite_cli::cli::filesystem::RealFs;
    use benitoite_core::modules::settings::LimitOverrides;
    use benitoite_core::proof::query::LimitSource;
    use std::num::NonZeroU64;

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/constant-proof-steps");
    let dir = proof_limit_project("export-constant-limits");
    fs::create_dir_all(dir.join("dep")).unwrap();
    fs::copy(
        fixture.join("dependency/dep/Values.bnt"),
        dir.join("dep/Values.bnt"),
    )
    .unwrap();
    let config = fs::read_to_string(fixture.join("dependency/dep/package.bnt")).unwrap();
    let root_config = fs::read_to_string(fixture.join("dependency/package.bnt")).unwrap();
    let original = fs::read_to_string(fixture.join("dependency/main.bnt")).unwrap();
    fs::write(
        dir.join("main.bnt"),
        original.replace(
            "function value()",
            r#"const nested: refinement(v: Integer) where 0 < v end refinement = Values.positive

trait Fetch[T]
  function fetch(value: T) -> Integer
end trait

implement Fetch[Unit]
  @proofSteps(1)
  function fetch(value: Unit) -> Integer
    return nested
  end function
end implement

function value()"#,
        ),
    )
    .unwrap();
    fs::write(
        dir.join("package.bnt"),
        root_config.replace("\"1\"", "\"17000\""),
    )
    .unwrap();
    let dependency_limit = |steps: u64| {
        fs::write(
            dir.join("dep/package.bnt"),
            format!("{config}limits\nproof-steps \"{steps}\"\nend limits\n"),
        )
        .unwrap();
    };
    dependency_limit(23_000);

    let check = |path: &Path, cli: Option<u64>| {
        pipeline::check_with_limits(
            &benitoite_cli::cli::filesystem::entry_spec(path).unwrap(),
            &RealFs,
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
            &LimitOverrides {
                proof_steps: cli.and_then(NonZeroU64::new),
                ..Default::default()
            },
        )
    };
    let stdlib = exchange::complete_stdlib().unwrap();
    let single = fixture.join("single.bnt");
    let dependency = fixture.join("dependency");
    for (path, cli, dependency, nested, consumer) in [
        (
            &single,
            None,
            (100_000, LimitSource::Default),
            None,
            "value",
        ),
        (
            &dependency,
            None,
            (100_000, LimitSource::Default),
            None,
            "value",
        ),
        (
            &dir,
            None,
            (23_000, LimitSource::DependencyPackage),
            Some((17_000, LimitSource::EntryPackage)),
            "fetch",
        ),
        (
            &dir,
            Some(10_000),
            (23_000, LimitSource::DependencyPackage),
            Some((10_000, LimitSource::CommandLine)),
            "fetch",
        ),
    ] {
        let checked = check(path, cli);
        assert_eq!(
            checked.error_count(),
            0,
            "{path:?}: {:?}",
            checked.diagnostics
        );
        let p = checked.program.unwrap();
        let core = pipeline::desugar_checked(&p).unwrap();
        let (input, coverage) =
            program::typed_input("fixture", "constant-limits", &p, &core).unwrap();
        let (parts, _) = program::catalog_parts(&p, &core, &stdlib, input, coverage).unwrap();
        let mut expected =
            std::collections::BTreeMap::from([("base", dependency), ("positive", dependency)]);
        if let Some(nested) = nested {
            expected.insert("nested", nested);
        }
        let mut names = std::collections::BTreeMap::new();
        for row in parts.corpus["constants"].as_array().unwrap() {
            let constant = core
                .consts
                .iter()
                .find(|c| row["name"] == format!("const:{}", c.binding.0))
                .unwrap();
            let name = constant.name.rsplit('.').next().unwrap();
            let (value, source) = expected.remove(name).unwrap();
            let selected = p
                .types
                .selected_constant_proof_steps(constant.binding)
                .unwrap();
            assert_eq!((selected.value, selected.source), (value, source));
            assert_eq!(row["effectiveProofSteps"], json!(selected.value));
            names.insert(name, row);
        }
        assert!(expected.is_empty(), "{expected:?}");
        assert_eq!(
            names["positive"]["body"]["constName"]["name"],
            names["base"]["name"]
        );
        if nested.is_some() {
            assert_eq!(
                names["nested"]["body"]["constName"]["name"],
                names["positive"]["name"]
            );
        }
        let body = parts.corpus["definitions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| {
                row["name"]
                    .as_str()
                    .unwrap()
                    .split_once(" (")
                    .unwrap()
                    .0
                    .rsplit('.')
                    .next()
                    == Some(consumer)
            })
            .unwrap();
        let surface = &body["scope"]["inScope"]["surface"];
        assert_eq!(surface["effectiveProofSteps"], 1);
        assert_eq!(!surface["method"].is_null(), consumer == "fetch");
    }

    let reject = |path: &Path, cli, file: &str, expression: &str| {
        let checked = check(path, cli);
        assert!(checked.program.is_none());
        assert!(
            checked.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == Some(benitoite_core::diag::DiagCode::E0475)
                    && diagnostic.primary.as_ref().is_some_and(|label| {
                        let span = label.span;
                        let source = checked.sources.get(span.file).unwrap();
                        let start = usize::try_from(span.start.0).unwrap();
                        let end = usize::try_from(span.end.0).unwrap();
                        source.name().ends_with(file)
                            && &source.text()[start..end] == expression.as_bytes()
                    })
            }),
            "{path:?}: {:?}",
            checked.diagnostics
        );
    };
    reject(&single, Some(1), "single.bnt", "20");
    dependency_limit(1);
    reject(&dir, Some(10_000), "Values.bnt", "20");
    dependency_limit(23_000);
    let main = dir.join("main.bnt");
    let source = fs::read_to_string(&main).unwrap();
    fs::write(
        &main,
        source
            .replace(
                "fetch(value: T) -> Integer",
                "fetch(value: T) -> refinement(v: Integer) where -1 < v",
            )
            .replace(
                "fetch(value: Unit) -> Integer",
                "fetch(value: Unit) -> refinement(v: Integer) where -1 < v",
            ),
    )
    .unwrap();
    reject(&dir, None, "main.bnt", "nested");
    fs::remove_dir_all(dir).unwrap();
}

// 関門: UserRefinedEntryExamples.summaryJson の guard と同じ header・let・型引数を出す。
#[test]
fn export_accepts_refined_type_in_user_positions() {
    let source = "type NonEmpty = refinement(v: List[Integer]) where 0 < List.length(v)\n\
        function probe(xs: NonEmpty) -> NonEmpty\n\
          bind ys <- id(value: xs)\n return ys\nend function\n\
        function id[T](value: T) -> T\n return value\nend function\n";
    let actual = refined_user_definitions(source);
    let expected = lean_user_refined_json("summaryJson");
    assert_user_surfaces(&actual, &expected);
    // record_origins も同じ型の出力を通り、篩のある式の材料を保持する。
    let program = checked_program("summary-interval", source);
    let core = pipeline::desugar_checked(&program).unwrap();
    let material = exchange::definitions_recorded(&program, &core, true)
        .expect("exchange definitions")
        .0;
    let refined =
        &expected["input"]["definitions"][0]["scope"]["inScope"]["surface"]["header"]["params"][0];
    assert_eq!(material[0]["params"][0], *refined);
    assert_eq!(material[0]["type"], *refined);
    assert_eq!(material[0]["outside"], json!([]));
    let mut pending = vec![&material[0]["body"]];
    let mut typed_origins = 0;
    while let Some(value) = pending.pop() {
        if value.get("$interval").is_some() && value["$interval"]["type"] == *refined {
            typed_origins += 1;
        }
        match value {
            Value::Object(o) => pending.extend(o.values()),
            Value::Array(a) => pending.extend(a),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    assert!(typed_origins >= 2);
    // summaryBeyondJson は同じ header のまま結果に長さ0を要求し、実入口が拒否する。
    let rejected = pipeline::check_text(
        "summary-beyond",
        source
            .replace(
                "return ys",
                "bind empty: refinement(v: List[Integer]) where List.length(v) = 0 <- ys\n return ys",
            )
            .as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert!(rejected.program.is_none());
    assert!(
        rejected
            .diagnostics
            .iter()
            .any(|d| d.code == Some(benitoite_core::diag::DiagCode::E0474))
    );
    // RefinedJson.encodeTy は算術の形の利用者の述語も保持する。生成した算術結果だけを
    // 基の型で読む例外が、宣言・明示の束縛・型引数へ及ばないことを同じ境界で確かめる。
    let arithmetic = refined_user_definitions(
        "function probe(x: Integer, y: refinement(v: Integer) where v = x + 1) -> refinement(v: Integer) where v = x + 1\n bind z: refinement(v: Integer) where v = x + 1 <- y\n bind result <- id(value: z)\n return result\nend function\nfunction id[T](value: T) -> T\n return value\nend function\n",
    );
    let surface = &arithmetic[0]["scope"]["inScope"]["surface"];
    let expected = json!({"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"add":{"left":{"var":{"index":2}},"right":{"integer":{"value":1}}}}}}}});
    assert_eq!(surface["header"]["ret"], expected);
    assert_eq!(surface["body"]["bind"]["ty"], expected);
    let mut argument = expected;
    argument["refined"]["predicate"]["eq"]["right"]["add"]["left"]["var"]["index"] = json!(3);
    assert_eq!(
        surface["body"]["bind"]["rest"]["bind"]["expr"]["call"]["callee"]["funName"]["tys"][0],
        argument
    );
}

fn lean_user_refined_json(name: &str) -> Value {
    lean_example_json(
        include_str!("../formal-shared/Benitoite/Exchange/UserRefinedEntryExamples.lean"),
        name,
    )
}

fn lean_standard_refined_json(name: &str) -> Value {
    lean_example_json(
        include_str!("../formal-shared/Benitoite/Exchange/StandardRefinedEntryExamples.lean"),
        name,
    )
}

// Lean の例の `private def <name> : String := r#"…"#` の字面を JSON として読む。
fn lean_example_json(lean: &str, name: &str) -> Value {
    let start = format!("private def {name} : String := r#\"\n");
    let text = lean
        .split_once(&start)
        .unwrap()
        .1
        .split_once("\n\"#")
        .unwrap()
        .0;
    serde_json::from_str(text).unwrap()
}

fn refined_user_definitions(source: &str) -> Vec<Value> {
    let checked = pipeline::check_text(
        "user-refined",
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.unwrap();
    let core = pipeline::desugar_checked(&program).unwrap();
    let definitions = exchange::named_definitions(&program, &core);
    serde_json::from_slice(
        &exchange::to_vec(exchange::Document::Corpus, &json!(definitions)).unwrap(),
    )
    .unwrap()
}

fn join_fields(value: &Value, count: &mut usize) {
    match value {
        Value::Object(map) => {
            if map.contains_key("join") {
                *count += 1;
            }
            for child in map.values() {
                join_fields(child, count);
            }
        }
        Value::Array(items) => {
            for item in items {
                join_fields(item, count);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

#[test]
fn destination_join_guides_follow_visible_locals() {
    for (source, expected_guides) in [
        (
            "function need(n: Integer, k: refinement(v: Integer) where v <= n) -> Unit\n  ()\nend function\nfunction f(c: Boolean, n: refinement(v: Integer) where 2 <= v) -> Unit\n  need(n: n, k: if c then 1 else 2 end if)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            1usize,
        ),
        (
            "function need(n: Integer, k: refinement(v: Integer) where v <= n) -> Unit\n  ()\nend function\nfunction f(c: Boolean) -> Unit\n  bind n <- 5\n  need(n: n, k: if c then 1 else 2 end if)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            1,
        ),
        (
            "function g() -> refinement(v: Integer) where 2 <= v\n  return 2\nend function\nfunction need(n: Integer, k: refinement(v: Integer) where v <= n) -> Unit\n  ()\nend function\nfunction f(c: Boolean) -> Unit\n  need(n: g(), k: if c then 1 else 2 end if)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            0,
        ),
    ] {
        let checked = pipeline::check_text(
            "destination-guide.bnt",
            source.as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{source}\n{:?}",
            checked.diagnostics
        );
        let program = checked.program.as_ref().unwrap();
        assert_eq!(
            program.types.join_guides.iter().count(),
            expected_guides,
            "{source}"
        );
    }
}

#[test]
fn literal_call_argument_gets_automatic_join_guide() {
    let source = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(c: Boolean) -> Unit\n  needPositive(n: if c then 1 else 2 end if)\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let checked = pipeline::check_text(
        "literal-call.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.as_ref().unwrap();
    assert_eq!(program.types.join_guides.iter().count(), 1);
}

#[test]
fn candidate_join_guides_are_exported_with_join_fields() {
    let source = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\n\nrecord PosBox\n  value: refinement(v: Integer) where 0 < v\nend record\n\nrecord PosPair\n  left: Integer\n  right: refinement(v: Integer) where 0 < v\nend record\n\nfunction clampPos(x: Integer) -> refinement(v: Integer) where 0 < v\n  return if x > 0 then x else 1 end if\nend function\n\nfunction pickOne(c: Boolean) -> Integer\n  bind y <- if c then 1 else 2 end if\n  needPositive(n: y)\n  return y\nend function\n\nfunction branchCtx(x: Integer) -> Integer\n  bind y <- if x > 0 then x else 1 end if\n  needPositive(n: y)\n  return y\nend function\n\nfunction ctorPos(x: Integer) -> PosBox\n  return PosBox(value: if x > 0 then x else 1 end if)\nend function\n\nfunction recordPos(x: Integer) -> PosPair\n  return PosPair(left: 1, right: if x > 0 then x else 1 end if)\nend function\n\nfunction takeList(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  ()\nend function\n\nfunction listPos(x: Integer) -> Unit\n  bind xs <- [1, if x > 0 then x else 1 end if]\n  takeList(xs: xs)\n  ()\nend function\n\nfunction pipePos(x: Integer) -> Unit\n  if x > 0 then x else 1 end if |> needPositive()\n  ()\nend function\n\nfunction chain(x: Integer) -> Integer\n  bind y <- if x > 0 then x else if x = 0 then 1 else 2 end if\n  needPositive(n: y)\n  return y\nend function\n\nfunction main() -> Unit\n  bind _ <- clampPos(x: 5)\n  bind _ <- pickOne(c: true)\n  bind _ <- branchCtx(x: 5)\n  bind _ <- ctorPos(x: 5)\n  bind _ <- recordPos(x: 5)\n  listPos(x: 5)\n  pipePos(x: 5)\n  bind _ <- chain(x: 5)\n  ()\nend function\n";
    let definitions = refined_user_definitions(source);
    let mut count = 0;
    join_fields(&Value::Array(definitions), &mut count);
    // clampPos は期待の型が篩付きなので候補の案内を書かない。pickOne・branchCtx・
    // ctorPos・recordPos・listPos・pipePos の 6 箇所と、入れ子の else if の
    // 内側・外側の 2 箇所に join が入る。
    assert_eq!(count, 8);
    let clamp = refined_user_definitions(
        "function clampPos(x: Integer) -> refinement(v: Integer) where 0 < v\n  return if x > 0 then x else 1 end if\nend function\n",
    );
    let mut clamp_count = 0;
    join_fields(&Value::Array(clamp), &mut clamp_count);
    assert_eq!(clamp_count, 0);
}

#[test]
fn failure_raise_join_exports_join_guide_and_result_type() {
    let source = "import Benitoite.Unofficial.Failure\nfunction needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction raiseJoin(c: Boolean, x: refinement(v: Integer) where 0 < v) -> Integer uses Failure.Fail[String]\n  bind y <- if c then x else Failure.raise(error: \"bad\") end if\n  needPositive(n: y)\n  return y\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let definitions = refined_user_definitions(source);
    let text = Value::Array(definitions).to_string();
    let mut count = 0;
    join_fields(&serde_json::from_str(&text).unwrap(), &mut count);
    assert_eq!(count, 1, "{text}");
    assert!(text.contains("\"join\""), "{text}");
    assert!(
        text.contains("\"raise\"") && text.contains("\"refined\""),
        "{text}"
    );
}

#[test]
fn accepted_join_program_keeps_baseline_queries() {
    let source = "function needOr(a: Integer, k: Integer, b: refinement(v: Integer) where v >= k or v = a) -> Unit\n  return ()\nend function\n@proofSteps(25000)\nfunction wasAccepted(c: Boolean, p: refinement(v: Integer) where 0 < v, x0: Integer, x: Integer, w: refinement(u: Unit) where x = x0 or x = x0 + 1 or x = x0 + 2 or x = x0 + 3) -> Unit\n  bind y <- if c then 1 else 2 end if\n  needOr(a: y, k: x0, b: x)\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let checked = pipeline::check_text(
        "accepted-join.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    assert_eq!(checked.proof_steps.conditions.total, 1);
    assert_eq!(checked.proof_steps.conditions.proved, 1);
    assert_eq!(checked.proof_steps.max_used, 23954);
    assert_eq!(checked.proof_steps.total_used, 23954);
    assert_eq!(checked.proof_steps.work.queries, 1);
    let definitions = refined_user_definitions(source);
    let mut count = 0;
    join_fields(&Value::Array(definitions), &mut count);
    assert_eq!(count, 0);
}

#[test]
fn reference_class_and_mixed_data_rows() {
    for source in [
        "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction useRef(r: Reference[Integer]) -> Unit uses State\n  return ()\nend function\nfunction now(c: Boolean, x: refinement(v: Integer) where 0 < v) -> Unit uses State\n  bind y <- if c then x else 1 end if\n  needPositive(n: y)\n  bind r <- Reference.new(value: y)\n  useRef(r: r)\nend function\nfunction main() -> Unit uses State\n  now(c: true, x: 5)\nend function\n",
        "trait Show[T]\n  function show(x: T) -> String\nend trait\nimplement Show[Integer]\n  function show(x: Integer) -> String\n    return \"int\"\n  end function\nend implement\nfunction needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction genericShow[T: Show](value: T) -> String\n  return Show.show(x: value)\nend function\nfunction pickOne(c: Boolean) -> Integer\n  bind y <- if c then 1 else 2 end if\n  needPositive(n: y)\n  return y\nend function\nfunction main() -> Unit\n  bind _ <- genericShow(value: 1)\n  bind _ <- pickOne(c: true)\n  ()\nend function\n",
        "function need2(a: Integer, k: refinement(v: Integer) where 0 <= v) -> Integer\n  return k\nend function\nfunction need3(a: Integer, k: refinement(v: Integer) where 0 <= v, m: refinement(v: Integer) where v = 0) -> Integer\n  return m\nend function\nfunction f1(x: Integer) -> Integer\n  return need2(a: x, k: if x >= 0 then x else 0 end if)\nend function\nfunction f2(x: Integer) -> Integer\n  return need3(a: x, k: if x >= 0 then x else 0 end if, m: if x >= 0 then 0 else 0 end if)\nend function\nfunction main() -> Unit\n  bind _ <- f1(x: 5)\n  bind _ <- f2(x: 5)\n  ()\nend function\n",
        "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(c: Boolean) -> Unit\n  needPositive(n: if c then 1 else 2 end if)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
        "function isNonneg(k: refinement(v: Integer) where 0 <= v) -> Boolean\n  return true\nend function\nfunction andRight(x: Integer, y: Integer, c: Boolean) -> Integer\n  if 0 <= x and 0 <= y and isNonneg(k: if c then x else y end if) then\n    return 1\n  end if\n  return 0\nend function\nfunction orRight(x: Integer, y: Integer, c: Boolean) -> Integer\n  if 0 <= x or 0 <= y and isNonneg(k: if c then 1 else 2 end if) then\n    return 1\n  end if\n  return 0\nend function\nfunction main() -> Unit\n  bind _ <- andRight(x: 5, y: 2, c: true)\n  bind _ <- orRight(x: 5, y: 2, c: true)\n  ()\nend function\n",
    ] {
        let checked = pipeline::check_text(
            "accepted.bnt",
            source.as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{source}\n{:?}",
            checked.diagnostics
        );
    }
    let mixed = "data Color\n  Red\n  Green\nend data\ndata Shape\n  Circle(Integer)\n  Square(Integer)\nend data\nfunction needRed(c: refinement(v: Color) where Color.isRed(v)) -> Unit\n  ()\nend function\nfunction needShape(s: refinement(v: Shape) where not Shape.isCircle(v)) -> Unit\n  ()\nend function\nfunction mixed(flag: Boolean, s: refinement(v: Shape) where not Shape.isCircle(v)) -> Unit\n  needShape(s: s)\n  bind c <- if flag then Color.Red else Color.Green end if\n  needRed(c: c)\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let checked = pipeline::check_text(
        "mixed-data.bnt",
        mixed.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert!(
        checked
            .diagnostics
            .iter()
            .any(|d| d.code == Some(benitoite_core::diag::DiagCode::E0474)),
        "{:?}",
        checked.diagnostics
    );
}

fn assert_user_surfaces(actual: &[Value], expected: &Value) {
    let expected = expected["input"]["definitions"].as_array().unwrap();
    assert_eq!(actual.len(), expected.len());
    let all_actual = actual;
    let all_expected = expected;
    for (actual, expected) in actual.iter().zip(expected) {
        let mut actual = actual["scope"]["inScope"]["surface"].clone();
        // 束縛番号は各プログラムで異なる。宣言順の同じ関数へ名前だけを対応させる。
        let mut text = serde_json::to_string(&actual).unwrap();
        for (a, e) in all_actual.iter().zip(all_expected) {
            let a = a["name"]
                .as_str()
                .unwrap()
                .split_once('(')
                .unwrap()
                .1
                .trim_end_matches(')');
            let e = e["name"]
                .as_str()
                .unwrap()
                .split_once('(')
                .unwrap()
                .1
                .trim_end_matches(')');
            text = text.replace(&format!("\"{a}\""), &format!("\"{e}\""));
        }
        actual = serde_json::from_str(&text).unwrap();
        let expected = &expected["scope"]["inScope"]["surface"];
        assert!(actual.is_object());
        for field in ["header", "dictParams", "implementation", "method", "supers"] {
            assert_eq!(actual[field], expected[field], "{field}");
        }
        let mut body = actual["body"].clone();
        // summary/local の guard は末尾の値を直接書く。Rust のソースは return が必要なので、
        // その構文の包みだけを投影する。clamp の guard は returnE 自体を比較する。
        if !serde_json::to_string(&expected["body"])
            .unwrap()
            .contains("returnE")
        {
            project_tail_returns(&mut body);
        }
        assert_eq!(body, expected["body"], "body");
    }
}

// 関門: UserRefinedEntryExamples の直接値・非値・文脈から出る層を実際の型の位置で照合する。
#[test]
fn export_refined_call_results_follow_lean_closing() {
    for (name, source) in [
        // E_CallDirectValues / localJson: 元の局所に置換する一層、除去0。
        (
            "localJson",
            "function probe(x: Integer) -> refinement(r: Integer) where r = x\n bind y <- same(n: x)\n return y\nend function\n",
        ),
        // 値でない引数を隠れた束縛へ出す（設計書 02-05「Hoisting non-value arguments」）。
        // 出した局所は値なので localJson と同じ一層が残る（nonvalueHoistedJson）。
        // 出さない位置の closeCallResult（非値を読む一層の除去）は、下の opaque と mixed が通す。
        (
            "nonvalueHoistedJson",
            "function probe(x: Integer) -> Integer\n bind y <- same(n: block\n x\n end block)\n return y\nend function\n",
        ),
        // outerType / escapingJson: 内側0、束縛の文脈を出る時1層を除去する。
        (
            "escapingJson",
            "function probe(x: Integer) -> Integer\n bind y <- block\n bind z <- same(n: x)\n same(n: z)\n end block\n return y\nend function\n",
        ),
    ] {
        let source = format!(
            "{source}function same(n: Integer) -> refinement(r: Integer) where r = n\n return n\nend function\n"
        );
        let actual = refined_user_definitions(&source);
        assert_user_surfaces(&actual, &lean_user_refined_json(name));
        let body = &actual[0]["scope"]["inScope"]["surface"]["body"];
        let ty = if name == "nonvalueHoistedJson" {
            assert_eq!(body["bind"]["ty"], json!({"base":{"name":"Integer"}}));
            &body["bind"]["rest"]["bind"]["ty"]
        } else {
            &body["bind"]["ty"]
        };
        let retained = usize::from(ty.get("refined").is_some());
        let dropped = usize::from(name == "escapingJson");
        assert_eq!(1 - retained, dropped, "{name}: dropped layers");
        if name == "escapingJson" {
            let inner = &actual[0]["scope"]["inScope"]["surface"]["body"]["bind"]["expr"]["block"]
                ["body"]["bind"]["ty"];
            assert_eq!(usize::from(inner.get("refined").is_some()), 1);
        }
    }
    // CheckOuterValues.slots / simultaneousImage: 値と非値の引数が混ざる旧分岐でも、
    // 元の局所を読む層は残り、後の型引数では一つ増えた文脈の番号へ写る。
    let mixed = refined_user_definitions(
        "function probe(x: Integer) -> Unit\n bind a <- same(n: x, flag: block true end block)\n bind b <- id(value: a)\n ()\nend function\nfunction same(n: Integer, flag: Boolean) -> refinement(r: Integer) where r = n\n return n\nend function\nfunction id[T](value: T) -> T\n return value\nend function\n",
    );
    let body = &mixed[0]["scope"]["inScope"]["surface"]["body"];
    let mut expected = json!({"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}});
    assert_eq!(body["bind"]["ty"], expected);
    expected["refined"]["predicate"]["eq"]["right"]["var"]["index"] = json!(2);
    assert_eq!(
        body["bind"]["rest"]["bind"]["expr"]["call"]["callee"]["funName"]["tys"][0],
        expected
    );
    // closeCallResult は呼び出しごとに閉じる。内側の呼び出しの依存列は、外側の式の型
    // （リストの要素の型、record・構成子・呼び出しの頭の型引数）でも同じ一層に閉じる。
    // 値の引数は localJson と同じ一層（元の局所 x、結果の層の中で var 1）、値でない引数は
    // nonvalueJson と同じく層を除いた Integer である。外側の型を内側の呼び出しより先に
    // 書き出すと、閉じ方が未登録の ArgSlot を引いて止まる。
    // 外側の式は、結果型が引数を読まない `keep` の引数に置く。`return` の直下の呼び出しの
    // 結果型が引数を読むと、値でない引数を隠れた束縛へ出すので（設計書 02-05「Hoisting
    // non-value arguments」）、内側の呼び出しが外側の式の型の中に残らない。
    let nested = refined_user_definitions(
        "record Box[T]\n  value: T\nend record\n\
         function listed(x: Integer) -> Integer\n return keep(v: List.length(xs: [same(n: x)]))\nend function\n\
         function boxed(x: Integer) -> Box[Integer]\n return Box(value: same(n: x))\nend function\n\
         function paired(x: Integer) -> Integer\n return keep(v: Pair.second(Pair(same(n: x), 1)))\nend function\n\
         function opaque(x: Integer) -> Integer\n return keep(v: List.length(xs: [same(n: block\n x\n end block)]))\nend function\n\
         function same(n: Integer) -> refinement(r: Integer) where r = n\n return n\nend function\n\
         function keep(v: Integer) -> Integer\n return v\nend function\n",
    );
    let inner = |name: &str| -> Value {
        let prefix = format!("{name} (");
        let returned = nested
            .iter()
            .find(|d| d["name"].as_str().unwrap().starts_with(&prefix))
            .unwrap()["scope"]["inScope"]["surface"]["body"]["last"]["expr"]["returnE"]["inner"]
            .clone();
        if name == "boxed" {
            returned
        } else {
            returned["call"]["args"][0].clone()
        }
    };
    let kept = json!({"refined":{"base":{"base":{"name":"Integer"}},"predicate":{"eq":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}});
    let integer = json!({"base":{"name":"Integer"}});
    let listed = inner("listed");
    let boxed = inner("boxed");
    let paired = inner("paired");
    let opaque = inner("opaque");
    for (position, actual, expected) in [
        (
            "list elem",
            &listed["call"]["args"][0]["list"]["elem"],
            &kept,
        ),
        (
            "call head tys",
            &listed["call"]["callee"]["primName"]["tys"][0],
            &kept,
        ),
        ("record tys", &boxed["record"]["tys"][0], &kept),
        (
            "constructor tys",
            &paired["call"]["args"][0]["conCall"]["tys"][0],
            &kept,
        ),
        (
            "nonvalue list elem",
            &opaque["call"]["args"][0]["list"]["elem"],
            &integer,
        ),
        (
            "nonvalue call head tys",
            &opaque["call"]["callee"]["primName"]["tys"][0],
            &integer,
        ),
    ] {
        assert_eq!(actual, expected, "{position}");
    }
    // localBeyondJson の拒否: 元の引数より小さいとする主張は示せない。
    let bad = pipeline::check_text("local-beyond", b"function probe(x: Integer) -> refinement(r: Integer) where r < x\n bind y <- same(n: x)\n return y\nend function\nfunction same(n: Integer) -> refinement(r: Integer) where r = n\n return n\nend function\n", CheckOptions { require_main: false, deny_warnings: false });
    assert!(bad.program.is_none());
    assert!(
        bad.diagnostics
            .iter()
            .any(|d| d.code == Some(benitoite_core::diag::DiagCode::E0474))
    );
}

fn project_tail_returns(value: &mut Value) {
    if let Some(inner) = value.get("returnE") {
        assert_eq!(inner["ret"], json!({"base":{"name":"Unit"}}));
        *value = inner["inner"].clone();
    }
    match value {
        Value::Array(values) => values.iter_mut().for_each(project_tail_returns),
        Value::Object(fields) => fields.values_mut().for_each(project_tail_returns),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

// 関門: 値でない引数を隠れた束縛へ出す形（設計書 02-05「Hoisting non-value arguments」）を、
// UserRefinedEntryExamples の三つの独立入力と照合する。Lean はこの表層を既存の規則
// （B_Bind・E_CallDirectValues）で受理する（#guard accepted）。結果型は篩を持たせず、
// 論理の照会（証明書の要る問い）を作らない形にした。出した局所を読む層が束縛の型に
// 残ることは、Lean の #guard が型の字面で確かめる。
// - hoistedBindJson: 束縛の右辺の入れ子の呼出し。内側の呼出しを出す（P2-b の形）。
// - hoistedContraJson: 結果の関数型の引数（負の位置）が引数を読む呼出し。値でない引数を出す（P3）。
//   P3 の `seed + 1` の形は、出さずに手で書いた `bind y <- seed + 1` と同じく、加算の関係の照会に
//   Lean の証明書が要るので、ここでは呼出しの引数にした。
// - hoistedReturnOpJson: return の右辺の演算。被演算子の呼出しと、その引数の呼出しを順に出す（r10）。
const HOISTED_EXAMPLES: [(&str, &str); 3] = [
    (
        "hoistedBindJson",
        "function probe(seed: Integer) -> Integer\n bind m <- same(n: same(n: seed))\n return m\nend function\nfunction same(n: Integer) -> refinement(r: Integer) where r = n\n return n\nend function\n",
    ),
    (
        "hoistedContraJson",
        "function probe(seed: Integer) -> Integer\n bind f <- contra(n: same(n: seed))\n return 0\nend function\nfunction contra(n: Integer) -> function(x: refinement(v: Integer) where v = n) -> Integer\n return lambda(x: refinement(v: Integer) where v = n) -> Integer\n return x\n end lambda\nend function\nfunction same(n: Integer) -> refinement(r: Integer) where r = n\n return n\nend function\n",
    ),
    (
        "hoistedReturnOpJson",
        "function probe(seed: Integer) -> Integer\n return same(n: same(n: seed)) + 1\nend function\nfunction same(n: Integer) -> refinement(r: Integer) where r = n\n return n\nend function\n",
    ),
];

#[test]
fn export_hoisted_arguments_follow_lean_examples() {
    for (name, source) in HOISTED_EXAMPLES {
        let actual = refined_user_definitions(source);
        assert_user_surfaces(&actual, &lean_user_refined_json(name));
    }
}

// 関門: StandardOperatorPrecision.entries の比較48行と、UserRefinedEntryExamples.clampRefinedJson を照合する。
#[test]
fn export_refined_comparisons_match_lean_json() {
    let operators = exchange::operators();
    for kind in [
        "Integer8",
        "Integer16",
        "Integer32",
        "Integer",
        "UnsignedInteger16",
        "UnsignedInteger32",
        "UnsignedInteger64",
        "Byte",
        "Character",
        "Float32",
        "Float",
        "Decimal",
    ] {
        for (op, name) in [
            ("lt", "less"),
            ("le", "lessOrEqual"),
            ("gt", "greater"),
            ("ge", "greaterOrEqual"),
        ] {
            // StandardOperatorPrecision.Entry.name / entries、StandardOrderResponse.name。
            let entry = operators
                .iter()
                .find(|e| e["op"] == op && e["operand"] == json!({"base":{"name":kind}}))
                .unwrap();
            assert_eq!(entry["name"], format!("%{kind}.{name}.refined"));
        }
    }
    // StandardEqualityPrecision.Entry.name / entries。十五のスカラーの型ごとの等号の別名。
    for kind in [
        "Integer8",
        "Integer16",
        "Integer32",
        "Integer",
        "UnsignedInteger16",
        "UnsignedInteger32",
        "UnsignedInteger64",
        "Byte",
        "Character",
        "Float32",
        "Float",
        "Decimal",
        "Boolean",
        "String",
        "Unit",
    ] {
        for (op, name) in [("eq", "equal"), ("ne", "notEqual")] {
            let entry = operators
                .iter()
                .find(|e| e["op"] == op && e["operand"] == json!({"base":{"name":kind}}))
                .unwrap();
            assert_eq!(entry["name"], format!("%{kind}.{name}.refined"));
        }
    }
    // 精密な比較へ切り替える範囲に無い演算子の通常名を維持する。被演算子を問わない
    // `%eq`・`%ne` の行は、スカラーでない型のために別名の後ろに残す。
    for (op, name) in [
        ("add", "%Integer.add"),
        ("mul", "%Integer.multiply"),
        ("eq", "%eq"),
        ("ne", "%ne"),
    ] {
        let entry = operators
            .iter()
            .find(|e| {
                e["op"] == op
                    && if op == "eq" || op == "ne" {
                        e["operand"].is_null()
                    } else {
                        e["operand"] == json!({"base":{"name":"Integer"}})
                    }
            })
            .unwrap();
        assert_eq!(entry["name"], name);
    }
    let source = "function probe(low: Integer, high: refinement(h: Integer) where low <= h, r: Integer)\n -> refinement(x: Integer) where low <= x and x <= high\n if low <= r then\n if r <= high then\n return r\n end if\n return high\n end if\n return low\nend function\n";
    let expected = lean_user_refined_json("clampRefinedJson");
    let actual = refined_user_definitions(source);
    assert_user_surfaces(&actual, &expected);
    // 証明書は呼出側が明示する有限な入力である。既存の logicCertificates 欄へ含め、
    // ExchangeJson が空の既定値で上書きしないことも実際の出力で確かめる。
    // 比較の事実は比較そのものなので、Lean は証明書なしでも受理する（accepted
    // clampStatementsNoCertificatesJson）。clampRefinedJson は一つの反証を渡し、それを壊した
    // clampBadCertificateJson を断ることで、渡した証明書を読むことを確かめる。
    let mut input = json!({"group":"refinement_domains","name":"scalarClampStatementsRefined","excluded":[],"definitions":actual,
        "constants":[],"ops":[],"effects":[],"primOps":[],"classes":[],"impls":[],
        "logicCertificates":expected["input"]["logicCertificates"]});
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let checked = checked_program("clamp", source);
    let mut coverage = json!({});
    let builtins = exchange::attach_metadata(&checked, &mut input, &stdlib, &mut coverage)
        .expect("exchange metadata");
    let selected: Vec<_> = operators
        .into_iter()
        .filter(|e| e["op"] == "le" && e["operand"] == json!({"base":{"name":"Integer"}}))
        .collect();
    let core = pipeline::desugar_checked(&checked).unwrap();
    let declarations = exchange::named_stdlib_declarations(&checked, &core, &input)
        .expect("standard declarations");
    let corpus =
        json!({"input":input,"builtins":builtins,"stdlib":declarations,"operators":selected});
    let written: Value =
        serde_json::from_slice(&exchange::to_vec(exchange::Document::Corpus, &corpus).unwrap())
            .unwrap();
    // 実際の標準表は未使用の拡張可能な data も持つ。既存の coverageView の追加分だけは
    // 最小の Lean 入力に無いため、型・本体・契約の字面の比較から投影する。
    let mut actual_surface =
        written["input"]["definitions"][0]["scope"]["inScope"]["surface"].clone();
    let mut expected_surface =
        expected["input"]["definitions"][0]["scope"]["inScope"]["surface"].clone();
    actual_surface
        .as_object_mut()
        .unwrap()
        .remove("coverageView");
    expected_surface
        .as_object_mut()
        .unwrap()
        .remove("coverageView");
    // 独立の Lean 入力は上限を選ばない。設定・属性のない Rust 入力の期待は既定値。
    expected_surface["effectiveProofSteps"] = json!(100_000);
    assert_eq!(actual_surface, expected_surface);
    // 標準の表に既存の未使用の実装があることは、最小の guard の表との字面の差である。
    // この入力は標準の関数を参照しないので、宣言の functions は双方とも空である。
    assert_eq!(
        written["stdlib"]["functions"],
        expected["stdlib"]["functions"]
    );
    assert_eq!(written["operators"], expected["operators"]);
    assert_eq!(
        written["input"]["logicCertificates"],
        expected["input"]["logicCertificates"]
    );
    assert_eq!(
        written["input"]["logicCertificates"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    // 比較の枝で示した結果を H・E・T に通す。CheckInfer の tel の番号に従い、
    // got を一つ束縛した後の型引数では low/high がそれぞれ4/3になる。
    let usage = format!(
        "{}\nfunction use(low: Integer, high: refinement(h: Integer) where low <= h, r: Integer) -> refinement(x: Integer) where low <= x and x <= high\n bind got <- clamp(low: low, high: high, r: r)\n bind same <- id(value: got)\n return same\nend function\nfunction id[T](value: T) -> T\n return value\nend function\n",
        source.replace("function probe(", "function clamp(")
    );
    let all = refined_user_definitions(&usage);
    let use_body = &all[1]["scope"]["inScope"]["surface"];
    let contract =
        &expected["input"]["definitions"][0]["scope"]["inScope"]["surface"]["header"]["ret"];
    assert_eq!(use_body["header"]["ret"], *contract);
    assert_eq!(use_body["body"]["bind"]["ty"], *contract);
    let argument =
        &use_body["body"]["bind"]["rest"]["bind"]["expr"]["call"]["callee"]["funName"]["tys"][0];
    let mut shifted = contract.clone();
    shifted["refined"]["predicate"]["and"]["left"]["le"]["left"]["var"]["index"] = json!(4);
    shifted["refined"]["predicate"]["and"]["right"]["le"]["right"]["var"]["index"] = json!(3);
    assert_eq!(*argument, shifted);
    // clampBadReturnJson の guard と同じ、不正な return high -> return r の対照。
    let bad = pipeline::check_text(
        "clamp-beyond",
        source.replace("return high", "return r").as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert!(bad.program.is_none());
    assert!(
        bad.diagnostics
            .iter()
            .any(|d| d.code == Some(benitoite_core::diag::DiagCode::E0474))
    );
}

// 関門: 型の外側の篩を読まずに分解すると落ちる六位置を、同じ交換の境界で照合する。
#[test]
fn export_refined_types_in_destructured_positions() {
    use benitoite_core::syntax::ast as a;
    use benitoite_core::types::{
        Ty,
        refine::{BinderName, Pred},
    };
    let source = "import Benitoite.Trait\nrecord Box\n value: Integer\nend record\n\
        function identity[T: Trait.Show](value: T) -> T\n return value\nend function\n\
        function probe(x: Integer, b: Box, o: Option[Integer]) -> Option[Integer]\n\
        bind called <- identity(value: x)\n\
        bind xs <- [x]\n\
        bind f <- lambda(value: Integer) return value end lambda\n\
        bind text <- \"${x}\"\n\
        bind updated <- Box(..b, value: x)\n\
        bind n <- try o or return\n\
        return Option.Some(n)\nend function\n";
    let wrap = |ty: Ty| {
        let refined = Ty::refined(ty.clone(), BinderName("v".into()), Pred::False);
        assert_ne!(refined, ty);
        refined
    };
    // CheckInfer の fn/list/interp/record/try の分解は core（篩を除いた外形）を読む。
    // 篩自体の出力は RefinedJson.encodeTy に従い、ここで消すことは検査しない。
    for position in [
        "dictionary",
        "list",
        "lambda",
        "interpolation",
        "record base",
        "try return",
    ] {
        let mut p = checked_program("destructured", source);
        let core = pipeline::desugar_checked(&p).unwrap();
        let baseline = exchange::named_definitions(&p, &core);
        let probe = p
            .asts
            .iter()
            .flat_map(|ast| &ast.decls)
            .find_map(|d| match &d.item {
                a::Item::Fn(f) if f.name.text == "probe" => Some(f.clone()),
                a::Item::Fn(_)
                | a::Item::Const(_)
                | a::Item::Data(_)
                | a::Item::Alias(_)
                | a::Item::ExternalType(_)
                | a::Item::Record(_)
                | a::Item::Trait(_)
                | a::Item::Effect(_)
                | a::Item::Impl(_)
                | a::Item::Error(_) => None,
            })
            .unwrap();
        let binds: Vec<_> = probe
            .body
            .as_ref()
            .unwrap()
            .stmts
            .iter()
            .filter_map(|s| match s {
                a::Stmt::Bind(b) => Some(b.as_ref()),
                a::Stmt::Expr(_) | a::Stmt::Error(_) => None,
            })
            .collect();
        match position {
            "dictionary" => {
                let a::Expr::Call(call) = &binds[0].value else {
                    panic!("call")
                };
                let node = call.callee.id();
                let ty = p.types.expr_types.get(node).unwrap().clone();
                p.types.expr_types.insert(node, wrap(ty));
            }
            "list" | "lambda" => {
                let node = binds[if position == "list" { 1 } else { 2 }].value.id();
                let ty = p.types.expr_types.get(node).unwrap().clone();
                p.types.expr_types.insert(node, wrap(ty));
            }
            "interpolation" => {
                let a::Expr::Interp(i) = &binds[3].value else {
                    panic!("interpolation")
                };
                let node = i.segments[0].expr.id();
                let ty = p.types.interp_types.get(node).unwrap().clone();
                p.types.interp_types.insert(node, wrap(ty));
            }
            "record base" => {
                let a::Expr::Record(r) = &binds[4].value else {
                    panic!("record update")
                };
                let node = r.base.as_ref().unwrap().id();
                let ty = p.types.expr_types.get(node).unwrap().clone();
                p.types.expr_types.insert(node, wrap(ty));
            }
            "try return" => {
                let node = binds[5].value.id();
                let mut info = p.types.try_kinds.get(node).unwrap().clone();
                let benitoite_core::typeck::TryActionInfo::Return { ret } = &mut info.action else {
                    panic!("return")
                };
                *ret = wrap(ret.clone());
                p.types.try_kinds.insert(node, info);
            }
            _ => unreachable!(),
        }
        let actual = exchange::named_definitions(&p, &core);
        assert_eq!(actual, baseline, "{position}");
    }
}

// 篩が現れる位置の表の一行の期待。受理の行は書き出した JSON と Lean の字面の組を並べ、
// 拒否の行は固定の入力の一か所を Lean の拒否の例と同じ主張へ変える。
enum PositionExpect {
    Same(Vec<(&'static str, Value, Value)>),
    Rejected {
        from: &'static str,
        to: &'static str,
    },
}

// 関門: 篩が現れる交換の出力の位置（H・S・B・E・T と区間の材料）を、名前を持つ一つの
// 固定の入力で一度ずつ通す。期待は Lean の #guard が読む JSON の字面から取り、実装の
// 出力から写さない。標準の写しは作らず、S は精密な標準の宣言、B は精密な組込みの署名を
// 採った検査済みの表で通す。
#[test]
fn export_refined_positions_are_covered() {
    use benitoite_core::types::{
        Ty,
        refine::{BinderName, ConName, Measure, Pred, Term, TermVar},
    };
    let source = include_str!("desugar_export/refined-positions.bnt");
    let p = checked_program("refined-positions", source);
    let core = pipeline::desugar_checked(&p).unwrap();
    // named_program_parts は、名前を持つ入力の全ての定義が版の内であることを要求する。
    let (raw, _, _) = exchange::named_program_parts(&p, &core);
    for definition in &raw {
        assert!(definition["scope"].get("inScope").is_some(), "{definition}");
    }
    let definitions: Vec<Value> =
        serde_json::from_slice(&exchange::to_vec(exchange::Document::Corpus, &json!(raw)).unwrap())
            .unwrap();
    assert_eq!(definitions.len(), 8);
    let surface = |name: &str| -> Value {
        let prefix = format!("{name} (");
        definitions
            .iter()
            .find(|d| d["name"].as_str().unwrap().starts_with(&prefix))
            .unwrap()["scope"]["inScope"]["surface"]
            .clone()
    };
    let at = |value: &Value, pointer: &str| -> Value {
        value
            .pointer(pointer)
            .unwrap_or_else(|| panic!("{pointer}"))
            .clone()
    };
    const LEAN: &str = "/input/definitions/0/scope/inScope/surface";
    let summary = lean_user_refined_json("summaryJson");
    let local = lean_user_refined_json("localJson");
    let nonvalue = lean_user_refined_json("nonvalueHoistedJson");
    let clamp = lean_user_refined_json("clampRefinedJson");
    let map_json = lean_standard_refined_json("mapJson");
    let head_json = lean_standard_refined_json("headJson");
    let refined = at(&summary, &format!("{LEAN}/header/params/0"));
    assert!(refined.get("refined").is_some());

    // 区間の材料（record_origins の Surface）も同じ型の出力を通る。
    let material = exchange::definitions_recorded(&p, &core, true)
        .expect("exchange definitions")
        .0;
    let recorded = |name: &str| -> Value {
        let suffix = format!(".{name}");
        material
            .iter()
            .find(|m| m["name"].as_str().unwrap().ends_with(&suffix))
            .unwrap()
            .clone()
    };
    // 元位置を記録する材料にも、依存する呼出しの頭の型を含める。
    assert_eq!(material.len(), 8);
    for m in &material {
        assert_eq!(m["outside"], json!([]), "{}", m["name"]);
    }
    // probe の本体で型が NonEmpty の式は xs・id(value: xs)・ys の三つであり、
    // それぞれの印は header の引数と同じ篩型を持つ。
    let probe_material = recorded("probe");
    let mut pending = vec![&probe_material["body"]];
    let mut typed_origins = 0;
    while let Some(value) = pending.pop() {
        if value.get("$interval").is_some() && value["$interval"]["type"] == refined {
            typed_origins += 1;
        }
        match value {
            Value::Object(o) => pending.extend(o.values()),
            Value::Array(a) => pending.extend(a),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }

    // S・B: named::export_refined_stdlib_header_and_builtin と同じく、List.map・List.head とも
    // 型検査が採った精密な Scheme をそのまま通す。
    let item = named::input("refined-positions", raw);
    let map = p.resolved.stdlib("Benitoite.List.map").unwrap();
    let head = p.resolved.stdlib("Benitoite.List.head").unwrap();
    let none = p.resolved.stdlib("Benitoite.Option.None").unwrap();
    let option = p.resolved.stdlib("Benitoite.Option.Option").unwrap();
    let bound = |i| Term::Var(TermVar::Bound(i));
    let length = |i| Term::Measure(Measure::ListLength, Box::new(bound(i)));
    for (binding, predicate) in [
        (map, Pred::Eq(length(0), length(2))),
        (
            head,
            Pred::Or(
                Box::new(Pred::Not(Box::new(Pred::ConstructorIs {
                    value: bound(0),
                    constructor: ConName::declared(none),
                }))),
                Box::new(Pred::Eq(length(1), Term::Integer(0))),
            ),
        ),
    ] {
        let scheme = p.types.decl_types.get(binding).unwrap().clone();
        let refined = Ty::refined(
            scheme.ret.base().clone(),
            BinderName("result".into()),
            predicate,
        );
        // 精密な Scheme は mapJson・headJson と同じ一層の述語を既に持つ（List.map は標準の
        // 宣言、List.head は組込みの表）。重ねると and になるので、そのまま書き出す。
        assert_eq!(scheme.ret, refined);
    }
    let declarations =
        exchange::named_stdlib_declarations(&p, &core, &item).expect("standard declarations");
    let map_name = format!("fn:{}", map.0);
    let map_declaration = declarations["functions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["name"] == map_name)
        .unwrap()
        .clone();
    let table = exchange::named_builtin_tables(
        &p,
        &item,
        &exchange::complete_stdlib().expect("checked standard library"),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let head_prim = table["prims"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["name"] == "List.head")
        .unwrap()
        .clone();
    // headJson の型名と構成子名を、既存の交換形式の束縛の名前へ対応させる。
    let mut expected_head = at(&head_json, "/builtins/prims/0");
    expected_head["ret"]["refined"]["base"]["data"]["name"] = json!(format!("data:{}", option.0));
    let benitoite_core::resolve::BindingKind::Ctor { data, tag } =
        p.resolved.bindings.get(none).unwrap().kind
    else {
        panic!("Option.None constructor")
    };
    assert_eq!(data, option);
    expected_head["ret"]["refined"]["predicate"]["or"]["left"]["not"]["argument"]["constructorIs"]
        ["constructor"] = json!(format!("con:{}:{tag}", option.0));

    // 固定ソース上の四つの頭を、Lean の固定例にある依存列の引数名・結果の述語と照合する。
    const BOUND_CALLEE: &str = "/body/bind/expr/expr/call/callee";
    const RETURNED_CALLEE: &str = "/body/last/expr/expr/returnE/inner/expr/call/callee";
    const HOISTED_CALLEE: &str = "/body/bind/rest/bind/expr/expr/call/callee";
    let same_header = &local["input"]["definitions"][1]["scope"]["inScope"]["surface"]["header"];
    let map_header = &map_json["stdlib"]["functions"][0]["header"];
    for (definition, pointer, call_source, header) in [
        ("localResult", BOUND_CALLEE, "same(n: x)", same_header),
        // 値でない引数を隠れた束縛へ出した後の呼び出し（nonvalueHoistedJson）。
        (
            "nonvalueResult",
            HOISTED_CALLEE,
            "same(n: block",
            same_header,
        ),
        (
            "first",
            RETURNED_CALLEE,
            "List.head(xs: xs)",
            &expected_head,
        ),
        (
            "mapped",
            RETURNED_CALLEE,
            "List.map(xs: xs, f: f)",
            map_header,
        ),
    ] {
        let head = at(&recorded(definition), pointer);
        let origin = &head["$interval"];
        let mut calls = source.match_indices(call_source);
        let (start, _) = calls.next().expect("fixed source call");
        assert!(calls.next().is_none(), "{definition}: repeated source call");
        let (spelling, _) = call_source.split_once('(').unwrap();
        let span = origin["span"].as_array().expect("callee source span");
        assert_eq!(span.len(), 3, "{definition}");
        assert_eq!(
            span[1..],
            [json!(start), json!(start + spelling.len())],
            "{definition}"
        );
        assert!(origin["node"].is_u64(), "{definition}: missing source node");
        let dependent = &origin["type"]["dependentFn"];
        assert_eq!(dependent["names"], at(header, "/names"), "{definition}");
        assert_eq!(
            dependent["ret"]["refined"]["predicate"],
            at(header, "/ret/refined/predicate"),
            "{definition}"
        );
    }

    let rows = [
        (
            "H",
            // UserRefinedEntryExamples の decodeTy / Header / Expr.call の #guard（summaryJson）と
            // makeOpPrim / StandardOperatorPrecision の #guard accepted clampRefinedJson。
            "summaryJson; clampRefinedJson",
            PositionExpect::Same(vec![
                (
                    "probe header（篩付きの別名）",
                    surface("probe")["header"].clone(),
                    at(&summary, &format!("{LEAN}/header")),
                ),
                (
                    "clamp header（比較の枝の事実で示す結果の篩）",
                    surface("clamp")["header"].clone(),
                    at(&clamp, &format!("{LEAN}/header")),
                ),
            ]),
        ),
        (
            "S",
            // StandardRefinedEntryExamples の Exchange.decodeTy の #guard（mapJson、fn:103 の header）。
            "mapJson",
            PositionExpect::Same(vec![
                (
                    "List.map header",
                    map_declaration["header"].clone(),
                    at(&map_json, "/stdlib/functions/0/header"),
                ),
                (
                    "List.map dictParams",
                    map_declaration["dictParams"].clone(),
                    at(&map_json, "/stdlib/functions/0/dictParams"),
                ),
            ]),
        ),
        (
            "B",
            // StandardRefinedEntryExamples の Exchange.decodeTy の #guard（headJson の prim）。
            "headJson",
            PositionExpect::Same(vec![("List.head prim", head_prim, expected_head)]),
        ),
        (
            "E",
            // decodeTy / Header / Expr.call（summaryJson の let）、E_CallDirectValues / B_Bind
            // （localJson、置換して保持する一層）、値でない引数を隠れた束縛へ出した形
            // （nonvalueHoistedJson、出した局所の Integer と、それを読む一層）の #guard。
            "summaryJson; localJson; nonvalueHoistedJson",
            PositionExpect::Same(vec![
                (
                    "probe let",
                    surface("probe")["body"]["bind"]["ty"].clone(),
                    at(&summary, &format!("{LEAN}/body/bind/ty")),
                ),
                (
                    "localResult let（局所の変数で呼ぶ）",
                    surface("localResult")["body"]["bind"]["ty"].clone(),
                    at(&local, &format!("{LEAN}/body/bind/ty")),
                ),
                (
                    "nonvalueResult hidden let（値でない引数を出した局所）",
                    surface("nonvalueResult")["body"]["bind"]["ty"].clone(),
                    at(&nonvalue, &format!("{LEAN}/body/bind/ty")),
                ),
                (
                    "nonvalueResult let（出した局所で呼ぶ）",
                    surface("nonvalueResult")["body"]["bind"]["rest"]["bind"]["ty"].clone(),
                    at(&nonvalue, &format!("{LEAN}/body/bind/rest/bind/ty")),
                ),
            ]),
        ),
        (
            "T",
            // decodeTy / Header / Expr.call の #guard（summaryJson の funName の型引数）。
            "summaryJson",
            PositionExpect::Same(vec![(
                "probe id[T]",
                surface("probe")["body"]["bind"]["expr"]["call"]["callee"]["funName"]["tys"][0]
                    .clone(),
                at(
                    &summary,
                    &format!("{LEAN}/body/bind/expr/call/callee/funName/tys/0"),
                ),
            )]),
        ),
        (
            "区間の材料",
            // 同じ RefinedJson.encodeTy の型。summaryJson の header の引数と結果、localJson の
            // 引数を参照する結果（閉じた署名の文脈）、clampRefinedJson の header の字面。
            "summaryJson; localJson; clampRefinedJson",
            PositionExpect::Same(vec![
                (
                    "probe params",
                    probe_material["params"].clone(),
                    at(&summary, &format!("{LEAN}/header/params")),
                ),
                (
                    "probe type",
                    probe_material["type"].clone(),
                    at(&summary, &format!("{LEAN}/header/ret")),
                ),
                (
                    "localResult type",
                    recorded("localResult")["type"].clone(),
                    at(&local, &format!("{LEAN}/header/ret")),
                ),
                (
                    "clamp params",
                    recorded("clamp")["params"].clone(),
                    at(&clamp, &format!("{LEAN}/header/params")),
                ),
                (
                    "clamp type",
                    recorded("clamp")["type"].clone(),
                    at(&clamp, &format!("{LEAN}/header/ret")),
                ),
                ("probe の篩型の印の数", json!(typed_origins), json!(3)),
            ]),
        ),
        (
            "H",
            // checkProgramAccepted の #guard rejected summaryBeyondJson: 結果に長さ0を主張する。
            "summaryBeyondJson",
            PositionExpect::Rejected {
                from: "function probe(xs: NonEmpty) -> NonEmpty",
                to: "function probe(xs: NonEmpty) -> refinement(v: List[Integer]) where List.length(v) = 0",
            },
        ),
        (
            "H",
            // #guard rejected localBeyondJson: 結果の篩を lt (var 0) (var 0) にする。
            "localBeyondJson",
            PositionExpect::Rejected {
                from: "function localResult(x: Integer) -> refinement(r: Integer) where r = x",
                to: "function localResult(x: Integer) -> refinement(r: Integer) where r < r",
            },
        ),
        (
            "H",
            // #guard rejected nonvalueBeyondJson: どの事実からも出ない主張を結果に書く。処理系は
            // 値でない引数を隠れた束縛へ出す形で検査するが、出した局所の層 r = $1 からも出ない。
            "nonvalueBeyondJson",
            PositionExpect::Rejected {
                from: "function nonvalueResult(x: Integer) -> Integer\n",
                to: "function nonvalueResult(x: Integer) -> refinement(r: Integer) where r < r\n",
            },
        ),
        (
            "H",
            // #guard rejected clampBadReturnJson: return high（local 1）を return r（local 0）にする。
            "clampBadReturnJson",
            PositionExpect::Rejected {
                from: "    return high\n",
                to: "    return r\n",
            },
        ),
    ];
    let mut covered = std::collections::BTreeMap::new();
    for (position, guard, expect) in &rows {
        match expect {
            PositionExpect::Same(checks) => {
                *covered.entry(*position).or_insert(0) += 1;
                assert!(!checks.is_empty());
                for (label, actual, expected) in checks {
                    assert_eq!(actual, expected, "{position} {guard}: {label}");
                }
            }
            PositionExpect::Rejected { from, to } => {
                assert_eq!(source.matches(from).count(), 1, "{guard}");
                let rejected = pipeline::check_text(
                    "refined-positions-rejected",
                    source.replacen(from, to, 1).as_bytes(),
                    CheckOptions {
                        require_main: false,
                        deny_warnings: false,
                    },
                );
                assert!(rejected.program.is_none(), "{guard}");
                assert!(
                    rejected
                        .diagnostics
                        .iter()
                        .any(|d| d.code == Some(benitoite_core::diag::DiagCode::E0474)),
                    "{guard}: {:?}",
                    rejected.diagnostics
                );
            }
        }
    }
    // 関数・束縛・分岐・式・型と区間の材料を一行ずつ受理し、特定の位置だけの成功で済ませない。
    assert_eq!(
        covered,
        ["H", "S", "B", "E", "T", "区間の材料"]
            .into_iter()
            .map(|p| (p, 1))
            .collect()
    );
}

// 関門: 依存列の二番目の引数は、一番目の引数を参照する。
#[test]
fn export_dependent_function_type() {
    use benitoite_core::types::refine::{BinderName, Pred, Term, TermVar};
    let program = checked_program("dependent", "function main() -> Unit\n  ()\nend function\n");
    let integer = benitoite_core::types::Ty::Con(
        benitoite_core::types::TyCon::Builtin(
            benitoite_core::types::builtin::BuiltinTypeId::INTEGER,
        ),
        Vec::new(),
        benitoite_core::types::builtin::RangeIndex::TOP,
    );
    let dependent = benitoite_core::types::Ty::refined(
        integer.clone(),
        BinderName("v".into()),
        Pred::Lt(Term::Var(TermVar::Bound(0)), Term::Var(TermVar::Bound(1))),
    );
    let ty = benitoite_core::types::Ty::Fn(Box::new(benitoite_core::types::FnTy {
        param_names: vec!["x".into(), "y".into()],
        params: vec![integer, dependent],
        ret: benitoite_core::types::Ty::Con(
            benitoite_core::types::TyCon::Builtin(
                benitoite_core::types::builtin::BuiltinTypeId::UNIT,
            ),
            Vec::new(),
            benitoite_core::types::builtin::RangeIndex::TOP,
        ),
        effects: benitoite_core::types::EffectSet::empty(),
    }));
    assert_eq!(
        exchange::named_type(&program, &ty),
        json!({"dependentFn":{
            "names":["x","y"],
            "params":[{"base":{"name":"Integer"}},{"refined":{
                "base":{"base":{"name":"Integer"}},
                "predicate":{"lt":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}
            }}],
            "ret":{"base":{"name":"Unit"}},
            "eff":[]
        }})
    );
}

// 関門: Lean が右辺で関係を検査できるように、通常の式の型と交換の束縛型を区別する
// （設計書 02-05「Value terms and binding relations」、07-04「Correspondence with 01-12」）。
#[test]
fn export_unannotated_binding_keeps_relation_out_of_expression_types() {
    use benitoite_core::syntax::ast::{Expr, Item, Stmt};
    use benitoite_core::types::{Ty, TyCon, builtin::BuiltinTypeId};
    let source = "function id() -> Integer\n  bind y <- 1\n  return y\nend function\nfunction tail() -> Unit\n  bind y <- 1\nend function\nfunction main() -> Unit\n  ()\nend function";
    let checked = pipeline::check_text(
        "unannotated-binding.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.as_ref().unwrap();
    let id = program
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|decl| {
            let Item::Fn(f) = &decl.item else {
                return None;
            };
            if f.name.text == "id" {
                f.body.as_ref()
            } else {
                None
            }
        })
        .unwrap();
    let [Stmt::Bind(binding), Stmt::Expr(Expr::Return(ret))] = id.stmts.as_slice() else {
        panic!("束縛と戻り値がない");
    };
    for node in [binding.id, binding.value.id(), ret.value.id()] {
        assert!(
            matches!(
                program.types.expr_types.get(node),
                Some(Ty::Con(TyCon::Builtin(BuiltinTypeId::INTEGER), _, _))
            ),
            "{node:?}: {:?}",
            program.types.expr_types.get(node)
        );
    }
    let mut exports = named::Export::new();
    exports.push(
        "unannotated-binding",
        "unannotated-binding.bnt",
        program,
        &exchange::complete_stdlib().expect("checked standard library"),
    );
    let input = exports.inputs.pop().unwrap();
    let body = |name: &str| {
        let definition = input["definitions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|definition| {
                definition["name"]
                    .as_str()
                    .is_some_and(|n| n.starts_with(name))
            })
            .unwrap();
        &definition["scope"]["inScope"]["surface"]["body"]
    };
    let related = json!({"refined": {
        "base": {"base": {"name": "Integer"}},
        "predicate": {"eq": {"left": {"var": {"index": 0}}, "right": {"integer": {"value": 1}}}}
    }});
    let expected = json!({
        "bind": {
            "expr": {"literal": {"value": {"integer": {"value": 1}}}},
            "rest": {"last": {"expr": {"returnE": {
                "inner": {"local": {"index": 0}},
                "ret": {"base": {"name": "Unit"}}
            }}}},
            "shadow": false,
            "ty": related
        }
    });
    assert_eq!(*body("id ("), expected);
    assert_eq!(
        *body("tail ("),
        json!({"lastBind": {
            "expr": {"literal": {"value": {"integer": {"value": 1}}}},
            "shadow": false,
            "ty": related
        }})
    );
}

fn export_declaration_fixture(name: &str, source: &str) -> Value {
    let checked = pipeline::check_text(
        &format!("{name}.bnt"),
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    export("golden", name, checked, None, &mut Vec::new())
}

// 関門: 等値の表層の選択の型（`binary.operand`）と、脱糖が書いた `%eq`・`%ne` の型実引数は、
// 篩まで同じ型である。Lean の脱糖は選択の型をそのまま型実引数にする（`Operator.typeArgs`）ので、
// 食い違うと全件の脱糖の比較で不一致になる。選択の型を芯にして合わせると、集合の要素・マップの
// キーに篩を持つオペランドを Lean の表層の検査が拒み、処理系の受理を超える（P1。設計書 02-06
// 「Core IR」の理由）。脱糖の段の試験は交換の書き出しを通らず、書き出しの退行に届かない。
// 期待の数は各入力の篩付きの等値の数である（golden は `structuralEquality` の 10 か所）。
#[test]
fn equality_selection_type_matches_core_type_argument() {
    let cases = [
        (
            export_declaration_fixture(
                "opaque-wrapper-equality",
                include_str!("../testdata/test/opaque-wrapper-equality.bnt"),
            ),
            10,
        ),
        (
            export_declaration_fixture(
                "refined-equality-positions",
                "type Pos = refinement(v: Integer) where 0 < v
type Length[T] = refinement(xs: List[T]) where 0 < List.length(xs)
function sets(a: Set[Pos], b: Set[Pos]) -> Boolean
  return a = b
end function
function keys(a: Map[Pos, Integer], b: Map[Pos, Integer]) -> Boolean
  return a <> b
end function
function values(a: Map[Integer, Pos], b: Map[Integer, Pos]) -> Boolean
  return a = b
end function
function nested(a: List[Length[Integer]], b: List[Length[Integer]]) -> Boolean
  return a <> b
end function
function plain(a: Integer, b: Integer) -> Boolean
  return a = b
end function
",
            ),
            4,
        ),
    ];
    for (input, refined) in cases {
        let mut count = 0;
        for definition in input["definitions"].as_array().unwrap() {
            let scope = &definition["scope"]["inScope"];
            let mut selected: Vec<String> = exchange_nodes(&scope["surface"]["body"], "binary")
                .into_iter()
                .filter(|node| node["op"] == "eq" || node["op"] == "ne")
                .map(|node| node["operand"].to_string())
                .collect();
            let mut arguments: Vec<String> = exchange_nodes(&scope["core"]["body"], "prim")
                .into_iter()
                .filter(|prim| {
                    // スカラーの被演算子は精密な別名（`%<型>.equal.refined` など）を選ぶ。
                    let name = prim["name"].as_str().unwrap();
                    name == "%eq"
                        || name == "%ne"
                        || name.ends_with(".equal.refined")
                        || name.ends_with(".notEqual.refined")
                })
                .map(|prim| {
                    let [argument] = prim["tys"].as_array().unwrap().as_slice() else {
                        panic!("equality has one type argument: {prim}")
                    };
                    argument.to_string()
                })
                .collect();
            selected.sort();
            arguments.sort();
            assert_eq!(selected, arguments, "{}", definition["name"]);
            count += selected
                .iter()
                .filter(|t| t.contains("\"refined\""))
                .count();
        }
        assert_eq!(count, refined, "{}", input["name"]);
    }
}

// 関門: 生成判定関数の鍵と構成子の関係を、表層の呼び出しと同じ交換入力で照合する。
#[test]
fn export_records_generated_tester_once() {
    let input = export_declaration_fixture(
        "tester",
        "data Shape[T]
  Circle(T)
  Square(T)
end data
function probe(value: Shape[Integer]) -> Boolean
  return Shape.isCircle(value)
end function
",
    );
    let shape = input["dataTypes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["package"] == "root" && d["typeName"] == "Shape")
        .unwrap();
    let [definition] = input["definitions"].as_array().unwrap().as_slice() else {
        panic!("expected only the source function: {input}");
    };
    let term = &definition["scope"]["inScope"]["surface"]["body"]["last"]["expr"]["returnE"]["inner"]
        ["call"]["callee"]["funName"];
    assert_eq!(term["tys"], json!([{"base":{"name":"Integer"}}]));
    let testers = input["testers"].as_array().expect("tester table");
    assert_eq!(testers.len(), 2);
    assert_eq!(
        testers[0],
        json!({"function":term["name"],"constructor":shape["constructors"][0][0]})
    );
    assert_eq!(testers[1]["constructor"], shape["constructors"][1][0]);
    assert_ne!(testers[0]["function"], testers[1]["function"]);
    assert!(testers[1]["function"].is_string());
}

// 宣言した範囲変数は通常の交換と区間の材料の両方で番号を保つ
// （設計書 07-04「Exchange format versions」）。
#[test]
fn export_preserves_range_parameter_context() {
    let header = "import Benitoite.Unofficial.Scope\n";
    let plain = "function plain(x: Integer) -> Integer\n  return x\nend function\n";
    let size =
        "function size[range R: path](p: Scope.PathIn[R]) -> Integer\n  return 1\nend function\n";
    let ordered = "function ordered[range H: host, range P: path, range E: endpoint]() -> Integer\n  return 1\nend function\n";
    let checked = pipeline::check_text(
        "range-parameter.bnt",
        format!("{header}{plain}{size}{ordered}").as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.unwrap();
    let core = pipeline::desugar_checked(&program).unwrap_or_else(|error| panic!("{error:?}"));
    let (definitions, _, _) =
        exchange::definitions_recorded(&program, &core, true).expect("exchange definitions");
    let find = |name: &str| {
        definitions
            .iter()
            .find(|d| d["name"].as_str().is_some_and(|n| n.contains(name)))
            .unwrap()
    };
    let range = find("size");
    assert_eq!(range["outside"], json!([]), "{range}");
    assert_eq!(range["rangeParams"], json!(["path"]));
    assert_eq!(range["params"][0]["opaque"]["ix"], json!({"rvar":0}));
    assert_eq!(
        find("ordered")["rangeParams"],
        json!(["host", "path", "endpoint"])
    );
    let plain_definition = find("plain");
    assert_eq!(plain_definition["outside"], json!([]), "{plain_definition}");
    assert_eq!(plain_definition["rangeParams"], json!([]));

    // 同じ位置に置いた範囲パラメータを持たない関数だけの入力と同じ書き出しであること。
    let base = pipeline::check_text(
        "range-parameter.bnt",
        format!("{header}{plain}").as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(base.error_count(), 0, "{:?}", base.diagnostics);
    let base_program = base.program.unwrap();
    let base_core =
        pipeline::desugar_checked(&base_program).unwrap_or_else(|error| panic!("{error:?}"));
    let (base_definitions, _, _) = exchange::definitions_recorded(&base_program, &base_core, true)
        .expect("exchange definitions");
    let base_plain = base_definitions
        .iter()
        .find(|d| d["name"].as_str().is_some_and(|n| n.contains("plain")))
        .unwrap();
    assert_eq!(plain_definition, base_plain);

    // 通常の交換では header と引数型の同じ番号を保持する。
    let (normal, _, _) = exchange::definitions(&program, &core).expect("exchange definitions");
    let normal_size = normal
        .iter()
        .find(|d| {
            d["name"]
                .as_str()
                .is_some_and(|name| name.starts_with("size ("))
        })
        .unwrap();
    for layer in ["surface", "core"] {
        let header = &normal_size["scope"]["inScope"][layer]["header"];
        assert_eq!(header["rangeParams"], json!(["path"]), "{normal_size}");
        assert_eq!(header["params"][0]["opaque"]["ix"], json!({"rvar":0}));
    }
    let normal_plain = normal
        .iter()
        .find(|d| {
            d["name"]
                .as_str()
                .is_some_and(|name| name.starts_with("plain ("))
        })
        .unwrap();
    assert!(
        normal_plain["scope"].get("inScope").is_some(),
        "{normal_plain}"
    );
}

// 関門: 宣言の篩の番号と、取得結果を引数の欄の観測へ結ぶ番号を区別する。
#[test]
fn export_refined_record_fields_and_accessor_results() {
    let input = export_declaration_fixture(
        "record",
        "record Span
  low: refinement(l: Integer) where 0 <= l
  high: refinement(h: Integer) where low <= h
  ratio: Float
end record
record Box[T]
  value: T
end record
",
    );
    let [low, high, ratio, unobserved] = input["definitions"].as_array().unwrap().as_slice() else {
        panic!("expected four accessors: {input}");
    };
    let integer = json!({"base":{"name":"Integer"}});
    let float = json!({"base":{"name":"Float"}});
    let var = |index: u32| json!({"var":{"index":index}});
    let refined =
        |base: &Value, predicate: Value| json!({"refined":{"base":base,"predicate":predicate}});
    let low = &low["scope"]["accessor"];
    let high = &high["scope"]["accessor"];
    let unobserved = &unobserved["scope"]["accessor"];
    let span = &high["decl"]["data"];
    let con = &high["con"];
    assert_eq!(
        high["decl"],
        json!({"data":span,"ntys":0,"args":[integer,integer,float],"fields":["low","high","ratio"]})
    );
    let tvar = json!({"tvar":{"index":0}});
    assert_eq!(
        input["records"],
        json!([
            {"constructor":con,"data":span,"ntys":0,"fields":[
                ["low",refined(&integer,json!({"le":{"left":{"integer":{"value":0}},"right":var(0)}}))],
                ["high",refined(&integer,json!({"le":{"left":var(1),"right":var(0)}}))],
                ["ratio",float]
            ]},
            {"constructor":unobserved["con"],"data":unobserved["decl"]["data"],"ntys":1,"fields":[["value",tvar]]}
        ])
    );
    // Surface.Predicates の Span の例で、実際の宣言鍵だけを照合に使う。
    for (position, entry) in [(0, low), (1, high)] {
        assert_eq!(entry["k"], position);
        assert_eq!(
            entry["core"]["header"]["ret"],
            refined(
                &integer,
                json!({"eq":{
                    "left":var(0),
                    "right":{"field":{"ref":{"owner":span,"constructor":con,"position":position,"result":"integer"},"receiver":var(1)}}
                }})
            )
        );
    }
    // FieldRelationSyntax.floatFieldRelation の比較1節と分類6節は、
    // foldr の初期値を含む構造で交換される。
    let ret = &ratio["scope"]["accessor"]["core"]["header"]["ret"]["refined"];
    assert_eq!(ret["base"], float);
    let mut rest = &ret["predicate"];
    for _ in 0..7 {
        rest = &rest["and"]["right"];
    }
    assert_eq!(rest, "truth");
    assert_eq!(unobserved["core"]["header"]["ret"], tvar);
}

// 関門: 展開済みの別名本体に加え、未使用の別名の値引数の完全な型を宣言順に渡す。
#[test]
fn export_alias_declarations_preserve_value_and_type_binders() {
    let source = "import Benitoite.Unofficial.Scope
type CountIntegers(xs: List[Integer]) = refinement(r: Integer) where List.length(xs) = r
type CountStrings(xs: List[String]) = refinement(r: Integer) where List.length(xs) = r
type Window[T](upper: Integer, lower: Integer) = refinement(xs: List[T]) where lower <= List.length(xs) and List.length(xs) <= upper
type Selection[range R: path, T] = function(value: Scope.PathIn[R]) -> T
function probe(limit: Integer, xs: Window[refinement(x: Integer) where x <= 7](upper: 3, lower: 1)) -> Unit
  ()
end function
";
    let input = export_declaration_fixture("alias", source);
    let [integers, strings, window, selection] =
        input["aliases"].as_array().expect("alias table").as_slice()
    else {
        panic!("expected four aliases: {input}");
    };
    let integer = json!({"base":{"name":"Integer"}});
    let string = json!({"base":{"name":"String"}});
    let list = |elem: &Value| json!({"list":{"elem":elem}});
    let var = |index: u32| json!({"var":{"index":index}});
    let length = |argument| json!({"measure":{"operation":"listLength","argument":argument}});
    let le = |left, right| json!({"le":{"left":left,"right":right}});
    let number = |value: u32| json!({"integer":{"value":value}});
    let count_body = json!({"refined":{"base":integer,"predicate":{"eq":{"left":length(var(1)),"right":var(0)}}}});
    for (alias, element) in [(integers, &integer), (strings, &string)] {
        assert_eq!(alias["valueParams"], json!([["xs", list(element)]]));
        assert_eq!(alias["body"], count_body);
        assert_eq!(alias["tparams"], json!([]));
        assert_eq!(alias["tparamKinds"], json!([]));
        assert_eq!(alias["rangeParams"], json!([]));
        assert!(alias["name"].is_string());
    }
    assert_ne!(integers["name"], strings["name"]);
    assert_eq!(
        window["valueParams"],
        json!([["upper", integer], ["lower", integer]])
    );
    assert_eq!(window["tparams"], json!([[false, false]]));
    assert_eq!(window["tparamKinds"], json!(["value"]));
    assert_eq!(window["rangeParams"], json!([]));
    assert_eq!(
        window["body"],
        json!({"refined":{
            "base":{"list":{"elem":{"tvar":{"index":0}}}},
            "predicate":{"and":{"left":le(var(1),length(var(0))),"right":le(length(var(0)),var(2))}}
        }})
    );
    assert_eq!(selection["rangeParams"], json!(["path"]));
    assert_eq!(selection["tparams"], json!([[false, false]]));
    assert_eq!(selection["tparamKinds"], json!(["value"]));
    assert_eq!(selection["valueParams"], json!([]));
    let path_in = benitoite_core::types::builtin::BuiltinTypeId::PATH_IN;
    assert_eq!(
        selection["body"],
        json!({"fn":{
            "names":["value"],"params":[{"opaque":{"name":format!("{}:[]",path_in.0),"ix":{"rvar":0}}}],
            "ret":{"tvar":{"index":0}},"eff":[]
        }})
    );
    let header = &input["definitions"][0]["scope"]["inScope"]["surface"]["header"];
    assert_eq!(
        header["params"][1],
        json!({"refined":{
            "base":{"list":{"elem":{"refined":{"base":integer,"predicate":le(var(0),number(7))}}}},
            "predicate":{"and":{"left":le(number(1),length(var(0))),"right":le(length(var(0)),number(3))}}
        }})
    );
    let captured = pipeline::check_text(
        "captured-alias-argument.bnt",
        source.replace("x <= 7", "x <= limit").as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert!(captured.program.is_none());
    assert_eq!(
        captured
            .diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| d.code)
            .collect::<Vec<_>>(),
        [Some(benitoite_core::diag::DiagCode::E0471)]
    );
}

// 関門: CLI の検査が通っても、別名の展開で範囲の順序を取り違えると Lean には別の
// 契約が届く。表層とコアの両方で、閉じた範囲と呼出し側の範囲変数を照合する。
#[test]
fn export_alias_range_groups() {
    use benitoite_core::diag::DiagCode;

    let output = export_directory("alias-range-groups");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut stream = CorpusStream::new(&output, "alias-range-groups-");
    let options = CheckOptions {
        require_main: false,
        deny_warnings: false,
    };
    let path = json!({"fixed":{"path":{"tree":["data"]}}});
    let endpoint = |host: &str, lo: u16, hi: u16| json!({"fixed":{"endpoint":{"host":{"name":{"exact":[host,"example","com"]}},"ports":{"lo":lo,"hi":hi}}}});
    let cases = [
        (
            "path-endpoint",
            include_bytes!("../testdata/types/alias-range-group-path-endpoint.bnt").as_slice(),
            Some((
                ["path", "endpoint"],
                [path.clone(), endpoint("api", 443, 443)],
            )),
        ),
        (
            "two-endpoints",
            include_bytes!("../testdata/types/alias-range-group-two-endpoints.bnt").as_slice(),
            Some((
                ["endpoint", "endpoint"],
                [endpoint("source", 80, 81), endpoint("target", 443, 443)],
            )),
        ),
        (
            "mixed",
            include_bytes!("../testdata/types/alias-range-group-mixed.bnt").as_slice(),
            Some((["endpoint", "path"], [path, json!({"rvar":0})])),
        ),
        (
            "too-few",
            include_bytes!("../testdata/types/alias-range-group-too-few.bnt").as_slice(),
            None,
        ),
        (
            "too-many",
            include_bytes!("../testdata/types/alias-range-group-too-many.bnt").as_slice(),
            None,
        ),
    ];
    for (suffix, source, expected) in &cases {
        let name = format!("alias-range-group-{suffix}.bnt");
        let checked = pipeline::check_files(&[(&name, source)], options);
        assert_eq!(
            checked.program.is_some(),
            expected.is_some(),
            "{name}: {:?}",
            checked.diagnostics
        );
        let expected_code = expected.is_none().then_some(Some(DiagCode::E0520));
        assert_eq!(
            checked
                .diagnostics
                .iter()
                .map(|d| d.code)
                .collect::<Vec<_>>(),
            expected_code.into_iter().collect::<Vec<_>>(),
            "{name}"
        );
        stream.export("golden", &name, checked, &stdlib);
    }
    stream.finish(&output, "alias-range-groups");

    let corpus: Value =
        serde_json::from_slice(&fs::read(output.join("alias-range-groups-corpus.json")).unwrap())
            .unwrap();
    let rows = corpus["inputs"].as_array().unwrap();
    assert_eq!(rows.len(), cases.len());
    for (row, (suffix, _, expected)) in rows.iter().zip(cases) {
        assert_eq!(row["group"], "golden");
        assert_eq!(row["name"], format!("alias-range-group-{suffix}.bnt"));
        if let Some((kinds, indices)) = expected {
            assert_eq!(row["excluded"], json!([]));
            let [alias] = row["aliases"].as_array().unwrap().as_slice() else {
                panic!("expected one alias: {row}");
            };
            assert_eq!(alias["rangeParams"], json!(kinds));
            let probe = row["definitions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|definition| definition["name"].as_str().unwrap().starts_with("probe ("))
                .unwrap();
            for layer in ["surface", "core"] {
                let form = &probe["scope"]["inScope"][layer]["header"]["params"][0]["fn"];
                let [first, second] = form["params"].as_array().unwrap().as_slice() else {
                    panic!("expected two scoped types in {suffix}/{layer}: {form}");
                };
                assert_eq!(
                    [&first["opaqueApp"]["ix"], &second["opaqueApp"]["ix"]],
                    indices.each_ref(),
                    "{suffix}/{layer}"
                );
            }
        } else {
            assert_eq!(row["rustDiagnostic"]["code"], "E0520");
        }
    }
}

// CLI の受理だけでは、区間の材料で範囲変数が消えたり、表層とコアで
// 原子の順序がずれたりしても分からない（設計書 07-04「Exchange format versions」）。
#[test]
fn export_alias_range_review_shapes() {
    let output = export_directory("alias-range-review");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut stream = CorpusStream::new(&output, "alias-range-review-");
    let fixed_endpoint = json!({"fixed":{"endpoint":{
        "host":{"name":{"exact":["api","example","com"]}},
        "ports":{"lo":443,"hi":443}
    }}});
    let atom = |value, ix: Value| json!({"name":{"value":value,"ix":ix}});
    let rvar = |index| json!({"rvar":index});
    let read = atom("IO.File.Read", rvar(0));
    let connect = atom("Network.Http.Connect", fixed_endpoint.clone());
    let mixed = json!([read, connect]);
    let effects = [
        ("direct", mixed.clone()),
        (
            "names",
            json!([read, atom("Network.Http.Connect", rvar(1))]),
        ),
        ("mixed", mixed),
        (
            "mixedRows",
            json!([
                atom("IO.File.Read", rvar(1)),
                atom("IO.File.Write", rvar(0)),
                connect
            ]),
        ),
        ("directOne", json!([read])),
        ("aliasOne", json!([read])),
    ];
    let cases = [
        (
            "alias-range-group-effects.bnt",
            include_bytes!("../testdata/types/alias-range-group-effects.bnt").as_slice(),
        ),
        (
            "alias-range-group-single.bnt",
            include_bytes!("../testdata/types/alias-range-group-single.bnt").as_slice(),
        ),
    ];
    for (name, source) in cases {
        let checked = pipeline::check_files(
            &[(name, source)],
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert!(
            checked.diagnostics.is_empty(),
            "{name}: {:?}",
            checked.diagnostics
        );
        assert!(checked.program.is_some(), "{name}");
        stream.export("golden", name, checked, &stdlib);
    }
    stream.finish(&output, "alias-range-review");

    let read_json =
        |path| -> Value { serde_json::from_slice(&fs::read(output.join(path)).unwrap()).unwrap() };
    let corpus = read_json("alias-range-review-corpus.json");
    #[cfg(feature = "formal-exchange")]
    let material = read_json("alias-range-review-interval/interval-material.json");
    let [effect_row, single_row] = corpus["inputs"].as_array().unwrap().as_slice() else {
        panic!("expected exactly two accepted sources");
    };
    for (row, (name, _)) in [effect_row, single_row].into_iter().zip(cases) {
        assert_eq!(row["group"], "golden");
        assert_eq!(row["name"], name);
        assert_eq!(row["excluded"], json!([]));
    }
    #[cfg(feature = "formal-exchange")]
    let interval_input = material["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == "golden:alias-range-group-effects.bnt")
        .expect("effects interval input");
    fn checked_definition<'a>(row: &'a Value, name: &str) -> &'a Value {
        row["definitions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|definition| {
                definition["name"]
                    .as_str()
                    .unwrap()
                    .starts_with(&format!("{name} ("))
            })
            .unwrap_or_else(|| panic!("missing checked definition {name}"))
    }
    for (name, expected) in effects {
        let in_scope = &checked_definition(effect_row, name)["scope"]["inScope"];
        for layer in ["surface", "core"] {
            assert_eq!(
                in_scope[layer]["header"]["params"][0]["fn"]["eff"], expected,
                "{name}/{layer}"
            );
        }
        #[cfg(feature = "formal-exchange")]
        {
            let interval = interval_input["modules"][0]["definitions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|definition| definition["name"] == format!(".{name}"))
                .unwrap_or_else(|| panic!("missing interval definition {name}"));
            assert_eq!(
                interval["params"][0]["fn"]["eff"], expected,
                "{name}/interval"
            );
        }
    }
    let [host, endpoint, path] = single_row["aliases"].as_array().unwrap().as_slice() else {
        panic!("expected three single-range aliases");
    };
    for (alias, kind) in [(host, "host"), (endpoint, "endpoint"), (path, "path")] {
        assert_eq!(alias["rangeParams"], json!([kind]));
    }
    for (name, expected) in [
        ("endpoint", fixed_endpoint),
        ("path", json!({"fixed":{"path":{"tree":["data"]}}})),
        ("variable", rvar(0)),
    ] {
        let scope = &checked_definition(single_row, name)["scope"]["inScope"];
        for layer in ["surface", "core"] {
            assert_eq!(
                scope[layer]["header"]["params"][0]["opaqueApp"]["ix"], expected,
                "{name}/{layer}"
            );
        }
    }
    let scope = &checked_definition(single_row, "host")["scope"]["inScope"];
    for layer in ["surface", "core"] {
        assert_eq!(
            scope[layer]["header"]["params"][0]["fn"]["params"],
            json!([{"base":{"name":"Integer"}}])
        );
    }
}

// 関門: 推論した型引数と辞書が、Lean の dict の rawTyEq に同じ基の型で届く。
// 型検査の受理だけでは、型引数に元の篩を残したまま辞書を選ぶ誤りを捕まえられない。
#[test]
fn export_class_inference_core_arguments() {
    // Lean: CheckArguments.dict / rawTyEq、CheckOpenInfer.coerceExpr / Ty.LeQ.forget。
    let source = "trait Show[T]\n function show(x: T) -> String\nend trait\nimplement Show[Boolean]\n function show(x: Boolean) -> String\n  return \"bool\"\n end function\nend implement\nfunction describe[T: Show](x: T) -> String\n return Show.show(x)\nend function\nfunction sample(n: Integer) -> String\n return describe(n >= 0)\nend function\n";
    let checked = pipeline::check_text(
        "class-inference.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.unwrap();
    let core = pipeline::desugar_checked(&program).unwrap();
    let definitions = exchange::named_definitions(&program, &core);
    let sample = &definitions
        .iter()
        .find(|d| d["name"].as_str().unwrap().starts_with("sample ("))
        .unwrap()["scope"]["inScope"];
    let call = &sample["surface"]["body"]["last"]["expr"]["returnE"]["inner"]["call"]["callee"]["funDicts"];
    assert_eq!(call["tys"], json!([{"base":{"name":"Boolean"}}]));
    assert_eq!(call["params"], json!([{"base":{"name":"Boolean"}}]));
    let implementation = program
        .types
        .impls
        .iter()
        .find(|(_, i)| {
            matches!(&i.target, benitoite_core::types::TypeArg::Ty(benitoite_core::types::Ty::Con(benitoite_core::types::TyCon::Builtin(benitoite_core::types::builtin::BuiltinTypeId::BOOLEAN), args, _)) if args.is_empty())
        })
        .unwrap()
        .0;
    assert_eq!(
        call["dicts"],
        json!([{"impl":{"name":format!("impl:{}", implementation.0),"tys":[],"args":[]}}])
    );
    // コアにも、表層へ渡した型引数と同じ Boolean を書き出す。
    assert!(contains_json(
        &sample["core"],
        &json!({"fnRef":{"name":call["name"],"tys":[{"base":{"name":"Boolean"}}],"effs":[]}})
    ));
}

// 関門: 不変の位置で採らない演算子の層を、型引数に残したまま交換で隠す退行を防ぐ。
#[test]
fn export_operator_reference_core_arguments() {
    // 各行の先頭の照合は、演算子の関係を読む後段（網羅性の領域の絞り込み）を本体に
    // 置く。後段の無い本体は演算子の関係を作らないので、式自身の
    // 頂上の層を観察するこの試験は後段を置く。照合は値の流れを変えず、書き出しの
    // 範囲（篩の型を含まない定義）にも収まる。
    let rows = [
        // Lean: E_Call / coerceExpr / Ty.LeQ.forget、書き出すT=Integer。
        (
            "reference-known",
            "function f(x: Integer, y: Integer) -> Integer uses State\n match x with\n  case _ -> ()\n end match\n bind cell <- Reference.new(x + y)\n return Reference.get(cell)\nend function\nfunction main() -> Unit\n ()\nend function\n",
        ),
        // Lean: E_Call / coerceExpr / Ty.LeQ.forget、書き出すT=Integer。
        (
            "reference-delayed",
            "function f(x: Integer, y: Integer) -> Integer uses State\n match x with\n  case _ -> ()\n end match\n bind z <- y\n bind cell <- Reference.new(x + z)\n return Reference.get(cell)\nend function\nfunction main() -> Unit\n ()\nend function\n",
        ),
    ];
    for (name, source) in rows {
        let checked = pipeline::check_text(
            name,
            source.as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{name}: {:?}",
            checked.diagnostics
        );
        let program = checked.program.unwrap();
        use benitoite_core::syntax::ast::{Expr, Item, Stmt};
        let function = program
            .asts
            .iter()
            .flat_map(|ast| &ast.decls)
            .find_map(|top| match &top.item {
                Item::Fn(f) if f.name.text == "f" => Some(f),
                Item::Fn(_)
                | Item::Const(_)
                | Item::Data(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Impl(_)
                | Item::Error(_) => None,
            })
            .unwrap();
        let args: Vec<_> = function
            .body
            .as_ref()
            .unwrap()
            .stmts
            .iter()
            .filter_map(|stmt| {
                let value = match stmt {
                    Stmt::Bind(bind) => &bind.value,
                    Stmt::Expr(Expr::Return(ret)) => &ret.value,
                    Stmt::Expr(_) | Stmt::Error(_) => return None,
                };
                let Expr::Call(call) = value else {
                    return None;
                };
                if let Some(benitoite_core::syntax::ast::Arg::Expr(operand)) = call.args.first()
                    && matches!(operand, Expr::Binary(_))
                {
                    // 不変の型引数への寄与だけを落とし、式自身の関係は保持する。
                    assert!(
                        program
                            .types
                            .expr_types
                            .get(operand.id())
                            .unwrap()
                            .has_refinement(),
                        "{name}: 演算子の頂上の層を保持する"
                    );
                }
                Some(program.types.type_args.get(call.callee.id()).unwrap())
            })
            .collect();
        assert_eq!(args.len(), 2, "{name}: new/getの型引数を確認する");
        for arg in args {
            assert_eq!(arg.tys.len(), 1);
            assert!(
                matches!(&arg.tys[0], benitoite_core::types::TypeArg::Ty(benitoite_core::types::Ty::Con(benitoite_core::types::TyCon::Builtin(benitoite_core::types::builtin::BuiltinTypeId::INTEGER), inner, _)) if inner.is_empty()),
                "{name}: {arg:?}"
            );
        }
        let core = pipeline::desugar_checked(&program).unwrap();
        let definitions = exchange::named_definitions(&program, &core);
        // 表層・コアの全ての一引数の呼び出しに、実際のIntegerの型引数を渡す。
        let mut work: Vec<_> = definitions.iter().collect();
        let mut typed_heads = 0usize;
        while let Some(value) = work.pop() {
            match value {
                Value::Object(fields) => {
                    if let Some(tys) = fields.get("tys").and_then(Value::as_array)
                        && !tys.is_empty()
                    {
                        assert_eq!(
                            *tys,
                            vec![json!({"base":{"name":"Integer"}})],
                            "{name}: {value}"
                        );
                        typed_heads += 1;
                    }
                    work.extend(fields.values());
                }
                Value::Array(values) => work.extend(values),
                Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
            }
        }
        assert_eq!(typed_heads, 4, "{name}: 表層とコアのnew/getを全て確認する");
    }
}

// 関門: CheckedDataEntryExamples の四つの使用位置と、篩のない構成子を交換の境界で照合する。
#[test]
fn export_checked_records_match_lean_types() {
    let lean = include_str!("../formal-shared/Benitoite/Exchange/CheckedDataEntryExamples.lean");
    let standard = lean_example_json(lean, "standardHeaderJson");
    let user = lean_example_json(lean, "userHeaderJson");
    let ok = lean_example_json(lean, "okBindingJson");
    let argument = lean_example_json(lean, "typeArgumentJson");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let prefix = "import Benitoite.Unofficial.Range\n";
    // InternalContracts.checkedIntegerProjection / standardHeaderJson の rawTelEq guard。
    let source = format!(
        "{prefix}function probe(c: Range.CheckedInteger) -> Integer\n return Range.minimum(c) + Range.maximum(c) + Range.value(c)\nend function\n"
    );
    let (p, written) = checked_record_exchange(&source, &stdlib);
    let binding = p.resolved.stdlib("Benitoite.Range.minimum").unwrap();
    let header = &written["stdlib"]["functions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["name"] == format!("fn:{}", binding.0))
        .unwrap()["header"];
    assert_eq!(*header, standard["stdlib"]["functions"][0]["header"]);
    assert_eq!(header["names"], json!(["checked"]));
    // InternalContracts.checkedIntegerProjection n 0/1/2 の引数名も契約の一部である。
    assert_checked_parameter_names(&p, &written, &["minimum", "maximum", "value"]);
    assert_checked_constructor(&written, &standard, "CheckedInteger");

    // InternalContracts.checkedLengthType / userHeaderJson。既存の実入力の利用者 header を使う。
    let (p, written) = checked_record_exchange(
        include_str!("desugar_export/batch4/checked-lists.bnt"),
        &stdlib,
    );
    let length = written["input"]["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["name"].as_str().unwrap().starts_with("lengthSummary ("))
        .unwrap();
    assert_eq!(
        length["scope"]["inScope"]["surface"]["header"]["params"],
        user["input"]["definitions"][0]["scope"]["inScope"]["surface"]["header"]["params"]
    );
    assert_checked_constructor(&written, &user, "CheckedLength");
    // InternalContracts.checkedLengthProjection / checkedLength / checkedLengthValues /
    // checkedIndexProjection / checkedIndexValues / checkedGet は全て checked を使う。
    assert_checked_parameter_names(
        &p,
        &written,
        &[
            "lengthMinimum",
            "lengthMaximum",
            "checkedLength",
            "lengthValues",
            "indexValue",
            "indexValues",
            "get",
        ],
    );

    // InternalContracts.checkInteger / okBindingJson。成功腕で明示した let の注釈を照合する。
    let source = format!(
        "{prefix}function probe(v: Integer) -> Unit\n return match Range.checkInteger(minimum: 0, maximum: 9, value: v) with\n case Result.Ok(c) ->\n bind kept: Range.CheckedInteger <- c\n ()\n case Result.Error(_) -> ()\n end match\nend function\n"
    );
    let (_, written) = checked_record_exchange(&source, &stdlib);
    let body = &written["input"]["definitions"][0]["scope"]["inScope"]["surface"]["body"];
    let binds = exchange_nodes(body, "bind");
    assert_eq!(binds.len(), 1);
    assert_eq!(
        binds[0]["ty"],
        ok["input"]["definitions"][0]["scope"]["inScope"]["surface"]["body"]["last"]["expr"]["matchE"]
            ["arms"][0]["mk"]["body"]["bind"]["ty"]
    );
    assert_checked_constructor(&written, &ok, "CheckedInteger");

    // InternalContracts.checkedIndexType / Expr.conCall / typeArgumentJson。
    let source = format!(
        "{prefix}function probe(value: Range.CheckedIndex[Integer]) -> Option[Range.CheckedIndex[Integer]]\n return Option.Some(value)\nend function\n"
    );
    let (_, written) = checked_record_exchange(&source, &stdlib);
    let calls = exchange_nodes(
        &written["input"]["definitions"][0]["scope"]["inScope"]["surface"]["body"],
        "conCall",
    );
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0]["tys"],
        argument["input"]["definitions"][0]["scope"]["inScope"]["surface"]["body"]["last"]["expr"]
            ["conCall"]["tys"]
    );
    assert_checked_constructor(&written, &argument, "CheckedIndex");

    for source in [
        // InternalContracts.checkedLengthType / userBeyondJson: length < 0 は導けない。
        "function probe(value: Range.CheckedLength[Integer]) -> Unit\n bind kept: refinement(r: Range.CheckedLength[Integer]) where Range.checkedLength(r) < 0 <- value\n return ()\nend function\n",
        // InternalContracts.checkInteger / okBeyondJson: value < minimum は導けない。
        "function probe(v: Integer) -> Unit\n return match Range.checkInteger(minimum: 0, maximum: 9, value: v) with\n case Result.Ok(c) ->\n bind kept: refinement(r: Range.CheckedInteger) where Range.value(r) < Range.minimum(r) <- c\n ()\n case Result.Error(_) -> ()\n end match\nend function\n",
    ] {
        let rejected = pipeline::check_text(
            "checked-rejected",
            format!("{prefix}{source}").as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert!(rejected.program.is_none(), "{source}");
        assert!(
            rejected
                .diagnostics
                .iter()
                .any(|d| d.code == Some(benitoite_core::diag::DiagCode::E0474)),
            "{:?}",
            rejected.diagnostics
        );
    }
}

// 名前空間の番号だけを Lean の例の公開名へ対応させ、型と述語の形は変更しない。
fn checked_record_exchange(
    source: &str,
    stdlib: &pipeline::CheckedProgram,
) -> (pipeline::CheckedProgram, Value) {
    let result = pipeline::check_text(
        "checked-exchange",
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(result.error_count(), 0, "{:?}", result.diagnostics);
    let p = result.program.unwrap();
    let mut export = named::Export::new();
    export.push("refinement_domains", "checked-exchange", &p, stdlib);
    let value = json!({"input":export.inputs[0],"builtins":export.tables[0],"stdlib":export.declarations[0]});
    let mut text =
        String::from_utf8(exchange::to_vec(exchange::Document::Corpus, &value).unwrap()).unwrap();
    for name in ["CheckedInteger", "CheckedLength", "CheckedIndex"] {
        let qualified = format!("Benitoite.Range.{name}");
        let id = p.resolved.stdlib(&qualified).unwrap();
        for local in [format!("data:{}", id.0), exchange::con_name(&p, id, 0)] {
            text = text.replace(&format!("\"{local}\""), &format!("\"{qualified}\""));
        }
    }
    (p, serde_json::from_str(&text).unwrap())
}

fn exchange_nodes<'a>(value: &'a Value, tag: &str) -> Vec<&'a Value> {
    let mut todo = vec![value];
    let mut found = Vec::new();
    while let Some(value) = todo.pop() {
        match value {
            Value::Object(fields) => {
                if let Some(node) = fields.get(tag) {
                    found.push(node);
                }
                todo.extend(fields.values());
            }
            Value::Array(values) => todo.extend(values),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    found
}

fn assert_checked_parameter_names(p: &pipeline::CheckedProgram, written: &Value, names: &[&str]) {
    for name in names {
        let id = p
            .resolved
            .stdlib(&format!("Benitoite.Range.{name}"))
            .unwrap();
        let declaration = written["stdlib"]["functions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["name"] == format!("fn:{}", id.0))
            .unwrap();
        assert_eq!(declaration["header"]["names"], json!(["checked"]), "{name}");
    }
}

fn assert_checked_constructor(written: &Value, expected: &Value, name: &str) {
    // ConDecl / StandardOrdinaryCoreBodies.Record.fields の guard と同じ独立の欄の期待。
    let find = |value: &Value| {
        value["builtins"]["dataDecls"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["typeName"] == name)
            .unwrap()
            .clone()
    };
    let actual = find(written);
    let expected = find(expected);
    for field in [
        "name",
        "ntys",
        "typeName",
        "isRecord",
        "extensible",
        "package",
        "builtin",
        "ctors",
    ] {
        assert_eq!(actual[field], expected[field], "{name}.{field}");
    }
}

// 関門: 全 corpus と同じ書き出しを短い通常試験で通し、精密な標準宣言の版の外を検出する。
#[test]
fn export_corpus_sample_with_refined_stdlib() {
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut export = named::Export::for_exchange();
    // 穴を持つ部分適用へのパイプと直接呼び出しへのパイプを、それぞれ元入力で確かめる。
    const MAP_SAMPLE: &str = "function update(m: Map[String, Integer]) -> Integer\n  bind changed <- Map.set(m: m, k: \"b\", value: 20) |> Map.remove(k: \"c\")\n  bind mapped <- Map.map(m: changed, f: lambda(key, value) return value * 10 end lambda)\n  return Map.size(mapped) + List.length(Map.keys(mapped)) + List.length(Map.values(changed))\nend function\n";
    for (name, source, required) in [
        ("stdlib/range.bnt", None, &["Benitoite.Range.minimum"][..]),
        (
            "stdlib/l40-collections.bnt",
            None,
            &["Benitoite.Map.map"][..],
        ),
        (
            "map-sample.bnt",
            Some(MAP_SAMPLE),
            &["Benitoite.Map.map"][..],
        ),
        (
            "eval/list_hof_order.bnt",
            None,
            &["Benitoite.List.filter"][..],
        ),
    ] {
        let checked = match source {
            None => benitoite_cli::cli::filesystem::check_path(
                &Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("testdata")
                    .join(name),
                CheckOptions {
                    require_main: true,
                    deny_warnings: false,
                },
            )
            .unwrap(),
            Some(text) => pipeline::check_text(
                name,
                text.as_bytes(),
                CheckOptions {
                    require_main: false,
                    deny_warnings: false,
                },
            ),
        };
        assert_eq!(
            checked.error_count(),
            0,
            "{name}: {:?}",
            checked.diagnostics
        );
        let p = checked.program.unwrap();
        export.push("golden", name, &p, &stdlib);
        let input = export.inputs.last().unwrap();
        assert_eq!(input["excluded"], json!([]), "{name}");
        let declarations = export.declarations.last().unwrap();
        assert!(
            input["definitions"]
                .as_array()
                .unwrap()
                .iter()
                .all(|d| d["scope"].get("inScope").is_some()),
            "{name}: outside definition"
        );
        if name == "stdlib/l40-collections.bnt" {
            let [main] = input["definitions"].as_array().unwrap().as_slice() else {
                panic!("expected the original l40-collections main");
            };
            assert!(main["name"].as_str().unwrap().starts_with("main ("));
            let core = &main["scope"]["inScope"]["core"];
            assert!(exchange_nodes(core, "unsupported").is_empty());
            let lambdas = exchange_nodes(core, "dependentLam");
            assert_eq!(lambdas.len(), 1);
            assert_eq!(
                lambdas[0]["signature"]["dependentFn"]["names"],
                json!(["m"])
            );
        }
        exchange::to_vec(exchange::Document::Stdlib, declarations).unwrap();
        for required in required {
            let id = p.resolved.stdlib(required).unwrap();
            assert!(
                declarations["functions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|f| f["name"] == format!("fn:{}", id.0)),
                "{name}: missing {required}"
            );
        }
        assert!(
            !exchange_nodes(declarations, "refined").is_empty(),
            "{name}: no refined standard header"
        );
    }
    assert_eq!(export.inputs.len(), 4);
    export.write(&export_directory("refined-corpus-sample"));
}

// パイプの左辺は、右辺の直接の呼び出しの位置 0 の引数である。結果の篩が左辺を参照するとき、
// 書き出しは左辺の値で閉じる（Lean の `inferPipeFuel` の `E_PipeCallDirect` の `closeCallResult`）。
#[test]
fn export_pipe_left_operand_closes_call_result() {
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let source = "function drop(m: Map[String, Integer]) -> Map[String, Integer]\n  bind r <- m |> Map.remove(k: \"c\")\n  return r\nend function\n";
    let checked = pipeline::check_text(
        "pipe-left.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let p = checked.program.unwrap();
    let mut export = named::Export::new();
    export.push("golden", "pipe-left.bnt", &p, &stdlib);
    let definitions = export.inputs.last().unwrap()["definitions"].clone();
    let [definition] = definitions.as_array().unwrap().as_slice() else {
        panic!("one definition: {definitions}")
    };
    let bind = &definition["scope"]["inScope"]["surface"]["body"]["bind"];
    // 結果の層の m は、篩の自己（0）の外の局所 m（1）に閉じる。
    let size =
        |index: u32| json!({"measure":{"argument":{"var":{"index":index}},"operation":"mapSize"}});
    assert_eq!(
        bind["ty"]["refined"]["predicate"],
        json!({"or":{
            "left":{"eq":{"left":size(0),"right":size(1)}},
            "right":{"eq":{"left":size(0),"right":{"add":{"left":size(1),"right":{"integer":{"value":-1}}}}}}
        }})
    );
}

// リストのパターンの事実（Lean の `inferFieldLinks` と `FieldLink.predicate`）の受理・拒否を、
// Lean の実入口と同じ形で確かめる。要素の関係は前・残り・後ろの順で、要素の型が篩を持つとき
// パターンの変数へ移り、持たないときは正しさを導かない。
#[test]
fn list_pattern_facts_accept_and_reject_like_lean() {
    let accepted = [
        // 前の変数と後ろの変数（`fieldRelation` の整数等号と `listAt` の前後の添字）。
        "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  match xs with\n  case [a, b] ->\n    needPositive(n: a)\n    needPositive(n: b)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
        // 残りの束縛（`obsEq .list` と `listSlice`）と、後ろの `back` 添字。
        "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  match xs with\n  case [first, ..rest] ->\n    needPositive(n: first)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
        "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(xs: List[refinement(v: Integer) where 0 < v]) -> Unit\n  match xs with\n  case [..init, last] ->\n    needPositive(n: last)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
        // NaN の Float 要素でも `floatFieldRelation` は NaN 同士を含み受理する。
        "function needNaN(x: refinement(v: Float) where Float.isNaN(v)) -> Unit\n  ()\nend function\nfunction f(xs: List[refinement(v: Float) where Float.isNaN(v)]) -> Unit\n  match xs with\n  case [a, ..rest] ->\n    needNaN(x: a)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function",
    ];
    for source in accepted {
        let checked = pipeline::check_text(
            "list-facts.bnt",
            source.as_bytes(),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        );
        assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    }
    let rejected = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(xs: List[Integer]) -> Unit\n  match xs with\n  case [a, b] ->\n    needPositive(n: a)\n  case _ ->\n    ()\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let checked = pipeline::check_text(
        "list-facts-rejected.bnt",
        rejected.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert!(
        checked
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == Some(benitoite_core::diag::DiagCode::E0474)),
        "{:?}",
        checked.diagnostics
    );
    // 前後が空の `[..rest]` も受理する。
    let pure_rest = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction f(xs: List[Integer]) -> Unit\n  match xs with\n  case [..rest] ->\n    needPositive(n: 1)\n  end match\nend function\nfunction main() -> Unit\n  ()\nend function";
    let checked = pipeline::check_text(
        "list-facts-pure-rest.bnt",
        pure_rest.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
}

// リストの束縛の関係（`fieldRelation .list` の長さの等式と `obsEq .list`）と、
// record の欄のリストの取り出しの関係（`accessorMeasure` の list を none にしたこと）を、
// 長さの等式を要する義務と、関係に `obsEq .list` が入ることを確かめる。
#[test]
fn list_relation_and_accessor_measure_accept_like_lean() {
    fn predicates_in_ty(
        ty: &benitoite_core::types::Ty,
        out: &mut Vec<benitoite_core::types::refine::Pred>,
    ) {
        match ty {
            benitoite_core::types::Ty::Refined(refined) => {
                out.push(refined.pred().clone());
                predicates_in_ty(refined.base(), out);
            }
            benitoite_core::types::Ty::Con(_, arguments, _)
            | benitoite_core::types::Ty::App(_, arguments) => {
                for argument in arguments {
                    predicates_in_ty(argument, out);
                }
            }
            benitoite_core::types::Ty::Fn(function) => {
                for parameter in &function.params {
                    predicates_in_ty(parameter, out);
                }
                predicates_in_ty(&function.ret, out);
            }
            benitoite_core::types::Ty::Param(_) | benitoite_core::types::Ty::Rigid { .. } => {}
        }
    }
    fn has_list_relation(predicate: &benitoite_core::types::refine::Pred) -> (bool, bool) {
        use benitoite_core::types::refine::{Measure, Pred, Sort, Term};
        fn walk(predicate: &Pred, length: &mut bool, obs: &mut bool) {
            match predicate {
                Pred::Eq(
                    Term::Measure(Measure::ListLength, _),
                    Term::Measure(Measure::ListLength, _),
                ) => *length = true,
                Pred::ObsEq(Sort::List, _, _) => *obs = true,
                Pred::And(left, right) | Pred::Or(left, right) => {
                    walk(left, length, obs);
                    walk(right, length, obs);
                }
                Pred::Not(inner) => walk(inner, length, obs),
                Pred::Eq(..)
                | Pred::Le(..)
                | Pred::Lt(..)
                | Pred::Compare { .. }
                | Pred::FloatClass { .. }
                | Pred::DecimalRepresented(..)
                | Pred::CharactersIn { .. }
                | Pred::Member { .. }
                | Pred::ConstructorIs { .. }
                | Pred::ObsEq(..)
                | Pred::True
                | Pred::False => {}
            }
        }
        let mut length = false;
        let mut obs = false;
        walk(predicate, &mut length, &mut obs);
        (length, obs)
    }
    let binding = "function needLength(xs: refinement(v: List[Integer]) where List.length(v) = 2) -> Unit\n  ()\nend function\nfunction f(xs: refinement(v: List[Integer]) where List.length(v) = 2) -> Unit\n  bind ys <- xs\n  needLength(xs: ys)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let checked = pipeline::check_text(
        "list-relation-bind.bnt",
        binding.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.unwrap();
    let outcomes = &program.types.refine_obligations;
    let mut length_seen = false;
    let mut obs_seen = false;
    for outcome in outcomes {
        for ty in [&outcome.from, &outcome.to] {
            let mut predicates = Vec::new();
            predicates_in_ty(ty, &mut predicates);
            for predicate in &predicates {
                let (length, obs) = has_list_relation(predicate);
                length_seen |= length;
                obs_seen |= obs;
            }
        }
    }
    assert!(length_seen, "length relation missing: {outcomes:#?}");
    assert!(obs_seen, "obsEq list relation missing: {outcomes:#?}");
    let accessor = "record ListBag\n  items: List[Integer]\nend record\nfunction needSameLength(a: List[Integer], b: refinement(v: List[Integer]) where List.length(v) = List.length(a)) -> Unit\n  ()\nend function\nfunction f(b: ListBag) -> Unit\n  bind ys <- ListBag.items(b)\n  needSameLength(a: ListBag.items(b), b: ys)\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function";
    let checked = pipeline::check_text(
        "list-relation-accessor.bnt",
        accessor.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.unwrap();
    let outcomes = &program.types.refine_obligations;
    let mut length_seen = false;
    let mut obs_seen = false;
    for outcome in outcomes {
        for ty in [&outcome.from, &outcome.to] {
            let mut predicates = Vec::new();
            predicates_in_ty(ty, &mut predicates);
            for predicate in &predicates {
                let (length, obs) = has_list_relation(predicate);
                length_seen |= length;
                obs_seen |= obs;
            }
        }
    }
    assert!(
        length_seen,
        "accessor length relation missing: {outcomes:#?}"
    );
    assert!(
        obs_seen,
        "accessor obsEq list relation missing: {outcomes:#?}"
    );
}

fn inference_type_leaves(ty: &Value) -> Option<Vec<Value>> {
    let predicate = ty.get("refined")?.get("predicate")?;
    fn leaves(predicate: &Value, out: &mut Vec<Value>) {
        if let Some(and) = predicate.get("and") {
            if let Some(left) = and.get("left") {
                leaves(left, out);
            }
            if let Some(right) = and.get("right") {
                leaves(right, out);
            }
        } else {
            out.push(predicate.clone());
        }
    }
    let mut out = Vec::new();
    leaves(predicate, &mut out);
    Some(out)
}

fn collect_inference_json(value: &Value, key: &str, out: &mut Vec<Value>) {
    match value {
        Value::Object(map) => {
            if let Some(found) = map.get(key) {
                out.push(found.clone());
            }
            for child in map.values() {
                collect_inference_json(child, key, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_inference_json(item, key, out);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

fn inference_leaf_zero_le() -> Value {
    json!({"le": {"left": {"integer": {"value": 0}}, "right": {"var": {"index": 0}}}})
}

fn inference_leaf_zero_lt() -> Value {
    json!({"lt": {"left": {"integer": {"value": 0}}, "right": {"var": {"index": 0}}}})
}

fn inference_leaf_le_ten() -> Value {
    json!({"le": {"left": {"var": {"index": 0}}, "right": {"integer": {"value": 10}}}})
}

fn inference_leaf_le_five() -> Value {
    json!({"le": {"left": {"var": {"index": 0}}, "right": {"integer": {"value": 5}}}})
}

fn inference_lambda_params(definitions: &Value, names: &[&str]) -> Vec<Vec<Vec<Value>>> {
    let mut lambdas = Vec::new();
    collect_inference_json(definitions, "lam", &mut lambdas);
    let expected_names = Value::Array(names.iter().map(|name| json!(name)).collect());
    let mut found = Vec::new();
    for lambda in lambdas {
        if lambda.get("names") != Some(&expected_names) {
            continue;
        }
        let Some(params) = lambda.get("params").and_then(Value::as_array) else {
            continue;
        };
        let param_leaves: Vec<Vec<Value>> = params
            .iter()
            .map(|param| inference_type_leaves(param).unwrap_or_default())
            .collect();
        if !found.contains(&param_leaves) {
            found.push(param_leaves);
        }
    }
    found
}

fn inference_fun_name_types(definitions: &Value, arity: usize) -> Vec<Vec<Vec<Value>>> {
    let mut fun_names = Vec::new();
    collect_inference_json(definitions, "funName", &mut fun_names);
    let mut found = Vec::new();
    for fun_name in fun_names {
        let Some(tys) = fun_name.get("tys").and_then(Value::as_array) else {
            continue;
        };
        if tys.len() != arity {
            continue;
        }
        let leaves: Vec<Vec<Value>> = tys
            .iter()
            .map(|ty| inference_type_leaves(ty).unwrap_or_default())
            .collect();
        if !found.contains(&leaves) {
            found.push(leaves);
        }
    }
    found
}

#[test]
fn inference_writes_join_accumulator_types_to_corpus() {
    let sum_positive = "function sumPositive(xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v\n  return List.fold(xs: xs, initial: 0,\n    f: lambda(acc, value) return acc + value end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let definitions = Value::Array(refined_user_definitions(sum_positive));
    let fold_types = inference_fun_name_types(&definitions, 2);
    assert!(
        fold_types.iter().any(|tys| {
            tys.first().is_some_and(|leaves| {
                leaves.contains(&inference_leaf_zero_lt())
                    && leaves.contains(&inference_leaf_zero_le())
            }) && tys
                .get(1)
                .is_some_and(|leaves| leaves == &vec![inference_leaf_zero_le()])
        }),
        "{fold_types:?}"
    );
    let lambdas = inference_lambda_params(&definitions, &["acc", "value"]);
    assert!(
        lambdas.iter().any(|params| {
            params
                .first()
                .is_some_and(|leaves| leaves == &vec![inference_leaf_zero_le()])
                && params.get(1).is_some_and(|leaves| {
                    leaves.contains(&inference_leaf_zero_lt())
                        && leaves.contains(&inference_leaf_zero_le())
                })
        }),
        "{lambdas:?}"
    );

    let flip = "function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit\n  return ()\nend function\nfunction flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  needSmall(n: r)\n  return r\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let definitions = Value::Array(refined_user_definitions(flip));
    let fold_types = inference_fun_name_types(&definitions, 2);
    assert!(
        fold_types.iter().any(|tys| {
            tys.first().is_some_and(Vec::is_empty)
                && tys.get(1).is_some_and(|leaves| {
                    leaves.contains(&inference_leaf_zero_le())
                        && leaves.contains(&inference_leaf_le_ten())
                })
        }),
        "{fold_types:?}"
    );
    let lambdas = inference_lambda_params(&definitions, &["acc", "value"]);
    assert!(
        lambdas.iter().any(|params| {
            params.first().is_some_and(|leaves| {
                leaves.contains(&inference_leaf_zero_le())
                    && leaves.contains(&inference_leaf_le_ten())
            }) && params.get(1).is_some_and(Vec::is_empty)
        }),
        "{lambdas:?}"
    );
}

#[test]
fn inference_lambda_result_relation_is_writable() {
    let source = "function needPos(n: refinement(v: Integer) where 0 < v) -> Unit\n  return ()\nend function\nfunction acceptInt(n: Integer) -> Unit\n  return ()\nend function\nfunction f() -> Unit\n  bind g <- lambda(value)\n    acceptInt(n: value)\n    needPos(n: value)\n    return value + value\n  end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let definitions = Value::Array(refined_user_definitions(source));
    let mut lambdas = Vec::new();
    collect_inference_json(&definitions, "lam", &mut lambdas);
    let lambda = lambdas
        .iter()
        .find(|lambda| lambda["names"] == json!(["value"]) && lambda.get("ret").is_some())
        .expect("surface lambda");
    assert_eq!(lambda["ret"]["base"]["name"], json!("Integer"), "{lambda}");
}

#[test]
fn inference_works_in_range_parameterized_function() {
    let source = "import Benitoite.Unofficial.Scope\nfunction sumPositive[range R: path](p: Scope.PathIn[R], xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v\n  return List.fold(xs: xs, initial: 0,\n    f: lambda(acc, value) return acc + value end lambda)\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let definitions = Value::Array(refined_user_definitions(source));
    let fold_types = inference_fun_name_types(&definitions, 2);
    assert!(
        fold_types.iter().any(|tys| {
            tys.first().is_some_and(|leaves| {
                leaves.contains(&inference_leaf_zero_lt())
                    && leaves.contains(&inference_leaf_zero_le())
            }) && tys
                .get(1)
                .is_some_and(|leaves| leaves == &vec![inference_leaf_zero_le()])
        }),
        "{fold_types:?}"
    );
}

#[test]
fn inference_removes_only_unprovable_conjunct_per_position() {
    let flip_with_extra = "function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit\n  return ()\nend function\nfunction needTiny(n: refinement(v: Integer) where v <= 5) -> Unit\n  return ()\nend function\nfunction flipWithExtra(xs: List[Integer], k: refinement(v: Integer) where v <= 5) -> refinement(v: Integer) where 0 <= v\n  needTiny(n: k)\n  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  needSmall(n: r)\n  return r\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let definitions = Value::Array(refined_user_definitions(flip_with_extra));
    let fold_types = inference_fun_name_types(&definitions, 2);
    assert!(
        fold_types.iter().any(|tys| {
            tys.get(1).is_some_and(|leaves| {
                leaves.contains(&inference_leaf_zero_le())
                    && leaves.contains(&inference_leaf_le_ten())
                    && !leaves.contains(&inference_leaf_le_five())
            })
        }),
        "{fold_types:?}"
    );
    let lambdas = inference_lambda_params(&definitions, &["acc", "value"]);
    assert!(
        lambdas.iter().any(|params| {
            params.first().is_some_and(|leaves| {
                leaves.contains(&inference_leaf_zero_le())
                    && leaves.contains(&inference_leaf_le_ten())
                    && !leaves.contains(&inference_leaf_le_five())
            })
        }),
        "{lambdas:?}"
    );

    let two_folds = "function twoFolds(xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v\n  bind a <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return acc + value end lambda)\n  bind b <- List.fold(xs: xs, initial: -1, f: lambda(acc, value) return acc - 1 end lambda)\n  return a\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let definitions = Value::Array(refined_user_definitions(two_folds));
    let fold_types = inference_fun_name_types(&definitions, 2);
    assert!(
        fold_types.iter().any(|tys| {
            tys.get(1)
                .is_some_and(|leaves| leaves == &vec![inference_leaf_zero_le()])
        }) && fold_types
            .iter()
            .any(|tys| tys.get(1).is_some_and(Vec::is_empty)),
        "{fold_types:?}"
    );
}

#[test]
fn inference_handles_unannotated_and_nested_lambdas() {
    let lambda_infer = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  return ()\nend function\nfunction make() -> Unit\n  bind g <- lambda(x)\n    needPositive(n: x)\n    ()\n  end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let definitions = Value::Array(refined_user_definitions(lambda_infer));
    let lambdas = inference_lambda_params(&definitions, &["x"]);
    assert!(
        lambdas.iter().any(|params| {
            params
                .first()
                .is_some_and(|leaves| leaves == &vec![inference_leaf_zero_lt()])
        }),
        "{lambdas:?}"
    );

    let nested = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  return ()\nend function\nfunction make() -> Unit\n  bind f <- lambda(x)\n    bind g <- lambda(y)\n      needPositive(n: y)\n      ()\n    end lambda\n    needPositive(n: x)\n    ()\n  end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let definitions = Value::Array(refined_user_definitions(nested));
    for name in ["x", "y"] {
        let lambdas = inference_lambda_params(&definitions, &[name]);
        assert!(
            lambdas.iter().any(|params| {
                params
                    .first()
                    .is_some_and(|leaves| leaves == &vec![inference_leaf_zero_lt()])
            }),
            "{name}: {lambdas:?}"
        );
    }

    let annotated = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  return ()\nend function\nfunction make() -> Unit\n  bind g <- lambda(x: Integer)\n    needPositive(n: x)\n    ()\n  end lambda\n  ()\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let checked = pipeline::check_text(
        "annotated-lambda.bnt",
        annotated.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 1, "{:?}", checked.diagnostics);
    assert_eq!(
        checked.diagnostics[0].code,
        Some(benitoite_core::diag::DiagCode::E0474)
    );
    assert!(
        checked.diagnostics[0]
            .notes
            .iter()
            .all(|note| !note.contains("inference at ")),
        "{:?}",
        checked.diagnostics[0].notes
    );

    let reject = "function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit\n  return ()\nend function\nfunction flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 11 - acc end lambda)\n  needSmall(n: r)\n  return r\nend function\nfunction main() -> Unit\n  ()\nend function\n";
    let checked = pipeline::check_text(
        "flip-reject.bnt",
        reject.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 2, "{:?}", checked.diagnostics);
    assert!(
        checked
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code == Some(benitoite_core::diag::DiagCode::E0474)),
        "{:?}",
        checked.diagnostics
    );
}

struct TestTempDirectory(PathBuf);

impl Drop for TestTempDirectory {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.0));
    }
}

fn test_temp_directory(label: &str) -> TestTempDirectory {
    let root = std::env::temp_dir().join(format!(
        "benitoite-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&root).unwrap();
    TestTempDirectory(root)
}

fn check_report(path: &Path) -> (Option<i32>, Value) {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_benitoite"))
        .arg("check")
        .arg("--report=json")
        .arg(path)
        .env("BENITOITE_DEV_PROOF_ATTEMPTS", "1")
        .output()
        .expect("check report");
    let report = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
    (output.status.code(), report)
}

fn check_report_plain(path: &Path) -> (Option<i32>, Value) {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_benitoite"))
        .arg("check")
        .arg("--report=json")
        .arg(path)
        .env_remove("BENITOITE_DEV_PROOF_ATTEMPTS")
        .output()
        .expect("check report");
    let report = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
    (output.status.code(), report)
}

fn condition_rows(report: &Value, symbol: &str) -> Vec<Value> {
    report["proofSteps"]["work"]["conditionDetails"]
        .as_array()
        .map_or_else(Vec::new, |rows| {
            rows.iter()
                .filter(|row| row["symbol"] == symbol)
                .map(|row| {
                    let mut row = row.clone();
                    row["location"]["file"] = Value::Null;
                    row
                })
                .collect()
        })
}

#[test]
fn accepted_body_queries_match_standalone_beside_an_inference_body() {
    let accepted = "function use(f: function(value: refinement(v: Integer) where 0 <= v) -> Integer) -> Integer\n  return f(value: 1)\nend function\nfunction accepted() -> Integer\n  return use(f: lambda(value) return value + 1 end lambda)\nend function\n";
    let refined = "function useRefined(f: function(value: Integer) -> refinement(v: Integer) where v = v) -> refinement(v: Integer) where v = v\n  return f(value: 1)\nend function\nfunction acceptedRefined() -> refinement(v: Integer) where v = v\n  return useRefined(f: lambda(value) return value + 0 end lambda)\nend function\n";
    let standalone = format!("{accepted}{refined}function main() -> Unit\n  ()\nend function\n");
    let inference = "function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit\n  return ()\nend function\nfunction flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  needSmall(n: r)\n  return r\nend function\n";
    let mixed =
        format!("{accepted}{refined}{inference}function main() -> Unit\n  ()\nend function\n");
    let temp = test_temp_directory("inference-mixed");
    let standalone_path = temp.0.join("standalone.bnt");
    let mixed_path = temp.0.join("mixed.bnt");
    fs::write(&standalone_path, standalone).unwrap();
    fs::write(&mixed_path, mixed).unwrap();
    let (standalone_code, standalone_report) = check_report(&standalone_path);
    let (mixed_code, mixed_report) = check_report(&mixed_path);
    assert_eq!(standalone_code, Some(0));
    assert_eq!(mixed_code, Some(0));
    for symbol in ["accepted", "acceptedRefined"] {
        let standalone_rows = condition_rows(&standalone_report, symbol);
        let mixed_rows = condition_rows(&mixed_report, symbol);
        assert_eq!(standalone_rows, mixed_rows, "{symbol}");
        assert!(!standalone_rows.is_empty(), "{symbol}");
    }
}

#[test]
fn passing_body_queries_match_standalone_beside_discarded_and_inferred_bodies() {
    let passing = "function needPos(n: refinement(v: Integer) where 0 < v) -> Unit\n  return ()\nend function\nfunction passing(c: Boolean) -> Integer\n  needPos(n: if c then 1 else 2 end if)\n  return 0\nend function\n";
    let discarded = "function head(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Integer\n  return 0\nend function\nfunction bad() -> Unit\n  bind f <- lambda(xs) -> Integer\n    match xs with\n    case [] -> ()\n    case _ -> ()\n    end match\n    bind a <- head(xs: xs)\n    return a\n  end lambda\n  ()\nend function\n";
    let inferred = "function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit\n  return ()\nend function\nfunction flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  needSmall(n: r)\n  return r\nend function\n";
    let main = "function main() -> Unit\n  ()\nend function\n";
    let temp = test_temp_directory("passing-mixed");
    let standalone_path = temp.0.join("standalone.bnt");
    let discarded_path = temp.0.join("discarded.bnt");
    let inferred_path = temp.0.join("inferred.bnt");
    fs::write(&standalone_path, format!("{passing}{main}")).unwrap();
    fs::write(&discarded_path, format!("{passing}{discarded}{main}")).unwrap();
    fs::write(&inferred_path, format!("{passing}{inferred}{main}")).unwrap();
    let (standalone_code, standalone_report) = check_report(&standalone_path);
    let (discarded_code, discarded_report) = check_report(&discarded_path);
    let (inferred_code, inferred_report) = check_report(&inferred_path);
    assert_eq!(standalone_code, Some(0));
    assert_eq!(discarded_code, Some(2));
    assert_eq!(inferred_code, Some(0));
    let errors: Vec<_> = discarded_report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|diagnostic| diagnostic["severity"] == "error")
        .collect();
    assert!(
        errors
            .iter()
            .all(|diagnostic| diagnostic["code"] == "E0474"),
        "{errors:?}"
    );
    let standalone_rows = condition_rows(&standalone_report, "passing");
    assert_eq!(
        standalone_rows,
        condition_rows(&discarded_report, "passing")
    );
    assert_eq!(standalone_rows, condition_rows(&inferred_report, "passing"));
    assert!(!standalone_rows.is_empty());
}

#[test]
fn candidate_queries_are_marked_only_in_development_attempts() {
    let flip = "function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit\n  return ()\nend function\nfunction flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v\n  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)\n  needSmall(n: r)\n  return r\nend function\n";
    let pick = "function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit\n  ()\nend function\nfunction pickOne(c: Boolean) -> Unit\n  bind y <- if c then 1 else 2 end if\n  needPositive(n: y)\nend function\n";
    let baseline = "function needOr(a: Integer, k: Integer, b: refinement(v: Integer) where v >= k or v = a) -> Unit\n  return ()\nend function\n@proofSteps(25000)\nfunction wasAccepted(c: Boolean, p: refinement(v: Integer) where 0 < v, x0: Integer, x: Integer, w: refinement(u: Unit) where x = x0 or x = x0 + 1 or x = x0 + 2 or x = x0 + 3) -> Unit\n  bind y <- if c then 1 else 2 end if\n  needOr(a: y, k: x0, b: x)\nend function\n";
    let main = "function main() -> Unit\n  ()\nend function\n";
    let temp = test_temp_directory("candidate-queries");
    for (name, source, marked_expected, expected_work_queries, expected_conditions) in [
        ("flip", format!("{flip}{main}"), true, 18, (4, 9551, 12363)),
        ("pick", format!("{pick}{main}"), true, 5, (3, 1044, 1140)),
        (
            "baseline",
            format!("{baseline}{main}"),
            false,
            1,
            (1, 23954, 23954),
        ),
    ] {
        let path = temp.0.join(format!("{name}.bnt"));
        fs::write(&path, &source).unwrap();
        let (dev_code, dev) = check_report(&path);
        let (plain_code, plain) = check_report_plain(&path);
        assert_eq!(dev_code, Some(0), "{name}: {dev:?}");
        assert_eq!(plain_code, Some(0), "{name}: {plain:?}");
        let dev_steps = &dev["proofSteps"];
        let plain_steps = &plain["proofSteps"];
        assert_eq!(dev_steps["conditions"], plain_steps["conditions"], "{name}");
        assert_eq!(dev_steps["maxUsed"], plain_steps["maxUsed"], "{name}");
        assert_eq!(dev_steps["totalUsed"], plain_steps["totalUsed"], "{name}");
        assert_eq!(
            (
                plain_steps["conditions"]["total"].as_u64().unwrap(),
                plain_steps["maxUsed"].as_u64().unwrap(),
                plain_steps["totalUsed"].as_u64().unwrap(),
            ),
            expected_conditions,
            "{name}"
        );
        for field in ["queries", "totalUsed", "maxPerCondition"] {
            assert_eq!(
                dev_steps["work"][field], plain_steps["work"][field],
                "{name}: {field}"
            );
        }
        assert!(
            plain_steps["work"].get("conditionDetails").is_none(),
            "{name}"
        );
        assert!(!plain.to_string().contains("candidateQuery"), "{name}");
        assert_eq!(
            plain_steps["work"]
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["maxPerCondition", "queries", "totalUsed"],
            "{name}"
        );
        let details = dev_steps["work"]["conditionDetails"].as_array().unwrap();
        let attempts: Vec<&Value> = details
            .iter()
            .flat_map(|detail| detail["attempts"].as_array().unwrap())
            .collect();
        let marked = attempts
            .iter()
            .filter(|attempt| attempt.get("candidateQuery") == Some(&Value::Bool(true)))
            .count();
        let unmarked = attempts.len() - marked;
        assert_eq!(
            attempts.len() as u64,
            plain_steps["work"]["queries"].as_u64().unwrap()
        );
        if marked_expected {
            assert!(marked > 0, "{name}: {details:?}");
            assert!(unmarked > 0, "{name}: {details:?}");
            assert!(
                marked as u64 + unmarked as u64
                    > plain_steps["conditions"]["total"].as_u64().unwrap()
            );
        } else {
            assert_eq!(marked, 0, "{name}: {details:?}");
            assert_eq!(plain_steps["conditions"]["total"], json!(1), "{name}");
            assert_eq!(plain_steps["maxUsed"], json!(23954), "{name}");
            assert_eq!(plain_steps["totalUsed"], json!(23954), "{name}");
        }
        assert_eq!(
            plain_steps["work"]["queries"],
            json!(expected_work_queries),
            "{name}"
        );
        for detail in details {
            let detail_attempts = detail["attempts"].as_array().unwrap();
            let detail_marked = detail_attempts
                .iter()
                .filter(|attempt| attempt.get("candidateQuery").is_some())
                .count();
            if marked_expected && detail_marked > 0 {
                assert_eq!(detail_marked, detail_attempts.len(), "{name}: {detail:?}");
                assert!(
                    detail_attempts
                        .iter()
                        .all(|attempt| attempt["candidateQuery"] == json!(true))
                );
            } else {
                assert_eq!(detail_marked, 0, "{name}: {detail:?}");
                assert!(
                    detail_attempts
                        .iter()
                        .all(|attempt| attempt.get("candidateQuery").is_none())
                );
            }
        }
    }

    let standalone_path = temp.0.join("down4-standalone.bnt");
    let mixed_path = temp.0.join("down4-mixed.bnt");
    fs::write(&standalone_path, format!("{baseline}{main}")).unwrap();
    fs::write(&mixed_path, format!("{baseline}{flip}{main}")).unwrap();
    let (standalone_code, standalone_report) = check_report(&standalone_path);
    let (mixed_code, mixed_report) = check_report(&mixed_path);
    assert_eq!(standalone_code, Some(0));
    assert_eq!(mixed_code, Some(0));
    let standalone_rows = condition_rows(&standalone_report, "wasAccepted");
    let mixed_rows = condition_rows(&mixed_report, "wasAccepted");
    assert_eq!(standalone_rows, mixed_rows);
    assert!(!standalone_rows.is_empty());
    assert!(
        standalone_rows
            .iter()
            .flat_map(|row| row["attempts"].as_array().unwrap())
            .all(|attempt| attempt.get("candidateQuery").is_none())
    );
    let symbols: Vec<&str> = mixed_report["proofSteps"]["work"]["conditionDetails"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["symbol"].as_str().unwrap())
        .collect();
    let last_baseline = symbols
        .iter()
        .rposition(|symbol| *symbol == "wasAccepted")
        .unwrap();
    let first_candidate = symbols.iter().position(|symbol| *symbol == "flip").unwrap();
    assert!(last_baseline < first_candidate, "{symbols:?}");
}
