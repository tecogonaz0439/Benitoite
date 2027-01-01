//! 篩型の述語の終わりの読み分けの試験。等しさの `=`、外側の篩の `end refinement`、区間の略記、
//! 他の言語の波括弧のブロック、`refinement` の無い `where` の条件を、公開の parse の診断と構文木で
//! 確かめる。

use super::{accepted, bound_lambda, user};
use crate::diag::DiagCode;
use crate::syntax::ast::{Expr, Item, LambdaEnding};
use crate::syntax::parser::test_support::codes;

// `const` の型の述語の中の `=` は等しさの比べである。`end refinement` か `uses` で閉じた述語の後の
// `=` が型と値を分ける。
#[test]
fn equalities_inside_closed_constant_conditions_are_comparisons() {
    for src in [
        "const c: refinement(x: Integer) where x = 1 end refinement = 1",
        "const f: function(x: Integer) -> refinement(r: Integer) where r = x uses IO = lambda(x) return x",
        "const g: refinement(x: Integer) where x = 1 or x = 2 end refinement = 2",
        "const h: refinement(x: Integer) where\n  x = 1\nend refinement = 1",
        "const k: refinement(x: List[refinement(a: Integer) where a = 1 end refinement]) where List.length(x) = 1 end refinement = [1]",
    ] {
        accepted(src);
    }
}

// 閉じていない短い形の述語の中に `=` が二つあれば、比べは連ねられないので、同じ項の二つ目の比べの
// `=` を型と値の区切りとして読み、E0265 を一つ出して値を読む。
#[test]
fn unclosed_conditions_with_equalities_report_one_e0265() {
    for src in [
        "const bad: refinement(x: Integer) where x = 1 and x < 10 = 1",
        "const bad: refinement(x: Integer) where x = 1 = 1",
        "const bad: refinement(x: Integer) where 0 < x = 1",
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
        assert!(matches!(constant.value, Expr::Lit(_)), "{src}");
    }
}

// 短い本体の中で開いていない `end refinement` は、外側の篩の閉じである。篩の述語の中の短いラムダは
// その前で終わり、外側のラムダは `end lambda` で閉じる。
#[test]
fn short_lambdas_end_before_an_outer_end_refinement() {
    let out = accepted(
        "function g(f: function(a: Integer) -> Integer) -> Unit\n  bind outer <- lambda() -> Unit bind x: refinement(f: function(a: Integer) -> Integer) where lambda(a) return a end refinement <- f end lambda\n  ()\nend function",
    );
    assert!(matches!(bound_lambda(&out), LambdaEnding::Explicit { .. }));
}

// 篩の述語に区間の略記を書けば、比べを `and` でつなぐ形を示す。
#[test]
fn interval_shorthand_shows_comparisons() {
    for src in [
        "type Bad = refinement(x: Integer) where x in 0..10",
        "type BadLong = refinement(x: Integer) where\n  x in 0..10\nend refinement",
        "function f(x: refinement(n: Integer) where n in 0..10, y: Integer) -> Unit\n  ()\nend function",
    ] {
        let out = user(src);
        assert_eq!(
            codes(&out),
            [DiagCode::E0201],
            "{src}: {:?}",
            out.diagnostics
        );
        let helps = format!("{:?}", out.diagnostics[0].helps);
        assert!(helps.contains("joined by `and`"), "{src}: {helps}");
    }
}

// 型の後の `{` は、束縛名の後の `|` か比べがあるときだけ古い形の篩と読む。他の言語の 1 行の
// ブロックはブロックの `{` として報告する。
#[test]
fn block_braces_after_a_result_type_are_not_refinements() {
    for src in [
        "function main() -> Unit { () }",
        "function f() -> Integer { return 1 }",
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
        "type Bad = Integer{x | 0 < x}",
        "type Bad = Integer{x > 0}",
        "type Bad = Integer{0 < x}",
        "type Bad = Integer{record | record > 0}",
    ] {
        assert_eq!(codes(&user(src)), [DiagCode::E0263], "{src}");
    }
}

