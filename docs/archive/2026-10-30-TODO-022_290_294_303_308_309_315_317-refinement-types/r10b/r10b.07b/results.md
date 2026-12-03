# R10b.07b 篩型を結果型に書いたラムダの構文解析 — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.07b`、基準 B_WORK は
`c12cf751e4b4f9e57c264c913e208102aa026cb0`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git diff`・`git status` は読むだけに使った。

## 1. 読んだもの

- `r10b/units.md` の冒頭と R10b.07b の節、`r10b/detail.md` 第4.0節（依頼文に写された
  共通の指示）、`r10b/signatures.md` のうち型と構文解析に関わる箇所（この単位で署名は
  変えていない）。
- `src/syntax/lambda_bounds.rs` の `Cursor::ty`・`Bounds::new`・`delimiter_pairs`、
  `src/syntax/token.rs` の `TokenKind`・`TokenValue`・`outside_strings`、
  `src/syntax/parser/types.rs` の `refinement_ahead`・`with_refinement`・
  `parse_refinement`、`src/syntax/parser/exprs.rs` の `parse_lambda`・
  `parse_short_body`、`src/syntax/parser/mod.rs` の既存のラムダの分類の試験。
- `docs/design/01-spec/01-02-syntax.md` の「ラムダ」「ブロックと文」、
  `docs/design/02-impl/02-03-frontend.md` の「ラムダの境界走査」「型の解析」。
  篩型の表層の構文そのものは、この時点の `docs/design/01-spec/` に独立の節が無く、
  構文解析器の `parse_refinement` と `01-12-core-calculus.md` の `Ty.refined` を
  突き合わせて読んだ。
- 既存の構文解析の試験（`short_lambdas_preserve_boundaries_and_explicit_endings`・
  `refinement_after_named_type_is_parsed`・`multiline_refinement_is_parsed`）と
  ゴールデンの `c11-braces`・`refinement-syntax-s1-brace-accepted`。
- AGENTS.md「実装の規約」「テストの運用」、スキル `test-audit`。

## 2. 変えたファイル

`git diff c12cf751e4b4f9e57c264c913e208102aa026cb0 --numstat -- crates/benitoite/src`:

```text
47	1	crates/benitoite/src/syntax/lambda_bounds.rs
107	0	crates/benitoite/src/syntax/parser/mod.rs
```

| ファイル | 変えたこと |
|---|---|
| `src/syntax/lambda_bounds.rs` | `Cursor::symbol` と `Cursor::refinement` を足した。`Cursor::ty` が、名前・型引数・括弧の型の直後の篩 `{ 束縛 \| 述語 }` を、入れ子の波括弧を数えて読み飛ばす。補間を含む文字列は既存の `delimiter_pairs` の対応で `StrEnd` の次まで飛ばす。閉じの `}` が無い形は見出しを分類せず、通常の構文診断に委ねる。 |
| `src/syntax/parser/mod.rs` | 試験 `lambda_result_refinement_on_next_line_parses` と、その比較の補助 `type_shape`・`block_shape` を足した。 |

署名（引数・戻り値・欄・構成子）は変えていない。ゴールデンと `r10b/sweep/` は
変えていない（第8節の 2・3）。

## 3. 実装した形

- `refinement` は、今の位置が記号 `{` のときだけ始まる。`TokenValue::Symbol` の `{` を
  数え、`}` で一段戻す。深さが 0 に戻った位置の次を型の終わりとする。`}` が先に来る
  形と、ファイル末まで閉じない形は `false` を返す。
- 文字列は `StrStart` を見たときに `pairs` の対応で `StrEnd` の次まで位置を進める。
  文字列の本文と補間の中の波括弧を、外側の篩の入れ子として数えない。`delimiter_pairs`
  自体は変えていない。
- `Cursor::ty` は、`(型)` の括弧の後と、名前（`A.B` を含む）と任意の型引数の後で
  `refinement` を呼ぶ。関数型の戻り値は今までどおりループで読み、各段の戻り値の型で
  篩を読み飛ばす。`uses` の読み取りはその後で今までどおり行う。
- 篩を持たない型、`-> (Integer{…})`、`-> List[Integer{…}]` は、篩を読む位置が増えて
  いないか、既存の括弧・型引数の飛ばし方だけで読めるため、分類は変わらない。

## 4. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力をそのまま写す。

### 4.1 `syntax::parser::tests::lambda_result_refinement_on_next_line_parses`

```text
$ cargo test -p benitoite --lib -- --exact syntax::parser::tests::lambda_result_refinement_on_next_line_parses
test syntax::parser::tests::lambda_result_refinement_on_next_line_parses ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1814 filtered out; finished in 0.01s
```

表の行（すべて `function f() -> Unit` の本体の先頭のラムダ。本体は `bind y <- n` と
`return y` の二文、または短い形の一文）:

| 行 | 結果型 | 本体の始まり | 期待した分類 | 結果 |
|---|---|---|---|---|
| 1 | `Integer{v \| v < n}`（篩をそのまま） | 次の行 | `Explicit`、本体 2 文 | ok |
| 2 | `(Integer{v \| v < n})`（括弧付き） | 次の行 | `Explicit`、本体 2 文。行 1 と同じ型・本体の形 | ok |
| 3 | `List[Integer{v \| v < n}]` | 次の行 | `Explicit`、本体 2 文（もとから通る形） | ok |
| 4 | `Integer`（篩なし） | 次の行 | `Explicit`、本体 2 文（もとから通る形） | ok |
| 5 | `Integer{v \| g(f: lambda(w: Integer{u \| u < v}) return w end lambda, s: "${v}")}`（入れ子の波括弧と補間を含む文字列） | 次の行 | `Explicit`、本体 2 文 | ok |
| 6 | `Integer{v \| v < n}` | 同じ行（`return n`） | `Omitted`、本体 1 文（短い本体を長く読まない） | ok |
| 7 | `Integer` | 同じ行（`return n`） | `Omitted`、本体 1 文（もとから通る形） | ok |

行 1 と行 2 は、位置とノード番号を除いた次の正規化した形でも一致することを確かめた
（`type_shape` と `block_shape`。比較の値を一度だけ `println!` で出して確かめ、直後に
その出力を消した）:

```text
plain=Integer[] where v | (Lt v n)
paren=Integer[] where v | (Lt v n)
body=["bind n", "(return y)"]
```

行 5 は、外側の篩の中の内側の `Integer{u | u < v}` の `{`・`}` を数え、述語の文字列
`"${v}"` を飛ばさないと、本体が 1 文の `Omitted` になる。行 5 が `Explicit` で 2 文に
なることが、入れ子と文字列の読み飛ばしの確認である。

### 4.2 `cargo test -p benitoite --test golden`

```text
$ cargo test -p benitoite --test golden
test golden_suite ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 64.93s
```

### 4.3 `cargo test -p benitoite --test spec_examples`

```text
$ cargo test -p benitoite --test spec_examples
test spec_and_appendix_examples_are_readable ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.74s
```

### 4.4 直す前のコードで退行テストが失敗すること

`Cursor::symbol` を一時的に常に `false` にして篩の読み飛ばしを止め（ほかの補助は
そのまま使い、未使用の警告を出さない形にした）、4.1 の試験を実行した。行 1 で意図した
理由の失敗になった:

```text
lambda() -> Integer{v | v < n}
  bind y <- n
  return y
