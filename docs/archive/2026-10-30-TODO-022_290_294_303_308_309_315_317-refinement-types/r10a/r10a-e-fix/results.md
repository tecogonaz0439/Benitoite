# R10a 群 E のレビューの処置（その1）

## 1. 基準と変えたファイル

- 基準のコミット: `7ab4e7e7a9e87719223d84275f59c813a70df913`（B_WORK。群 E の最後の取り込み）
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `src/typeck/calls.rs` | E-1 の効果の結び、E-3 の範囲が決まらない直接呼び出しの断り・zonk、E-4 の `TOP` 検査の削除、E-7 の `shift_rest`、E-8 の Flow の引数のまとめ、E-10 の文言 |
| `src/typeck/scoped_calls.rs` | E-2 の開いた範囲の効果の `EffSub`、E-10 の文言、`index_covers_all` の向き |
| `src/typeck/generate.rs` | E-8。`flow_impl` の `#[allow(clippy::too_many_arguments)]` を削除し、`FlowRequest` にまとめた |
| `src/typeck/context.rs` | E-10 の文脈 id の溢れ、義務の所有者が無いときの処理系の不具合 |
| `src/typeck/decls.rs` | 範囲付き関数の値の断りのコメントと残りの整理 |
| `src/typeck/mod.rs` | `call_ranges` の鍵の文書コメント |
| `src/types/builtin.rs` | `RangeIndex::suffix` の文書コメント |
| `src/typeck/tests/refinement.rs` | E-1・E-3・E-7・E-11 のテスト |
| `docs/.../r10a/r10a-e-fix/results.md` | 本書（新規） |
| `docs/.../r10a/r10a.27/results.md` | 群 E の処置で直した箇所の注 |

`src/diag/codes.rs` は変えていない。`gen_skill` も実行していない。

## 2. 所見ごとの処置

### E-1（重大）範囲を具体化した呼び出しの効果

- `calls::resolve_arguments` の範囲を具体化した腕の関数性の等号の `expected` の効果を、呼び出し先の効果ではなく `call.effect` にした。呼び出し先の具体化した効果が `call.effect` に結ばれ、本体の効果へ入る。
- 反例の `caller` が `uses` を書かずに `read(p: p)` を呼ぶ形は E0501、`outer[range R: path]` が `uses` を書かずに呼ぶ形も E0501 になった。
- 名前付きの引数の順を入れ替えた呼び出しで `uses` を一つ欠く形も E0501 になった。
- 付記の `RangeIndex::covers` の `(Top, Var)` は、`types/signature.rs` の既存の契約（範囲変数を含む原子の覆いは構造の等号）を守るため、**広げない**側にした。`scoped_calls.rs` の `index_covers_all` は `(Top, Var)` を偽に揃えた。外側が `TOP` の開いた範囲は、この単位では受理を狭める側になる。全ての具体化で `TOP` が覆うという理由で広げる案は、`types/signature.rs` の `atom_ranges_remain_structural_and_substitution_is_independent` と衝突するため採らなかった。

### E-2（重大）開いた範囲の組み込みの潜在効果

- `scoped_calls::resolve_selected` の範囲変数の腕でも、`signature` の効果を `RangeIndex` で具体化し、閉じた腕と同じ二つの `EffSub`（具体化した効果と `latent` の相互）を足した。
- 本体の直下で `uses` を書かない形は E0519 で断られる（`open_range_builtin_call_effect_is_checked`）。
- ラムダの中の反例は、効果の制約を返り値の列ではなく `ctx.add` で登録するよう直した後、閉じた範囲の形と同じく E0401 で断られるようになった。原因と直しは第8節に書く。

### E-3（中）範囲が決まらない利用者の呼び出し

- `user_call_ranges` は実引数の型を zonk してから範囲を取る。期待と実引数の片方だけが篩型の場合は基へ下りて比べる。
- 直接の利用者の呼び出しで範囲が決まらない形は、`user range parameter was not determined by call arguments` の処理系の不具合で断る。
- 部分適用・パイプの挿入で範囲変数を含む関数型が残る形は E0519 で断る。
- R10a.27 の results.md の該当箇所に「（群 E の処置で直した）」の注を足した。
- 実行して確かめた形は第3節の表にある。

