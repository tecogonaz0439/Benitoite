use super::{
    CheckOptions, exchange, exchange_nodes, export_declaration_fixture, export_directory, named,
    pipeline,
};
use serde_json::{Value, json};

// 関門: 結果位置の match に宣言の篩を付け、腕・block では引数の参照番号に
// 局所変数の分を加えることを実際の書き出しで確かめる。
#[test]
fn exported_match_result_annotations_follow_return_positions() {
    let input = export_declaration_fixture(
        "match-result-annotations",
        include_str!("match-result-annotations.bnt"),
    );

    let base = |name| json!({"base": {"name": name}});
    let dependent_integer = |index| {
        json!({"refined": {"base": base("Integer"), "predicate": {"eq": {
            "left": {"var": {"index": 0}}, "right": {"var": {"index": index}}
        }}}})
    };
    let cases = [
        ("tailMatch", vec![dependent_integer(1)]),
        ("unrefinedTailMatch", vec![base("String")]),
        (
            "armReturn",
            vec![dependent_integer(1), dependent_integer(2)],
        ),
        ("blockMatch", vec![dependent_integer(2)]),
        (
            "scrutineeMatch",
            vec![dependent_integer(1), base("Boolean")],
        ),
        ("bindingMatch", vec![base("Integer")]),
        ("argumentMatch", vec![base("Integer")]),
        ("ifOnlyMatch", vec![base("Unit")]),
        ("andMatch", vec![base("Boolean")]),
        ("ifOnlyWith", vec![base("Unit")]),
        ("andWith", vec![base("Boolean")]),
        ("returnedWith", vec![dependent_integer(2)]),
        ("returnedWithExit", vec![dependent_integer(2)]),
        ("unrefinedWithMatch", vec![base("Integer")]),
        ("builderRest", vec![dependent_integer(2)]),
        ("handlerReturn", vec![dependent_integer(3)]),
        ("lambdaMatch", vec![base("Integer")]),
        ("lambdaWithMatch", vec![base("Integer")]),
        // 結果型を書かないラムダの推論した結果型が引数を読む形。with の局所の分だけずらす。
        ("lambdaDependentWith", vec![dependent_integer(2)]),
        // 推論のラムダの中の、結果型を宣言したラムダ。with の局所 2 個と内側のラムダの束縛の分だけずらす。
        (
            "lambdaNestedDeclared",
            vec![dependent_integer(4), dependent_integer(1)],
        ),
        ("partialMatch", vec![base("Integer")]),
    ];
    let definitions = input["definitions"].as_array().unwrap();
    for (name, expected) in cases {
        let definition = definitions
            .iter()
            .find(|definition| {
                definition["name"]
                    .as_str()
                    .unwrap()
                    .starts_with(&format!("{name} ("))
            })
            .unwrap_or_else(|| panic!("{name}: 定義が書き出されていない"));
        let surface = &definition["scope"]["inScope"]["surface"];
        if name == "unrefinedTailMatch" {
            assert_eq!(surface["header"]["ret"], base("String"));
            assert_eq!(definition["annotations"]["tailMatch"], json!([1, 0]));
        } else if matches!(
            name,
            "unrefinedWithMatch" | "lambdaDependentWith" | "lambdaNestedDeclared"
        ) {
            assert_eq!(surface["header"]["ret"], base("Integer"));
        } else {
            assert!(surface["header"]["ret"].get("refined").is_some(), "{name}");
        }
        let actual: Vec<&Value> = exchange_nodes(&surface["body"], "matchE")
            .into_iter()
            .map(|m| &m["ret"])
            .collect();
        assert_eq!(actual, expected.iter().collect::<Vec<_>>(), "{name}");
        if name == "lambdaDependentWith" {
            let returns = exchange_nodes(&surface["body"], "returnE");
            assert_eq!(
                returns
                    .iter()
                    .filter(|ret| ret["ret"] == dependent_integer(2))
                    .count(),
                2,
                "{name}: early returns in the lambda are not shifted"
            );
        }
        if name == "lambdaNestedDeclared" {
            // 外側の推論のラムダの早期返却 2 件は、内側のラムダの後でも外側の番号でずらす。
            let returns = exchange_nodes(&surface["body"], "returnE");
            assert_eq!(
                returns
                    .iter()
                    .filter(|ret| ret["ret"] == dependent_integer(4))
                    .count(),
                2,
                "{name}: early returns of the outer lambda are not shifted"
            );
        }
        if name == "returnedWithExit" {
            assert!(
                exchange_nodes(&surface["body"], "returnE")
                    .iter()
                    .any(|ret| ret["ret"] == dependent_integer(2)),
                "{name}: missing shifted return type"
            );
        }
    }
}

