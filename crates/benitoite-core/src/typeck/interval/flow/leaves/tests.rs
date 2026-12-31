//! 設計書 02-05「Independent inputs and separate bodies in interval analysis」。
#![allow(clippy::unwrap_used)]

use super::*;
use crate::typeck::interval::{Coverage, analyze_body, identity};
use crate::typeck::test_support::check_files;

// 関門: 返却と正常値は別の成分である。葉を正常終了だけの値に変える退行と、
// 前の式で立てた印を join や文の逐次合成で消す退行を区別する。
#[test]
fn leaf_flags_are_independent_of_normal_values_and_order() {
    use SurfaceForm as F;
    for form in [
        F::FunName,
        F::FunDicts,
        F::MethName,
        F::PrimName,
        F::OpName,
        F::OpDicts,
        F::Raise,
        F::NullCon,
        F::ConValue,
        F::Literal,
        F::NegInt,
        F::NegInteger8,
        F::NegInteger16,
        F::NegInteger32,
        F::NegFloat,
        F::NegDecimal,
        F::NegFloat32,
    ] {
        let leaf = Approx::unknown_form(form);
        assert!(leaf.unsupported && !leaf.return_unknown && leaf.live && leaf.may_fail);
        assert_eq!(leaf.normal, Interval::top());
        assert!(leaf.returned.is_bottom());
        let mut later = Approx::empty();
        later.returned = Interval::normalize(7, 7);
        later.preceded_by(&leaf);
        assert!(later.unsupported && !later.return_unknown);
        assert_eq!(later.returned.bounds(), Some((7, 7)));
        later.join(&Approx::unknown());
        assert!(later.unsupported && later.return_unknown);
        let mut reversed = leaf;
        reversed.preceded_by(&Approx::unknown());
        assert!(reversed.unsupported && reversed.return_unknown);
    }
    for form in [
        F::Call,
        F::PartialCall,
        F::Lambda,
        F::Lazy,
        F::Handle,
        F::HandleFail,
        F::List,
        F::Match,
    ] {
        let value = Approx::unknown_form(form);
        assert!(value.unsupported && value.return_unknown);
    }
}

// 関門: 型検査後の i8 では値域外の端点を表せない。数学的な整数を使う分岐と
// 型検査の診断を別々に確かめ、値の丸めや受理の変更を検出する。
#[test]
fn outside_integer8_is_an_unknown_normal_value_but_not_a_return() {
    for n in [-129, 128] {
        let value = Approx::width_literal(IntKind::Integer8, n);
        assert_eq!(
            value.range_kind(IntKind::Integer8).bounds(),
            Some((-128, 127))
        );
        assert!(value.unsupported && !value.return_unknown && value.may_fail);
        assert!(value.returned.is_bottom());
        assert!(value.returned_widths.range(IntKind::Integer8).is_bottom());
    }
    let source = "function bad() -> Integer8\n return 128s8\nend function\n";
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    let errors: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.code)
        .collect();
    assert_eq!(errors, [Some(crate::diag::DiagCode::E0447)]);
}

// 関門: 根、最後の文、return、二重の括弧、葉の六段のほかに、未対応の名前・字句だけが
// 子の走査の深さを要する。成功側とその直前の停止を本物の型検査済み本体で比べる。
#[test]
fn depth_boundary_counts_only_unmodeled_leaf_walks() {
    let source = "function high() -> Integer8\n return ((127s8))\nend function\n\
        function low() -> Integer8\n return ((-128s8))\nend function\n\
        function text() -> String\n return ((\"text\"))\nend function\n\
        function named() -> function() -> Integer8\n return ((high))\nend function\n";
    identity::tests::fixture_owned(source, |inputs, tables| {
        assert_eq!(inputs.len(), 4);
        for (input, (depth, point)) in
            inputs
                .iter()
                .zip([(6_u32, Some(127)), (6, Some(-128)), (7, None), (7, None)])
        {
            let short = analyze_body(
                input,
                tables,
                &BTreeMap::new(),
                &mut Budget::default(),
                depth.saturating_sub(1),
            );
            assert_eq!(short.coverage, Coverage::Stopped(IdentityStop::Depth));
            let stopped = short.flow.unwrap();
            assert!(!stopped.unsupported && !stopped.return_unknown);
            let full = analyze_body(
                input,
                tables,
                &BTreeMap::new(),
                &mut Budget::default(),
                depth,
            );
            assert_eq!(full.coverage, Coverage::Prepared);
            let flow = full.flow.unwrap();
            assert_eq!(flow.unsupported, point.is_none());
            assert!(!flow.return_unknown);
            if let Some(n) = point {
                assert_eq!(
                    flow.value
                        .unwrap()
                        .returned_widths
                        .range(IntKind::Integer8)
                        .bounds(),
                    Some((n, n))
                );
            }
        }
    });
}
