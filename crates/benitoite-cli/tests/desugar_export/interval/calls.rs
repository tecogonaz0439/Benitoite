//! 通常の呼出しの返却先（設計書 02-05「Independent inputs and separate bodies in interval analysis」）。
use super::*;

pub(super) const SOURCE: &str = r#"effect E
 function get() -> Integer
end effect
function identity(x: Integer) -> Integer
 return x
end function
function take(f: function(x: Integer) -> Integer) -> Integer
 return f(x: 0)
end function
function early(flag: Boolean) -> Integer
 bind _ <- identity(x: if flag then return 9 else 0 end if)
 return 7
end function
function applyAndReturn(f: function(x: Integer) -> Integer) -> Integer
 bind _ <- f(x: 3)
 return 7
end function
function nested(flag: Boolean) -> Integer
 bind _ <- identity(x: identity(x: if flag then return 9 else 0 end if))
 return 7
end function
function partialArgument() -> Integer
 bind _ <- take(f: identity(x: _))
 return 7
end function
function handleArgument() -> Integer
 bind _ <- identity(x: handle get() with case get() -> 8 end handle)
 return 7
end function
function pipeArgument() -> Integer
 bind _ <- identity(x: 3 |> identity())
 return 7
end function
function lambdaArgument() -> Integer
 bind _ <- take(f: lambda(x: Integer) return 11 end lambda)
 return 7
end function
function recursiveCall(n: Integer) -> Integer
 if n > 0 then
  bind _ <- recursiveCall(n: n - 1)
 end if
 return 7
end function
function abruptCallee(flag: Boolean) -> Integer
 bind _ <- (if true then return 5 else identity end if)(x: if flag then return 9 else 0 end if)
 return 7
end function
function earlyWidth(flag: Boolean) -> Integer8
 bind _ <- identity(x: if flag then return 9s8 else 0 end if)
 return 7s8
end function
"#;

// 関門: 保存順と末尾の子の返却を、宣言位置ではなく元の出現順で照合する。
pub(super) fn assert_returns(rows: &[Value]) {
    for (name, lo, hi) in [
        ("early", "7", "9"),
        ("applyAndReturn", "7", "7"),
        ("nested", "7", "9"),
        ("recursiveCall", "7", "7"),
        ("abruptCallee", "5", "9"),
        ("earlyWidth", "7", "9"),
    ] {
        let row = leaves::body(rows, name);
        assert_eq!(row["unsupported"], true, "{name}");
        assert_eq!(row["returnUnknown"], false, "{name}");
        let mut widths = integer_widths();
        let interval = json!({"closed":[lo,hi]});
        let integer = if name == "earlyWidth" {
            widths["Integer8"] = interval;
            json!("bottom")
        } else {
            interval
        };
        assert_eq!(row["value"]["returnedInteger"], integer, "{name}");
        assert_eq!(row["value"]["returnedWidths"], widths, "{name}");
    }
    let nested = &leaves::body(rows, "nested")["independent"];
    let starts: Vec<_> = nested
        .as_array()
        .unwrap()
        .iter()
        .map(|r| &r["start"])
        .collect();
    assert_eq!(starts, ["2", "4", "5", "3"]);
    assert_eq!(nested[3]["returnUnknown"], false);
    assert_eq!(
        nested[3]["value"]["returnedInteger"],
        json!({"closed":["9","9"]})
    );
    for name in [
        "partialArgument",
        "handleArgument",
        "pipeArgument",
        "lambdaArgument",
    ] {
        let parent = leaves::body(rows, name);
        assert_eq!(parent["returnUnknown"], true, "{name}");
        assert_full_return(&parent["value"]);
    }
    let lambda = leaves::body(rows, "lambdaArgument%body:3:0");
    assert_eq!(lambda["kind"], "separate");
    assert_eq!(
        lambda["value"]["returnedInteger"],
        json!({"closed":["11","11"]})
    );
    // 未知の正常値をそのまま返すと、印がなくても全値域になる。
    let take = leaves::body(rows, "take");
    assert_eq!(take["returnUnknown"], false);
    assert_full_return(&take["value"]);
}

#[test]
fn fixed_and_constructor_arguments_keep_their_own_returns() {
    let rows = leaves::observations(
        r#"data Color
 Rgb(Integer, Integer, Integer)
end data
function pair(first: Integer, second: Integer) -> Integer
 return first + second
end function
function fixed(flag: Boolean) -> Integer
 bind _ <- pair(first: if flag then return 9 else 0 end if, second: _)
 return 7
end function
function rgb(flag: Boolean) -> Integer
 bind _ <- Color.Rgb(if flag then return 9 else 0 end if, 0, 0)
 return 7
end function
"#,
    );
    for (name, form, start) in [("fixed", "PartialCall", "3"), ("rgb", "ConCall", "2")] {
        let parent = leaves::body(&rows, name);
        assert_eq!(parent["occurrences"][1]["form"], form);
        assert_eq!(parent["coverage"], "Prepared");
        assert_eq!(parent["returnUnknown"], true);
        assert_full_return(&parent["value"]);
        let argument = parent["independent"]
            .as_array()
            .unwrap()
            .iter()
            .find(|child| child["start"] == start)
            .unwrap();
        assert_eq!(argument["returnUnknown"], false);
        assert_eq!(
            argument["value"]["returnedInteger"],
            json!({"closed":["9","9"]})
        );
        assert_eq!(argument["value"]["returnedWidths"], integer_widths());
    }
}

#[test]
fn nested_call_budget() {
    // 深い入力の構文解析にも通常の検査と同じスタックを使う。
    std::thread::Builder::new()
        .stack_size(pipeline::STAGE_STACK_BYTES)
        .spawn(|| {
            let text = format!(
                "function identity(x: Integer) -> Integer\n return x\nend function\n\
                 function deep() -> Integer\n bind _ <- {}(return 9){}\n return 7\nend function\n",
                "identity(".repeat(100),
                ")".repeat(100)
            );
            let rows = leaves::observations(&text);
            let deep = leaves::body(&rows, "deep");
            assert_eq!(deep["coverage"], "Prepared");
            assert_eq!(deep["returnUnknown"], false);
            assert_eq!(
                deep["value"]["returnedInteger"],
                json!({"closed":["7","9"]})
            );
            assert_eq!(deep["next"], "206");
            assert_eq!(deep["independent"].as_array().unwrap().len(), 200);
            assert_eq!(
                deep["contextBudget"]["body"],
                json!({
                    "operations":"816", "temporary":"0", "saved":"407", "peak":"711"
                })
            );
        })
        .unwrap()
        .join()
        .unwrap();
}