// `refinement` を書かずに `where` を続けた形の読み飛ばしは、補間の中の `,` で止まらない。明示の
// ラムダの結果型に書いたときは、次の行の本体を `end lambda` まで読む。
#[test]
fn where_conditions_without_the_keyword_are_skipped_whole() {
    for src in [
        "function f(s: String where s <> \"${g(a, b)}\") -> Unit\n  ()\nend function",
        "function h() -> Unit\n  bind y <- lambda(x: Integer) -> Integer where 0 < x\n    return x\n  end lambda\n  ()\nend function",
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

// 結果型の短い形の述語の後ろに `return`・`uses` があれば、空白を置いた呼び出しも述語の一部である。
// `record` は小文字の名前として値になる。
#[test]
fn result_conditions_read_spaced_calls_before_return() {
    accepted(
        "function f(g: function(n: Integer) -> Boolean) -> Unit\n  bind h <- lambda(x: Integer) -> refinement(r: Integer) where g (r) return x\n  ()\nend function",
    );
    let out = user(
        "function f(record: Integer) -> Unit\n  bind g <- lambda(x: Integer) -> refinement(r: Integer) where 0 < record x\n  ()\nend function",
    );
    assert_eq!(codes(&out), [DiagCode::E0265], "{:?}", out.diagnostics);
    assert!(matches!(bound_lambda(&out), LambdaEnding::Omitted { .. }));
}

// `end refinement` で閉じた述語の中では、二つ目の比べの `=` も、ラムダの見出しの `uses` も、
// `block` の後の `=` も型の終わりではない。閉じた述語の中の連ねた比べは、述語を読む側が E0202 で
// 報告する。
#[test]
fn closed_constant_conditions_are_read_to_end_refinement() {
    for src in [
        "const c: refinement(f: function(a: Integer) -> Boolean uses IO.All) where f = lambda(a: Integer) -> Boolean uses IO.All return a = 1 end refinement = g",
        "const c: refinement(x: Integer) where block x = 1 end block = true end refinement = 1",
        "const k: refinement(k: refinement(m: Integer) where m < 10) where 0 < k end refinement = 1",
    ] {
        accepted(src);
    }
    for (src, expected) in [
        (
            "const c: refinement(x: Integer) where 0 < x = 1 end refinement = 1",
            DiagCode::E0202,
        ),
        (
            "const bad: refinement(x: Integer) where x in 0..10 end refinement = 5",
            DiagCode::E0201,
        ),
        (
            "const bad: refinement(x: Integer) where x = 1 and (x < 10) = 1",
            DiagCode::E0265,
        ),
    ] {
        let out = user(src);
        assert_eq!(codes(&out), [expected], "{src}: {:?}", out.diagnostics);
        let Item::Const(constant) = &out.module.decls[0].item else {
            panic!("{src}: {:?}", out.module)
        };
        assert!(matches!(constant.value, Expr::Lit(_)), "{src}");
    }
}

// ラムダの結果型の後の 1 行の波括弧は、篩ではなく短い本体のブロックの `{` である。
#[test]
fn block_braces_after_a_lambda_result_are_not_refinements() {
    for src in [
        "function f() -> Unit\n  bind g <- lambda() -> Unit { () }\n  ()\nend function",
        "function h() -> Unit\n  bind g <- lambda() -> Integer { return 1 }\n  ()\nend function",
    ] {
        let out = user(src);
        assert_eq!(
            codes(&out).first(),
            Some(&DiagCode::E0212),
            "{src}: {:?}",
            out.diagnostics
        );
        assert!(!codes(&out).contains(&DiagCode::E0263), "{src}");
        assert!(
            matches!(bound_lambda(&out), LambdaEnding::Omitted { .. }),
            "{src}"
        );
    }
}

// 短いラムダの述語の後の `end refinement` と、本体の中の篩型を `<-` で終える形。
#[test]
fn lambda_conditions_close_before_the_body() {
    accepted(
        "function f(g: function(n: Integer) -> Boolean) -> Unit\n  bind h <- lambda(x: Integer) -> refinement(r: Integer) where g (r) end refinement return x\n  ()\nend function",
    );
    let out = accepted(
        "function f(h: function(a: Integer) -> Integer) -> Unit\n  bind outer <- lambda() -> Unit bind x: refinement(f: function(a: Integer) -> Integer) where lambda(a: Integer) -> Unit bind y: refinement(n: Integer) where 0 < n <- a end refinement <- h end lambda\n  ()\nend function",
    );
    assert!(matches!(bound_lambda(&out), LambdaEnding::Explicit { .. }));
}

// `refinement` の無い `where` の後の `record` は小文字の名前の値であり、条件を始める。
#[test]
fn where_without_the_keyword_reads_record_as_a_value() {
    let out = user(
        "function f(record: Integer) -> Unit\n  bind g <- lambda(x: Integer) -> Integer where record > 0\n    return x\n  end lambda\n  ()\nend function",
    );
    assert_eq!(codes(&out), [DiagCode::E0266], "{:?}", out.diagnostics);
}

// 述語の中のラムダの結果の型の短い篩は `return` で終わり、`return` の無いラムダは `end lambda` で
// 終わる。`end` で閉じる構文の中の比べは、その後の `=` と同じ項にしない。どれも閉じた条件として
// 読み、述語に書けない式は後の段が報告する。
#[test]
fn constructs_inside_constant_conditions_close_before_the_value() {
    for src in [
        "const c: refinement(f: function() -> refinement(r: Integer) where r = 1) where block 1 = 1 end block = true and f = lambda() -> refinement(r: Integer) where r = 1 return 1 end refinement = g",
        "const c: function() -> refinement(f: function() -> Unit) where block 1 = 1 end block = true and f = lambda() -> Unit () end lambda uses IO = g",
        "const c: refinement(f: function() -> refinement(r: Boolean) where r = true) where lambda() -> refinement(r: Boolean) where r = true return 1 = 1 end lambda = f and f = lambda() -> refinement(r: Boolean) where r = true return 1 = 1 end lambda end refinement = h",
        "const c: refinement(x: Integer) where block 1 = 1 end block = true and x = 1 end refinement = 1",
        "const c: refinement(x: Integer) where match x with case _ -> x = 1 end match = true end refinement = 1",
        "const c: refinement(x: Integer) where if x = 1 then true else x = 2 end if = true end refinement = 1",
    ] {
        let out = accepted(src);
        let Item::Const(constant) = &out.module.decls[0].item else {
            panic!("{src}: {:?}", out.module)
        };
        assert!(
            matches!(constant.value, Expr::Name(_) | Expr::Lit(_)),
            "{src}: {:?}",
            constant.value
        );
    }
}

// 閉じていない条件の中の `end` で閉じる構文の後の `=` は、同じ項の二つ目の比べではない。その後の
// `=` を型と値の区切りとして、E0265 を一つ出す。
#[test]
fn unclosed_conditions_after_closed_constructs_report_one_e0265() {
    for src in [
        "const bad: refinement(x: Integer) where block x = 1 end block = true = 1",
        "const bad: refinement(x: Integer) where match x with case _ -> x = 1 end match = true = 1",
        "const bad: refinement(x: Integer) where x = block 1 = 1 end block = 1",
        "const bad: refinement(x: Integer) where x = lazy 1 = 1 end lazy = 1",
        "const bad: refinement(x: Integer) where x = handle 1 = 1 with case Fail.fail() -> true end handle = 1",
        "const bad: refinement(x: Integer) where with a = 1 do x = a end with = 1",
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
        assert!(matches!(constant.value, Expr::Lit(_)), "{src}");
    }
    let src = "const bad: refinement(x: Integer) where x = 1 and (x < 10) = lambda(a) return a = 1";
    let out = user(src);
    assert_eq!(
        codes(&out),
        [DiagCode::E0265],
        "{src}: {:?}",
        out.diagnostics
    );
}
