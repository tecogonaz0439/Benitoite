//! 篩型の新しい書き方の試験。公開の parse の AST と診断を契約とし、本物の字句解析と改行の判定を
//! つなぐ（test-audit の作成時の関門、設計書 07-03「Test design principles」）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use super::LEGACY_BRACE_FORM;
use crate::base::SourceKind;
use crate::diag::DiagCode;
use crate::syntax::ast::{Expr, Item, LambdaEnding, Stmt, TypeExpr};
use crate::syntax::parser::ParseOutput;
use crate::syntax::parser::test_support::{assert_recovers, codes, parse_source};

fn user(src: &str) -> ParseOutput {
    let (out, lexical) = parse_source(src, SourceKind::User);
    assert!(lexical.is_empty(), "{src}: {lexical:?}");
    out
}

fn accepted(src: &str) -> ParseOutput {
    let out = user(src);
    assert!(out.diagnostics.is_empty(), "{src}: {:?}", out.diagnostics);
    out
}

// 位置だけを消した構文木の表示。ノードの番号・名前・入れ子の形は残る。
fn without_positions(out: &ParseOutput) -> String {
    let text = format!("{:?}", out.module);
    let mut erased = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(at) = rest.find("BytePos(") {
        let (head, tail) = rest.split_at(at + "BytePos(".len());
        erased.push_str(head);
        erased.push('_');
        rest = tail.trim_start_matches(|c: char| c.is_ascii_digit());
    }
    erased.push_str(rest);
    erased
}

fn function_body(out: &ParseOutput) -> &[Stmt] {
    let Item::Fn(function) = &out.module.decls[0].item else {
        panic!("function: {:?}", out.module)
    };
    &function.body.as_ref().unwrap().stmts
}

fn bound_lambda(out: &ParseOutput) -> LambdaEnding {
    let Stmt::Bind(bind) = &function_body(out)[0] else {
        panic!("bind: {:?}", out.module)
    };
    let Expr::Lambda(lambda) = &bind.value else {
        panic!("lambda: {:?}", out.module)
    };
    lambda.ending
}

