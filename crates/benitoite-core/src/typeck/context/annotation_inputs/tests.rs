//! 本体の注釈での名前の解決と sort の決定（設計書 02-05「Declaration checks」）。

use crate::diag::DiagCode;
use crate::typeck::test_support::check_files;

// 自己と同名の局所を挟み、二つの局所を宣言の逆順に繰り返し読む。
// どちらかの参照先や自己の番号がずれると、下端と上端を区別できない。
#[test]
fn repeated_local_references_keep_their_bindings() {
    for (value, expected) in [("lo", vec![]), ("upper", vec![Some(DiagCode::E0474)])] {
        let source = format!(
            r#"function pick(lo: Integer, hi: Integer{{n | lo < n}}) -> Unit
  bind v <- "unused"
  bind upper <- hi
  bind y: Integer{{v | (v < upper) and (lo = v) and (lo < upper)}} <- {value}
  ()
end function"#
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        let codes: Vec<_> = diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, expected, "{diagnostics:#?}");
    }
}

// ラムダを後で整数に適用しても、注釈の位置では仮引数の型が未確定である。
// 確定時の代替型から sort を補って等号を受理してはならない。
#[test]
fn later_call_does_not_give_a_lambda_parameter_a_sort_in_an_annotation() {
    let source = "function f() -> Unit
  bind h <- lambda(x)
    bind y: Integer{v | x = x} <- 1
    return y
  end lambda
  bind _ <- h(x: 1)
  ()
end function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    let codes: Vec<_> = diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(codes, [Some(DiagCode::E0469)], "{diagnostics:#?}");
}
