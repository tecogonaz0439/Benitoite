use super::*;
use crate::{base::FileId, syntax::lexer::lex};

// 構文解析の成否だけでは、使われなかった終端候補や補間の外へのずれを検出できない。
#[test]
fn only_lambda_headers_contribute_boundaries() {
    for source in ["f(x, [y])", "end lambda", "// lambda(x) x\n\"lambda(x) x\""] {
        let tokens = lex(FileId(0), source.as_bytes()).tokens;
        let Bounds {
            by_start,
            short_boundaries,
        } = Bounds::new(&tokens);
        assert!(
            by_start.is_empty() && short_boundaries.is_empty(),
            "{source}"
        );
    }

    let tokens = lex(FileId(0), br#""${lambda(x) x}""#).tokens;
    let bounds = Bounds::new(&tokens);
    assert_eq!(bounds.by_start.len(), 1);
    let bound = bounds.by_start.get(&BytePos(3));
    assert_eq!(
        bound.map(|b| (b.explicit, b.line, b.end, b.boundary)),
        Some((false, 1, 6, BytePos(14)))
    );
    assert_eq!(bounds.short_boundaries, BTreeSet::from([BytePos(14)]));
}

// 結果型の篩型の述語は `return`・`uses`・行の終わり・同じ行の `end refinement` で切れ、短い本体と
// 明示の本体の分け方を構文解析器と同じにする（設計書 01-02「Refinement types」の短い形と長い形）。
#[test]
fn refinement_results_end_before_the_lambda_body() {
    for (source, explicit) in [
        (
            "lambda(x) -> refinement(r: Integer) where 0 < r return x",
            false,
        ),
        (
            "lambda(x) -> refinement(r: Integer) where 0 < r end refinement return x",
            false,
        ),
        (
            "lambda(x) -> refinement(r: Integer) where 0 < r\nreturn x\nend lambda",
            true,
        ),
        (
            "lambda(x) -> refinement(r: Integer) where\n0 < r\nend refinement\nreturn x\nend lambda",
            true,
        ),
        (
            "lambda(x) -> refinement(r: Integer) where 0 < r uses IO return x",
            false,
        ),
    ] {
        let tokens = lex(FileId(0), source.as_bytes()).tokens;
        let bounds = Bounds::new(&tokens);
        let bound = bounds.by_start.get(&BytePos(0));
        assert_eq!(bound.map(|b| b.explicit), Some(explicit), "{source}");
    }
}
