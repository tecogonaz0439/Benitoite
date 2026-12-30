//! 短絡と整数の選択肢の合流後も、入口で検査した値だけを精密化する。

use super::*;

const CHECK: &str = "R.checkInteger(minimum: 1, maximum: 10, value: x)";
const ADD: &str = "R.value(c) + 9223372036854775807";

#[test]
fn fixed_width_alternatives_keep_the_outer_checked_binding() {
    use crate::syntax::ast::{Expr, Stmt};

    let source = format!(
        "import Benitoite.Unofficial.Range as R
function sample(x: Integer, y: Integer8) -> Integer
 return match {CHECK} with
 case Result.Ok(c) -> match y with
   case n -> {ADD}
 end match
 case Result.Error(_) -> 0
 end match
end function\n"
    );
    identity::tests::fixture_owned(&source, |inputs, tables| {
        let mut input = inputs.into_iter().next().unwrap();
        let BodySource::Function { declaration, body } = input.definition.source else {
            panic!("expected a function");
        };
        // 変数の後の選択肢は言語では到達不能。型検査後の本体の写しでだけ、
        // 同じ番号を束縛する選択肢を二つにして幅付き整数の合流を通す。
        let mut body = body.clone();
        let [Stmt::Expr(Expr::Return(ret))] = body.stmts.as_mut_slice() else {
            panic!("expected a single return");
        };
        let Expr::Match(outer) = ret.value.as_mut() else {
            panic!("expected a Range result match");
        };
        let [Stmt::Expr(Expr::Match(inner))] = outer.arms[0].body.stmts.as_mut_slice() else {
            panic!("expected an Integer8 match");
        };
        let patterns = &mut inner.arms[0].patterns;
        patterns.push(patterns[0].clone());
        input.definition.source = BodySource::Function {
            declaration,
            body: &body,
        };
        let result = analyze_body(
            &input,
            tables,
            &BTreeMap::new(),
            &mut budget::Budget::default(),
            200,
        );
        assert_eq!(result.coverage, Coverage::Prepared);
        let flow = result.flow.unwrap();
        assert!(!flow.unsupported);
        assert_eq!(flow.value.unwrap().returned.bounds(), Some((0, 0)));
        assert_overflow(&source, &flow.candidates, ADD, (1, 10));
    });
}

#[test]
fn match_guard_and_single_live_alternative_keep_checked_bounds() {
    for body in [
        format!(
            "match (if flag then 3s8 else 4s8 end if) with\n case n if n = 3s8 or n = 4s8 -> {ADD}\n case _ -> 0\n end match"
        ),
        format!("match 4 with\n case 3, 4 -> {ADD}\n case _ -> 0\n end match"),
    ] {
        check_overflow(&body, ADD, (1, 10));
    }
}

#[test]
fn match_binding_and_last_representable_sum() {
    // 加算の下限だけが型域に残る。別の腕の return は正常区間を広げない。
    for (body, expected) in [
        ("match x with\n case n -> R.value(c)\n end match", (1, 10)),
        (
            "match x with\n case 3, 4 -> R.value(c) + 9223372036854775806\n case _ -> return 0\n end match",
            (Interval::MAX, Interval::MAX),
        ),
    ] {
        let source = projection_source("", CHECK, body);
        inspect_projection(&source, |value, candidates, unsupported| {
            assert_eq!(value.normal.bounds(), Some(expected), "{source}");
            assert!(candidates.is_empty());
            assert!(!unsupported);
        });
    }
}

#[test]
fn pattern_variable_cannot_hide_a_checked_binding() {
    let source = projection_source(
        "",
        CHECK,
        "match x with\n case c -> c + 9223372036854775807\n end match",
    );
    let (_, _, output, diagnostics) = check_files(&[("main.bnt", &source)], false);
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    let diagnostic = &diagnostics[0];
    assert_eq!(diagnostic.code, Some(crate::diag::DiagCode::E0338));
    let span = diagnostic.primary.as_ref().unwrap().span;
    assert_eq!(
        usize::try_from(span.start.0).unwrap(),
        source.find("c ->").unwrap()
    );
    assert!(output.interval.bodies.is_empty());
}

