use super::{TestDirectory, command, exit_code};
use serde_json::Value;

// IDE は本体の参照を一度ずつ数える。構文の回復だけで得た宣言では参照数を報告しない。
#[test]
fn outline_distinguishes_resolved_references_from_recovered_methods() {
    let directory = TestDirectory::new();
    let mut source = String::from("const base: Integer = 1\n");
    for i in 0..128 {
        source.push_str(&format!("const value{i}: Integer = base\n"));
    }
    source.push_str(
        "trait Ops[T]
 function first(x: T) -> T
 function second(y: T) -> T
end trait
implement Ops[Integer]
 function first(x: Integer) -> Integer
  return base + x
 end function
 function second(y: Integer) -> Integer
  return base + y
 end function
end implement
function main() -> Unit
end function\n",
    );
    let missing = source.replace("  return base + x\n end function", "");
    for (text, complete) in [(source, true), (missing, false)] {
        directory.write("main.bnt", &text);
        let output = command()
            .current_dir(&directory.path)
            .args(["ide", "outline", "--references", "--format=json"])
            .output()
            .unwrap();
        assert_eq!(exit_code(&output), 0, "{output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["complete"], complete);
        let declarations = &report["results"][0]["declarations"];
        let base = &declarations[0];
        assert_eq!(base["name"], "base");
        if complete {
            assert_eq!(base["references"], 130);
        } else {
            assert_eq!(report["diagnostics"][0]["code"], "E0808");
            assert!(base["references"].is_null());
            let implementation = declarations
                .as_array()
                .unwrap()
                .iter()
                .find(|decl| decl["kind"] == "implementation");
            let methods = &implementation.unwrap()["members"];
            assert_eq!(methods[0]["name"], "first");
            assert_eq!(methods[1]["name"], "second");
        }
    }
}

// 本体の参照に置き換わると、署名にだけ現れる非公開型を見落とす。
#[test]
fn public_contracts_report_private_types_in_declaration_order() {
    let directory = TestDirectory::new();
    let script = directory.write(
        "main.bnt",
        "data Hidden
 Hide
end data
public const item: Hidden = Hidden.Hide
public function leak() -> Hidden
 return item
end function
function main() -> Unit
end function\n",
    );
    let output = command()
        .args(["check", "--diagnostics=json"])
        .arg(script)
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 2, "{output:?}");
    let diagnostics: Vec<Value> = serde_json::Deserializer::from_slice(&output.stderr)
        .into_iter()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(diagnostics.len(), 2, "{diagnostics:?}");
    for (d, name, line, column) in [
        (&diagnostics[0], "constant `item`", 4, 20),
        (&diagnostics[1], "function `leak`", 5, 27),
    ] {
        assert_eq!(d["code"], "E0329");
        assert_eq!(
            d["message"],
            format!("the public {name} uses the non-public type `Hidden`")
        );
        assert_eq!(d["primary"]["start"]["line"], line);
        assert_eq!(d["primary"]["start"]["column"], column);
    }
}
