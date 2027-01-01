use super::assert_newlines;

// 長い形の述語の中の改行は、括弧の中と同じく文を区切らない。`end refinement` の後の改行は残す。
// 短い形と、篩の頭でない `)` の後の `where` は区切りを変えない。
#[test]
fn long_refinements_read_their_condition_like_a_parenthesis() {
    assert_newlines(
        "type T = refinement(n: Integer) where\n0 < n\nand n < 3\nend refinement\nnext",
        &[4],
    );
    assert_newlines(
        "type T = refinement(n: Integer) where\n\n// note\n0 < n\nend refinement\nnext",
        &[5],
    );
    assert_newlines("type T = refinement(n: Integer) where 0 < n\nnext", &[1]);
    assert_newlines(
        "type T = refinement(n: Integer) where 0 < n end refinement\nnext",
        &[1],
    );
    assert_newlines("f(x) where\nnext", &[1]);
    assert_newlines("refinement(where: Integer) where where > 0\nnext", &[1]);
    // 入れ子の長い形は、内側の `end refinement` で外側を閉じない。
    assert_newlines(
        "type T = refinement(xs: List[refinement(a: Integer) where\n0 < a\nend refinement]) where\n0 < List.length(xs)\nend refinement\nnext",
        &[5],
    );
}

// 短い形の同じ行の `end refinement` は開きを積まない短い形の閉じなので、外側の長い形も括弧も
// 降ろさない。長い形の中の余分な `}` も長い形を閉じない。`)` の後で行を変えた `where` は長い形を
// 始めない。
#[test]
fn only_end_refinement_closes_the_long_form_it_opened() {
    assert_newlines(
        "type T = refinement(xs: L) where\n(f(y: refinement(a: Integer) where 0 < a end refinement))\nand g(xs)\nend refinement\nnext",
        &[4],
    );
    assert_newlines(
        "type T = refinement(n: Integer) where\n0 < n }\nand n < 3\nend refinement\nnext",
        &[4],
    );
    assert_newlines(
        "type T = refinement(n: Integer) where\n0 < n\nfunction g(\na: refinement(x: Integer) where 0 < x end refinement,\nb: Integer\n) -> Unit\n()\nend function",
        &[2, 6, 7],
    );
    assert_newlines(
        "type T = refinement(x: Integer)\nwhere\n0 < x\nend refinement\nnext",
        &[1, 2, 3, 4],
    );
}
