# R10a 群 F の段末レビューの処置

## 1. 基準と変えたファイル

- 基準のコミット: `3245c086f8f171f0ccd9a622a16c3c3e37c1df0c`
- 主な変更: `src/ir/desugar/exprs.rs`・`decls.rs`・`tests.rs`、`src/types/signature.rs`・`types/mod.rs`、`src/ir/check.rs`、`src/typeck/tests/refinement.rs`、`tests/desugar_export/exchange.rs`・`desugar_export.rs`。
- R10a.30・R10a.31 の results に注を足した。

## 2. F-1 関数の参照の型

- 名前の型を、宣言のスキームに範囲の列を先に当て、その後に型引数を代入する順で作るようにした。呼び出し元の範囲変数は型引数の側に残る。
- 反例の `id(x: p)` は `run` で `1`、終了 0。`both(p: r, x: r)` はコア IR の検査を通り、`r` の型が `PathIn[var(0)]` のままであることを `range_and_type_arguments_preserve_caller_range` で確かめた。
- `List.map` の形は、同じ順の具体化で直ることをコードで確かめたが、個別のゴールデンは足していない。

## 3. F-2 篩の消去

- 脱糖が IR に書く型（局所、定義のスキーム、値、型引数、型引数の Ty）に `Ty::erase_refinements` を当てた。型検査の `TypeckOutput` は変えない。
- `tester_result_binding_erases_refinements` と `refined_parameter_definition_passes_core_check` で、判定の関数の結果の束縛と、呼ばれない篩型の引数の定義がコア IR の検査を通ることを確かめた。
- 篩を持つ値を作る呼び出しは型検査が E0473 で断るので、受理は広がらない。

## 4. F-3 入れ子の範囲

- `RangeSignature::instantiate_indices_user` を足し、利用者の関数では標準署名の最上位の制限を当てず、`Ty::instantiate_indices` で全ての位置を具体化するようにした。標準署名は今の制限を保つ。
- `nested_user_range_signature_passes_core_check` で `List[Scope.PathIn[R]]` と関数型の引数を確かめた。

## 5. F-4 部分適用・パイプ

- 範囲が実引数から決まる部分適用・パイプは受理される。`user_range_partial_and_pipe_are_accepted_when_ranges_are_determined` で `size(p: p, k: _)` と `p |> size(k: 7)` の受理、`uses` を欠いた形の E0501 を確かめた。
- 受理に変わったのは、範囲の呼び出しを待つ `user_ranges` の変更（R10a.29a の B1 と見られる）による。

## 6. F-5 record の欄の篩

- 書き出しの止めを `TypeckOutput.record_refinements` の `Pred::True` 以外を見る形に直した。`export_rejects_refined_record_field` で止まることを確かめた。
- R10a.30 の「型検査で断られる」の記述を、「（段末のレビューの処置で直した）」の注を付けて直した。

## 7. 軽

- L-1: `ir/check.rs` の `flow` の `u32::MAX` を `range_count` にした。
- L-2: `EffectName`・`Ty`・`EffectSet` の `instantiate_indices`・`instantiate_ranges` の説明を付け直した。
- L-4: 孤立した重複コメントを消した。補助関数の二度辿りと断言の文言は残っている。
- L-5: R10a.30 の開いた範囲の表の行を、止める形に直した。

## 8. F-6・F-7 文書

- R10a.31 の correspondence に、群 F で分かった追加の形 8 行を足した。
- Lean の `Term.shift`・`Pred.shift`・`Term.sort`・`Pred.sort` の行を、実在する `*.shiftV`・`Term.HasSort`・`Pred.Sorted` に直した。`Comparison` は `ScopeSyntax.lean:216`、`RefinedType`・`IntArg` は `syntax::ast` の型に直した。
- `Term.shift`・`Ty.has_refinement`・`SortCtx` の 3 行は Lean の名前を確かめられないとした。

## 9. 検査の結果

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了 0 |
| 足したテストの `--exact` | 各 ok. 1 passed |
| `cargo test -p benitoite --lib` | 1515 passed, 0 failed, 22 ignored（85.75s） |
| `--test golden` | 2 passed（60.45s） |
| `--test spec_examples` | 7 passed（3.63s） |
| `--test desugar_export` | 53 passed、1 ignored（13.12s） |
| `--test coverage_export` | 3 passed、1 ignored（1.07s） |
| `--test verify` | 3 passed（72.52s） |
| `--test declarations` | 33 passed、1 ignored（25.17s） |
| `--test scoped_calls` | 34 passed（3.47s） |
| `--test scope_annotations` | 18 passed（3.31s） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0 |
| `cargo fmt --all -- --check` | 差なし |
| 追加行の禁止形 grep | 一致 0 件 |

## 10. 足したテスト

- `ir::desugar::tests::tester_result_binding_erases_refinements`
- `ir::desugar::tests::refined_parameter_definition_passes_core_check`
- `ir::desugar::tests::nested_user_range_signature_passes_core_check`
- `ir::desugar::tests::generic_application_preserves_caller_range`
- `ir::desugar::tests::range_and_type_arguments_preserve_caller_range`
- `typeck::tests::refinement::user_range_partial_and_pipe_are_accepted_when_ranges_are_determined`
- `desugar_export::export_rejects_refined_record_field`

## 11. 申し送り

