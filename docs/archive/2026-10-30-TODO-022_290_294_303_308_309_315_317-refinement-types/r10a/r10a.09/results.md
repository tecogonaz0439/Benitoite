# R10a.09 の結果

2026-11-09。構文解析器が型の直後の `{` を篩として読み、`TypeExpr::Refined(RefinedType { id, span, base, binder, pred })` を作るようにした。束縛名か `|` の欠けた形は既存の構文の誤りで断り、型注釈の後のブロックの `{` は篩として読まずに既存の E0212 の経路へ戻す。formatter が篩の型式を元の字面の形で出すことをテストで確かめた。

## 1. 基準と変えたファイル

- B_WORK: `22e9ca112797747744c0e7c99d1946b2cf73195b`
- ブランチ: `m014/r10a.09`
- 変えたファイル: 4。ほかにこの `results.md` を新規に作った。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/syntax/parser/types.rs` | `parse_type_in` の後で篩を読む `with_refinement`・`refinement_ahead`・`parse_refinement`・`recover_refinement` と、`mod tests` の 4 テスト |
| `crates/benitoite/src/syntax/parser/mod.rs` | `BadSymbol` の字面を読む補助 `symbol_at`（今の位置から `offset` 個先の記号を見る） |
| `crates/benitoite/src/syntax/parser/text.rs` | 期待する区切りの呼び名 `VERTICAL_BAR`・`RBRACE` |
| `crates/benitoite/src/cli/tools/formatter/tests.rs` | 篩の型式を整形する 1 テスト |

`git diff 22e9ca112797747744c0e7c99d1946b2cf73195b --stat` は 4 ファイル・326 行の追加・7 行の削除である。

## 2. 篩を読む位置と読み方

### 2.1 位置

`parse_type_in` が型の始まりの字句（`start`）を控え、名前の型・括弧の型・関数型のいずれかを読んだ後に `with_refinement` を呼ぶ。型を書ける位置（引数・結果・`bind` の注釈・型引数・`const`・別名の右辺・data の構成子・record の欄）はすべてこの関数を通るので、どの位置でも同じ規則で篩を読む。

関数型に篩を付ける形は、u02 の決定と candidates.md の S5 が「篩は型であり、型を書ける位置のどこにも書ける」とするので、構文として禁じない。`function(...) -> T{f | p}` の `{` は、戻り値の型を読む再帰が先に受け取るため `T` の篩になる。関数型そのものに付けるには `(function(...) -> T){f | p}` と括弧で囲む（括弧の型の後に読む）。

### 2.2 篩の始まりの判別（E0212 を先に残す）

`refinement_ahead` は字句を読まずに、`{` の直後が NEWLINE・ファイルの終わり・字句の誤り・`}` のいずれかなら篩ではないと決める。それ以外は、束縛名の欠落を含めて篩の形として読む。ブロックを開こうとした `{` は普通 `{` の直後が改行か `}` なので、既存の E0212 の経路に残る。

### 2.3 読む順

1. `{`（`BadSymbol`）を読み、`p.reported_symbols` に入れて記号の汎用の診断を抑える。
2. 束縛名を `expect_name(LowerIdent)` で読む。
3. `|`（`BadSymbol`）を読み、同じく汎用の診断を抑える。
4. 述語を `exprs::parse_expr` で読む。これは `or` を含む式の水準（`OrExpr` に当たる）で、既存の式の構文解析をそのまま使う。
5. `}`（`BadSymbol`）を読み、`p.reported_symbols` に入れる。
6. `TypeExpr::Refined(RefinedType { id: p.node_id(), span: p.span_from(start), base, binder, pred })` を作る。`span` は基の最初の字句から `}` までである。

### 2.4 読めないとき

篩として読み始めた後に誤りを見つけたら、`recover_refinement` で閉じの `}` まで（改行・ファイルの終わりまでに限る）を読み飛ばし、篩の記号を `p.reported_symbols` に入れる。一つの誤りから `}` や `|` の記号の診断（E0212・E0105）が重ならないようにするためである。読み飛ばした後は `Err(Fail)` を返し、外側の誤りからの回復に任せる。篩を捨てて基の型として受理する経路は無い。

## 3. 束縛名の無い形の符号と理由

符号は **E0201**（`expected {expected}, found {found}`）にした。

- `Integer{0 < x}` は `expected a lowercase name, found an integer literal`
- `Integer{x > 0}` は `` expected `|`, found `>` ``

理由: E0201 は `Parser::unexpected` と `Parser::expect` が「その位置に要るもの」と「実際にあったもの」を示すために既に使う構文の誤りの符号であり、欠けている束縛名か `|` をそのまま名指しできる。新しい符号を足す必要は無い。`Integer{0 < x}` は束縛名の位置で、`Integer{x > 0}` は `|` の位置で同じ符号になり、どちらも基の型を AST に残さない。

`Integer{x}` のように `|` の代わりに `}` が来る形は、`unexpected` が `BadSymbol` の `}` を記号の誤り（E0212）として報告する。これも構文の誤りであり、束縛名の無い形を受理しない。

## 4. E0212 を保った方法

`refinement_ahead` が偽のときは `{` を読まずにそのまま返す。後を読む構文（関数の本体、`bind` の `<-`、別名の改行など）が今までどおり `{` を受け取り、`foreign::report_unclaimed` が E0212 と `open` の修正案を出す。篩として読んだ後だけ `recover_refinement` が `}` を抑えるので、E0212 の経路には影響しない。

確かめた入力:

- `function f() -> Unit {\n}`（既存の `diag/render/help_tests.rs` にある形）: `{` に E0212 と `open` の修正案。
- `function f() -> Unit\n bind x: Integer {\n ()\nend function`: `bind` の注釈の後の `{` に同じ E0212 と修正案。
- ゴールデン `crates/benitoite/testdata/syntax/c11-braces.bnt` と `brace_next_line.bnt`（どちらも `{` の直後が改行）: `cargo test -p benitoite --test golden` が通る。

同じ行に中身が続くブロックの `{`（`function f() -> Unit { () }` など）は、篩の形として読むため E0201 になる。E0212 の修正案は付かない。S1 が想定した「ブロックを篩の構文の誤りとして報告しうる」場合であり、R60 で E0212 の修正案を併記するかを決める（第 9 節）。

## 5. 入れ子の深さの数え方

- 基の型は今までどおり `parse_type_in` の `enter(depth)` と、型引数・括弧・関数型の既存の `child`・`nth_child` で数える。
- 篩を付けた分を `parse_refinement` の `p.enter(child(depth))` で一段として数える。
- 述語の式は篩の子として `exprs::parse_expr(p, child(depth))` で読む。
- 型引数の中や関数型の引数・結果の中の篩は、外側の型が既に `child`・`nth_child` で数えた深さの `parse_type_in` から始まるので、その位置の一段として数えられる。

基は篩の有無が分かる前に外側の深さで読み終えているため、基の内部の子は最終的な AST より一段浅く数える。篩を付けるたびに一段を `enter` で数えるので、篩の連なりで上限を越えることはない。上限の内側で最も深い形がどれだけのスタックを要するかは、R10a.12 の `stack_probe` の形 `refined-type`・`refinement-predicate` で測る。

## 6. テストと test-audit の作成時の関門

テストを置いた場所と完全名:

- `crates/benitoite/src/syntax/parser/types.rs` の既存の `mod tests`（`syntax::parser::types::tests::…`）に 4 件。
- `crates/benitoite/src/cli/tools/formatter/tests.rs`（`cli::tools::formatter::tests::…`）に 1 件。既存の `check(name, input, expected)` の形に合わせ、整形の結果と冪等性を確かめる。

問いの文は detail.md の 4.0 のとおりに写す。

### 6.1 `syntax::parser::types::tests::refinement_after_named_type_is_parsed`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   別名の右辺の `Integer{x | 0 < x}` と `List[T]{xs | 0 < List.length(xs)}` が `TypeExpr::Refined` になり、基・束縛名・述語・span が字面に対応すること。述語が `or` を含む式の水準で読まれること（`Boolean{b | b = true or b = false}`）。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
   名前の型の後に篩を付けない、基と述語を取り違える、span を基の前や `}` の前で終える、述語を比較の水準で切り落として `or` を読まない、束縛名を述語の変数と取り違える、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
   既存の型式のテストは名前付きの関数型の引数名だけを確かめ、篩の型式を一度も作らない。`TypeExpr::Refined` の腕は R10a.08 で足したが、構文解析器が作る前なのでテストが無い。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。
   要さない。公開の `parse_source` と既存の AST だけを使う。

### 6.2 `syntax::parser::types::tests::refinement_inside_list_and_function_types_is_parsed`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   型引数の中（`List[Integer{x | 0 <= x}]`）と、関数型の引数・結果（`function(arg: Integer{x | 0 < x}) -> Integer{y | y < 10}`）の篩が、それぞれの位置の型として読まれ、外側の型に付かないこと。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
   篩を名前の型の直後だけに読み、括弧や関数型の位置で読まない。`{` を外側の型（`List` や関数型）の篩として読む。引数名と束縛名を取り違える。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
   6.1 は別名の右辺の最上位の篩だけを確かめ、並びの要素・関数型の引数・結果を通る経路を確かめない。これらの位置は `comma_list`・`parse_fn` の別の深さと回復を通る。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。
   要さない。

### 6.3 `syntax::parser::types::tests::brace_after_bind_annotation_keeps_e0212_hint`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   型の直後の `{` がブロックの形（直後が改行か `}`）のとき、構文解析器がそれを篩として読まず、`{` の位置に E0212 と `open` の修正案を出すこと。既存の関数の戻り値の形と `bind` の注釈の形の両方。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
   型の直後の `{` をすべて篩として読み、`function f() -> Unit {` を E0201 にする。E0212 の修正案を落とす。篩の判別で字句を先に読んでしまい、E0212 の位置が `{` でなくなる。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
   ゴールデンの `c11-braces.bnt`・`brace_next_line.bnt` は関数の戻り値の形を全体のパイプラインで確かめるが、`bind` の注釈の形を覆わない。この単位の変更は構文解析器の判別なので、変更した境界でも確かめる。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。
   要さない。

### 6.4 `syntax::parser::types::tests::refinement_without_binder_is_a_syntax_error`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   束縛名か `|` の欠けた篩が E0201 の構文の誤りになり、基の型として受理されないこと。誤りの後の宣言が読み続けられること。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
   篩として読むかを決めた後に誤りで基へ戻し、`{...}` を捨てて `Integer` として受理する。E0201 の代わりに別の理由（E0212・E0105）だけで失敗する。誤りからの回復で後続の宣言を失う。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
   既存の E0212 のテストは `{` の直後が改行か `}` の形だけで、束縛名のある篩を読む経路を通らない。束縛名を必須にすることは、この単位で初めて構文解析器の契約になる。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。
   要さない。

### 6.5 `cli::tools::formatter::tests::refined_types_keep_the_brackets_and_the_binder`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   名前の型・型引数の中・関数型の中の篩を、`基{` と `述語}` を密着させ、`|` の前後に空白を置く形で出し、整形し直しても変わらないこと。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
   formatter の `Refined` の腕が `{`・`}`・束縛名・述語のどれかを落とす、`基 {` のように離す、述語を式として整形しない。構文解析器の変更で整形が入力を受け付けなくなる。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
   既存の formatter のテストは篩の型式を一度も整形しない。R10a.08 は腕を足したが、篩を読む入力が無いためテストを足していない。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。
   要さない。既存の `format_source` と `check` だけを使う。

## 7. 途中の検査

すべてリポジトリの根で実行した。作業末の `scripts/check.sh --level work` は取りまとめが実行するので、ここでは実行していない。

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::refinement_after_named_type_is_parsed` | 0 | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::refinement_inside_list_and_function_types_is_parsed` | 0 | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::brace_after_bind_annotation_keeps_e0212_hint` | 0 | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::refinement_without_binder_is_a_syntax_error` | 0 | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact cli::tools::formatter::tests::refined_types_keep_the_brackets_and_the_binder` | 0 | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib syntax::` | 0 | `test result: ok. 129 passed; 0 failed; 0 ignored`（R10a.08 の記録では 125 件。足した 4 件を含む） |
| `cargo test -p benitoite --lib cli::tools::formatter` | 0 | `test result: ok. 32 passed; 0 failed; 0 ignored`（足した 1 件を含む） |
| `cargo test -p benitoite --test spec_examples` | 0 | `test result: ok. 7 passed; 0 failed; 0 ignored` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし |
| `cargo fmt --all -- --check` | 0 | 差分なし |
| `git diff 22e9ca112797747744c0e7c99d1946b2cf73195b -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 1 | 0 行（`grep` が一致なしで終了 1） |
| （追加）`cargo test -p benitoite --lib` | 0 | `test result: ok. 1412 passed; 0 failed; 22 ignored`（110.90 秒） |
| （追加）`cargo test -p benitoite --test golden` | 0 | `test result: ok. 2 passed; 0 failed`（85.98 秒） |

## 8. 計画からのずれ

1. **関数型の中の篩のテストの入力を変えた。** 依頼の例 `(Integer{x | 0 < x}) -> Integer{y | y < 10}` は、この言語の関数型が `function` で始まり引数名を必ず書く（E0257）ため、そのままでは型として読めない。テストは `function(arg: Integer{x | 0 < x}) -> Integer{y | y < 10}` にした。確かめる契約（関数型の引数と結果の中の篩）は変えていない。
2. **関数型に篩を付ける形を禁じなかった。** u02 の決定と candidates.md の S5 が「篩は型であり、型を書ける位置のどこにも書ける」とするので、構文として禁じる根拠が無いと判断した。2.1 のとおり、関数型そのものの篩は括弧で囲んだ形で読める。
3. **篩として読み始めた後の誤りからの回復を足した。** 依頼には無いが、`recover_refinement` を置かないと、`Integer{0 < x}` の E0201 に加えて `}` の E0212 が重なり、一つの誤りから派生した診断になる（02-03「誤りからの回復」）。`types.rs` の中だけで閉じている。
4. **`mod.rs` に `symbol_at` を足した。** `{` の直後の `}` を字句として読まずに見るためである。依頼が許す「`BadSymbol` の字面を見る補助だけ」に当たる。
5. **最初のテストに `or` の述語を足した。** S3 の「`OrExpr` に当たる、`or` を含む式の水準」を、同じ契約の表の行として確かめる。
6. **複数行の篩はまだ読めない。** `{`・`|`・`}` は字句として受け付けない記号なので、改行の判定はこれらを括弧として扱わない。`{` の直後や `|` の後の改行は NEWLINE のまま残り、述語の式がそこで止まる。u02 の candidates.md の S5 も改行の扱いを案として残しているので、この単位では扱わない。

## 9. 申し送り

- **R10a.10 へ**: 値引数の適用は `parse_named` の中で型引数の後に読む。篩の判別は `parse_type_in` が `parse_named` の戻りを受けた後なので、値引数の適用を足しても `NamedType` の後に `{` が来る形はそのまま篩になる。値引数の丸括弧の後で `{` を篩として読む順序を保つこと。
- **R10a.11 へ**: `@proofSteps` と範囲パラメータは `types.rs` の別の入口（`parse_type_params`・`items.rs`）であり、この単位の篩の判別とは干渉しない。範囲の角括弧の要素に大文字の名前を受けるとき、`parse_type_in` を通る型の篩の扱いを変えないこと。
- **R10a.12 へ**: `stack_probe` の形 `refined-type`・`refinement-predicate` を足すとき、第 5 節の数え方（基は外側の深さ、篩の段と述語は `child`）に合わせる。複数行の篩の受理は、改行の判定（`syntax/newline.rs`）を変える別の作業になる。
- **R60 へ**: 同じ行に中身が続くブロックの `{`（`function f() -> Unit { () }`）は、この単位では E0201 になる。E0212 の修正案をそこでも出すかは、S1 の「篩として読めない場合に E0212 の修正案を併記する」の判断として R60 で決める。
- **R10a.13 以降へ**: 篩の型式は名前解決でまだ処理系の不具合として断られる（`resolve/walk.rs` の `ty_in_list`）。構文解析器が作るようになったので、名前解決の腕を置き換える作業でこの経路が実際に届く。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 22e9ca112797747744c0e7c99d1946b2cf73195b --test golden --test spec_examples --test fmt_command --test random_programs`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 選んだ単位 | fmt・lint_default・lib_default・tests_related（golden・spec_examples・fmt_command・random_programs）・source_rules・skill_generated・spec_tally |
| 終了状態 | 0（selected checks passed）。lib 1,412 件成功・22 件 ignored。統合テストは 23・2・7・7 件成功 |
| 外側の時間・最大常駐量 | 208.99 秒・1,888,419,840 バイト |
| ヒープの検査 | 対象外。構文解析器と formatter のテストだけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめの判断: 型の直後で同じ行に中身が続く `{`（C 風の波括弧のブロック）が E0212 の修正案でなく E0201 になる点は、もともと誤りの入力で、受理は変わらない。E0212 のよくある形（`{` の後で改行する形）はゴールデンで保たれている。診断の改善は R60 への申し送りとする。複数行の篩が読めない点は R10a.12 で扱う。
