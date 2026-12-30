//! 通常の呼出しと返却先の境界（設計書 02-05「Independent inputs and separate bodies in interval analysis」）。
#![allow(clippy::unwrap_used)]

use super::*;
use crate::typeck::interval::{Coverage, analyze_body, identity};
use crate::typeck::test_support::check_files;

// 関門: 子の最終値にはない印を保存行から読む。停止を単独で合わせても両印が立つ。
#[test]
fn saved_flags_and_stops_are_conservative() {
    let mut child = Approx::empty();
    child.returned = Interval::normalize(9, 9);
    let mut entry = IndependentResult {
        start: 1,
        value: Ok(child),
        candidates: vec![],
        unsupported: true,
        return_unknown: true,
    };
    let mut call = Approx::unknown_leaf();
    call.merge_call_return(Some(&entry));
    assert!(call.unsupported && call.return_unknown && call.may_fail && call.live);
    assert_eq!(call.normal, Interval::top());
    assert_eq!(call.returned.bounds(), Some((9, 9)));
    entry.value = Err(IdentityStop::Depth);
    for stopped in [Some(&entry), None] {
        let mut parent = Approx::any_value();
        parent.merge_call_return(stopped);
        assert!(parent.unsupported && parent.return_unknown);
        assert!(parent.returned.is_bottom());
    }
}

// 関門: 未認定の呼出しの正常な結果を捨てても、引数の早期返却は捨てない。
// 呼び先から必ず返却する場合も、後続の引数は従来どおり独立に解析する。
#[test]
fn ordinary_calls_merge_only_returns_from_direct_children() {
    let source = r#"effect Read
 function read() -> Integer
end effect
function id(x: Integer) -> Integer
 return x
end function
function useFn(f: function(x: Integer) -> Integer) -> Integer
 return f(x: 1)
end function
function early(flag: Boolean) -> Integer
 bind _ <- id(if flag then return 9 else 0 end if)
 return 7
end function
function localCall(f: function(x: Integer) -> Integer) -> Integer
 bind _ <- f(x: 3)
 return 7
end function
function nested(flag: Boolean) -> Integer
 bind _ <- id(id(if flag then return 9 else 0 end if))
 return 7
end function
function recurse(n: Integer) -> Integer
 if n > 0 then
  bind _ <- recurse(n - 1)
 end if
 return 7
end function
function abrupt(flag: Boolean) -> Integer
 bind _ <- (if true then return 5 else id end if)(x: if flag then return 9 else 0 end if)
 return 7
end function
function partialArg() -> Integer
 bind _ <- useFn(id(_))
 return 7
end function
function handleArg() -> Integer
 bind _ <- id(handle read() with case read() -> 8 end handle)
 return 7
end function
function pipeArg() -> Integer
 bind _ <- id(3 |> id())
 return 7
end function
function lambdaArg() -> Integer
 bind _ <- useFn(lambda(x: Integer) return 11 end lambda)
 return 7
end function
"#;
    let (_, _, output, diagnostics) = check_files(&[("main.bnt", source)], false);
    assert!(!diagnostics.iter().any(|d| d.is_error()), "{diagnostics:?}");
    for (name, lo, hi, unknown) in [
        (".early", 7, 9, false),
        (".localCall", 7, 7, false),
        (".nested", 7, 9, false),
        (".recurse", 7, 7, false),
        (".abrupt", 5, 9, false),
        (".partialArg", 7, 7, true),
        (".handleArg", 7, 7, true),
        (".pipeArg", 7, 7, true),
        (".lambdaArg", 7, 7, true),
    ] {
        let body = output
            .interval
            .bodies
            .iter()
            .find(|r| r.name == name)
            .unwrap();
        assert_eq!(body.coverage, Coverage::Prepared, "{name}");
        let flow = body.flow.as_ref().unwrap();
        assert!(flow.unsupported, "{name}");
        assert_eq!(flow.return_unknown, unknown, "{name}");
        let value = flow.value.as_ref().unwrap();
        assert_eq!(value.returned.bounds(), Some((lo, hi)), "{name}");
    }
}

// 先行する保存行を再利用せず、子の深さ停止を同じ理由で親へ伝える。
#[test]
fn stopped_argument_stops_the_parent() {
    let source = "function id(x: Integer) -> Integer\n return x\nend function\n\
                  function sample() -> Integer\n return id((((3))))\nend function\n";
    identity::tests::fixture_owned(source, |inputs, tables| {
        assert_eq!(inputs.len(), 2);
        let input = inputs.last().unwrap();
        let stopped = analyze_body(input, tables, &BTreeMap::new(), &mut Budget::default(), 7);
        assert_eq!(stopped.coverage, Coverage::Stopped(IdentityStop::Depth));
        let flow = stopped.flow.unwrap();
        assert_eq!(flow.independent.len(), 2);
        let callee = flow.independent.first().unwrap();
        let arg = flow.independent.last().unwrap();
        assert!(callee.value.is_ok());
        assert!(matches!(arg.value, Err(IdentityStop::Depth)));
        assert!(matches!(flow.value, Err(IdentityStop::Depth)));
    });
}