- F-1 の `List.map` の個別ゴールデンは未了。
- L-4 の補助関数の二度辿り、断言の文言、`u32::try_from(...).unwrap_or(u32::MAX)` の `ready` の残りは未了。
- F-6 の追加 8 行は correspondence に足したが、各形の今の結果の再実行は一部だけである。

## 取りまとめの確かめと判断

- 判断（**設計者の見直しの対象**。設計者の指示「推奨の方法で進めて」に従う取りまとめの判断）: R10a.29 で判定の関数の IR の型にだけ使った篩の消去を、脱糖が IR に書く全ての型へ広げた（F-2）。篩は静的な条件で IR と実行は使わない。型検査の出力の型は変えない。篩を持つ値を作る呼び出しは型検査が E0473 で断るので、受理は広がらない。
- 確かめ（`benitoite check`・`run`）: 段末のレビュー担当が残した反例のプログラム（約 70 個）を、処置の後の処理系で全て走らせた。`run` の終了状態 3 は、開いた範囲の列がコード生成の段に届く形（R30 までの止め）と、`r10a.31/correspondence.md` の R10b への一覧に担当付きで載った形（範囲パラメータを持つ関数の値・名前だけのパイプ・効果だけに範囲が現れる関数・判定の関数の結果を二つ並べたリスト）だけだった。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `3245c086f`（群 F の取り込み） |
| コマンド | `scripts/check.sh --level work --base 3245c086f --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack --test golden --test spec_examples --test desugar_export --test coverage_export --test verify --test declarations --test scoped_calls --test scope_annotations`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1515 件成功・22 件 ignored。統合テスト 8 本は全て成功。release_stack は 10 件成功 |
| 外側の時間 | 398.10 秒（最大常駐量 5290049536 バイト） |

## 12. 処置その2（処置の確認の所見）

### 12.1 F-3

- コア IR の検査器の `instantiate` で、`self.defs` に定義がある利用者の関数は `instantiate_indices_user`、組み込み・操作は `instantiate_indices` を使うように分けた。
- `nested_user_range_call_passes_core_check` で `count(ps: [p, p])` を `main` から呼ぶ形がコア IR の検査を通ることを確かめた。

### 12.2 N-4

- 脱糖の組み込みの腕は、標準署名の `instantiate_indices` に戻した。利用者の関数だけに `instantiate_indices_user` を使う。

### 12.3 N-1

- `effects.rs` の節のスキーム、`const_def` のスキーム、`ConstRef` の型を `erase_scheme` に通した。
- `handler_continuation_erases_refined_operation_result` で、篩の結果型を持つ操作を再開しない節で扱う形がコア IR の検査を通ることを確かめた。

### 12.4 N-2

- `closed_and_open_arguments_keep_the_caller_range` を足した。閉じた範囲の `e` と、呼出し元の範囲 `R` の `r` を `both(p: e, x: r)` に渡す形である。
- 旧い順（型引数の代入を先にし、その後に範囲を当てる）では `r` の型が `PathIn["/etc/**"]` に読み替わり、このテストのコア IR の検査が型の不一致になる。処置後の順では `PathIn[var(0)]` のままなので通る。

### 12.5 N-3・N-6・軽

- correspondence の #4・#7・#23・#24・#25・#35・#43・#47・#48・#50・#52、第1節末の列挙、第2節の `Body::annotation` を直した。`Comparison` は `ScopeSyntax.lean:216`、`Ty.base` は `fieldBase`（`Surface/Basic.lean:463`）にした。
- `erase_scheme` の説明を「スキームの型から篩を消す」に直し、生成判定関数の説明を `tester_definition` へ移した。
- L-1 の `flow` は `range_count` のまま。L-2 の `EffectSet` の二つの説明を足した。L-3 の O124・#36・第5節の見出し、L-5 の R10a.30 の記述を直した。

### 12.6 検査

```text
cargo test -p benitoite --lib: 1518 passed, 0 failed, 22 ignored（93.56s）
golden: 2 passed（65.14s）
spec_examples: 7 passed（3.67s）
desugar_export: 53 passed, 1 ignored（13.25s）
coverage_export: 3 passed, 1 ignored（1.09s）
verify: 3 passed（74.59s）
declarations: 33 passed, 1 ignored（21.50s）
scoped_calls: 34 passed（3.06s）
scope_annotations: 18 passed（2.89s）
clippy: 終了 0
fmt: 差なし
追加行の禁止形 grep: 0 件
```

### 12.7 残り

- `ready` の `u32::try_from(...).unwrap_or(u32::MAX)` は残る。
- L-4 の補助関数の二度辿り、断言の文言、`tester_lowers_to_constructor_test` の変換、`erase_refinement_tests` の置き場所は残る。
- F-4 の計画への記録は取りまとめが行う。

### 処置その2 の後の作業末の検査（取りまとめ）

同じコマンドを処置その2 の後にもう一度実行した（前の回は処置その2 の前の状態なので古くなった）。終了 0（`selected checks passed`）。lib 1518 件成功・22 件 ignored、統合テスト 8 本は全て成功、release_stack は 10 件成功。外側の時間 429.79 秒、最大常駐量 5241634816 バイト。

取りまとめの確かめ: 処置の確認の担当の反例（約 40 個）を処置の後の処理系で走らせ、期待どおりだった。篩型の定数（`const c: Integer{v | true} = 1` など）は、処置の前から型検査の処理系の不具合（`refined type reached type checking`、終了状態 3）で止まる形で、R10b への一覧に無かったので、取りまとめが `../r10a.31/correspondence.md` の第5.1節に足した。
