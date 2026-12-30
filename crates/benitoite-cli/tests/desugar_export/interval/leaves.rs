//! 返却の域と未対応の印を元の出現と照合する（設計書 07-04「Standalone exchange reader for interval analysis」）。
use super::*;

pub(super) fn assert_flags(records: &[Value]) {
    for body in records.iter().filter(|row| row["kind"] != "whole") {
        for row in std::iter::once(body).chain(body["independent"].as_array().unwrap()) {
            let unsupported = row["unsupported"].as_bool().unwrap();
            let unknown = row["returnUnknown"].as_bool().unwrap();
            assert!(!unknown || unsupported, "{}: {row}", body["definition"]);
        }
    }
}

const LEAVES: &[(&str, &str, &str)] = &[
    ("alias", "f <- identity", "FunName"),
    (
        "constrained",
        "f: function(x: Integer) -> String <- describe",
        "FunDicts",
    ),
    (
        "methodValue",
        "f: function(x: Integer) -> String <- Trait.Show.show",
        "MethName",
    ),
    ("primitive", "f <- Integer.absolute", "PrimName"),
    ("operation", "f <- readValue", "OpName"),
    (
        "constrainedOp",
        "f: function(x: Integer) -> String uses Text <- render",
        "OpDicts",
    ),
    (
        "raiser",
        "f: function(error: Integer) -> Integer uses Failure.Fail[Integer] <- Failure.raise",
        "Raise",
    ),
    ("nullary", "v <- Color.Red", "NullCon"),
    ("constructorValue", "f <- Color.Rgb", "ConValue"),
    ("recordValue", "f <- Point", "ConValue"),
    ("textValue", "v <- \"text\"", "Literal"),
    ("floatValue", "v <- 1.25", "Literal"),
    ("decimalValue", "v <- 1.25m", "Literal"),
    ("characterValue", "v <- 'a'", "Literal"),
    ("byteValue", "v <- 1u8", "Literal"),
    ("negativeFloat", "v <- -1.25", "NegFloat"),
    ("negativeDecimal", "v <- -1.25m", "NegDecimal"),
    ("negativeFloat32", "v <- -1.25f32", "NegFloat32"),
];

pub(super) fn source() -> String {
    let mut text = String::from(
        r#"import Benitoite.Trait
import Benitoite.Unofficial.Failure
data Color
 Red
 Rgb(Integer)
end data
record Point
 x: Integer
end record
effect Text
 function readValue() -> Integer
 function render[T: Trait.Show](x: T) -> String
end effect
function describe[T: Trait.Show](x: T) -> String
 return Trait.Show.show(x)
end function
function identity(x: Integer) -> Integer
 return x
end function
function compound(xs: List[Integer]) -> Integer
 bind _ <- [1, ..xs, 2]
 bind _ <- "${1}"
 return 7
end function
function called() -> Integer
 bind _ <- identity(3)
 return 7
end function
"#,
    );
    for (name, binding, _) in LEAVES {
        text.push_str(&format!(
            "function {name}() -> Integer\n bind {binding}\n return 7\nend function\n"
        ));
    }
    text
}

pub(super) fn observations(text: &str) -> Vec<Value> {
    let (load, resolved, _, diagnostics) =
        benitoite_core::typeck::test_support::check_files(&[("main.bnt", text)], false);
    assert!(!diagnostics.iter().any(|d| d.is_error()), "{diagnostics:?}");
    let (_, _, records) = benitoite_core::typeck::typecheck_with_interval_observations(
        &load.modules,
        &load.asts,
        &load.sources,
        &resolved,
        false,
    );
    assert_flags(&records);
    records
}

pub(super) fn body<'a>(rows: &'a [Value], name: &str) -> &'a Value {
    let definition = format!(".{name}");
    rows.iter()
        .find(|r| r["definition"] == definition)
        .unwrap_or_else(|| panic!("missing {name}"))
}

fn assert_leaf(row: &Value, form: &str) {
    assert_eq!(row["occurrences"][1]["form"], form, "{row}");
    assert_eq!(row["unsupported"], true);
    assert_eq!(row["returnUnknown"], false);
    assert_eq!(row["value"]["returnedInteger"], json!({"closed":["7","7"]}));
    assert_eq!(row["value"]["returnedWidths"], integer_widths());
}

// 関門: 束縛の種類だけでは辞書付きの参照や構成子の形を区別できない。
// 型検査と同定を経て書き出した形、印、返却の域を同じ本体で検査する。
#[test]
fn names_and_literals_preserve_a_later_return() {
    let rows = observations(&source());
    for &(name, _, form) in LEAVES {
        assert_leaf(body(&rows, name), form);
    }
    // リストの連結・補間の変換・呼び先は独立入力。親は依然として未対応である。
    for (name, count) in [("compound", 2), ("called", 1)] {
        let parent = body(&rows, name);
        assert_eq!(parent["unsupported"], true);
        if name == "called" {
            assert_eq!(parent["returnUnknown"], false);
            assert_eq!(
                parent["value"]["returnedInteger"],
                json!({"closed":["7","7"]})
            );
            assert_eq!(parent["value"]["returnedWidths"], integer_widths());
        } else {
            assert_eq!(parent["returnUnknown"], true);
            assert_full_return(&parent["value"]);
        }
        let mut found = 0;
        for child in parent["independent"].as_array().unwrap() {
            let start: usize = child["start"].as_str().unwrap().parse().unwrap();
            if matches!(
                parent["occurrences"][start]["form"].as_str(),
                Some("PrimName" | "FunName")
            ) {
                assert_eq!(child["unsupported"], true);
                assert_eq!(child["returnUnknown"], false);
                assert_eq!(child["value"]["returnedInteger"], "bottom");
                assert_eq!(child["value"]["returnedWidths"], integer_widths());
                found += 1;
            }
        }
        assert_eq!(found, count);
    }
}

// 外部宣言の照合前に、型検査で参照に割り当てた形を確かめる。
#[test]
fn external_reference_is_a_function_leaf() {
    let rows = observations(
        r#"@external("wasm", "x.wasm", "f")
function f() -> Integer
function foreignValue() -> Integer
 bind g <- f
 return 7
end function
"#,
    );
    assert_leaf(body(&rows, "foreignValue"), "FunName");
}
