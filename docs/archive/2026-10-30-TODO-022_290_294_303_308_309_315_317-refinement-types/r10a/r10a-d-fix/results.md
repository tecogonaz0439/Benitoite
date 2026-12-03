# R10a 群 D のレビューの処置

## 1. 基準と変えたファイル

- 基準のコミット: `1edaaac16c7a1516d0ed3b6efc244e7ef1626abc`（群 D の最後の取り込み）
- ブランチ: `m014/r10a-d-fix`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/solve.rs` | D-1: 依存する篩の述語を構造の等号で比べない |
| `crates/benitoite/src/typeck/decls.rs` | D-2: uses の解けない範囲の群を断る。D-3: 値引数の有無によらない捕獲。D-4/D-5: 関数型の引数の束縛の表引きと `inline(never)` の位置 |
| `crates/benitoite/src/diag/codes.rs` | D-3: E0471 の手がかりの出し分け |
| `crates/benitoite/src/typeck/tests/refinement.rs` | D-1・D-2・D-3 のテスト |
| `crates/benitoite/skill/references/diagnostics.md` | `gen_skill` による E0471 の更新 |
| `crates/benitoite/testdata/types/refinement-*` | D-6 の拒否と受理の対照 8 組 |
| `docs/.../r10a/r10a-d-fix/results.md` | 本書（新規） |

## 2. 所見ごとの処置

### 2.1 D-1（重大）依存する篩の述語の構造の等号

- `equal_with_outer` の `(Refined, Refined)` は、基を比べた後、両方の述語が自由な値の変数を含まないときだけ `x.pred == y.pred` で成功させる。
- 自由な値の変数は、`Bound(i)` の `i >= 1`、`Local`、`ArgSlot` とした。`Bound(0)` は篩の束縛名である。
- 自由な値を含む述語どうしの比較は、`Solver` の `dependent_refinement_failure` の印を立てて E0401 を返す。`pair_failure`（および `failure`）がその印を見て、`dependent refinement comparison reached type checking` の処理系の不具合を報告する。`equal`・`flow` の入口で印を戻す。
- これにより、呼び出しの位置の置換と本体の文脈への移しがまだ無い間、別の値を指す述語が構造の等号で受理されない。生成判定関数の結果型も `Bound(1)` を持つので同じ規則に入る。
- テスト `typeck::tests::refinement::dependent_refinement_comparison_is_not_structural` を足した。
  - `f(n: Integer, x: Integer{v | v < n})` を `g` から `f(n: 0, x: x)` で呼ぶ形は内部の断りになる。
  - 結果型 `Integer{r | r < n}` を返す関数を、同じ形の結果型の呼び出しから返す形も内部の断りになる。
  - 自由な値を持たない `Integer{v | 0 < v}` どうしを渡す形は受理する。

### 2.2 D-2（再現が要る）uses の範囲の群

- **再現しなかった。** `uses File.Read["/tmp/**", R]` は構文解析が要素ごとの効果に分けるので、`declared_uses` は閉じた範囲の原子と範囲パラメータの原子を別々に受け取り、それぞれ `RangeIndex::fixed` と `RangeIndex::var(0)` になる。TOP に広がらなかった。
- `uses File.Read[R, S]` は型引数の並びとして届き、既存の E0513 で断られる。
- ただし、`e.scope` があって `range_index_from_scope` が `None` のまま既定の `TOP` を残す経路は、将来の構文・解決の変化で開き得る。型の位置と同じく、`e.scope` があり `range_index` が `None` なら `scoped effect group has no range index` の処理系の不具合で断るようにした。
- テスト `typeck::tests::refinement::mixed_range_group_in_uses_is_not_widened` を足した。混在の形は `File.Read` の範囲が二つ（固定と範囲変数 0）であり、どれも TOP でないこと、`[R, S]` は誤りになることを確かめる。

### 2.3 D-3（中）値引数を持たない別名の型引数の捕獲

- `alias_type` の E0471 の判定を、値引数の有無によらず行うようにした。Lean の `AliasTypeArgs.wf` が型引数を使う位置の値の文脈で整形式であることに合わせる。
- E0471 の手がかりを出し分ける。
  - 値引数を持つ別名: `pass the value as a value argument of the alias`。
  - 値引数を持たない別名: `do not refer to a use-site value in a type argument`。
- コードの説明も、値引数として渡す形と、型引数の中で使う位置の値を参照しない形の両方を述べる最小の文にした。
- `alias_type_argument_capturing_a_local_value_is_rejected` に、レビューの反例 `type F[T] = function(y: Integer) -> T` と `F[Integer{v | v < n}]` の行を足した。値引数の無い別名の受理の対照は、自己完結した `Integer{x | 0 <= x}` に変えた。

### 2.4 D-4（軽）関数型の引数の束縛の表引き

- `Decls` に `function_type_bindings: HashMap<Span, BindingId>` を足し、`Decls::new` で `Local(Param)` の束縛を名前の位置から一度だけ引けるようにした。`function_type_parameter_binding` は線形の走査をやめ、この表を引く。
- 同じ位置の束縛が二つできる経路では、先に作られた束縛を返す（以前の `find_map` と同じ）。その経路があるかは確かめていない。

### 2.5 D-5（軽）`inline(never)` の位置

- `function_type_parameter_binding` に付いていた `#[inline(never)]` と「関数型だけに要る効果と予算の枠を…」のコメントを、`function_type` の直前へ戻した。