end lambda: [Diagnostic { kind: Check, severity: Error, code: Some(E0201), message: "expected an expression, found a newline", ... }]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1814 filtered out; finished in 0.00s
```

直後に `Cursor::symbol` を元へ戻し、4.1 が通ることを確かめ直した。

## 5. 途中の検査

units.md R10b.07b の「途中の検査」:

```text
$ cargo test -p benitoite --lib syntax::
test result: ok. 140 passed; 0 failed; 0 ignored; 0 measured; 1675 filtered out; finished in 2.92s
```

## 6. test-audit の作成時の関門の四つの問い

SKILL.md の文のままの問いに答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - 構文解析の公開の結果（`ParseOutput` の AST と診断）で、ラムダの結果型が篩型で
     本体が次の行から始まるときに、明示の終端付きのラムダとして本体を保つことを守る。
     結果型が `(Integer{…})` の形と同じ型・本体の形になること、`List[Integer{…}]` と
     篩の無い型の分類を変えないこと、同じ行に始まる短い本体を長い本体と読まないことを、
     同じ表の行で確かめる。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   - `Cursor::ty` が結果型の篩を読み飛ばさない、または波括弧の対応を誤って内側の `}` で
     止まる。4.4 のとおり、読み飛ばしを止めると行 1 が E0201 で失敗する。行 5 は内側の
     `}` で止まる退行を捕まえる。
   - `Cursor::ty` が短い本体の位置まで型として読み進める。行 6・7 が `Omitted` で
     1 文になることを確かめる。
   - `StrStart` の飛ばし方を壊し、補間の中の `}` を外側の篩の閉じと数える。行 5 の
     位置がずれ、`Explicit` で 2 文にならない。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界
   （下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、
   その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを
   足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の
   処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   - 既存の `short_lambdas_preserve_boundaries_and_explicit_endings` は、結果型に篩を
     持たないラムダと短い本体だけを見る。`refinement_after_named_type_is_parsed`・
     `refinement_inside_list_and_function_types_is_parsed`・`multiline_refinement_is_parsed`
     は型の別名と関数の型の位置で篩を読み、ラムダの見出しの分類を見ない。
   - ラムダの見出しの分類は `lambda_bounds` の非公開の走査であり、観察できる境界は
     構文解析の公開の結果である。そのため、持ち主の境界で一つの表の試験にした。
     分類の内側の関数を直接呼ぶ試験は足していない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、
   注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   - 要しない。試験は既存の `user`・`body`・`function`・`shape` と、この試験の
     モジュールの中の `type_shape`・`block_shape` だけを使う。本番のコードに試験用の
     公開・フラグ・引数を足していない。

この試験は Lean の規則を行にした表ではない（構文解析の分類の表である）ため、共通の
指示の 6 の「受理の行を足したら拒否の行を足す」は当たらない。受理・拒否の判定は
変えていない。

## 7. 共通の指示の 9 の grep

`git diff c12cf751e4b4f9e57c264c913e208102aa026cb0 -- crates/benitoite/src` に対する
`grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'`
の出力:

