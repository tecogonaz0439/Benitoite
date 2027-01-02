//! `const` の型と値を分ける `=` の回復の試験。閉じていない述語・行をまたいだ述語・語の無い `end`・
//! 値の側の `if` とラムダ・束縛の型の述語を、公開の parse の診断と構文木で確かめる。

use super::{accepted, user};
use crate::diag::DiagCode;
use crate::syntax::ast::{Expr, Item};
use crate::syntax::parser::ParseOutput;
use crate::syntax::parser::test_support::codes;

fn constant_value(out: &ParseOutput) -> &Expr {
    let Item::Const(constant) = &out.module.decls[0].item else {
        panic!("const: {:?}", out.module)
    };
    &constant.value
}

// 短い形の述語を次の行へ続け、その次の行の始めの `end refinement` で閉じた形は、E0264 を一つ出し、
// `end refinement` の後の `=` から値を読む。述語の中の `=` を型の終わりにしない。
#[test]
fn constant_conditions_continued_to_end_refinement_report_one_e0264() {
    for src in [
        "const c: refinement(x: Integer) where x = 1 and\n  x <= 100\nend refinement = 1",
        "const c: refinement(x: Integer) where x = 1\nend refinement = 1",
    ] {
        let out = user(src);
        assert_eq!(
            codes(&out),
            [DiagCode::E0264],
            "{src}: {:?}",
            out.diagnostics
        );
        assert!(matches!(constant_value(&out), Expr::Lit(_)), "{src}");
    }
}

// 長い形の述語の中の束縛の型の短い形の述語は `<-` で閉じる。束縛の値の後の行も長い形の述語として
// 読み、`end refinement` の後の `=` を型の終わりとする（`block` を述語に書けないことは後の段が断る）。
// `where` の後のコメントは長い形を変えない。
#[test]
fn long_constant_conditions_read_bindings_and_comments() {
    for src in [
        "const c: refinement(x: Integer) where\n  block\n    bind y: refinement(a: Integer) where a = 1 <- x\n    y = 1\n  end block = true\nend refinement = 1",
        "const c: refinement(x: Integer) where // at most 100\n  x <= 100\nend refinement = 1",
    ] {
        let out = accepted(src);
        assert!(matches!(constant_value(&out), Expr::Lit(_)), "{src}");
    }
}

// 語の続かない `end` は、その後の字句を飛ばさない。`end` の後の `=` を読み落とさず、型の後の `end`
// を E0201 の一つで報告する。
#[test]
fn bare_end_in_a_constant_condition_keeps_the_next_token() {
    let src = "const bad: refinement(x: Integer) where x = 1 end = 5";
    let out = user(src);
    assert_eq!(
        codes(&out),
        [DiagCode::E0201],
        "{src}: {:?}",
        out.diagnostics
    );
    assert!(out.diagnostics[0].message.contains("`end`"), "{src}");
}

// 閉じていない述語の後の値の側の `if` とラムダの中の `=` は、その構文の一部であり、型と値の区切りに
// しない。E0265 を一つ出し、値として `if` とラムダを読む。
#[test]
fn equalities_inside_constructs_of_the_value_are_not_separators() {
    let out =
        user("const bad: refinement(b: Boolean) where true = if 1 = 1 then true else false end if");
    assert_eq!(codes(&out), [DiagCode::E0265], "{:?}", out.diagnostics);
    assert!(matches!(constant_value(&out), Expr::If(_)));
    let out = user(
        "const bad: refinement(f: function(a: Integer) -> Boolean) where true = lambda(a) return a = 1",
    );
    assert_eq!(codes(&out), [DiagCode::E0265], "{:?}", out.diagnostics);
    assert!(matches!(constant_value(&out), Expr::Lambda(_)));
    let out = user(
        "const bad: refinement(b: Boolean) where true = if 1 = 1 then true else if 2 = 2 then true else false end if",
    );
    assert_eq!(codes(&out), [DiagCode::E0265], "{:?}", out.diagnostics);
    assert!(matches!(constant_value(&out), Expr::If(_)));
}