// 新しい書き方は、古い書き方と同じ構文木（ノードの番号・基・束縛名・述語）を作る。交換の形式と
// 形式化が読む形を変えないことと、書き換えの前後で構文木が変わらないことの根拠になる。
#[test]
fn keyword_form_builds_the_same_tree_as_the_brace_form() {
    let pairs = [
        (
            "type Percent = Integer{n | 0 <= n and n <= 100}",
            "type Percent = refinement(n: Integer) where 0 <= n and n <= 100",
        ),
        (
            "type Window[T](n: Integer) = List[T]{xs |\n  List.length(xs) = n\n    and 0 < n\n}",
            "type Window[T](n: Integer) = refinement(xs: List[T]) where\n  List.length(xs) = n\n    and 0 < n\nend refinement",
        ),
        (
            "function f(x: Integer{v | 0 <= v}, y: Integer) -> Integer{r | r = x}\n  return x\nend function",
            "function f(x: refinement(v: Integer) where 0 <= v, y: Integer) -> refinement(r: Integer) where r = x\n  return x\nend function",
        ),
        (
            "type Nested = List[Integer{a | 0 < a}]{xs | 0 < List.length(xs)}",
            "type Nested = refinement(xs: List[refinement(a: Integer) where 0 < a]) where 0 < List.length(xs)",
        ),
        (
            "function f(x: Integer) -> Unit\n  bind z: Integer{u | u <= x} <- x\n  ()\nend function",
            "function f(x: Integer) -> Unit\n  bind z: refinement(u: Integer) where u <= x <- x\n  ()\nend function",
        ),
        (
            "function f() -> Unit\n  bind g <- lambda(x: Integer) -> Integer{r | 0 < r} return x\n  ()\nend function",
            "function f() -> Unit\n  bind g <- lambda(x: Integer) -> refinement(r: Integer) where 0 < r return x\n  ()\nend function",
        ),
        (
            "const c: Integer{x | true} = 5",
            "const c: refinement(x: Integer) where true end refinement = 5",
        ),
        (
            "type F = function(x: Integer) -> Integer{r | 0 < r} uses Console.Write",
            "type F = function(x: Integer) -> refinement(r: Integer) where 0 < r uses Console.Write",
        ),
        (
            "record Range\n  low: Integer\n  high: Integer{h | low <= h}\nend record",
            "record Range\n  low: Integer\n  high: refinement(h: Integer) where low <= h\nend record",
        ),
        (
            "function f() -> Unit uses Failure.Fail[Integer{n | 0 <= n}]\n  ()\nend function",
            "function f() -> Unit uses Failure.Fail[refinement(n: Integer) where 0 <= n]\n  ()\nend function",
        ),
        (
            "uses Failure.Fail[Integer{n | 0 <= n}]\nfunction f() -> Unit\n  ()\nend function",
            "uses Failure.Fail[refinement(n: Integer) where 0 <= n]\nfunction f() -> Unit\n  ()\nend function",
        ),
        (
            "implement Show[Integer{n | 0 < n}]\n  function show(value: Integer) -> String\n    return \"\"\n  end function\nend implement",
            "implement Show[refinement(n: Integer) where 0 < n]\n  function show(value: Integer) -> String\n    return \"\"\n  end function\nend implement",
        ),
        (
            "function f(n: Integer, x: Bounded(n){x | 0 < x}) -> Unit\n  ()\nend function",
            "function f(n: Integer, x: refinement(x: Bounded(n)) where 0 < x) -> Unit\n  ()\nend function",
        ),
        (
            "function f() -> Unit\n  bind g <- lambda(x: Integer) -> Integer{r | 0 < r} uses IO return x\n  ()\nend function",
            "function f() -> Unit\n  bind g <- lambda(x: Integer) -> refinement(r: Integer) where 0 < r uses IO return x\n  ()\nend function",
        ),
        (
            "type T = Integer{n | // note\n  0 < n\n}",
            "type T = refinement(n: Integer) where // note\n  0 < n\nend refinement",
        ),
        (
            "const c: Integer{x |\n  0 <= x\n} = 5",
            "const c: refinement(x: Integer) where\n  0 <= x\nend refinement = 5",
        ),
        (
            "function f(x: Integer) -> Unit\n  bind z: Integer{u |\n    u <= x\n  } <- x\n  ()\nend function",
            "function f(x: Integer) -> Unit\n  bind z: refinement(u: Integer) where\n    u <= x\n  end refinement <- x\n  ()\nend function",
        ),
        (
            "type W = (function(x: Integer) -> Integer uses IO){f | true}",
            "type W = refinement(f: (function(x: Integer) -> Integer uses IO)) where true",
        ),
        (
            "data D\n  A(Integer{n | 0 < n}, String)\nend data",
            "data D\n  A(refinement(n: Integer) where 0 < n, String)\nend data",
        ),
        // 述語の中の補間とコメントは述語の字句のまま残る。
        (
            "type S = String{s | s <> \"${1}\"} // note",
            "type S = refinement(s: String) where s <> \"${1}\" // note",
        ),
        (
            "type S = String{s |\n  // first\n  s <> \"\" // tail\n}",
            "type S = refinement(s: String) where\n  // first\n  s <> \"\" // tail\nend refinement",
        ),
    ];
    for (brace, keyword) in pairs {
        let brace_out = user(brace);
        let keyword_out = accepted(keyword);
        if LEGACY_BRACE_FORM {
            assert!(
                brace_out.diagnostics.is_empty(),
                "{brace}: {:?}",
                brace_out.diagnostics
            );
            assert_eq!(
                without_positions(&brace_out),
                without_positions(&keyword_out),
                "{keyword}"
            );
        } else {
            assert!(codes(&brace_out).contains(&DiagCode::E0263), "{brace}");
        }
    }
}

// 短い形の述語は、式を続けない字句の前と行の終わりで切れ、後ろの構文を取り込まない。
#[test]
fn short_form_ends_before_the_surrounding_syntax() {
    for src in [
        "function f(x: refinement(n: Integer) where 0 < n, y: Integer) -> Integer\n  return x\nend function",
        "type L = List[refinement(n: Integer) where 0 < n]",
        "type F = function(value: Integer) -> refinement(n: Integer) where 0 <= n uses IO",
        "const c: (refinement(x: Integer) where true) = 5",
        // 篩型の基に篩型を書ける（古い書き方には無い形）。長い形の入れ子も書ける。
        "type Twice = refinement(k: refinement(m: Integer) where m < 10) where 0 < k",
        "type Twice = refinement(k: refinement(m: Integer) where\n  m < 10\nend refinement) where\n  0 < k\nend refinement",
        // 関数の型を括弧なしで基にできる。
        "type Wrapped = refinement(f: function(x: Integer) -> Integer uses IO) where true",
        "function f() -> Unit\n  bind checked: Result[refinement(n: Integer) where 0 <= n, Refinement.CheckError] <- Refinement.check(value: 1)\n  ()\nend function",
        "function f() -> refinement(n: Integer) where 0 <= n\n  return 1\nend function",
        "function f(where: Integer) -> refinement(where: Integer) where where > 0\n  return where\nend function",
    ] {
        accepted(src);
    }
}