```text
+            let Stmt::Expr(Expr::Lambda(lambda)) = &function(&out).body.as_ref().unwrap().stmts[0]
+            type_shape(lambdas[0].ret.as_ref().unwrap()),
+            type_shape(lambdas[1].ret.as_ref().unwrap())
+            let Stmt::Expr(Expr::Lambda(lambda)) = &function(&out).body.as_ref().unwrap().stmts[0]
```

四行とも `src/syntax/parser/mod.rs` の `#[cfg(test)] mod tests` の中の `Option::unwrap`
である。テストのモジュールでは `clippy::unwrap_used`・`clippy::expect_used` などを許す
（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。試験のモジュールの外の
`unwrap()`・`expect()` は足していない。数値の `as` と `equal(` も足していない。

## 8. 計画からのずれと申し送り

1. **試験の場所。** 分類の走査は `lambda_bounds` の非公開の関数だが、観察できる契約は
   構文解析の公開の結果なので、`src/syntax/parser/mod.rs` の既存のラムダの試験の隣に
   置いた。完全名は `syntax::parser::tests::lambda_result_refinement_on_next_line_parses`
   である。units.md の「`src/syntax/` の該当する `tests`」に当たる。
2. **ゴールデンを足していない。** 単位の「必要ならゴールデン」に当たる差が無く、
   既存の `golden` と `spec_examples` が通ることを確かめた。新しいゴールデンを足すと、
   同じ契約を二つの境界で重ねて確かめることになる（test-audit の作成時の関門 3）。
3. **反例の台本を変えていない。** 受理・拒否・診断の符号を変える単位ではなく、
   `r10b/sweep/expected.tsv` の該当する形（`c16`・`e07` など）はすべて同じ行の短い本体で
   ある。台本の実行は取りまとめが行う。
4. **誤った `{` の扱い。** `Bounds` は改行の字句を落としてから走査するため、構文解析器の
   `refinement_ahead` が「篩ではない」とする `{`（直後が改行、または `{}`）も、対応する
   `}` があれば篩として読み飛ばしうる。有効な短い本体は `{` で始まらないので受理は
   広げない。誤ったブロック形 `lambda() -> Integer { … }` は、直した版でも E0212 で
   拒否することを手元で確かめた（直す前より後続の「`function` が閉じない」の重なりが
   一つ減った）。ラムダの結果型の直後の誤ったブロック形の専用のゴールデンは無い。
5. **署名を変えていない。** `Cursor` は非公開の補助で、`Bounds` と `Cursor::ty` の
   呼び出し側（`parser/mod.rs`）の形は変えていない。
6. **作業末の work は実行していない。** 依頼の補足のとおり、`scripts/check.sh --level work`
   は取りまとめが行う。ここでは `cargo build`・`clippy`・`fmt` と 4.1〜4.3・5 の
   局所の検査だけを実行した。
7. **時間。** 見込みは 30〜45 分だった。外側の時間は測っていない。見込みの上端の
   2 倍を超えたという自覚はない。

## 9. 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.81s

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.35s

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

作業の途中で `cargo fmt --all` を一度実行し（試験の `assert_eq!` の折り返しの差）、
その後の編集の後に `--check` で差分なしを確かめた。

## 取りまとめの確かめ（2026-11-14）

- 差分を読んだ。本番の変更は `syntax/lambda_bounds.rs` の先読みだけで、`syntax/parser/mod.rs` は試験のモジュールに表の試験を足しただけである。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base c12cf751e4b4f9e57c264c913e208102aa026cb0 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs --test spec_examples`（構文を変えたので `spec_examples` を足した）。終了 0、外側の時間 318 秒（ビルドと台本を含む）、lib 1,783 件（ignored 32）。`--only` なしの dry-run の自動の選択は固定集合に含まれていた。