### E-4（中）`TOP` の検査

- `calls::resolve_arguments` の `caller_effect_covers_top` の検査を外した。範囲パラメータを持たない呼出し元の閉じた範囲の効果は、従来どおり効果の制約で確かめる。
- 閉じた範囲を宣言した関数が `TOP` の値を渡す形は、E0519（`File.Read` が `File.Read["/a/**"]` に覆われない）になった。群 E の前の符号は読んだ限り E0519 で、変わっていない。
- 範囲パラメータを持つ呼出し元の `TOP` の値は、`symbolic_ranges` の範囲の決定と効果の覆いで断る。

### E-7（中）外の値の捕獲

- `bind_parameter`・`bind_result` の `ValueEnv` の `shift_rest` を 1 にした。像の外の番号は篩の束縛名 `Bound(0)` へ潰れず、自由な変数として残る。D-1 の断りに入る。
- `dependent_function_argument_does_not_capture_outer_value` で `h(n, f: function(x: Integer{v | v < n}) -> Unit)` の `f(5)` の義務の `to` が `v < v` でなく `v < Bound(1)` であることを確かめた。根本の `bindParams` 相当の移しは次の依頼で扱う。

### E-8（中）`#[allow]`

- `generate.rs` の `flow_impl` の `#[allow(clippy::too_many_arguments)]` を削除し、`FlowRequest { e, kind, related, declared }` にまとめた。許可は残っていない。

### E-10（軽）文言と診断

- `"operation"` を `typeck::text::OPERATION` にした。
- `push_value_context` の id の溢れは、`u32::MAX` に丸めず、処理系の不具合を診断して止める形にした。
- E0519 の三箇所の組み立ての一本化は行っていない。文言の定数化だけをした。

### その他の軽い所見

- `check_range_calls` のコメントを、今の「範囲付き関数を値として使う形を断る」に合わせた。`let _ = (caller_has_ranges, &calls);` と使わない `calls` を消した。
- `RangeIndex::suffix` の文書コメントを、開いた列で範囲変数が残る形に合わせた。
- `finish_refine_obligations` の、所有者が無い・宣言の束縛が引けないときは、黙って捨てず処理系の不具合にする。
- `TypeckOutput.call_ranges` の鍵の決まりを文書コメントに書いた（揃えるのは R30）。

## 3. E-3・E-4 の再現の結果

| 入力 | 期待 | 処置の前 | 処置の後 |
|---|---|---|---|
| `g[range S: path]() -> Unit uses File.Read[S]` を引数なしで呼ぶ | 範囲が決まらないので内部の断り | 通常の腕へ進み、範囲変数が残った | `user range parameter was not determined by call arguments` の内部の断り |
| `bind q <- p` の後に `read(p: q)`（`p: Scope.PathIn["/data/**"]`） | 実引数の zonk で範囲が決まる | 実引数の型が変数のままで決まらないことがあった | 受理 |
| 期待と実引数の片方だけが篩型 | 基へ下りて範囲を取る | `(Refined, Refined)` だけ下りた | コードを直した。実行の表には入れていない（第7節の3）。 |
| `read(_)`（部分適用） | 範囲が決まらないので E0519 | 通常の腕へ進んだ | E0519 |
| `p |> read()`（パイプ） | 範囲が決まらないので E0519 | 通常の腕へ進んだ | E0519 |
| `function f(p: Scope.PathIn) uses File.Read["/a/**"]` で `File.readTextIn(path: p)` | 効果の範囲の誤り | E0519 | E0519（変わらず） |

範囲パラメータが効果か結果型にだけ現れる関数の呼び出し、部分適用、パイプは、実行して上の結果を確かめた。`read(p: q)` は受理された。

E-4 のラムダを返す関数の形は、構文の細部を確かめきれず、実行の表には入れていない。`caller_effect_covers_top` の検査は外したので、範囲パラメータを持たない呼出し元の `TOP` の検査は効果の制約だけになる。

## 4. 足したテスト

- `user_range_call_effects_must_be_declared_by_caller`
- `named_argument_order_missing_effect_is_rejected`
- `user_range_partial_application_is_rejected`
- `dependent_function_argument_does_not_capture_outer_value`
- `open_range_builtin_call_effect_is_checked`
- `open_range_lambda_effect_reaches_function_type`

