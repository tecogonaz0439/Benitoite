//! 改行の判定（設計書 01-01「Line breaks as separators」、02-03「Processing flow」の工程 2）。
//! 閉じ方の誤りでは一致する開きまで戻し、診断は構文解析器に委ねる。

mod refinement;
mod scan;

pub use scan::resolve_newlines;

#[cfg(test)]
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::resolve_newlines;
    use crate::base::FileId;
    use crate::syntax::lexer::lex;
    use crate::syntax::token::{Token, TokenKind};
    use TokenKind as K;

    mod lookahead;
    mod refinement;

    // 補間内の未対応の括弧やブロックで外側の文の改行を消さない契約を守る。
    // 既存の平坦な補間の例では、入れ子から外側への状態の漏れを検出できない。
    #[test]
    fn interpolation_state_does_not_change_surrounding_newlines() {
        for inner in [
            "(",
            "[",
            "if",
            "lambda() x",
            "die(",
            "end block",
            "<-8",
            "#^",
        ] {
            for expression in [
                format!("\"${{n:{inner}}}\""),
                format!("\"${{\"${{n:{inner}}}\"}}\""),
            ] {
                for newline in ["\n", "\r\n"] {
                    let src = format!("function f() -> Unit\n{expression}\n()\nend function\n")
                        .replace('\n', newline);
                    assert_newlines(&src, &[1, 2, 3, 4]);
                }
            }
        }
    }

    /// 物理的な行の番号で残す改行を指定し、公開の二つの工程をつないで確かめる。
    fn assert_newlines(src: &str, lines: &[usize]) -> Vec<Token> {
        let lexed = lex(FileId(7), src.as_bytes());
        assert_eq!(lexed.diagnostics, [], "{src}");
        let breaks: Vec<_> = lexed
            .tokens
            .iter()
            .filter(|t| t.kind == K::LineBreak)
            .map(|t| t.span)
            .collect();
        let expected: Vec<_> = lines.iter().map(|line| breaks[line - 1]).collect();
        let output = resolve_newlines(lexed.tokens);
        assert_eq!(
            output
                .iter()
                .filter(|t| t.kind == K::Newline)
                .map(|t| t.span)
                .collect::<Vec<_>>(),
            expected,
            "{src}"
        );
        assert!(output.iter().all(|t| t.kind != K::LineBreak));
        assert!(
            output
                .windows(2)
                .all(|w| w[0].kind != K::Newline || w[1].kind != K::Newline)
        );
        assert_eq!(output.last().unwrap().kind, K::Eof);
        output
    }

    #[test]
    fn continuation_and_new_statement_boundaries() {
        for src in [
            "bind total <- price\n  * quantity",
            "lines\n  |> f",
            "a,\n b",
            "T: A &\nB",
            "f(\na,\nb\n)",
            "[\na,\nb\n]",
        ] {
            assert_newlines(src, &[]);
        }
        for (src, lines) in [
            ("return\n  x", vec![1]),
            ("return\n+ x", vec![1]),
            ("return\n|> f", vec![1]),
            ("return\n(x)", vec![1]),
            ("(return\n x)", vec![1]),
            ("[return\n x]", vec![1]),
            ("return // comment\r\n\r\n// next\r\n+ x", vec![1]),
            ("return x +\n y", vec![]),
            ("return (\n x\n)", vec![]),
            ("return f(\n x\n)", vec![]),
            ("x\n-y", vec![1]),
            ("x\nnot y", vec![1]),
            ("x\nwith", vec![1]),
            ("x\n+ y", vec![]),
            ("x +\ny", vec![]),
            ("x -\ny", vec![]),
            ("x\ndo", vec![]),
            ("match x\nwith", vec![1]),
            ("end if\nfoo()", vec![1]),
            ("end function\nfoo()", vec![1]),
            ("die\nnext", vec![1]),
            ("die // comment\r\nnext", vec![1]),
        ] {
            assert_newlines(src, &lines);
        }
        let out = assert_newlines("\n// c\na\n\n// d\n b\n", &[3, 6]);
        assert_eq!(
            out.iter().map(|t| t.kind).collect::<Vec<_>>(),
            [K::LowerIdent, K::Newline, K::LowerIdent, K::Newline, K::Eof]
        );
    }

    #[test]
    fn lexical_spec_examples() {
        let cases: &[(&str, &[usize])] = &[
            ("bind total <- price\n  * quantity\n", &[2]),
            (
                "bind n <- lines\n  |> List.filter(p: lambda(value) return value <> \"\" end lambda)\n  |> List.length\n",
                &[3],
            ),
            (
                "if ready then\n  start()\nelse\n  wait()\nend if\n",
                &[4, 5],
            ),
            (
                "match response with\n  case Result.Ok(body) -> body\n  case Result.Error(message) ->\n    Console.writeLine(message)\n    \"\"\nend match\n",
                &[2, 4, 5, 6],
            ),
            (
                "List.forEach(xs: items, f: lambda(value)\n  bind name <- Item.name(value)\n  Console.writeLine(name)\nend lambda)\n",
                &[1, 2, 3, 4],
            ),
            (
                "function double(x: Integer)\n  -> Integer\n  return x * 2\nend function\n",
                &[2, 3, 4],
            ),
        ];
        for (src, expected) in cases {
            assert_newlines(src, expected);
        }
    }

    #[test]
    fn with_scopes_and_handler_arms() {
        let cases: &[(&str, &[usize])] = &[
            (
                "(match x with\n case a -> f()\n case b -> g()\nend match)\nnext",
                &[2, 3, 4],
            ),
            (
                "(handle\n f()\nwith\n case E.op(x) ->\n  f(x)\n  g(x)\nend handle)\nnext",
                &[2, 5, 6, 7],
            ),
            (
                "(with r = open() do\n f(r)\n g(r)\nend with)\nnext",
                &[2, 3, 4],
            ),
            ("(lazy\n f()\n g()\nend lazy)\nnext", &[2, 3, 4]),
            (
                "match x with\n// comment\n case a -> a\nend match\nnext",
                &[3, 4],
            ),
        ];
        for (src, expected) in cases {
            assert_newlines(src, expected);
        }
    }

    #[test]
    fn guards_parenthesized_if_and_else_if() {
        let cases: &[(&str, &[usize])] = &[
            (
                "(match x with\n case n if n > 0 ->\n  f(n)\n end match)\nnext",
                &[3, 4],
            ),
            (
                "match x with\n case n if (if a then\n  b\n else\n  c\n end if) ->\n f(n)\nend match",
                &[5, 7],
            ),
            (
                "(if a then\n f()\nelse if b then\n g()\nelse\n h()\nend if)\nnext",
                &[6, 7],
            ),
            (
                "match x with\n case n if f(lambda(x)\n  bind y <- x\n  return y\n end lambda) ->\n f(n)\nend match",
                &[2, 3, 4, 6],
            ),
        ];
        for (src, expected) in cases {
            assert_newlines(src, expected);
        }
    }

    #[test]
    fn malformed_closings_and_lexical_errors_do_not_break_resolution() {
        for (src, expected) in [
            (
                "(lazy\n f()\nend if\n g()\nend lazy)\nnext",
                vec![2, 3, 4, 5],
            ),
            ("(if a then\n [x\nend if\ny)\nnext", vec![4]),
            ("(a\n]\nb)\nnext", vec![3]),
            ("a)\nb]\nc\nend lambda\nd", vec![1, 2, 3, 4]),
            ("a ==\nb\n{\nc", vec![1, 2, 3]),
        ] {
            assert_newlines(src, &expected);
        }
        // 閉じの無い篩の `{` の後でも、文と宣言を始める語の前の改行を残す。
        // 述語の続きの行（`n > 0}`）と、内側の括弧の中の行は今までどおり捨てる。
        for (src, expected) in [
            (
                "if (x > 0) { return x\nreturn 0\nend function\nfunction g",
                vec![1, 2, 3],
            ),
            // `|` も比べも無い `{` は篩の開きでなく、ブロックの `{` の開きである。
            (
                "Point { x: 1,\ny: 2\n()\nend function\nfunction g",
                vec![2, 3, 4],
            ),
            ("lambda() -> Unit { ()\n}\nx", vec![1, 2]),
            ("f(x: Integer{n |\nn > 0}) -> Integer\nreturn x", vec![2]),
            ("T{n | f(a,\nreturn)}\nx", vec![2]),
            ("T{n | n\nrecord}\nreturn x", vec![2]),
            ("T{n | n\nrecord Point\nx", vec![1, 2]),
            ("T{n | n\n@test\nx", vec![1, 2]),
            // 閉じの無い開きが重なれば、全て降ろす。`else` の枝の文の区切りも残し、
            // `else` の前の改行は今までどおり捨てる。
            ("T{n | U{m | m\nreturn 0", vec![1]),
            (
                "if (x > 0) { return x\nelse\ng()\ng()\nend if\nreturn 0",
                vec![3, 4, 5],
            ),
            // 述語の中の `else` は内側の `if` の上に来るので、篩の開きを降ろさない。
            ("T{n | if n > 0 then true\nelse false end if}\nx", vec![2]),
            // `else if` の連なりでも、先頭の `if` が最も内側の積みに残る。`else` の前の改行は
            // 捨て、`end if` の前と篩の後の改行だけを残す。
            (
                "T{n | if n > 0 then true\nelse if n = 0 then false\nelse true\nend if}\nx",
                vec![3, 4],
            ),
        ] {
            assert_newlines(src, &expected);
        }
        let out = resolve_newlines(lex(FileId(0), b"007\nx").tokens);
        assert_eq!(
            out.iter().map(|t| t.kind).collect::<Vec<_>>(),
            [K::Error, K::Newline, K::LowerIdent, K::Eof]
        );
        let out = assert_newlines("\"${x}\"\ny", &[1]);
        assert_eq!(
            out.iter().map(|t| t.kind).collect::<Vec<_>>(),
            [
                K::StrStart,
                K::LowerIdent,
                K::StrEnd,
                K::Newline,
                K::LowerIdent,
                K::Eof
            ]
        );
    }

    #[test]
    fn block_braces_close_with_their_construct() {
        // 括弧とリストの中で、語のブロックの始まりの `{` を `}` で閉じた後の改行は、括弧の中の
        // 改行として捨てる。ブロックの中の文の区切りは残す（02-03「Error recovery」）。
        let cases: &[(&str, &[usize])] = &[
            ("f(\nlambda(x) {\nreturn x\n}\n)\nnext", &[2, 3, 5]),
            ("[\nblock {\n1\n}\n]\nnext", &[2, 3, 5]),
            ("(\nblock {\n1\n}\n- 2\n)\nnext", &[2, 3, 6]),
            ("f(lazy {\nbind a <- 1\na\n}\n)\nnext", &[1, 2, 3, 5]),
            ("f(with r = 1 do {\nr\n}\n)\nnext", &[1, 2, 4]),
            (
                "f(match x {\ncase 1 -> 1\ncase _ -> 0\n}\n)\nnext",
                &[1, 2, 3, 5],
            ),
            ("apply(g: lambda(x: Integer) { return x })\nnext", &[1]),
            // 内側のラムダの `}` は、内側のラムダだけを閉じる。
            (
                "f(block {\nbind g <- lambda(x) {\nreturn x\n}\ng(1)\n}\n)\nnext",
                &[1, 2, 3, 4, 5, 7],
            ),
            // `} else` と `} with` の後は同じ構文が続くので、語の開きを残す（`else` の枝と
            // 節の中の文の区切りを残す）。
            (
                "f(if (c) {\nx\n} else\ny\nz\nend if)\nnext",
                &[1, 2, 4, 5, 6],
            ),
            ("f(if (c) {\nx\n}\nelse {\ny\n}\n)\nnext", &[1, 2, 4, 5, 7]),
            (
                "f(handle {\nx\n}\nwith\ncase E.op() -> 1\nend handle)\nnext",
                &[1, 2, 3, 5, 6],
            ),
            (
                "f(handle {\nx\n} with\ncase E.op() -> 1\nend handle)\nnext",
                &[1, 2, 4, 5],
            ),
            // 資源の `with` は節を始めないので、`handle` の開きを降ろす。
            (
                "f(handle {\nx\n}\nwith r = 1 do\nr\nend with)\nnext",
                &[1, 2, 5, 6],
            ),
            // `then {` と腕の `-> {` の `{` は語の開きの `{` でないので、`}` は語の開きを残す。
            (
                "f(if c then {\nbind a <- 1\na\n}\nend if)\nnext",
                &[1, 2, 3, 4, 5],
            ),
            (
                "f(match x with\ncase 1 -> {\na\n}\ncase _ -> 0\nend match)\nnext",
                &[2, 3, 4, 5, 6],
            ),
            // 本体が始まった後の文の中の `{` も、語の開きを閉じない。
            (
                "f(block\ng() {\nx\n}\ny\nend block)\nnext",
                &[2, 3, 4, 5, 6],
            ),
            // 関数の本体の `{` は語の開きを持たないので、中の文の区切りを残す。
            (
                "function f() -> Integer {\nbind a <- 1\nreturn a\n}\nnext",
                &[1, 2, 3, 4],
            ),
            // `else if` の `{` も語の開きの `{` で、`} else` の後に `if` の開きを残し、最後の `}`
            // で降ろす。
            (
                "f(if (a) {\n1\n} else if (b) {\n2\n} else {\n3\n}\n)\nnext",
                &[1, 2, 3, 4, 5, 6, 8],
            ),
            // `match x {` の中のガード付きの腕。ガードの `if` を積まない。
            (
                "f(match x {\ncase n if n > 0 -> 1\ncase _ -> 0\n}\n)\nnext",
                &[1, 2, 3, 5],
            ),
            // 末尾の `else` の無い `else if` の連なり。`else if` の `{` も語の開きの `{` なので、
            // 最後の `}` で `if` の開きを降ろす。
            (
                "f(if (a) {\n1\n} else if (b) {\n2\n}\n)\nnext",
                &[1, 2, 3, 4, 6],
            ),
        ];
        for (src, expected) in cases {
            assert_newlines(src, expected);
        }
    }

    #[test]
    fn braces_without_a_keyword_block_keep_the_surrounding_delimiters() {
        // 語のブロックを記さない `{`（閉じの無い `{`、関数の本体の `{`）は、括弧の中の改行の扱い
        // を変えない。括弧の中の余分な `}` は、括弧の外の `{` の開きに対応させない。
        // `end function` は関数の中の `{` の開きを降ろす（02-03「Processing flow」の工程 2）。
        let cases: &[(&str, &[usize])] = &[
            ("[\n1 {,\n2\n]\nnext", &[4]),
            (
                "f() {\nreturn 1\nend function\n[\n1 },\n2\n]\nnext",
                &[1, 2, 3, 7],
            ),
            ("g() {\n[\n1 },\n2\n]\n}\nnext", &[1, 5, 6]),
            (
                "(\nf() {\nend function\nlambda(x)\nx }\ny\nend lambda",
                &[4, 5, 6],
            ),
            // `with` の後の改行を読み飛ばした先が資源の束縛なら、節を始めないので `handle` の
            // 開きを降ろす（構文解析器と同じ区別。token::with_starts_clause）。
            (
                "f(handle {\nx\n}\nwith\nr = 1 do\nr\nend with\n)\nnext",
                &[1, 2, 6, 8],
            ),
        ];
        for (src, expected) in cases {
            assert_newlines(src, expected);
        }
    }

    #[test]
    fn braces_inside_a_block_keep_the_enclosing_block_open() {
        // `{` で開いていない語のブロックの中の `}` と、文の始まりで篩でなくなった `{` の閉じの
        // `}` は、外側の `block {` の開きを降ろさない。ブロックの中の文の区切りを残し、
        // `end block` の後の `]` の前の改行は捨てる（02-03「Processing flow」の工程 2）。
        let cases: &[(&str, &[usize])] = &[
            (
                "[\nblock {\nif true then\n1\n}\n2\nend block\n]\nnext",
                &[2, 4, 5, 6, 8],
            ),
            (
                "[\nblock {\nPoint { x: 1\nbind a <- 1 }\n1\n2\nend block\n]\nnext",
                &[2, 3, 4, 5, 6, 8],
            ),
        ];
        for (src, expected) in cases {
            assert_newlines(src, expected);
        }
    }
}
