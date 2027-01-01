//! 枝をまたがない文脈の順序と、除外に使う位置（設計書 02-05「Post-body checks」）。

use super::*;
use crate::diag::DiagCode;
use crate::typeck::test_support::check_files;
use crate::types::refine::Pred;

#[test]
fn preserves_table_positions_and_stops_at_missing_parents() {
    let fact = |parent, pred| ValueCtx {
        parent,
        entry: ValueCtxEntry::Fact {
            pred,
            append: false,
        },
    };
    let root = fact(None, Pred::True);
    let other = fact(Some(ValueCtxId(7)), Pred::True);
    let leaf = fact(Some(ValueCtxId(0)), Pred::False);
    let contexts = [root.clone(), other.clone(), leaf.clone()];
    assert_eq!(
        iter(&contexts, ValueCtxId(2)).collect::<Vec<_>>(),
        [(2, &leaf.entry), (0, &root.entry)]
    );
    assert_eq!(
        iter(&contexts, ValueCtxId(1)).collect::<Vec<_>>(),
        [(1, &other.entry)]
    );
    assert_eq!(iter(&contexts, ValueCtxId(u32::MAX)).next(), None);
}

// 型の決まらない x を除いて再試行しても、外側の n の篩と呼び出しの義務が残る。
#[test]
fn retry_without_an_unused_parameter_keeps_the_outer_fact_and_the_obligation() {
    for (arg, expected) in [("n", vec![]), ("0", vec![Some(DiagCode::E0474)])] {
        let source = format!(
            "function take(v: refinement(k: Integer) where 0 < k) -> Unit
  ()
end function
function f(n: refinement(v: Integer) where 0 < v) -> Unit
  bind g <- lambda(x)
    take({arg})
  end lambda
  ()
end function
function main() -> Unit
  ()
end function\n"
        );
        let (_, _, _, diagnostics) = check_files(&[("main.bnt", &source)], true);
        let codes: Vec<_> = diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, expected, "{diagnostics:#?}");
        for diagnostic in diagnostics {
            assert!(diagnostic.is_error());
            assert_eq!(
                diagnostic.message,
                "the refinement condition is not satisfied"
            );
            let span = diagnostic.primary.map(|label| label.span);
            assert_eq!(span.map(|s| s.file), Some(crate::base::FileId(0)));
            let start = source.rfind('0');
            assert_eq!(span.and_then(|s| usize::try_from(s.start.0).ok()), start);
            assert_eq!(
                span.and_then(|s| usize::try_from(s.end.0).ok()),
                start.and_then(|i| i.checked_add(1))
            );
        }
    }
}