`open_range_builtin_call_effect_is_checked` は、開いた範囲の組み込みの呼び出しが本体の効果の検査に届き、E0519 で断られることを確かめる。これは効果の制約が消えていても、関数の宣言の覆いの検査で先に E0519 になるため、効果そのものは観測していない。効果の観測は `open_range_lambda_effect_reaches_function_type` で行う。

## 5. 途中の検査

すべてリポジトリの根で実行した。release_stack・`scripts/check.sh --level work` は実行していない。

### 5.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0。

### 5.2 足したテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::user_range_call_effects_must_be_declared_by_caller
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::named_argument_order_missing_effect_is_rejected
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::user_range_partial_application_is_rejected
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::dependent_function_argument_does_not_capture_outer_value
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::open_range_builtin_call_effect_is_checked
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::open_range_lambda_effect_reaches_function_type
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1514 filtered out; finished in 0.16s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1514 filtered out; finished in 0.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1514 filtered out; finished in 0.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1514 filtered out; finished in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1514 filtered out; finished in 0.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1515 filtered out; finished in 0.16s
```

### 5.3 関係するまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib
```

```text
test result: ok. 279 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 39.79s
test result: ok. 1494 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 83.87s
```

### 5.4 統合テスト

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test coverage_export
cargo test -p benitoite --test scoped_calls
cargo test -p benitoite --test scope_annotations
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 72.93s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.90s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 22.05s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.89s
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.08s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.00s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.98s
```

### 5.5 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 5.6 禁止した書き方の確認

```text
git diff 7ab4e7e7a9e87719223d84275f59c813a70df913 -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

一致は 0 件であった。

## 6. test-audit の作成時の関門

### 6.1 `user_range_call_effects_must_be_declared_by_caller`

1. **守る契約**: 範囲を具体化した利用者の関数の呼び出しで、呼び出し先の効果が呼出し元の効果へ入り、宣言の欠けを E0501 で断ること。
2. **現実的な退行**: 関数性の等号で呼び出し先の効果を自分自身と比べる、呼び出しの効果を落とす、E0501 にしない、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 効果を正しく宣言した受理のテストだけで、宣言の欠けを見るテストが無かった。
4. **差し込み口**: なし。`check_files` の診断を使う。

### 6.2 `named_argument_order_missing_effect_is_rejected`

1. **守る契約**: 名前付きの引数の順を入れ替え、呼出し元の `uses` を一つ欠いた形を E0501 で断ること。
2. **現実的な退行**: 範囲の対応をソース順に戻す、効果の入れ替わりを見ない、E0501 にしない、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 効果を宣言した受理のテストだけだった。
4. **差し込み口**: なし。`check_files` の診断を使う。

### 6.3 `user_range_partial_application_is_rejected`

1. **守る契約**: 範囲パラメータを持つ利用者の関数の部分適用が、範囲の決まらない呼び出しとして E0519 で断られること。
2. **現実的な退行**: 部分適用を通常の腕へ流す、範囲変数を残して受理する、内部の不具合にする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 部分適用の入口の範囲のテストが無かった。
4. **差し込み口**: なし。`check_files` の診断を使う。

### 6.4 `dependent_function_argument_does_not_capture_outer_value`

1. **守る契約**: 引数の関数型の内側の篩が、外の値 `n` を `Bound(1)` のまま残し、`v < v` に捕獲しないこと。
2. **現実的な退行**: `shift_rest` を 0 に戻す、外の値を束縛名へ写す、義務の `to` を捨てる、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 依存する関数型の引数の義務の `to` を見るテストが無かった。
4. **差し込み口**: なし。`check_files` の `refine_obligations` を使う。

### 6.5 `open_range_builtin_call_effect_is_checked`

1. **守る契約**: 範囲変数を含む組み込みの呼び出しが本体の効果の検査に届き、宣言の欠けを E0519 で断ること。
2. **現実的な退行**: `latent` との `EffSub` を落とす、開いた範囲を受理する、内部の不具合にする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 開いた範囲の組み込みの効果の欠けを見るテストが無かった。
4. **差し込み口**: なし。`check_files` の診断を使う。

### 6.6 `open_range_lambda_effect_reaches_function_type`

