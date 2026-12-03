# R10a.22a 入れ子の関数型の自分の引数の名前解決

## 1. 基準と変えたファイル

- 基準のコミット: `df76d8d805a1bd948b58f2537a21b88f364438a1`（B_WORK）
- ブランチ: `m014/r10a.22a`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/resolve/walk.rs` | 型の中の関数型の引数を値の名前として束縛し、後の引数の型・結果型・`uses` から引けるようにする。外側の後の値の参照も E0342 にする |
| `crates/benitoite/src/resolve/tests.rs` | `nested_function_type_parameters_are_visible` |
| `crates/benitoite/src/typeck/decls.rs` | 入れ子の関数型の自分の引数の番号付け（`function_type`）だけ |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `nested_function_type_index_counts_its_own_parameters` |
| `docs/.../r10a/r10a.22a/results.md` | 本書（新規） |

`src/diag/codes.rs`・生成物は変えていない。新しい診断の符号は要らなかった。

## 2. 名前解決の束縛の規則

`TypeExpr::Fn` を辿るとき、次の順にした。

1. 外側の `TypeNames` を退避し、値の名前の段を一つ積む。
2. 関数型の引数の名前ごとに、新しいノード番号を振って `BindingKind::Local(LocalKind::Param)` の束縛を作り、新しい段へ入れる。同じ名前の重複は E0310。引数の名前は型の名前の表には入れない。
3. `TypeNames` をその関数型の引数の一覧にし、`current` をその位置にする。これにより、引数 i の型からは前の引数だけを引け、後の引数（自分自身を含む）は E0342 になる。
4. 各引数の型を宣言順に辿る。内側の段が最後に積まれるので、内側の関数型の引数は外側の関数の引数・篩の束縛名より先に引ける。外側の値も、内側の引数に隠されない限り引ける。
5. `current` を外して結果型と `uses` を辿る。ここでは全ての引数を引ける。
6. 篩の束縛名がその関数型の引数と同じなら E0341（`refinement_binder` が内側の `TypeNames` を見る）。
7. 内側の一覧を外側へ戻す前に、内側で記録した参照のうち外側の**後ろ**の引数を指すものを、外側の `current` で E0342 にする。外側の前の値は今までどおり引ける。
8. 段を降ろし、外側の `TypeNames` を戻す。

引数の型を引く順は、束縛名（篩の中）→ 内側の関数型の前の引数 → 外側の値 → 定数・関数である。内側の段を最後に積むことでこの順になる。

## 3. 型検査の番号付け

`Decls::function_type` は、外側の値の文脈を複製した `ValueContext` から始め、関数型の引数を宣言順に足す。

- 引数 i の型は、外側の値と引数 0..i−1 の文脈で変換する。直前に足した引数 i−1 が番号 0、その前が 1、外側の値はその後ろに続く。
- 引数 i の型を変換した後に、その引数の束縛を文脈の先頭へ足す。sort と幅は変換した引数の型の基から取る。
- 結果型と `uses` は全ての引数を足した文脈で変換する。最後の引数が番号 0、外側の値はその後に続く。
- `FnTy` の引数・結果・効果が自分の引数を参照すれば `FnTy::is_dependent` が真になる。

関数型の引数の名前は AST の `Name` であり、`Param` のようなノード番号を持たない。名前解決が新しいノード番号で束縛を作るため、型検査は引数の名前の位置（`Name.span`）が一致する `Local(LocalKind::Param)` の束縛を引いて、`ValueContext` の番号に対応させる。名前の位置はソース上で一意である。

## 4. テスト

### 4.1 `resolve::tests::nested_function_type_parameters_are_visible`

次のソースで確かめる。

```text
function f(g: function(x: Integer, y: Integer{r | x < r}) -> Integer{r | r <= x}) -> Unit
  ()
end function
```

- 結果型の篩の `x` が、関数型の引数 `x` の束縛へ解ける。束縛の名前は `x`、種類は `Local(Param)`、位置は関数型の引数の名前の位置と同じである。
- 前の引数 `x` を後の引数 `y` の型で引く形は受理する。
- `function(x: Integer{r | n < r}, n: Integer) -> Unit` の `n` は後の引数なので E0342。
- `function(x: Integer) -> Integer{x | x <= 1}` は束縛名と引数の同名なので E0341。
- `function() -> Integer{r | r <= n}` を後の外側の引数 `n` の下に置く形も E0342（外側の後の値の検査）。

### 4.2 `typeck::tests::refinement::nested_function_type_index_counts_its_own_parameters`

次のソースで確かめる。

```text
function f(n: Integer, g: function(x: Integer, y: Integer{r | x < r}) -> Integer{r | r <= y and r <= n}) -> Unit
  ()