// 関門: 末尾の match の注釈の数 `[末尾の match の数, 置き換えの数]` を、Lean の
// `SurfaceCheck.walkExpr` の数え方にそろえる。Lean は全ての腕が抜ける末尾の match
// だけを R へ置き換える。腕が値を返す match は、Rust の型が腕の局所を読む篩を
// 持って R と違っても（`list_size` の `List.length(items)`）置き換えに数えない。
// 期待は Lean の規則から決める。処理系の出力を写すと、腕が値を返す match を誤って数えても検出できない。
#[test]
fn tail_match_count_follows_lean_replacements() {
    let input = export_declaration_fixture(
        "float_and_list_wild",
        include_str!("../../testdata/patterns/float_and_list_wild.bnt"),
    );
    // | 定義 | 腕 | 書き出す型 | Lean の置き換え | 期待 |
    // | float_name | `case _ -> "float"`（値を返す） | String = R | なし | [1, 0] |
    // | list_size | `case items -> List.length(items)`（値を返す） | Integer = R | なし | [1, 0] |
    for (name, ret) in [("float_name", "String"), ("list_size", "Integer")] {
        let definition = input["definitions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| {
                d["name"]
                    .as_str()
                    .is_some_and(|n| n.starts_with(&format!("{name} (")))
            })
            .unwrap_or_else(|| panic!("{name}: 定義が書き出されていない"));
        let surface = &definition["scope"]["inScope"]["surface"];
        let matches: Vec<&Value> = exchange_nodes(&surface["body"], "matchE")
            .into_iter()
            .map(|m| &m["ret"])
            .collect();
        assert_eq!(matches, vec![&json!({"base": {"name": ret}})], "{name}");
        assert_eq!(
            definition["annotations"]["tailMatch"],
            json!([1, 0]),
            "{name}"
        );
    }
}

// 関門: shadow の右辺の型にある等式を、束縛前の変数を指す番号で書き出す。
#[test]
fn exported_shadow_binding_type_keeps_inferred_relation() {
    let input = export_declaration_fixture(
        "f02_bindings",
        include_str!("../../testdata/syntax/f02_bindings.bnt"),
    );
    let definition = input["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| {
            d["name"]
                .as_str()
                .is_some_and(|n| n.starts_with("increment ("))
        })
        .expect("increment の書き出し");
    let bind = &definition["scope"]["inScope"]["surface"]["body"]["bind"];
    assert_eq!(bind["shadow"], true);
    assert_eq!(
        bind["ty"],
        json!({"refined": {"base": {"base": {"name": "Integer"}}, "predicate": {"eq": {
            "left": {"var": {"index": 0}},
            "right": {"add": {"left": {"var": {"index": 1}}, "right": {"integer": {"value": 1}}}}
        }}}})
    );
}

