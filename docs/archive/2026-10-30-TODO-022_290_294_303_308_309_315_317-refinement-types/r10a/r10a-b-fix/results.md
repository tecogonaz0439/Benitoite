# R10a.B-fix の結果

2026-11-09。独立レビュー RV-R10a.B の所見（重大 0・中 4・軽 3・情報 4）への処置である。構文解析の `@proofSteps` の `_` と幅の接尾辞の扱い（設計者の決定、2026-11-09。接尾辞は受けて無視する）、改行判定の篩の `{` の絞り込み、型の別名の `[R: path]` の修正案、重複したゴールデンの整理、コメントの根拠の書き直しを行った。ラムダの結果型と、レビューが取りまとめへ回した計画の修正は、コードを変えずに申し送りにした。

- B_WORK: `f85b33b76e9f60e182a74019af251329050d5e1f`
- ブランチ: `m014/r10a-b-fix`
- 読んだもの: `reviews/RV-R10a.B.md`、AGENTS.md「実装の規約」「テストの運用」、`r10a/detail.md` 第4.0節、`docs/design/01-spec/01-01-lexical.md`「整数リテラル」、`u02/decisions.md` の R6・S8・R10、所見が指すソースとゴールデン。

## 1. 所見ごとの処置

| 所見 | 処置 | 内容 |
|---|---|---|
| 中1 `@proofSteps` の `_` と幅の接尾辞 | 直した | `proof_steps_integer` は `_` の区切りと幅の接尾辞（`s8`〜`u64`）を受け、接尾辞は無視して回数は数字の部分だけで決める（`200000u64`・`1_000s32`・`300u8` を受ける）。接尾辞の型の範囲は確かめない（`300u8` も 300）。0（`0u64` を含む）と十進でない形（`0xffu8`・`0b1010u16`）は断る。`IntArg` の形は変えず、`digits` は接尾辞を除いた数字の部分の字面（`_` を含む）、`span` はリテラル全体。受理のゴールデンに接尾辞の例を足し、拒否の例から接尾辞付きの十進（`200000u64`）を外して `0xffu8` を足した |
| 中2 ラムダの結果型の括弧なしの値引数 | コードを変えない（取りまとめへ） | 設計者の確認待ちであり、修正案を後の段（R60 と別名の展開の段）へ送る。results.md の申し送りに残した |
| 中3 改行判定が型の直後でない `{` にも働く | 直した | `newline.rs` の `refinement_brace_ahead` を、`{` の直前の字句が型を終えうる字句（`UpperIdent`・`KwDie`・`RParen`・`RBracket`）のときだけ開きにする形に絞った。式の位置の `{` の改行と診断を確かめるテストを足した |
| 中4 控えた扱いの申し送り | 一部を直し、他は取りまとめへ | 型の別名の型パラメータの `[R: path]` に、関数と同じ E0222 と `range` の修正案を出すようにした。R4（`File.Read[R, "/tmp/**"]`）の構文解析と、型の直後で同じ行に中身が続く `{` の E0212 の修正案は、計画の修正として取りまとめへ回した |
| 軽1 本番のコメントが計画の文書と決定の記号を引く | 直した | `exprs.rs`・`items.rs`・`types.rs` の本番のコメントから `signatures.md` と決定の記号を外し、今の設計書の節か、なぜそうするかの説明にした。同じファイルのテストのコメントも同じように直した |
| 軽2 `@proofSteps` のゴールデンと単体テストの重複 | 直した | 受理のゴールデンを `refinement-syntax-s10-proof-steps-accepted` の 1 件にまとめ、`refinement-syntax-r6-proof-steps-accepted` と `refinement-proof-steps-accepted` を消した。拒否は `refinement-syntax-r6-proof-steps-rejected-values` に `0` を加え、`refinement-proof-steps-rejected-zero` を消した。`brace_after_bind_annotation_keeps_e0212_hint` から、ゴールデン `c11-braces` と同じ入力の行を外した |
| 軽3 R10 の形の構文の例が無い | 直した | `record Span` の `high: Integer{h \| low <= h}` が `TypeExpr::Refined` として読めることを確かめるテスト `record_field_refinement_is_parsed` を足した |
| 情報1 受理のゴールデンは fmt-check | 変更なし | 構文と整形だけを確かめる今の方式を保つ。`check` への引き上げは、名前解決と型検査が篩を扱う段の完了条件へ送る（レビューのとおり） |
| 情報2 新しい形を後段が黙って捨てる経路 | 変更なし | レビューの確認を覆す経路は今回の変更で作っていない |
| 情報3 入れ子の深さと stack_probe | 変更なし | 深さの数え方と stack_probe は変えていない |
| 情報4 決定との一致 | 変更なし | 中3 の修正のほかは、レビューが確かめた経路を変えていない |