end function
```

- 引数 `y` の型の篩 `x < r` は、`r` が 0、前の引数 `x` が 1 になり、`Lt(Bound(1), Bound(0))` になる。
- 結果型の篩 `r <= y and r <= n` は、`r` が 0、最後の引数 `y` が 1、外側の値 `n` が 3 になり、`And(Le(Bound(0), Bound(1)), Le(Bound(0), Bound(3)))` になる。
- 関数型の `is_dependent` が真になる。

## 5. 途中の検査

すべてリポジトリの根で実行した。`scripts/check.sh --level work` は取りまとめが実行するので、実行していない。

### 5.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0。

### 5.2 足したテスト

```text
cargo test -p benitoite --lib -- --exact resolve::tests::nested_function_type_parameters_are_visible
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::nested_function_type_index_counts_its_own_parameters
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1485 filtered out; finished in 0.09s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1485 filtered out; finished in 0.07s
```

`new_forms_…` も実行した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_an_internal_error
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1485 filtered out; finished in 0.78s
```

### 5.3 関係するまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 249 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 44.61s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1427 filtered out; finished in 1.54s
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 1424 filtered out; finished in 1.77s
```

### 5.4 統合テスト

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test scoped_calls
cargo test -p benitoite --test scope_annotations
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 62.51s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.73s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.18s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.42s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.93s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.96s
```

参考として lib の全件も実行した。

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1464 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 80.60s
```

### 5.5 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 5.6 生成物

診断の表・構文・標準ライブラリのソースを変えていないので、`cargo run -p benitoite --example gen_skill` は実行していない。生成物に差は無い。

### 5.7 禁止した書き方の確認

```text
git diff df76d8d805a1bd948b58f2537a21b88f364438a1 -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

一致は 0 件であった。本番のコードにもテストにも、この形の追加はない。

## 6. test-audit の作成時の関門

### 6.1 `resolve::tests::nested_function_type_parameters_are_visible`

1. **守る契約**: 型の中の関数型の結果型の篩の名前が、その関数型の引数の束縛へ解けること。前の引数の型からは前の引数だけを引け、後の引数は E0342、束縛名と引数の同名は E0341 になること。外側の前の値も引け、外側の後の値は E0342 になること。
2. **現実的な退行**: 関数型の引数を束縛しない、結果型で `current` を外し忘れる、内側の段を外側より先に引く、`TypeNames` の戻し忘れ、外側の後の値の検査を落とす、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 入れ子の関数型の引数は名前解決が束縛せず、結果型の名前は E0301 になっていた。番号のテストも無かった。
4. **差し込み口**: 要さない。`resolve_files` の公開の出力 `refs`・`bindings` を使う。

### 6.2 `typeck::tests::refinement::nested_function_type_index_counts_its_own_parameters`

1. **守る契約**: 関数型の引数 i の型では番号 0 が引数 i−1、結果型では番号 0 が最後の引数、外側の値はその後に続くこと。`FnTy::is_dependent` が真になること。
2. **現実的な退行**: 自分の引数を文脈へ足さない、引数の順を逆にする、外側の値を自分の引数の前に置く、結果型で全ての引数を足さない、`is_dependent` を偽にする、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 入れ子の関数型の自分の引数を型検査が番号付けするテストが無かった。名前解決が束縛しないため、そもそも型検査へ届かなかった。
4. **差し込み口**: 要さない。`check_files` と `TypeckOutput.decl_types` を使う。

## 7. 計画からのずれと申し送り

1. **関数型の引数の束縛は、AST の `Name` にノード番号がないため、名前解決が新しいノード番号を振って作る。** 型検査は引数の名前の位置が一致する `Local(Param)` の束縛を引く。将来 AST の関数型の引数にノード番号を足すなら、この位置の照合をやめて番号を直接引く形にできる。
2. **外側の後ろの値の検査は、内側の関数型を解決した後に記録した参照を外側の `TypeNames` と比べる形にした。** 外側の `TypeNames` を段として積む変更はしていない。そのため、自分の引数を持つ内側の関数型の中の束縛名が外側の引数と同じ名前のときの E0341 は、内側の一覧に外側の引数が無いので検査されない。自分の引数を持たない関数型は外側の一覧をそのまま使うので、この場合は今までどおり検査される。外側の型を解く位置（入れ子の関数型の外）の同名も今までどおりである。
3. **診断の符号は増やしていない。** E0310・E0341・E0342 の既存の符号を使う。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base df76d8d805a1bd948b58f2537a21b88f364438a1 --test golden --test spec_examples --test declarations --test desugar_export --test scoped_calls --test scope_annotations`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 235.40 秒・1872674816 バイト |
| ヒープの検査 | 対象外 |

取りまとめの点検: 型検査は関数型の引数の束縛を名前の位置（`Name.span`）で引く。関数型の引数は AST のノード番号を持たないための形で、一つのソースの中の位置は重ならないので受け入れた。
