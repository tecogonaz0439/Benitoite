//! 別名の範囲を置き換えた効果の交換（設計書 07-04「Exchange format versions」）。

use super::{CorpusStream, exchange, export_directory};
use benitoite_core::diag::DiagCode;
use benitoite_core::pipeline::{self, CheckOptions};
use serde_json::{Value, json};
use std::fs;

const OPTIONS: CheckOptions = CheckOptions {
    require_main: true,
    deny_warnings: false,
};

struct Exported {
    row: Value,
    #[cfg(feature = "formal-exchange")]
    interval: Value,
}

fn export(name: &str, source: &str) -> Exported {
    let output = export_directory(name);
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut stream = CorpusStream::new(&output, &format!("{name}-"));
    let file = format!("{name}.bnt");
    let checked = pipeline::check_files(&[(&file, source.as_bytes())], OPTIONS);
    assert!(
        checked.diagnostics.is_empty(),
        "{file}: {:?}",
        checked.diagnostics
    );
    assert!(checked.program.is_some(), "{file}");
    stream.export("golden", &file, checked, &stdlib);
    stream.finish(&output, name);

    let read_json = |path| -> Value {
        serde_json::from_slice(
            &fs::read(output.join(format!("{name}-{path}"))).expect("exchange output"),
        )
        .expect("exchange JSON")
    };
    let corpus = read_json("corpus.json");
    let [row] = corpus["inputs"].as_array().unwrap().as_slice() else {
        panic!("expected one input");
    };
    assert_eq!(row["group"], "golden");
    assert_eq!(row["name"], file);
    assert_eq!(row["excluded"], json!([]));
    #[cfg(feature = "formal-exchange")]
    let interval = {
        let material = read_json("interval/interval-material.json");
        material["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["name"] == format!("golden:{file}"))
            .expect("interval input")
            .clone()
    };
    Exported {
        row: row.clone(),
        #[cfg(feature = "formal-exchange")]
        interval,
    }
}

fn atom(label: &str, index: Value) -> Value {
    json!({"name":{"value":label,"ix":index}})
}

fn read_fixed(range: Value) -> Value {
    atom("IO.File.Read", json!({"fixed":range}))
}

fn parameter_types<'a>(
    exported: &'a Exported,
    name: &str,
    method: Option<&Value>,
    param: usize,
) -> Vec<(&'static str, &'a Value)> {
    let definitions = exported.row["definitions"].as_array().unwrap();
    let definition = definitions
        .iter()
        .find(|definition| match method {
            Some(key) => definition["scope"]["inScope"]["surface"]["method"] == *key,
            None => definition["name"]
                .as_str()
                .unwrap()
                .starts_with(&format!("{name} (")),
        })
        .unwrap_or_else(|| panic!("missing checked definition {name}"));
    let checked = &definition["scope"]["inScope"];
    #[cfg(feature = "formal-exchange")]
    let interval_definition = exported.interval["modules"][0]["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| {
            let key = d["name"].as_str().unwrap();
            key == format!(".{name}") || key.ends_with(&format!(":{name}"))
        })
        .unwrap_or_else(|| panic!("missing interval definition {name}"));
    vec![
        ("surface", &checked["surface"]["header"]["params"][param]),
        ("core", &checked["core"]["header"]["params"][param]),
        #[cfg(feature = "formal-exchange")]
        ("interval", &interval_definition["params"][param]),
    ]
}

fn assert_effect(
    exported: &Exported,
    name: &str,
    method: Option<&Value>,
    param: usize,
    expected: &Value,
) {
    for (layer, ty) in parameter_types(exported, name, method, param) {
        assert_eq!(&ty["fn"]["eff"], expected, "{name}/{layer}");
    }
}

fn assert_candidate_order(row: &Value, expected: &[Value]) {
    let candidates: Vec<_> = row["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|candidate| {
            let name = &candidate["name"];
            matches!(
                name["value"].as_str(),
                Some("IO.File.Read" | "Network.Http.Connect")
            ) && name["ix"]["fixed"] != "top"
        })
        .cloned()
        .collect();
    assert_eq!(candidates, expected);
}

// 個々の列と候補の列の両方で、拡張原子の符号が旧の原子との前後関係を決める
// （設計書 07-04「Exchange format versions」）。
#[test]
fn export_alias_range_atom_order() {
    let exported = export(
        "alias-range-atom-order",
        include_str!("fixtures/alias-range-atom-order.bnt"),
    );
    let absolute = read_fixed(json!({"path":{"tree":["data"]}}));
    let based = read_fixed(json!({"based":{"base":"root","pattern":{"tree":["data"]}}}));
    let secrets = read_fixed(json!("secrets"));
    let endpoint = atom(
        "Network.Http.Connect",
        json!({"fixed":{"endpoint":{
            "host":{"name":{"exact":["api","example","com"]}},
            "ports":{"lo":443,"hi":443}
        }}}),
    );
    for (name, expected) in [
        ("absolute", json!([absolute, endpoint])),
        ("based", json!([endpoint, based])),
        ("secrets", json!([secrets, endpoint])),
    ] {
        assert_effect(&exported, name, None, 0, &expected);
    }
    assert_candidate_order(&exported.row, &[absolute, secrets, endpoint, based]);
}

