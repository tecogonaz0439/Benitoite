//! 短絡と整数の選択肢の合流後も、入口で検査した値だけを精密化する。

use super::*;

const CHECK: &str = "R.checkInteger(minimum: 1, maximum: 10, value: x)";
const ADD: &str = "R.value(c) + 9223372036854775807";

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
    });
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