// 関門: Lean の実入口に Rust の書き出しを渡す。注釈を満たさない値を渡すか、
// 注釈を強めた対照を作り、型の検査で拒否されることを確かめる。
#[test]
#[ignore = "formal: BenitoiteFormal の scripts/check-formal.sh が走らせる"]
fn export_annotation_rejection_sources() {
    let cases = [
        (
            "match-result",
            r#"function fixture(flag: Boolean) -> refinement(r: Integer) where r = 1
  return match flag with
    case true -> 1
    case false -> 1
  end match
end function"#,
        ),
        (
            "tail-match-result",
            r#"function fixture(flag: Boolean) -> String
  match flag with
    case true -> return "yes"
    case false -> return "no"
  end match
end function"#,
        ),
        (
            "shadow-binding",
            r#"function fixture(x: refinement(v: Integer) where 0 < v) -> Unit
  shadow x <- x + 1
  ()
end function"#,
        ),
        (
            "result-constructor",
            r#"function fixture() -> Result[refinement(r: Integer) where r = 1, String]
  return Result.Ok(1)
end function"#,
        ),
        (
            "pair-constructor",
            r#"function fixture() -> Pair[refinement(r: Integer) where r = 1, String]
  return Pair(1, "value")
end function"#,
        ),
        (
            "generator-record",
            r#"import Benitoite.Unofficial.Test.Property
import Benitoite.Unofficial.IO.Random
function fixture() -> Unit
  bind _: Property.Gen[refinement(r: Integer) where r = 1] <- Property.Gen(run: lambda(generator: Random.Generator, size: Integer) -> Pair[refinement(r: Integer) where r = 1, Random.Generator]
    return Pair(1, generator)
  end lambda)
end function"#,
        ),
        (
            "set-binding",
            r#"import Benitoite.Set
function fixture(xs: List[Integer]) -> Unit
  bind s: Set[Integer] <- Set.fromList(xs)
end function"#,
        ),
        (
            "map-binding",
            r#"import Benitoite.Map
function fixture(xs: List[Pair[Integer, String]]) -> Unit
  bind m: Map[Integer, String] <- Map.fromList(xs)
end function"#,
        ),
        (
            "with-result",
            r#"import Benitoite.Unofficial.IO.File
function fixture(reader: File.Reader, flag: Boolean, n: Integer) -> refinement(r: Integer) where r = n uses State
  with scoped = reader do
    return match flag with
      case true -> n
      case false -> n
    end match
  end with
end function"#,
        ),
        (
            "with-exiting-match",
            r#"import Benitoite.Unofficial.IO.File
function fixture(reader: File.Reader, flag: Boolean) -> Integer uses State
  with scoped = reader do
    match flag with
      case true -> return 1
      case false -> return 2
    end match
  end with
end function"#,
        ),
        (
            "lambda-nested-declared",
            r#"import Benitoite.Unofficial.IO.File
function fixture(reader: File.Reader, other: File.Reader, flag: Boolean) -> Integer uses State
  return applyTwo(reader: reader, other: other, f: lambda(source: File.Reader, second: File.Reader, m: Integer)
    with scoped = source do
      with again = second do
        bind exact <- lambda(k: Integer) -> refinement(r: Integer) where r = k
          match flag with
            case true -> return k
            case false -> return k
          end match
        end lambda
        match flag with
          case true -> return m
          case false -> return m
        end match
      end with
    end with
  end lambda)
end function
function applyTwo(reader: File.Reader, other: File.Reader, f: function(source: File.Reader, second: File.Reader, m: Integer) -> refinement(r: Integer) where r = m uses State) -> Integer uses State
  return f(source: reader, second: other, m: 3)
end function"#,
        ),
        (
            "lambda-dependent-with",
            r#"import Benitoite.Unofficial.IO.File
function fixture(reader: File.Reader, flag: Boolean) -> Integer uses State
  return apply(reader: reader, f: lambda(source: File.Reader, m: Integer)
    with scoped = source do
      match flag with
        case true -> return m
        case false -> return m
      end match
    end with
  end lambda)
end function
function apply(reader: File.Reader, f: function(source: File.Reader, m: Integer) -> refinement(r: Integer) where r = m uses State) -> Integer uses State
  return f(source: reader, m: 3)
end function"#,
        ),
    ];
    let output = export_directory("annotation-rejections");
    let stdlib = exchange::complete_stdlib().expect("checked standard library");
    let mut export = named::Export::for_exchange();
    for (name, source) in cases {
        let checked = pipeline::check_text(
            &format!("{name}.bnt"),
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
        export.push("golden", name, &checked.program.unwrap(), &stdlib);
    }
    export.write_to(&output, "annotation-rejections");
}