// 一原子の列どうしの順序もプログラム全体の候補で決まる
// （設計書 07-04「Exchange format versions」）。
#[test]
fn export_alias_range_single_atom() {
    let exported = export(
        "alias-range-single-atom",
        include_str!("fixtures/alias-range-single-atom.bnt"),
    );
    let tmp = read_fixed(json!({"based":{"base":"tmp","pattern":{"tree":["data"]}}}));
    let root = read_fixed(json!({"based":{"base":"root","pattern":{"tree":["data"]}}}));
    let secrets = read_fixed(json!("secrets"));
    assert_effect(&exported, "tmp", None, 0, &json!([tmp]));
    assert_effect(&exported, "root", None, 0, &json!([root]));
    assert_effect(&exported, "secrets", None, 0, &json!([secrets]));
    assert_candidate_order(&exported.row, &[secrets, root, tmp]);
}

// 実装に書いた直接の型と照合し、別名を使った側の契約にも同じ原子が残ることを
// 確かめる（設計書 01-06「Type aliases (first release)」）。
#[test]
fn export_alias_range_effect_set() {
    let source = include_str!("fixtures/alias-range-effect-set.bnt");
    let exported = export("alias-range-effect-set", source);
    let a = read_fixed(json!({"path":{"tree":["a"]}}));
    let z = read_fixed(json!({"path":{"tree":["z"]}}));
    let av = atom("IO.File.Read", json!({"rvar":0}));
    let bv = atom("IO.File.Read", json!({"rvar":1}));
    let [reader] = exported.row["classes"].as_array().unwrap().as_slice() else {
        panic!("expected one user trait");
    };
    let methods = reader["methods"].as_array().unwrap();
    let expected = [
        ("same", json!([a])),
        ("reversed", json!([a, z])),
        ("ordered", json!([a, z])),
        ("sameVar", json!([av])),
        ("reversedVar", json!([av, bv])),
    ];
    assert_eq!(methods.len(), expected.len());
    for (method, (name, effects)) in methods.iter().zip(expected) {
        assert_eq!(
            method["header"]["params"][1]["fn"]["eff"], effects,
            "{name}/trait"
        );
        assert_effect(&exported, name, Some(&method["name"]), 1, &effects);
    }

    // 同じ名前で一方がもう一方を覆っても、等号の比較では別の原子である
    // （設計書 01-07「Closed scope arguments」）。
    let different = source.replacen(
        r#"Double["/a/**", "/a/**"]"#,
        r#"Double["/a/**", "/a/b"]"#,
        1,
    );
    assert_ne!(source, different);
    let rejected = pipeline::check_text("different.bnt", different.as_bytes(), OPTIONS);
    assert!(rejected.program.is_none());
    assert_eq!(
        rejected
            .diagnostics
            .iter()
            .map(|d| d.code)
            .collect::<Vec<_>>(),
        [Some(DiagCode::E0711)],
        "{:?}",
        rejected.diagnostics
    );
}

const TYPE_ARGUMENT: &str = include_str!("fixtures/alias-range-type-argument.bnt");

#[test]
fn export_alias_range_type_argument() {
    let exported = export("alias-range-type-argument", TYPE_ARGUMENT);
    let a = json!([atom("IO.File.Read", json!({"rvar":0}))]);
    let b = json!([atom("IO.File.Read", json!({"rvar":1}))]);
    for (name, inner, outer) in [("innerA", &a, &b), ("innerB", &b, &a)] {
        for (layer, ty) in parameter_types(&exported, name, None, 0) {
            assert_eq!(&ty["fn"]["params"][0]["fn"]["eff"], inner, "{name}/{layer}");
            assert_eq!(&ty["fn"]["eff"], outer, "{name}/{layer}");
        }
    }
    assert_effect(&exported, "typeOnly", None, 0, &a);
}

// 外側の契約が合っていても、コールバックの効果は型引数に書いた範囲に覆われなければならない
// （設計書 01-06「Type aliases (first release)」「Effect subsumption」）。
#[test]
fn reject_alias_range_callback_with_different_range() {
    for (requested, outer) in [("A", "B"), ("B", "A")] {
        let callback = |range| {
            format!(
                "g: function() -> Unit uses File.Read[{range}]) -> Unit uses File.Read[{outer}]"
            )
        };
        let source = TYPE_ARGUMENT.replacen(&callback(requested), &callback(outer), 1);
        assert_ne!(source, TYPE_ARGUMENT);
        let checked = pipeline::check_text("wrong-callback.bnt", source.as_bytes(), OPTIONS);
        assert!(checked.program.is_none());
        assert_eq!(
            checked
                .diagnostics
                .iter()
                .map(|d| d.code)
                .collect::<Vec<_>>(),
            [Some(DiagCode::E0519)],
            "{requested}: {:?}",
            checked.diagnostics
        );
    }
}