1. **守る契約**: 開いた範囲の組み込みを呼ぶラムダを効果の無い関数型へ渡す形が、閉じた範囲の形と同じく E0401 で断られること。
2. **現実的な退行**: `EffSub` を返り値の列へ戻して `solve_pair` に捨てさせる、`latent` を結ばない、閉じた形だけを確かめる、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: `open_range_builtin_call_effect_is_checked` は宣言の覆いの E0519 で先に止まり、効果そのものを見ていなかった。
4. **差し込み口**: なし。`check_files` の E0401 を開いた形と閉じた形の両方で見る。

## 7. 申し送り

1. **E-2 のラムダの効果は直した。** 範囲変数の腕の `EffSub` を返り値の列から `ctx.add` へ移した。`solve_pair` の型以外の制約を捨てる腕も `ctx.add` へ戻した。
2. **E-1 の付記の `(Top, Var)` は広げなかった。** `types/signature.rs` の構造の等号の契約を守り、`index_covers_all` を狭い側に揃えた。全ての具体化で `TOP` が覆う形を採るなら、`types/signature.rs` の契約とテストを同じ変更で見直す必要がある。
3. **E-3 の残りの形（期待と実引数の片方だけが篩型）はコードを直したが、実行の表には入れていない。** `read(p: q)` の zonk と部分適用・パイプは表で確かめた。
4. **E-4 のラムダを返す関数の形は構文を確かめきれず、実行の表に入れていない。** `caller_effect_covers_top` の検査は外した。
5. **E-5・E-6・E-9 と E-11 の義務の文脈の部分は、次の依頼（その2）で扱う。** E-9 の重複した述語の走査も残っている。（その2 の第9節で扱った。）
6. **E-10 の E0519 の組み立ての一本化はしていない。** `"operation"` の定数化と文脈 id の溢れだけを直した。
7. **record の構築の義務は作っていない。** R10a.24 の処理系の不具合の断りのままである。
8. **release_stack と `scripts/check.sh --level work` は実行していない。** 取りまとめが実行する。

## 8. 追加の処置（E-2 のラムダ）

### 8.1 効果の出どころ

- 開いた範囲の単一対象の組み込み（`PendingIo`）の効果を、`decl_types` の `scheme` だけからではなく、`range_signatures` の署名と `scheme` の両方から作るようにした。
  - `instantiate_open` で署名の型を作り、`IoShape::Single` の潜在効果の範囲を、決めた `RangeIndex` に置き換える。
  - 署名または `scheme` が引けないときは、制約を足さずに `continue` せず、処理系の不具合を報告する。
- これで、範囲変数の腕でも閉じた範囲の腕と同じ「組み込みの署名の効果を決めた範囲で具体化したもの」と `latent` の二つの `EffSub` を作る。

### 8.2 前の記述の訂正

前の節の「ラムダの効果を引数の関数型の効果へ伝える検査が無い」は誤りだった。範囲を閉じた形は `E0401 mismatched types`（expected `function() -> Unit`, found `function() -> Unit uses File.Read["/data/**"]`）で断られており、ラムダの効果を関数型の効果と比べる検査はある。開いた範囲の腕だけが、効果を `latent` に結ぶ制約を落としていた、というのが正しい読みである。

### 8.3 反例の結果

- **原因**: 範囲変数の腕は二つの `EffSub` を `constraints`（`resolve` の返り値）へ積んでいた。`solve_pair` は `Constraint::EffSub` を空の腕で捨てるため、効果が消えていた。閉じた範囲の腕は `ctx.add` で登録しており、この決まりに従っていなかった。
- **直し**: 範囲変数の腕の `EffSub` を `ctx.add` へ移した。`solve_pair` の型以外の制約（`EffSub`・`OneOf`・`Equality`・`Key`・`Class`・`Try`・`Resource`）を捨てる腕も、`ctx.add` で次の分類へ戻すようにした。
- **反例の結果**: `leak[range R: path]` が `File.readTextIn` を呼ぶラムダを `runPure` に渡す形は、閉じた範囲の対照と同じく `E0401 mismatched types`（expected `function() -> Unit`, found `function() -> Unit uses File.Read[rvar 0]`）で断られる。閉じた範囲の対照は `File.Read["/data/**"]` の E0401 である。
- 前の節の「ラムダの関数型との比較で E0401 にする経路が残っている」は誤りである。効果の制約が `solve_pair` で捨てられていたのが原因で、比較の経路自体はあった。