## 2. 中3 の絞り方

`newline.rs` の `resolve_newlines` は、`{` を篩の開きとして積むかの判定を、構文解析器の `types::refinement_ahead` に近づけた。

- 篩は型の直後にだけ書ける。そこで、`{` の直前の出力字句が型を終えうる字句のときだけ開きにする。対象は `UpperIdent`（`Integer`・`List[T]` の名前の型）、`KwDie`（`die` 型）、`RParen`（括弧の型・値引数の適用）、`RBracket`（型引数）である。
- `output.last()` を見るので、改行が残っている場合は直前が `Newline` になり、型の直後でない `{` は開きにならない。改行が読み飛ばされた括弧の中では、直前の型を終える字句が残るため、正しい篩は今までどおり読める。
- 直後の条件（改行・ファイルの終わり・字句の誤り・`}` なら開きにしない）と、閉じの `}` の扱い（`close_refinement_brace`）は変えていない。
- この絞りは字句だけの近似である。`f() {` や `xs[0] {` のように式が `)`・`]` で終わる形は、まだ篩の開きとして扱う。構文解析器は型の直後でだけ篩を読むので、これらの入力の受理は変わらず、改行の読み飛ばしと診断の回復だけが変わりうる。今回のテストが固定するのは、直前がリテラルか小文字の名前になる `if x > 0 {` の形である。
- 絞った規則で読めなくなる正しい篩が無いことは、群 B の受理のゴールデン（`List[T]{...}`・`Option[T]{...}`・`Span{...}` など）、`syntax::` の 137 件、`--test golden`・`--test spec_examples`・`--test random_programs` で確かめた。型引数の後の `]` は群 B のゴールデンが通り、括弧の型と値引数の後の `)` は `refinement_inside_list_and_function_types_is_parsed` に `(Integer){...}` と `Bounded(1){...}` の例を、述語を次の行に置いて足して通した。`]` と `)` は直後の `{` だけでなく、篩の中の改行の読み飛ばしも確かめている。
- 式の位置の `{` の診断は、レビューの例に近い `if x > 0 { bind y <- 1`（`}` は別の行）で E0212 の 2 件だけになり、群 B の前（`{` の直後で改行する形）と同じになった。足したテストは、`bind y <- 1` と `return y` が別の文として AST に残ることも確かめる。絞る前は、改行が捨てられて `bind y <- 1 return y` と同じ行として読まれ、E0201 が余分に出ていた。

## 3. 足した・直したテストとゴールデン

### 3.1 テスト

| 完全名 | 種別 | 内容 |
|---|---|---|
| `syntax::parser::tests::brace_after_expression_keeps_line_breaks` | 新規 | 式の位置の `{` の後の改行が残り、診断が E0212 の 2 件だけになり、`bind` と `return y` が別の文になる |
| `syntax::parser::items::tests::record_field_refinement_is_parsed` | 新規 | record の欄の型で前の欄を参照する篩が `TypeExpr::Refined` として読める |
| `syntax::parser::items::tests::proof_steps_takes_one_positive_decimal_integer` | 変更 | `1`・`1_000`・`200000`・`200000u64`・`1_000s32`・`300u8` を受理し、`digits` には接尾辞を除いた数字の部分（`_` を含む）が入り、`span` はリテラル全体。`0u64`・`0xffu8`・`0b1010u16` は拒否のまま |
| `syntax::parser::types::tests::missing_range_keyword_gets_a_fix` | 変更 | 関数と型の別名の `[R: path|host|endpoint]` に E0222 と `range` の修正案が出て、適用した形が診断なく読める |
| `syntax::parser::types::tests::refinement_inside_list_and_function_types_is_parsed` | 変更 | 括弧の型 `(Integer){...}` と値引数の型 `Bounded(1){...}` の後の篩も読める（型の終わりが `)` の形） |
| `syntax::parser::types::tests::brace_after_bind_annotation_keeps_e0212_hint` | 変更 | ゴールデン `c11-braces` と同じ関数の結果型の行を外し、bind の型注釈の直後だけを見る |

### 3.2 ゴールデン

