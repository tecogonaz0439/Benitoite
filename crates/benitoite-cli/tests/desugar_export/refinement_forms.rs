//! 篩型の基に篩型を直に書く形と、関数の型を括弧なしで基にする形の交換（設計書 07-04）。別名を
//! 基にした形・括弧で囲んだ形と同じ定義の JSON になり、形式化へ渡す形が広がらないことを確かめる。
use super::*;

fn definition(name: &str, source: &str) -> Value {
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
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut export = named::Export::for_exchange();
    export.push("golden", name, checked.program.as_ref().unwrap(), &stdlib);
    let input = export.inputs.last().unwrap();
    let definitions = input["definitions"].as_array().unwrap();
    let mut found = definitions
        .iter()
        .find(|d| d["name"].as_str().is_some_and(|n| n.starts_with("f (")))
        .unwrap_or_else(|| panic!("{name}: {definitions:#?}"))
        .clone();
    // 名前の後の括弧と `coverageView` の data の番号は、宣言の数で変わる（別名の宣言の分だけずれる）。
    found["name"] = json!("f");
    found["scope"]["inScope"]["surface"]["coverageView"] = Value::Null;
    found
}

#[test]
fn refinement_bases_export_like_aliases_and_parentheses() {
    let body = " -> Integer\n  return x\nend function\n";
    let nested = definition(
        "nested",
        &format!(
            "function f(x: refinement(k: refinement(m: Integer) where m < 10) where 0 < k){body}"
        ),
    );
    let alias = definition(
        "alias",
        &format!(
            "type Small = refinement(m: Integer) where m < 10\nfunction f(x: refinement(k: Small) where 0 < k){body}"
        ),
    );
    assert_eq!(nested, alias, "{nested:#}\n{alias:#}");
    let bare = definition(
        "bare",
        "function f(g: refinement(h: function(x: Integer) -> Integer) where true) -> Integer\n  return g(x: 1)\nend function\n",
    );
    let parenthesized = definition(
        "parenthesized",
        "function f(g: refinement(h: (function(x: Integer) -> Integer)) where true) -> Integer\n  return g(x: 1)\nend function\n",
    );
    assert_eq!(bare, parenthesized, "{bare:#}\n{parenthesized:#}");
}