### 8.4 足したテストと検査

- 足したテスト: 第4節の六つ。
- 追加の変更後の検査:

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib
```

```text
test result: ok. 279 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 39.79s
test result: ok. 1494 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 83.87s
```

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test coverage_export
cargo test -p benitoite --test scoped_calls
cargo test -p benitoite --test scope_annotations
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 59.68s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.65s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.91s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.26s
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.10s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.84s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.84s
```

`cargo clippy -p benitoite --all-targets -- -D warnings` は終了 0、`cargo fmt --all -- --check` は差なし、追加行の禁止形 grep は 0 件であった。

### 8.5 申し送り

- 開いた範囲の組み込みの効果を `latent` に結ぶ制約は `ctx.add` で登録し、ラムダの反例は E0401 になった。
- `File.Read[rvar 0]` の表示は、型の表示の共通部分を広く変える必要があるため直していない。利用者向けの文言に内部の表記を出さない表示は、型の表示の見直しの単位で扱う。
- `index_covers_all` と `symbolic_ranges` の `(Some(Range::Top), None)` は偽のままにした。これにより、`uses File.Read`（`TOP`）を宣言した関数が、範囲パラメータの値を開いた範囲の組み込みへ渡す形は、広い側の `TOP` でも受理されず E0519 になる。全ての具体化で `TOP` が覆う形へ広げるには、`types/signature.rs` の構造の等価の契約とテストを同じ変更で見直す必要がある。

## 9. その2（E-5・E-6・E-9・E-11）

### 9.1 E-5 義務の値の文脈

- (1) 呼び出しの引数の義務の `ctx` を、`ValueCtxEntry::Arg` を積んだ後の id にした。前は積む前の id を入れていた。
- (2) 文脈の id を呼び出しの生成時に `PendingCall.value_ctx` に保存し、解く段でその id から引数の `Arg` を積むようにした。後から足した束縛を文脈に入れない。
  - 関数の引数と `Pattern::Var` の束縛は `push_value_context` で文脈へ積む。
  - `Body::block` は入る前の `value_context` を保存し、出るときに戻す。`if` の枝の束縛は閉じた後に残らない。
  - ラムダの引数はラムダの間だけ積み、本体の後で戻す。
- (3) 鎖の根の `Fact(Pred::True)` は残した。`RefineObligation.ctx` は `ValueCtxId` で、束縛が一つも無い文脈を表す節が signatures.md の `ValueCtxEntry` に無い。根を外すには `ctx` を任意にするか空の節を足す必要があり、signatures.md を変えられないため、ここで止めて報告する。`value_context_lists_bindings_in_scope` は根を事実として見るままである。
- (4) 義務ごとに全ての `locals` を複製する `value_context_from_locals` は、現在の文脈が無いときの予備として残した。位置ごとの id を共有する形は、(2) で現在の文脈を使う呼び出しの経路では達成した。`locals` の走査の予備は残る。

### 9.2 E-6 本体の注釈の番号

- `ValueContext` に `local_values` を持たせ、本体の注釈では `with_local_binding` を使って局所を `TermVar::Local(BindingId)` に写すようにした。`with_binding` はモードを保つ。
- `SortCtx for ValueContext` の `local` を、束縛の id から sort を引く形にした。`refinement comparison has no left sort` の内部の不具合は消えた。
- `body_annotation_uses_local_value_ids` で、本体の注釈の `v < x` の `x` が `TermVar::Local` になることを確かめた。
- 署名の引数の型を本体へ入れるときに `Bound` を引数の束縛の `Local` へ置き換える移し（Lean の `bindParams` 相当）は、この回では作っていない。本体の注釈の局所と署名の相対番号が混ざる形は、R10b の前に「本体の引数の型の移し」の単位を置く必要がある。入出力は `Body::check_function` の引数の型、ラムダの引数、`Body::annotation`、`TermContext`、`ValueContext`、`sort` の解決であり、テストは `Bound` を含む署名の引数を本体の `Local` へ移す形と、依存する関数型の値の受け渡しである。detail.md への追加は取りまとめが行う。

