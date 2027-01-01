//! 問い合わせの篩型 `refinement(x: T) where p` の試験。公開の `parse_query` を契約とする。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use super::super::{QueryTypeKind, parse_query};

// 篩型は基の型として照合し、述語はどこで終わっても照合に使わない（規則 4）。
#[test]
fn keyword_refinements_in_queries_match_as_their_base_type() {
    let query = parse_query(
        "function(refinement(v: Integer) where 0 <= v and v < List.length([1, 2]), List[refinement(n: Integer) where 0 < n]) -> refinement(r: Integer) where 0 <= r uses Console.Write",
    )
    .unwrap();
    // 照合の表示は、古い書き方と同じく基の型の字面である。
    assert_eq!(query.params[0].ty.text, "Integer");
    let QueryTypeKind::Named { path, args } = &query.params[0].ty.kind else {
        panic!("{query:?}")
    };
    assert_eq!(path, &["Integer"]);
    assert!(args.is_empty());
    let QueryTypeKind::Named { path, args } = &query.params[1].ty.kind else {
        panic!("{query:?}")
    };
    assert_eq!(path, &["List"]);
    assert!(matches!(&args[0].kind, QueryTypeKind::Named { path, .. } if path == &["Integer"]));
    assert!(matches!(&query.ret.kind, QueryTypeKind::Named { path, .. } if path == &["Integer"]));
    assert_eq!(query.uses.unwrap()[0].path, ["Console", "Write"]);
    let closed =
        parse_query("function(refinement(s: String) where s <> \")\" end refinement) -> Unit")
            .unwrap();
    assert!(
        matches!(&closed.params[0].ty.kind, QueryTypeKind::Named { path, .. } if path == &["String"])
    );
    // 引数の名前の `where` は篩型の `where` でない。
    let named = parse_query("function(where: Integer) -> Integer").unwrap();
    assert!(
        matches!(&named.params[0].ty.kind, QueryTypeKind::Named { path, .. } if path == &["Integer"])
    );
}

#[test]
fn malformed_keyword_refinements_name_the_column() {
    for (query, column) in [
        ("function(refinement(Integer) where true) -> Unit", 21),
        ("function(refinement(v: Integer) 0 < v) -> Unit", 35),
        ("function(refinement(v: Integer where true) -> Unit", 32),
    ] {
        let error = parse_query(query).unwrap_err();
        assert_eq!(error.column, column, "{query}: {}", error.detail);
    }
}

// 述語の中の文字と文字列のリテラルの記号、括弧の中の `end` は、述語を終えない。述語の無い `where` は
// 問い合わせの誤りである。
#[test]
fn conditions_skip_literals_and_need_a_body() {
    for query in [
        "function(refinement(c: Character) where c <> ')') -> Unit",
        "function(refinement(s: String) where s <> \",]\") -> Unit",
        "function(refinement(n: Integer) where f(end, refinement) > 0) -> Unit",
    ] {
        let parsed = parse_query(query).unwrap_or_else(|error| panic!("{query}: {error:?}"));
        assert_eq!(parsed.params.len(), 1, "{query}");
    }
    for query in [
        "function(refinement(n: Integer) where) -> Unit",
        "function(refinement(n: Integer) where uses IO) -> Unit",
        "function(refinement(n: Integer) where end refinement) -> Unit",
    ] {
        let error = parse_query(query).unwrap_err();
        assert!(
            error.detail.contains("a refinement condition"),
            "{query}: {}",
            error.detail
        );
    }
}