| ファイル | 処置 | 内容 |
|---|---|---|
| `refinement-syntax-s10-proof-steps-accepted.bnt` | 変更 | `@proofSteps(1)`・`(1_000)`・`(200000)`・`(200000u64)`・`(1_000s32)`・`(300u8)` の 6 つの関数。`fmt-check`・終了 0 |
| `refinement-syntax-r6-proof-steps-rejected-values.bnt` | 変更 | `-1`・`0`・`0x10`・`0xffu8`・`"200000"` の 5 つ。`check`・終了 2、E0201 の 5 行 |
| `refinement-syntax-r6-proof-steps-accepted.bnt` と sidecar | 削除 | 受理の契約は S10 のゴールデンにまとめた |
| `refinement-proof-steps-accepted.bnt` と sidecar | 削除 | 同上。R10a.11 の完了条件が名指ししていたが、受理の境界は S10 のゴールデンが持つ |
| `refinement-proof-steps-rejected-zero.bnt` と sidecar | 削除 | `0` の拒否は `refinement-syntax-r6-proof-steps-rejected-values` が持つ |

受理のゴールデンを S10 の 1 件に残した理由は、`@proofSteps` の属性としての受理を S10 の決定の名前で残せることと、R6 の受理の境界（最小の `1` と `_` を含む `1_000`）を同じファイルの関数として並べられることである。拒否を R6 のファイルに残した理由は、値の形の拒否の契約が R6 の決定そのものであり、`0` をそこへ寄せると拒否のゴールデンが 1 件になるためである。削除した受理の `42` は、`1` と `1_000` と `200000` が同じ契約の境界と代表値を覆うので、独立の契約を失わない。

ゴールデンの `.exit` と `.diag.json` は、フィルタ付きの書き直しで作り、中身を読んでから書き直さずに通した。`0` の診断が `@proofSteps(0)` の `0` を指し、`-1`・`0x10`・`"200000"` の診断がそれぞれの字句を指すことを確認した。

## 4. 途中の検査