### 9.3 E-9 自由な値の判定の一本化

- `types/refine.rs` に `Pred::has_free_value` を置き、`And`・`Or` と `Add` の連なりを明示の `Vec` で辿る。
- `calls.rs` の `pred_has_outer_value`・`term_has_outer_value` と `solve.rs` の `pred_has_free_value`・`term_has_free_value` を消し、`Pred::has_free_value` を使う。
- `infer.rs` に `ITy::has_refinement` を置き、`generate.rs` と `calls.rs` の同じ本体を消した。

### 9.4 E-10 の残り

- E0519 の三箇所の組み立てを `typeck::text::scope_admission_diagnostic` にまとめた。呼び出し元は操作の名前と位置を渡す。

### 9.5 E-11 テスト

- `refine_obligations_record_reasons_and_contexts` を足した。束縛・戻り値・位置の引数・名前付きの引数の各形で、`TypeckOutput.refine_obligations` の数が一つ、理由が `BindAnnotation`・`Return`・`CallArg` であり、文脈に `Binding` が入ることを確かめる。
- `refine_obligation_context_excludes_closed_and_later_bindings` を足した。前の `if` の枝の束縛と呼び出しより後の束縛が文脈に入らないことを確かめる。
- `refine_obligation_context_records_evaluated_args` を足した。呼び出しの義務の文脈に `Arg { index: 0 }` が入ることを確かめる。
- `body_annotation_uses_local_value_ids` を足した。
- `dependent_argument_expected_type_uses_arg_slots` に三つ目の引数の行を足し、`ArgSlot { index: 1 }` を確かめるようにした。
- E0473 の重複は、既存の `call_argument_with_refinement_adds_obligation`・`dependent_refinement_comparison_is_not_structural`・`refine_outcomes_contain_no_type_variables` に残っている。E0473 の契約を `undecided_obligation_is_rejected_with_pending_code` とゴールデンへ寄せる整理は、この回では行っていない。旧と新の名前の変更もしていない。
- 戻り値の義務を R10a.28 の results.md の一覧へ、ファイルとテストの行で足した。
- テストのためだけの入口は、`calls::bind_parameter_for_test`・`bind_result_for_test` と `ir::desugar::close_accepted_ranges_for_test` の三つである。前者は置換の形を型検査の公開の入口を広げずに確かめるため、後者は開いた列が脱糖へ届く型検査の経路が今は無いためである。R10a.26・R10a.27 の results.md の作成時の関門の (4) に注を足した。

### 9.6 I-1〜I-5 の記録

- I-1: 篩を忘れる向きは `flow` を通る位置だけで働く。二項演算・`match`・`and`・`or` は `equal` で型を結ぶため、篩型の値を使うと E0401 になる。R10b の一覧に足す。
- I-2: 範囲変数を含む型への `Equality`・`Key` は、型の構成子と範囲の添字を見る限り、範囲の具体化で種類が変わらないので全ての具体化で成り立つ。実行の制約の照合はこの回では変えていない。
- I-3: `syntax/ast.rs` の `Param` に既定の値の欄は無い。R10a.26 の results.md の既定の値の記述を「（群 E の処置で直した）」で直した。
- I-4: `@external` の篩の結果型は、本体が無いため義務を作らずに信頼される。R10a ではその値を篩の位置へ渡すと E0473 で断られる。外部の宣言で篩を断るかは R10b で Lean の `Refinement/External.lean` と照らす。
- I-5: E-1 の後、名前付きの引数の範囲の対応を効果の側でもテストで観測できるようになった。
- `File.Read[rvar 0]` の内部の表記は、型の表示の共通部分を広く変える必要があるため直していない。R60 の文言の見直しへ送る。

### 9.7 その2 の検査

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib
```

```text
test result: ok. 283 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 41.69s
test result: ok. 1498 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 90.63s
```

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test coverage_export
cargo test -p benitoite --test scoped_calls
cargo test -p benitoite --test scope_annotations
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 68.54s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.79s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.73s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.37s
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.10s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.05s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.93s
```

`cargo clippy -p benitoite --all-targets -- -D warnings` は終了 0、`cargo fmt --all -- --check` は差なし、追加行の禁止形 grep は 0 件であった。

### 9.8 申し送り（その2）

