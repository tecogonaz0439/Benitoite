//! 篩型の新しい書き方の誤りの報告と回復の試験。誤りを一つの診断で報告し、後ろの値・本体・宣言を
//! 読み続けることを、公開の parse の診断と構文木で確かめる。

use super::super::LEGACY_BRACE_FORM;
use super::{accepted, bound_lambda, user};
use crate::diag::DiagCode;
use crate::syntax::ast::{Expr, Item, LambdaEnding};
use crate::syntax::parser::test_support::codes;

// `const` の型の末尾の短い形は、述語を括弧の外の `=` の前で切り、E0265 を一つ出して値を読む。
// 比較の連なりの E0202 や `=` の欠落の E0201 を重ねない。
#[test]
fn constant_values_after_a_short_refinement_report_one_e0265() {
    for src in [
        "const a: refinement(x: Integer) where 0 <= x = 5",
        "const b: refinement(x: Integer) where 0 <= x and x <= 100 = 5",
        "const c: refinement(x: Integer) where true and false = 5",
        "const d: refinement(x: Integer) where x = 5",
        "const e: refinement(s: String) where s <> \"${1 = 2}\" = \"a\"",
        "const f: function(x: Integer) -> refinement(r: Integer) where true = lambda(x) return x",
    ] {
        let out = user(src);
        assert_eq!(
            codes(&out),
            [DiagCode::E0265],
            "{src}: {:?}",
            out.diagnostics
        );
        let Item::Const(constant) = &out.module.decls[0].item else {
            panic!("{src}: {:?}", out.module)
        };
        assert!(
            matches!(
                constant.value,
                Expr::Lit(_) | Expr::Lambda(_) | Expr::Interp(_)
            ),
            "{src}: {:?}",
            constant.value
        );
    }
    // 括弧・`end refinement`・関数の型の `uses` の後なら、述語は `=` の前で終わっている。
    for src in [
        "const a: (refinement(x: Integer) where 0 <= x) = 5",
        "const b: refinement(x: Integer) where 0 <= x end refinement = 5",
        "const c: List[refinement(x: Integer) where x = 1] = [1]",
        "const d: function(x: Integer) -> refinement(r: Integer) where true uses IO = lambda(x) return x",
    ] {
        accepted(src);
    }
}

// 結果型の短い形の述語の後に同じ行で値が続けば、述語はその前で終わり、ラムダは短い形になる。
// 見出しの先読みと構文解析器が同じ所で切るので、次の行を本体に取り込まない。
#[test]
fn short_lambda_results_end_before_the_short_body() {
    for src in [
        "function f() -> Unit\n  bind g <- lambda(x: Integer) -> refinement(r: Integer) where 0 < r x\n  ()\nend function",
        "function h() -> Unit\n  bind g <- lambda() -> refinement(u: Unit) where true ()\n  ()\nend function",
        "function h() -> Unit\n  bind g <- lambda(x: Integer) -> refinement(r: Integer) where f(r) and 0 < r x\n  ()\nend function",
    ] {
        let out = user(src);
        assert_eq!(
            codes(&out),
            [DiagCode::E0265],
            "{src}: {:?}",
            out.diagnostics
        );
        assert!(
            matches!(bound_lambda(&out), LambdaEnding::Omitted { .. }),
            "{src}"
        );
    }
}

// `where` は予約語でないので、名前として短いラムダの本体に書ける。`where` の後に値が続く形だけを
// `refinement` の無い篩として報告する。報告の読み飛ばしは `<-`・`return`・`uses` の前で止まる。
#[test]
fn where_names_in_short_lambda_bodies_are_expressions() {
    for src in [
        "function f(where: Unit) -> Unit\n  bind g <- lambda() -> Unit where\n  g()\nend function",
        "function f(where: Unit) -> Unit\n  bind g <- lambda() -> Unit where()\n  bind k <- lambda() -> Unit where ()\n  g()\nend function",
        "function f(where: Integer) -> Unit\n  bind g <- lambda() -> Boolean where > 0\n  ()\nend function",
        "function f(where: Integer) -> Unit\n  bind g <- lambda() -> Integer where - 1\n  ()\nend function",
    ] {
        accepted(src);
    }
    for src in [
        "function h() -> Unit\n  bind x: Integer where 0 < x <- 5\n  ()\nend function",
        "function h() -> Unit\n  bind y <- lambda(x: Integer) -> Integer where 0 < x return x\n  ()\nend function",
        "function h() -> Unit\n  bind y <- lambda(x: Integer) -> Integer where x > 0 uses IO return x\n  ()\nend function",
        "const c: Integer where x > 0 = 5",
    ] {
        let out = user(src);
        assert_eq!(
            codes(&out),
            [DiagCode::E0266],
            "{src}: {:?}",
            out.diagnostics
        );
    }
}

// 長い形の中の短い形の同じ行の `end refinement` は、その短い形だけを閉じる。閉じの無い長い形の後の
// 宣言の括弧の中の `end refinement` も、括弧の外の開きを降ろさない。
#[test]
fn short_forms_close_only_themselves() {
    accepted(
        "type Outer = refinement(xs: List[Integer]) where\n  (lambda(y: refinement(a: Integer) where 0 < a end refinement) return true)(0)\n    and 0 < List.length(xs)\nend refinement",
    );
    let out = user(
        "type Broken = refinement(n: Integer) where\n  0 < n\nfunction g(\n  a: refinement(x: Integer) where 0 < x end refinement,\n  b: Integer\n) -> Unit\n  ()\nend function",
    );
    assert_eq!(codes(&out), [DiagCode::E0214], "{:?}", out.diagnostics);
    assert_eq!(out.module.decls.len(), 2, "{:?}", out.module);
}

// 行をまたぐ形の報告。短い形の閉じの `end refinement` は二語を同じ行に書く。`)` の後で行を変えた
// `where` は篩の続きとして読まない。括弧で短い形の述語を次の行へ続けることもできない。
#[test]
fn line_breaks_inside_a_refinement_are_reported() {
    for (src, expected) in [
        (
            "function f(x: refinement(n: Integer) where 0 < n end\n  refinement) -> Unit\n  ()\nend function",
            DiagCode::E0264,
        ),
        (
            "type T = refinement(x: Integer)\nwhere\n  0 < x\nend refinement",
            DiagCode::E0201,
        ),
        (
            "type T = refinement(n: Integer) where (\n  0 < n\n)",
            DiagCode::E0264,
        ),
    ] {
        let out = user(src);
        assert_eq!(
            codes(&out).first(),
            Some(&expected),
            "{src}: {:?}",
            out.diagnostics
        );
    }
    let out = user("type T = refinement(x: Integer)\nwhere\n  0 < x\nend refinement");
    assert_eq!(
        out.diagnostics[0].message,
        "expected `where`, found a newline"
    );
}

// 古い形を外した後は、複数行・入れ子・補間を含む古い形を一つの E0263 にし、後の宣言を読む。
#[test]
fn brace_forms_recover_into_the_next_declaration() {
    let out = user(
        "type A = List[Integer{a | 0 < a}]{xs |\n  0 < List.length(xs)\n}\ntype B = String{s | s <> \"${1}\"}\nfunction main() -> Unit\n  ()\nend function",
    );
    if LEGACY_BRACE_FORM {
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
    } else {
        assert!(
            codes(&out).iter().all(|code| *code == DiagCode::E0263),
            "{:?}",
            out.diagnostics
        );
        assert_eq!(codes(&out).len(), 2, "{:?}", out.diagnostics);
    }
    assert_eq!(out.module.decls.len(), 3, "{:?}", out.module);
}
