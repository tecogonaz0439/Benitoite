use super::assert_newlines;

// `record` の直後だけは生の改行を飛ばさない。飛ばすと閉じ忘れた篩の回復位置が変わる。
#[test]
fn recovery_reads_the_physical_token_after_record() {
    assert_newlines("Integer{v | v > 0\n\n\nrecord Point", &[1]);
    assert_newlines("Integer{v | v > 0\n\n\nrecord\nPoint", &[]);
    assert_newlines("Integer{v | v > 0\nrecord", &[]);
}

// 閉じた直後に入力が尽きても、節を探して改行や次の字句を消費しない。
#[test]
fn handler_lookahead_preserves_separators_at_the_end_and_across_blank_lines() {
    assert_newlines("f(handle {\nx\n}", &[1, 2]);
    assert_newlines("f(handle {\nx\n} with\n\n", &[1, 2]);
    assert_newlines(
        "f(handle {\nx\n}with\ncase E.op() -> 1\nend handle)\nnext",
        &[1, 2, 4, 5],
    );
    let gap = "\n".repeat(100);
    assert_newlines(
        &format!("f(handle {{\nx\n}}{gap}with{gap}case E.op() -> 1\nend handle)\nnext"),
        &[1, 2, 3, 203, 204],
    );
    assert_newlines("return\n\"${\"${x}\"}\"\nnext", &[1, 2]);
}