- E-5 の (3) の `Fact` の根は、`ValueCtxId` が任意でないため残した。signatures.md を変えられないので、形を変える単位で扱う必要がある。
- E-5 の (4) の `value_context_from_locals` の予備は残る。現在の文脈を使う呼び出しでは位置ごとの id を共有する。
- E-6 の `bindParams` 相当の移しは作っていない。R10b の前の単位の案を第9.2節に書いた。
- E0473 の重複の整理は残っている。E0473 の契約は `undecided_obligation_is_rejected_with_pending_code` とゴールデンに寄せる。
- `File.Read[rvar 0]` の表示は R60 へ送る。I-2 の `Equality`・`Key` の全具体化の照合は読んだ限り成り立つが、実行の確かめは別の単位である。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `7ab4e7e7a`（群 E の取り込み） |
| コマンド | `scripts/check.sh --level work --base 7ab4e7e7a --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack --test golden --test spec_examples --test declarations --test desugar_export --test coverage_export --test scoped_calls --test scope_annotations`（macOS の `/usr/bin/time -l` を付けて一度。群 E の完了条件の release_stack を含む） |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1498 件成功・22 件 ignored。統合テスト 7 本は全て成功。release_stack は 10 件成功 |
| 外側の時間 | 330.95 秒（最大常駐量 5099896832 バイト） |

取りまとめの確かめ（`benitoite check`）: E-1 の二つの反例は E0501、E-2 の反例は閉じた範囲の対照と同じ E0401 で断られる。処置その1 の最初の回では E-2 が受理されたままだった。原因は、範囲変数の腕が効果の `EffSub` を返り値の列へ積み、`solve_pair` がそれを空の腕で捨てていたことである。取りまとめが原因を読んで示し、その1 の追加の2 で直した。

## 10. その3（確認のレビューの所見）

### 10.1 N-1 本体の注釈の Local

- `ValueBinding` に「本体の局所か」の印を足し、`ValueContext::term_var` は印のある局所だけを `TermVar::Local(BindingId)` にした。篩の束縛名と関数型の引数は印が無いので、従来どおり `Bound` の番号（印の無い束縛だけを数える）になる。
- `with_binding` は印を付けず、`with_local_binding` だけが印を付ける。`SortCtx::bound` と `width` も印の無い束縛だけを数える。
- `body_annotation_uses_local_value_ids` を、`v < x` の左辺が `Bound(0)`、右辺が `Local(x)` であることを見る形に直した。
- `body_annotation_matches_signature_representation` を足した。署名と同じ篩型を本体の注釈に置く形と、その型のラムダを渡す形が、E0401 を出さないことを確かめる。

### 10.2 N-2 文脈の根と match

- 関数の本体の始めに `Fact(Pred::True)` の根を一つ積む。`value_context_from_locals` の予備を消し、文脈が無い義務は `require_value_context` が処理系の不具合にする。
- `match` の腕ごとに `value_context` を保存し、パターン・ガード・本体の後に戻す。腕の束縛は腕の外へ漏れない。
- `refine_obligation_context_excludes_match_arm_bindings` を足した。`Option.Some(a)` の後の束縛の文脈に `a` が入らないことを確かめる。
- 根の `Fact` は、signatures.md 第5節に「R10a の根は真の事実の節一つ」と取りまとめが書き足す前提で残した。

### 10.3 N-3 関数値の呼び出し

- `PendingCall` に `range_callee`（呼び出しの頭の名前の束縛）を足し、部分適用・パイプの断りを「頭の名前が範囲パラメータを持つ利用者の関数」に限った。呼出し元自身の範囲変数を含む関数値の呼び出しは具体化が要らないので受理する。
- `caller_range_function_value_call_is_accepted` を足した。範囲付きの引数 `f` を呼ぶ形と、局所のラムダ `g` を呼ぶ形が誤りにならないことを確かめる。
- 部分適用・パイプの診断の `effect` は、頭の束縛の名前（`read` など）にした。

### 10.4 N-4 生成の時点で解決する位置の引数

- 頭の名前が範囲パラメータを持つ利用者の関数の呼び出しは、生成の時点で `resolve` せず `named_calls` へ回し、解く段で zonk してから範囲を取るようにした。
- `bound_range_value_call_is_resolved_after_zonk` を足した。`bind q <- p` の後の `read(q)` と `read(p: q)` の両方が受理されることを確かめる。