### 2.6 D-6（中）DET-L03・L07・L28・L31 のゴールデン

- `testdata/types/refinement-*` に 8 組を置いた。期待のファイルは `BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=refinement-` で作り、中身を読んで確かめた。
  - DET-L03 の拒否: `Integer8` と `Integer` の比較で E0401。受理: 同じ幅の `Integer8` の別名宣言。
  - DET-L07 の拒否: `v div 2` と `a * b`（変数どうしの積）で E0469 が二つ。受理: `v * 2` と `v + 1` の別名宣言。
  - DET-L28 の拒否: 許可の表の外の `String.isEmpty("a")` の呼び出しで E0469。受理: `List.length(xs)` の measure の別名宣言。
  - DET-L31 の拒否: `List.length(String.byteLength("a"))` の入れ子の measure で E0470。受理: `String.byteLength(text)` の measure の別名宣言。
- 受理の対照を関数の署名にすると、`check` のゴールデンはコア IR の検査が篩型を拒むため通らない（R10a.29 の範囲）。第6.5節が挙げる「篩を付けた別名を宣言するだけの形」を受理の対照にした。拒否の例は関数の署名で作った。

### 2.7 D-7（軽）・D-8（情報）

- D-7 のテストは D-1・D-2・D-3 の処置と同じ変更で足した。
- D-8（生成判定関数を篩の外で呼ぶ受理の対照）は、この処置の依頼に無いため触っていない。R10a.25 の Flow の単位で確かめる。

## 3. 途中の検査

すべてリポジトリの根で実行した。release_stack は取りまとめが実行するので、実行していない。`scripts/check.sh --level work` も実行していない。

### 3.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0（最初のビルドは `target/` を消した後で長かった）。

### 3.2 足した・変えたテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::dependent_refinement_comparison_is_not_structural
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::mixed_range_group_in_uses_is_not_widened
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::alias_type_argument_capturing_a_local_value_is_rejected
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1494 filtered out; finished in 0.32s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1494 filtered out; finished in 0.21s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1494 filtered out; finished in 0.42s
```

### 3.3 関係するまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 258 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 49.81s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1436 filtered out; finished in 1.09s
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 1433 filtered out; finished in 1.61s
```

### 3.4 統合テスト

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test scoped_calls
cargo test -p benitoite --test scope_annotations
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 63.44s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.72s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.37s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.82s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.99s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.89s
```

参考として lib の全件も実行した。

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1473 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 87.69s
```

### 3.5 生成物

診断の表の E0471 の手がかりを変えたので、`cargo run -p benitoite --example gen_skill` を実行し、`crates/benitoite/skill/references/diagnostics.md` に `avoid_capture` の行と説明の更新が入ったことを確かめた。ほかの生成物に差は無い。

### 3.6 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 3.7 禁止した書き方の確認

