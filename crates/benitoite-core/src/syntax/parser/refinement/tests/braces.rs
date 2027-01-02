//! 型の後の `{` の試験。補間の境目、`end refinement` の後の `{`、結果の型の後の 1 行のブロック、
//! 短いラムダの結果の型の述語の後の `{` を、構文解析器・改行の判定・ラムダの境目の先読みを通した
//! 公開の parse の診断で確かめる。

use super::user;
use crate::diag::DiagCode;
use crate::syntax::parser::test_support::codes;

fn in_main(body: &str) -> String {
    format!("function main() -> Unit\n  bind x <- 1\n  bind y <- 2\n{body}\n  ()\nend function")
}

// 補間の終わり（`}${`）は、篩の条件の読み飛ばしと波括弧の判定の区間を終える。後の補間と文字列を
// 読み続ける。
#[test]
fn interpolation_boundaries_end_braces_and_conditions() {
    let src = in_main("  bind s <- \"${lambda() -> Integer where 0 < x}${y}\"");
    let out = user(&src);
    assert_eq!(
        codes(&out),
        [DiagCode::E0266],
        "{src}: {:?}",
        out.diagnostics
    );
    let src = in_main("  bind s <- \"${lambda() -> Unit { x }${x = y}\"");
    let out = user(&src);
    assert!(
        !codes(&out).contains(&DiagCode::E0263),
        "{src}: {:?}",
        out.diagnostics
    );
    assert_eq!(codes(&out).first(), Some(&DiagCode::E0212), "{src}");
}

// `end refinement` で閉じた篩型の後の古い形は、名前の型の後と同じく一つの E0263 にする。改行の判定も
// 篩の `{` として中の改行を読み飛ばし、閉じの `}` を別に報告しない。
#[test]
fn brace_forms_after_end_refinement_are_one_e0263() {
    for src in [
        "type F = function() -> refinement(x: Integer) where x > 0 end refinement {f |\n  true\n}\nfunction main() -> Unit\n  ()\nend function",
        "type T = refinement(x: Integer) where x > 0 end refinement {y |\n  true\n}\nfunction main() -> Unit\n  ()\nend function",
    ] {
        let out = user(src);
        assert_eq!(
            codes(&out),
            [DiagCode::E0263],
            "{src}: {:?}",
            out.diagnostics
        );
        assert_eq!(out.module.decls.len(), 2, "{src}");
    }
}

// 結果の型の後に空白を置いた `{` は、`|` が無ければ他の言語の本体の波括弧として E0212 にする。型に
// 付けて書いた `{` と `|` のある形は古い形の篩として E0263 に保つ。
#[test]
fn one_line_bodies_after_result_types_are_blocks() {
    for src in [
        "function f(x: Integer) -> Boolean { x > 0 }",
        "function g(a: Integer) -> Integer { let x = a + 1; return x }",
        "function h(a: Integer) -> List[Integer] { a = 1 }",
        "function main() -> Unit\n  bind k <- lambda(x: Integer) -> Boolean { x > 0 }\n  ()\nend function",
    ] {
        let out = user(src);
        assert_eq!(
            codes(&out).first(),
            Some(&DiagCode::E0212),
            "{src}: {:?}",
            out.diagnostics
        );
        assert!(!codes(&out).contains(&DiagCode::E0263), "{src}");
    }
    for src in [
        "function f(x: Integer) -> Integer{x > 0}\n  return x\nend function",
        "function f(x: Integer) -> Integer {r | 0 < r}\n  return x\nend function",
        "type F = function(x: Integer) -> Integer {r | 0 < r}",
    ] {
        let out = user(src);
        assert_eq!(
            codes(&out),
            [DiagCode::E0263],
            "{src}: {:?}",
            out.diagnostics
        );
    }
}

// 短いラムダの結果の型の短い形の述語は、値の後の `{` の前で終わる。E0265 で述語の終わりを示し、
// `{` は E0212 で報告する。
#[test]
fn lambda_result_conditions_end_before_a_brace() {
    let src = "function h() -> Unit\n  bind k <- lambda() -> refinement(u: Unit) where true { () }\n  ()\nend function";
    let out = user(src);
    let found = codes(&out);
    assert_eq!(
        found.get(..2),
        Some(&[DiagCode::E0265, DiagCode::E0212][..]),
        "{src}: {:?}",
        out.diagnostics
    );
    assert!(!found.contains(&DiagCode::E0105), "{src}");
}