// 長い形は括弧の中でも書け、述語の中の改行を文の区切りにしない。閉じが無ければ E0214 で報告し、
// 後の宣言を読み続ける（改行の判定が、宣言を始める語の前で長い形を降ろす）。
#[test]
fn long_form_reads_lines_until_end_refinement() {
    let out = accepted(
        "function f(x: refinement(n: Integer) where\n  0 < n\n    - 1\nend refinement, y: Integer) -> Unit\n  ()\nend function",
    );
    let Item::Fn(function) = &out.module.decls[0].item else {
        panic!("function")
    };
    let Some(TypeExpr::Refined(refined)) = &function.params[0].ty else {
        panic!("refined: {:?}", function.params[0].ty)
    };
    assert!(matches!(refined.pred.as_ref(), Expr::Binary(_)));
    accepted(
        "type T = refinement(n: Integer) where\n  if n > 0 then\n    true\n  else\n    false\n  end if\nend refinement",
    );
    assert_recovers(
        "type T = refinement(n: Integer) where\n  0 < n\n",
        &[DiagCode::E0214],
    );
}

// 見出しの先読みは、結果型の篩型の述語を `uses`・`return`・行の終わり・同じ行の
// `end refinement` で切り、短い本体と明示の本体を構文解析器と同じに分ける（設計書 01-02「Lambdas」）。
#[test]
fn lambda_result_refinements_keep_the_lambda_form() {
    for (src, explicit) in [
        (
            "function f() -> Unit\n  bind g <- lambda(x: Integer) -> refinement(r: Integer) where 0 < r return x\n  ()\nend function",
            false,
        ),
        (
            "function f() -> Unit\n  bind g <- lambda(x: Integer) -> refinement(r: Integer) where 0 < r end refinement return x\n  ()\nend function",
            false,
        ),
        (
            "function f() -> Unit\n  bind g <- lambda(x: Integer) -> refinement(r: Integer) where 0 < r\n    return x\n  end lambda\n  ()\nend function",
            true,
        ),
        (
            "function f() -> Unit\n  bind g <- lambda(x: Integer) -> refinement(r: Integer) where\n    0 < r\n  end refinement\n    return x\n  end lambda\n  ()\nend function",
            true,
        ),
        (
            "function f() -> Unit\n  bind g <- lambda(x: Integer) bind y: refinement(n: Integer) where 0 < n end refinement <- x\n  ()\nend function",
            false,
        ),
    ] {
        let out = accepted(src);
        assert_eq!(
            matches!(bound_lambda(&out), LambdaEnding::Explicit { .. }),
            explicit,
            "{src}"
        );
    }
}

#[test]
fn malformed_refinements_report_the_new_diagnostics() {
    for (src, expected) in [
        // `where` の行で始めた述語を次の行へ続ける形。
        (
            "type T = refinement(n: Integer) where 0 <= n and\n  n <= 100\nend refinement",
            &[DiagCode::E0264][..],
        ),
        (
            "type T = refinement(n: Integer) where 0 <= n\nend refinement",
            &[DiagCode::E0264],
        ),
        (
            "function f(x: refinement(n: Integer) where 0 <= n and\n  n < 3) -> Unit\n  ()\nend function",
            &[DiagCode::E0264],
        ),
        (
            "const c: refinement(x: Integer) where true = 5",
            &[DiagCode::E0265],
        ),
        (
            "function f() -> Unit\n  bind g <- lambda(x: Integer) -> refinement(r: Integer) where 0 < r x\n  ()\nend function",
            &[DiagCode::E0265],
        ),
        (
            "function f(x: Integer where x > 0) -> Integer\n  return x\nend function",
            &[DiagCode::E0266],
        ),
        (
            "function g[T](x: T) -> T where T: Ord\n  return x\nend function",
            &[DiagCode::E0266],
        ),
        (
            "function f(refinement: Integer) -> Unit\n  ()\nend function",
            &[DiagCode::E0216],
        ),
        ("type T = refinement(n: Integer) 0 < n", &[DiagCode::E0201]),
        (
            "type T = refinement(Integer) where true",
            &[DiagCode::E0201],
        ),
    ] {
        let out = user(src);
        assert_eq!(codes(&out), expected, "{src}: {:?}", out.diagnostics);
    }
    let out = user("function g[T](x: T) -> T where T: Ord\n  return x\nend function");
    let help = &out.diagnostics[0].helps;
    assert!(format!("{help:?}").contains("brackets"), "{help:?}");
}

// 古い形は移行の間だけ診断なしで読む。外した後は、閉じの `}` までを一つの E0263 にする。
#[test]
fn brace_form_is_reported_once_after_the_transition() {
    let out = user("type P = Integer{n | 0 <= n}\ntype Q = Integer{x > 0}");
    if LEGACY_BRACE_FORM {
        assert!(codes(&out).iter().all(|code| *code != DiagCode::E0263));
    } else {
        assert_eq!(codes(&out), [DiagCode::E0263, DiagCode::E0263]);
    }
}

mod recovery;