```text
git diff 1edaaac16c7a1516d0ed3b6efc244e7ef1626abc -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

一致は 0 件であった。

## 4. test-audit の作成時の関門

### 4.1 `dependent_refinement_comparison_is_not_structural`

1. **守る契約**: 自由な値の変数を持つ篩の述語どうしを、呼び出しの位置・本体の文脈へ移す前の構造の等号で受理しないこと。自由な値を持たない篩どうしは受理すること。
2. **現実的な退行**: 述語の構造の等号をそのまま使う、呼び出しだけを断って結果型を残す、自由な値の判定で束縛名 0 を外す、自由な値を持たない篩まで断る、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 依存する篩の呼び出し・結果型の比較のテストが無かった。
4. **差し込み口**: 要さない。`check_files` の内部診断と受理の対照を使う。

### 4.2 `mixed_range_group_in_uses_is_not_widened`

1. **守る契約**: `uses` の混在の範囲の群が TOP に広がらず、閉じた範囲と範囲変数のそれぞれの範囲になること。`[R, S]` は誤りになること。
2. **現実的な退行**: `e.scope` を見ずに既定の TOP を残す、混在の閉じた原子を落とす、範囲変数を TOP にする、`[R, S]` を受理する、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: uses の混在の群の範囲を検査するテストが無かった。
4. **差し込み口**: 要さない。`check_files` と `TypeckOutput.decl_types` の効果の範囲を使う。

### 4.3 `alias_type_argument_capturing_a_local_value_is_rejected`

1. **守る契約**: 値引数の有無によらず、型引数が使う位置の局所の値を参照する形を E0471 で断ること。値引数を持つ別名と持たない別名で手がかりを出し分けること。自己完結した篩型の型引数は受けること。
2. **現実的な退行**: 値引数の無い別名の捕獲を落とす、手がかりを値引数の無い別名にも「値引数として渡す」とする、自己完結した篩型を断る、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 値引数の無い別名の捕獲の行が無かった。
4. **差し込み口**: 要さない。`check_files` の診断を使う。

## 5. 計画からのずれと申し送り

1. **D-1 の断りは R10a.25・.26 までの暫定である。** 呼び出しの位置の `ArgSlot` と本体の文脈への移しが入ったら、依存する篩の比較を義務へ接続し、この内部の断りを外す。
2. **D-2 の混在の形は、この版では TOP に広がらなかった。** 構文解析が要素ごとの効果に分けるためである。`e.scope` があり `range_index` が `None` のときの内部の断りは、将来の構文・解決の変化に備える防御として入れた。`[R, S]` は既存の E0513 のままである。
3. **D-3 は J-R10a-3 の範囲の解釈を、値引数の有無によらない形に広げた。** Lean の `AliasTypeArgs.wf` に合わせる取りまとめの判断による。値引数の無い別名の型引数で局所の値を参照する形は、書ける形が狭くなる。
4. **D-6 の受理の対照は、篩を付けた型の別名の宣言で作った。** 関数の署名に篩型を置く受理のゴールデンは、`check` のコア IR の検査が篩型を拒むため、R10a.29 まで通らない。第6.5節が受理の例に挙げる別名の宣言を使った。
5. **D-4 の表引きは名前の位置（`Span`）を鍵にした。** 同じ型の式を名前解決が二度辿って同じ位置の束縛が二つできる経路では、先の束縛を返す。その経路の有無は確かめていない。
6. **D-8（生成判定関数を篩の外で呼ぶ形）は、この依頼に無いため触っていない。** R10a.25 の Flow の単位で、篩から篩の無い型への Flow が義務を作らない形と合わせて確かめる。
7. **release_stack は実行していない。** 取りまとめが群 D を閉じる検査として実行する。

## 作業末の検査（取りまとめ。群 D を閉じる検査）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 1edaaac16c7a1516d0ed3b6efc244e7ef1626abc --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack --test golden --test spec_examples --test declarations --test desugar_export --test scoped_calls --test scope_annotations`（macOS の `/usr/bin/time -l` を付けて一度。work の選択に release_stack を足した。群 D の完了条件） |
| 終了状態 | 0（selected checks passed。release_stack は 10 件成功） |
| 外側の時間・最大常駐量 | 409.20 秒・5169299456 バイト（target を消した後の作り直しを含む） |
| ヒープの検査 | 対象外 |
