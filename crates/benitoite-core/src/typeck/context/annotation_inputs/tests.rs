//! 本体の注釈での名前の解決と sort の決定（設計書 02-05「Declaration checks」）。

use crate::base::FileId;
use crate::diag::DiagCode;
use crate::typeck::test_support::{check_files, retain_user_refinements};
use crate::typeck::{OutCtxEntry, RefineOutcome};
use crate::types::Ty;

// 自己と同名の局所を挟み、二つの局所を宣言の逆順に繰り返し読む。
// どちらかの参照先や自己の番号がずれると、下端と上端を区別できない。
#[test]
fn repeated_local_references_keep_their_bindings() {
    for (value, expected) in [("lo", vec![]), ("upper", vec![Some(DiagCode::E0474)])] {
        let source = format!(
            r#"function pick(lo: Integer, hi: refinement(n: Integer) where lo < n) -> Unit
  bind v <- "unused"
  bind upper <- hi
  bind y: refinement(v: Integer) where (v < upper) and (lo = v) and (lo < upper) <- {value}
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
    bind y: refinement(v: Integer) where x = x <- 1
    return y
  end lambda
  bind _ <- h(x: 1)
  ()
end function";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    let codes: Vec<_> = diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(codes, [Some(DiagCode::E0469)], "{diagnostics:#?}");
}

const REFUTED: &str = "the refinement condition is not satisfied";

// 診断の位置には、宣言ではなく最後の使用を指定する。件数と順も照合する。
fn check(source: &str, expected: &[(DiagCode, &str, &str)]) -> Vec<RefineOutcome> {
    let source = format!("{source}\nfunction main() -> Unit\n  ()\nend function\n");
    let (load, resolved, mut out, diagnostics) = check_files(&[("main.bnt", &source)], true);
    assert_eq!(
        diagnostics.len(),
        expected.len(),
        "{source}\n{diagnostics:#?}"
    );
    for (diagnostic, &(code, message, token)) in diagnostics.iter().zip(expected) {
        assert!(diagnostic.is_error(), "{diagnostic:#?}");
        assert_eq!(diagnostic.code, Some(code), "{source}");
        assert_eq!(diagnostic.message, message, "{source}");
        let actual = diagnostic.primary.as_ref().map(|label| label.span);
        assert_eq!(actual.map(|span| span.file), Some(FileId(0)));
        let range = actual.and_then(|span| {
            Some(usize::try_from(span.start.0).ok()?..usize::try_from(span.end.0).ok()?)
        });
        let expected = source
            .rfind(token)
            .and_then(|start| Some(start..start.checked_add(token.len())?));
        assert_eq!(range, expected, "{source}");
    }
    retain_user_refinements(&load.modules, &resolved, &mut out);
    out.refine_obligations
}

// モジュールの定数と未解決の名前を、局所にないという理由で同じ誤りにしない。
#[test]
fn constants_and_unresolved_names_keep_distinct_diagnostics() {
    check(
        "const limit: Integer = 5
function f() -> Unit
  bind y: refinement(v: Integer) where v < limit <- 1
  ()
end function",
        &[(
            DiagCode::E0469,
            "this expression cannot be used in a refinement type (a constant)",
            "limit",
        )],
    );
    check(
        "function f() -> Unit
  bind y: refinement(v: Integer) where (bottom < v) and (v < ceiling) <- 1
  ()
end function",
        &[
            (
                DiagCode::E0301,
                "cannot find `bottom` in this scope",
                "bottom",
            ),
            (
                DiagCode::E0301,
                "cannot find `ceiling` in this scope",
                "ceiling",
            ),
        ],
    );
}

// 呼び出しの引数にある局所を読み、述語にできない式は式全体を指して断る。
#[test]
fn predicates_with_calls_and_conditionals_use_the_full_context() {
    for (value, expected) in [("0", vec![]), ("1", vec![(DiagCode::E0474, REFUTED, "1")])] {
        let source = format!(
            "function f(xs: List[Integer]) -> Unit
  bind y: refinement(v: Integer) where v <= List.length(xs) <- {value}
  ()
end function"
        );
        check(&source, &expected);
    }
    check(
        "function f(n: Integer) -> Unit
  bind y: refinement(v: Integer) where if n > 0 then v < n else v = n end if <- n
  ()
end function",
        &[(
            DiagCode::E0469,
            "this expression cannot be used in a refinement type (an `if` expression)",
            "if n > 0 then v < n else v = n end if",
        )],
    );
}

// 別名・幅付き整数・括弧の基でも、右辺と局所の値が等しいときだけ受理する。
#[test]
fn other_bases_preserve_local_equality() {
    for (header, base, one, two) in [
        ("type Count = Integer\n", "Count", "1", "2"),
        ("", "Integer8", "1s8", "2s8"),
        ("", "(Integer)", "1", "2"),
    ] {
        for (value, expected) in [(one, vec![]), (two, vec![(DiagCode::E0474, REFUTED, two)])] {
            let source = format!(
                "{header}function f() -> Unit
  bind x <- {one}
  bind y: refinement(n: {base}) where n = x <- {value}
  ()
end function"
            );
            check(&source, &expected);
        }
    }
}

// 注釈が読むのは hi だけだが、0 < hi の証明には lo の篩も要る。
// 基を括弧で包んだ形では全局所を集める。義務に残る束縛の番号・型・順を照合する。
#[test]
fn a_referenced_local_keeps_the_refinement_of_its_dependency() {
    for (value, expected) in [
        ("0", vec![]),
        ("hi", vec![(DiagCode::E0474, REFUTED, "hi")]),
    ] {
        let outcomes = |base: &str| {
            let source = format!(
                "function f(lo: refinement(a: Integer) where 0 <= a, hi: refinement(n: Integer) where lo < n) -> Unit
  bind y: refinement(v: {base}) where v < hi <- {value}
  ()
end function"
            );
            check(&source, &expected)
        };
        let selected = outcomes("Integer");
        let full = outcomes("(Integer)");
        assert!(!selected.is_empty());
        assert_eq!(selected.len(), full.len());
        for (a, b) in selected.iter().zip(&full) {
            assert_eq!(a.to, b.to);
            assert_eq!(a.ctx, b.ctx);
            // 型の等号は篩の束縛名を無視する。
            assert_eq!(binder_names(a), binder_names(b));
        }
    }
}

fn binder_names(outcome: &RefineOutcome) -> Vec<&str> {
    std::iter::once(&outcome.to)
        .chain(outcome.ctx.iter().filter_map(|entry| match entry {
            OutCtxEntry::Binding { ty, .. } => Some(ty),
            OutCtxEntry::Arg { .. } | OutCtxEntry::Fact { .. } => None,
        }))
        .filter_map(|ty| match ty {
            Ty::Refined(r) => Some(r.binder().0.as_str()),
            Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => None,
        })
        .collect()
}

// 関数値と型パラメータの値は、未解決の名前ではなく sort のない局所である。
#[test]
fn locals_without_a_sort_are_reported_at_each_use_in_order() {
    let message =
        "this expression cannot be used in a refinement type (a value that is not a predicate)";
    check(
        "function f[T](x: T) -> Unit
  bind bound <- lambda() -> Integer return 3 end lambda
  bind y: refinement(v: Integer) where v < bound <- 1
  bind z: refinement(v: Integer) where x = v <- 0
  ()
end function",
        &[
            (DiagCode::E0469, message, "bound"),
            (DiagCode::E0469, message, "x"),
        ],
    );
}