### 10.5 N-6・N-7・N-8

- N-6: `resolve_arguments` の引数の義務の後、`ctx.value_context` を入る前の id に戻すようにした。途中で処理系の不具合になった場合も戻す。
- N-7: `open_range_builtin_call_effect_is_checked` は、基準でも E0519 で退行を捕まえないため消した（旧 `open_range_builtin_call_effect_is_checked`、新は `open_range_lambda_effect_reaches_function_type` が効果の E0401 を見る）。`user_range_partial_application_is_rejected` は E0519 を見る形にした。`named_argument_order_missing_effect_is_rejected` は、`File.Write["/b/**"]` の欠けを文言まで見る形にした。
- N-8: `check_range_calls_in` の `let _ = binding;` を消し、`resolved.refs.get(name.id).is_some()` の条件にした。`scoped_calls` の「返り値の列へ積むと捨てられる」のコメントを、いまの `solve_pair` の扱いに合わせた。results.md の「第4節の五つ」を六つに直し、実行していない表の行にその旨を書き、第7節の 5 に第9節で扱った注を足した。

### 10.6 N-5・N-9 と `(Top, Var)`

- N-5: 名前付きの引数の順を入れ替えた呼び出しで、義務の `ArgSlot` が指す `Arg` が文脈に無い形が残る。`f(x: x, n: n)` の `x` の義務は `ArgSlot { index: 0 }` を参照するが、文脈はソース順で評価した引数だけを持つ。R10b の同時代入の一覧に送る。
- N-9: 開いた範囲の腕の効果は、型引数・行の置換を経ずに `instantiate_open` の効果を使う。今の単一対象の組み込みは型引数を持たないので差は出ないが、型引数・行を持つ単一対象を足すときは閉じた腕と同じ `substitute_effect` を通す必要がある。
- `(Top, Var)` を偽にした変更は、群 E の取り込み時点では受理していた形（`uses File.Read` の呼出し元から範囲変数の組み込み呼び出し）を E0519 にする。Lean の `AdmitsCheck` は全ての具体化で `TOP` が覆う形を受けるので、Rust の判定は Lean より狭い。R10b の前に見直す一覧へ送る。

### 10.7 その3 の検査

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib
```

```text
test result: ok. 286 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 42.27s
test result: ok. 1501 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 88.86s
```

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test coverage_export
cargo test -p benitoite --test scoped_calls
cargo test -p benitoite --test scope_annotations
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 65.26s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.72s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.25s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.55s
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.14s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.20s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.92s
```

`cargo clippy -p benitoite --all-targets -- -D warnings` は終了 0、`cargo fmt --all -- --check` は差なし、追加行の禁止形 grep は 0 件であった。

### 10.8 申し送り（その3）

- N-5・N-9 と `(Top, Var)` の狭さを R10b の前に見直す。
- ハンドラの節の引数とリストのパターンの残りの束縛は、まだ文脈へ積んでいない。N-2 の追加の入口として残る。
- E-6 の `bindParams` 相当の移しは、R10b の前の単位で扱う（第9.2節）。

### 処置その3 の後の作業末の検査（取りまとめ）

同じコマンドを処置その3 の後にもう一度実行した（前の回は処置その3 の前の状態なので古くなった）。終了 0（`selected checks passed`）。lib 1501 件成功・22 件 ignored、統合テスト 7 本は全て成功、release_stack は 10 件成功。外側の時間 328.77 秒、最大常駐量 5402853376 バイト。

取りまとめの確かめ（`benitoite check`）: E-1 の二つの反例は E0501、E-2 の反例は E0401 で断られる。`bind q <- p` の後の `read(q)` は受理され、同じ形で `uses` を書かないものは E0501 で断られる。範囲付きの関数の引数 `f(p)` を呼ぶ形（関数型の引数に名前を付けたもの）は受理される。

確認のレビュー `../../reviews/RV-R10a.E-confirm.md` の総評は条件付き可で、条件の N-1〜N-3（と N-4）は処置その3 で直した。根の節 `Fact(Pred::True)` の決まりは、取りまとめが `../signatures.md` 第5節に書き足した。