#[test]
fn condition_join_keeps_the_original_projection() {
    let call = "R.checkInteger(minimum: 0, maximum: 10, value: x)";
    for body in [
        "if x < 0 or x > 5 then R.value(c) else 1 end if",
        "if x >= 0 and x <= 5 then 1 else R.value(c) end if",
    ] {
        let source = projection_source("", call, body);
        inspect_projection(&source, |value, candidates, unsupported| {
            assert_eq!(value.normal.bounds(), Some((0, 10)), "{source}");
            assert!(candidates.is_empty());
            assert!(!unsupported);
        });
    }
}

// あふれる腕には正常値がない。反対側の 0 だけが正常区間に残る。
fn check_overflow(body: &str, addition: &str, left: (i128, i128)) {
    let source = projection_source("", CHECK, body);
    inspect_projection(&source, |value, candidates, unsupported| {
        assert!(!unsupported);
        assert_eq!(value.normal.bounds(), Some((0, 0)), "{source}");
        assert_overflow(&source, candidates, addition, left);
    });
}

fn assert_overflow(
    source: &str,
    candidates: &[arithmetic::Candidate],
    addition: &str,
    left: (i128, i128),
) {
    assert_eq!(candidates.len(), 1, "{source}");
    let candidate = &candidates[0];
    assert_eq!(candidate.cause, arithmetic::Cause::Overflow);
    assert_eq!(candidate.left.bounds(), Some(left));
    assert_eq!(
        candidate.right.bounds(),
        Some((Interval::MAX, Interval::MAX))
    );
    let start = usize::try_from(candidate.primary.start.0).unwrap();
    let end = usize::try_from(candidate.primary.end.0).unwrap();
    assert_eq!(&source[start..end], addition);
}

#[test]
fn joins_use_the_checked_bounds_for_addition() {
    for body in [
        format!("if x = 3 or x = 4 then {ADD} else 0 end if"),
        format!("if x <> 3 and x <> 4 then 0 else {ADD} end if"),
        format!("if (x = 3 or x = 4) or x = 5 then {ADD} else 0 end if"),
        format!("if flag or R.value(c) = 4 then {ADD} else 0 end if"),
        format!("if x = 3 or false then {ADD} else 0 end if"),
        format!("match x with\n case 3, 4 -> {ADD}\n case _ -> 0\n end match"),
    ] {
        check_overflow(&body, ADD, (1, 10));
    }
}

#[test]
fn join_distinguishes_two_checked_bindings() {
    // [100,110] - [1,10]。二つの記録を取り違えると、常にあふれるとは判定できない。
    let addition = "R.value(inner) - R.value(c) + 9223372036854775807";
    let body = format!(
        "match R.checkInteger(minimum: 100, maximum: 110, value: 105) with
         case Result.Ok(inner) -> if x = 3 or x = 4 then {addition} else 0 end if
         case Result.Error(_) -> 0
         end match"
    );
    check_overflow(&body, addition, (90, 109));
}

#[test]
fn join_neither_reuses_a_shadowed_fact_nor_warns_at_the_limit() {
    for (body, lower) in [
        (
            format!("shadow c <- other\n if x = 3 or x = 4 then {ADD} else 0 end if"),
            -1,
        ),
        (
            "if x = 3 or x = 4 then R.value(c) + 9223372036854775797 else 0 end if".to_owned(),
            0,
        ),
    ] {
        let source = projection_source("", CHECK, &body);
        inspect_projection(&source, |value, candidates, unsupported| {
            assert_eq!(
                value.normal.bounds(),
                Some((lower, Interval::MAX)),
                "{source}"
            );
            assert!(candidates.is_empty());
            assert!(!unsupported);
        });
    }
}
