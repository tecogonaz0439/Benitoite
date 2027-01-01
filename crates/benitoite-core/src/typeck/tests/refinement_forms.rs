//! 篩型の基に篩型を直に書く形（`refinement(k: refinement(m: T) where p) where q`）が、篩型の別名を
//! 基にした形と同じ型と診断になることを確かめる（設計書 01-06「Types」の篩型、02-05 の篩の検査）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use crate::typeck::test_support::check_files;

fn program(parameter: &str, alias: bool) -> String {
    let small = if alias {
        "type Small = refinement(m: Integer) where m < 10\n"
    } else {
        ""
    };
    format!(
        "{small}function f(x: {parameter}) -> Integer\n  return x\nend function\nfunction main() -> Unit\n  bind a <- f(x: 20)\n  bind b <- f(x: 0)\n  bind c <- f(x: 5)\n  ()\nend function\n"
    )
}

// 診断の表示から位置と、別名の名前で書いた型の字面を除いた形。
fn shown(source: &str) -> Vec<String> {
    let (_, _, _, diagnostics) = check_files(&[("main.bnt", source)], false);
    diagnostics
        .iter()
        .map(|d| {
            format!(
                "{:?} {} {:?} {:?}",
                d.code,
                d.message,
                d.primary.as_ref().map(|label| label.span.start),
                d.notes
            )
        })
        .collect()
}

#[test]
fn directly_nested_refinements_check_like_an_alias_base() {
    let nested = shown(&program(
        "refinement(k: refinement(m: Integer) where m < 10) where 0 < k",
        false,
    ));
    let through_alias = shown(&program("refinement(k: Small) where 0 < k", true));
    assert_eq!(nested.len(), 2, "{nested:#?}");
    assert!(
        nested.iter().all(|d| d.starts_with("Some(E0474)")),
        "{nested:#?}"
    );
    // 位置は別名の宣言の行の分だけずれる。位置を除いた診断の並びは同じである。
    let strip = |rows: Vec<String>| -> Vec<String> {
        rows.into_iter()
            .map(|row| {
                let (head, tail) = row.split_once(" Some(BytePos(").unwrap();
                let (_, notes) = tail.split_once("))").unwrap();
                format!("{head}{notes}")
            })
            .collect()
    };
    assert_eq!(strip(nested), strip(through_alias));
}