すべて作業ディレクトリの根で実行した。`scripts/check.sh --level work` は取りまとめが実行するので、実行していない。

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 成功（`Finished` dev profile、15.67 秒） |
| `cargo test -p benitoite --lib -- --exact syntax::parser::tests::brace_after_expression_keeps_line_breaks` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::items::tests::record_field_refinement_is_parsed` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::items::tests::proof_steps_takes_one_positive_decimal_integer` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::missing_range_keyword_gets_a_fix` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::refinement_inside_list_and_function_types_is_parsed` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::brace_after_bind_annotation_keeps_e0212_hint` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib syntax::` | `137 passed; 0 failed`（2.89 秒） |
| `cargo test -p benitoite --lib cli::tools::formatter` | `32 passed; 0 failed`（0.60 秒） |
| `cargo test -p benitoite --test golden` | `2 passed; 0 failed`（57.71 秒。ケースは全件） |
| `cargo test -p benitoite --test spec_examples` | `7 passed; 0 failed`（3.45 秒） |
| `cargo test -p benitoite --test random_programs` | `7 passed; 0 failed`（47.69 秒） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 成功（警告なし） |
| `cargo fmt --all -- --check` | 成功（差なし。先に `cargo fmt --all` を実行） |
| `git diff f85b33b76e9f60e182a74019af251329050d5e1f -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 5 行。すべてテストの中（`unwrap` 5 行）。本番の新しい `unwrap`・`expect`・数値の `as` は無い |

## 5. test-audit の作成時の関門

問いは SKILL.md の文のまま使う。(1) そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。(2) どんな現実的な退行があれば、そのテストは失敗するのか。(3) 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。(4) 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。

### `syntax::parser::tests::brace_after_expression_keeps_line_breaks`

1. 式の位置の `{` は篩ではなく、その中の改行が文の区切りとして残るという契約を守る。診断と AST の文の並びの両方で観察できる。
2. `refinement_brace_ahead` が直前の字句を見ずに全ての `{` を開きにすると、`bind y <- 1` と `return y` が同じ行として読まれ、E0201 が余分に出て、`then_block` の文が 2 つにならない。このときテストは失敗する。
3. 既存の `diagnostics_and_recovery_for_foreign_forms` は一行の `if x { () }` を見るが、`{` の後に同じ行の中身があり、閉じが別の行にある形を見ていない。`newline` のテストは字句の改行だけを見て、構文解析の E0212 と AST を通していない。
4. 要らない。公開の `parse` と本物の字句解析・改行判定だけを使う。

### `syntax::parser::items::tests::record_field_refinement_is_parsed`

1. record の欄の型でも、前の欄を参照する篩を型として読む契約を守る。AST の欄の型が `TypeExpr::Refined` になり、束縛名・基の型・述語が残ることを観察する。
2. `parse_record_decl` の欄の読み方が `parse_type` を通らなくなる、篩を落として基の型だけにする、束縛名か述語を取り違える、のどれかで失敗する。
3. 既存の `refinement_inside_list_and_function_types_is_parsed` は別名の右辺・List の要素・関数型の引数と結果を見るが、record の欄を見ていない。`aliases_constants_and_record_declarations_build_their_ast` の欄は篩のない型だけである。
4. 要らない。公開の `parse` だけを使う。

### `syntax::parser::items::tests::proof_steps_takes_one_positive_decimal_integer`

1. 正の十進の整数リテラル（`_` の区切りと幅の接尾辞を含む）を受理して数字の部分の字面を `digits` に残し、接尾辞を無視し、接尾辞の型の範囲は確かめない。0（`0u64` を含む）・負の数・十進以外の基数（`0xffu8` を含む）・文字列・欠落・二つ目の引数を拒否し、トップレベル以外の宣言への指定を拒否する契約を守る。
2. `_` を再び断る、幅の接尾辞を拒否する、`digits` に接尾辞を含める、接尾辞の型の範囲を検査する、`0u64` や `0xffu8` を受理する、E0802 の検査を落とす、のどれかで失敗する。
3. ゴールデンは CLI の受理と拒否を見るが、`IntArg` の字面と、拒否の表の全項目を AST の段で見ていない。`IntArg` を読むほかのテストは無い。
4. 要らない。公開の `parse` を使う。

### `syntax::parser::types::tests::missing_range_keyword_gets_a_fix`

1. `[R: path|host|endpoint]` が E0222 になり、`range R: 種類` の修正案が付き、適用した形が関数でも型の別名でも診断なく読める契約を守る。
2. 型の別名を E0425 の修正案なしに戻す、修正案の置き換えの位置か文言を変える、適用した形が別の誤りになる、のどれかで失敗する。
3. `range_parameter_declares_its_kind` は `range` を書いた形を見るが、書き忘れの修正案を見ていない。`missing_range_keyword_gets_a_fix` は関数だけを見ていたので、別名の入口の退行を捕まえられなかった。
4. 要らない。公開の `parse` を使う。

### `syntax::parser::types::tests::refinement_inside_list_and_function_types_is_parsed` の追加の行

1. 括弧の型と値引数の後の `)` で終わる型の後に篩を書き、その中の改行も読み飛ばされる契約を守る。
2. `refinement_brace_ahead` が `RParen` を型の終わりとして扱わないと、篩の中の改行が残って述語が切れ、診断が出る。
3. 既存のこのテストは `]` と `UpperIdent` の後だけを見ており、`)` の後の篩を見ていなかった。
4. 要らない。公開の `parse` を使う。

### ゴールデン `refinement-syntax-s10-proof-steps-accepted`

1. トップレベルの関数に `@proofSteps(1)`・`(1_000)`・`(200000)`・`(200000u64)`・`(1_000s32)`・`(300u8)` を付けた入力が、構文解析と整形の入口を通って受理される契約を守る。接尾辞は無視され、`300u8` も 300 として受ける。
2. 接尾辞を拒否する、接尾辞付きの字面を整形が変える、`_` を断る、のどれかで失敗する。
3. 単体テストは AST を見るが、CLI の `fmt-check` の終了状態と整形の冪等性を見ていない。
4. 要らない。既存の `fmt-check` の方式を使う。

### ゴールデン `refinement-syntax-r6-proof-steps-rejected-values`

1. `@proofSteps(-1)`・`(0)`・`(0x10)`・`(0xffu8)`・`("200000")` が `check` で E0201（終了 2）になり、診断の文言と位置がそれぞれの字句を指す契約を守る。
2. いずれかを受理する、符号か位置を変える、終了状態を変える、のどれかで失敗する。
3. 単体テストは符号と AST を見るが、CLI の診断 JSON の形・位置・終了状態を見ていない。
4. 要らない。既存の `check` の方式を使う。

### `brace_after_bind_annotation_keeps_e0212_hint` の行の削除

関数の結果型の直後の `{` の行は、ゴールデン `c11-braces` が同じ入力で E0212 の位置と修正案を CLI の入口から確かめている。単体テストは bind の型注釈の直後だけを見る。独立した契約を失わない。

## 6. 計画からのずれと申し送り

- **中1 の幅の接尾辞（設計者の決定、2026-11-09）**: 01-01 の十進の整数リテラルに幅の接尾辞（`s8`・`s16`・`s32`・`s64`・`u8`・`u16`・`u32`・`u64`）を一つ付けた形を受ける。接尾辞は無視し、回数は数字の部分だけで決める。接尾辞の型の範囲（`300u8` が `Byte` の範囲外であること）は確かめない。値の上限（u64 に収まるか）は今のとおり後の段で確かめる。`0u64` と十進でない形（`0xffu8` など）は断る。`IntArg` の形は変えず、`digits` は接尾辞を除いた数字の部分の字面（`_` を含む）、`span` はリテラル全体。
- **ゴールデンの名前**: 受理のゴールデンを `refinement-syntax-s10-proof-steps-accepted` に寄せたため、`detail.md` の R10a.11 の完了条件が名指しする `refinement-proof-steps-accepted.bnt` と `...-rejected-zero.bnt` は存在しない。R10a.11・R10a.12 の results.md と `detail.md` の参照は古いままである（過去の results.md は直していない）。取りまとめが計画の参照を直すこと。
- **中2**: ラムダの結果型の括弧なしの値引数は、コードを変えていない。設計者の確認の後、別名の展開の段（R10a.22）で、値引数を宣言した別名を値引数なしで使った誤りに `-> (Bounded(…))` の修正案を添える作業と、01-02 にこの位置の書き方と理由を書く作業（D10）を、R60 か該当の単位へ明記すること。
- **中4 (b)**: 型の直後で同じ行に中身が続く `{` は、今も E0212 になり、修正案が付かない。S1 の決定には反しないが、R10a.09 の手順と candidates.md の S1 が挙げた「同じ行のブロックの `{` に E0212 の修正案を併記するか」は R60 で決めること。
- **中4 (c)**: R4（`File.Read[R, "/tmp/**"]`）の構文解析は、`ScopeArgKind` に名前の要素を足し、範囲の角括弧の入口を要素の種類で選ぶ変更が要る。`detail.md` の R10a.15 の「触るファイル」に `src/syntax/ast.rs`・`src/syntax/parser/types.rs`・`src/syntax/parser/scope.rs` を足し、完了条件に R4 の構文のテストかゴールデンを足すこと。
- **情報1**: 受理のゴールデンを `fmt-check` から `check` へ上げる作業は、名前解決と型検査が篩・値引数・範囲パラメータ・整数の属性を扱う段（R10a.13 以降と R10a.21）の完了条件に残すこと。
- **情報2**: 範囲パラメータを data・record・implement・メソッドに書いた入力を利用者向けの誤りにする作業は、R10a.15 の対象に implement とメソッドの型パラメータも含めること。
- **情報3**: `stages_fit_the_measured_stack_through_refined_types` は、check の段が篩を扱った後に送る判断のままである。
- **設計書**: 01-02 の属性・値引数・範囲パラメータ・篩の文法、01-06 の型の記述は D10 で反映する。今回のコメントの書き直しで、設計書にまだ節が無い内容は「なぜそうするか」だけを書いた。
- **触らなかったもの**: レビューの記録、`detail.md`、`signatures.md`、設計書、`r10a.11`・`r10a.12` の results.md は直していない。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base f85b33b76e9f60e182a74019af251329050d5e1f --test golden --test spec_examples --test random_programs --test fmt_command`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 選んだ単位 | fmt・lint_default・lib_default・tests_related（golden・spec_examples・random_programs・fmt_command）・source_rules・skill_generated・spec_tally |
| 終了状態 | 0（selected checks passed）。lib 1,420 件成功・22 件 ignored。統合テストは 23・2・7・7 件成功 |
| 外側の時間・最大常駐量 | 206.57 秒・1,880,129,536 バイト |
| ヒープの検査 | 対象外。構文解析器とゴールデンだけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめ: 中2 と中1 の接尾辞は設計者が決めた（plan「計画の変更と取りまとめへの確認点」の 2026-11-09 の群 B の項）。中4 は detail.md の R10a.11・R10a.15 の行と 2.2 節の R60 の行を直した。

取りまとめの訂正（処置の確認 RV-R10a.B の軽）: 第6節の「中4 (b)」の「今も E0212 になり」は誤りで、型の直後で同じ行に中身が続く `{` は E0201 になり、E0212 の修正案は付かない（R10a.09 の results.md のとおり）。R4 の構文解析に要る箇所は `syntax/parser/scope.rs` でなく `syntax/ast.rs` の `ScopeArgKind` と `syntax/parser/types.rs` の分岐であり、detail.md の R10a.15 の行を直した。
