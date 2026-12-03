# R10a.26 呼び出しの引数の義務と依存する引数

## 1. 基準と変えたファイル

- 基準のコミット: `8c6627ddc3c3a7487018eabebe04da7836978250`（B_WORK）
- ブランチ: `m014/r10a.26`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/calls.rs` | `ArgSlot` の置換、引数の義務、結果型の置換、値の文脈の引数 |
| `crates/benitoite/src/typeck/solve.rs` | 依存する篩の判定を失敗した型の組の両方で見る形に補正 |
| `crates/benitoite/src/typeck/tests.rs` | `new_forms_…` に篩の引数の呼び出しの行を追加 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | R10a.26 のテストと、D-1 のテストの更新 |
| `docs/.../r10a/r10a.26/results.md` | 本書（新規） |

`generate.rs`・`context.rs`・`infer.rs`・`codes.rs` は変えていない。診断の表を変えていないので `gen_skill` は実行していない。

## 2. 引数の義務

- `calls::resolve_arguments` で、引数 i の期待の型を `bind_parameter` で作り、その型が篩を持つなら次の二つを作る。
  - `Constraint::Flow` の行き先を篩型の基にした Flow。
  - 同じ `Reason` の `Constraint::Refine(RefineObligation { ctx, from, to, reason })`。
- 義務の文脈は `Body::value_context_from_locals` で局所の束縛を並べ、その呼び出しで既に評価した引数を `ValueCtxEntry::Arg { call, index, ty }` として内側へ足す。`index` は宣言の順の位置である。
- 篩の無い期待の型は今までどおり Flow だけである。義務を解く段はまだ無いので、篩の引数へ値を渡す呼び出しは `refine obligation reached solving` の処理系の不具合で止まる。
- 一引数の位置呼び出しの `prepare` の早い Flow は、期待の型が篩を持つときは作らない。本体の文脈を持つ `resolve_arguments` が義務と一緒に作る。

## 3. `ArgSlot` の置換

- 引数 i の期待の型には、`ValueEnv` の像を次のように作って `pred.bind` を掛ける。
  - 番号 0（その引数自身）は `Bound(0)` のまま。
  - 番号 j（1 ≤ j ≤ i、前の引数）は `TermVar::ArgSlot { call, index: i−j }`。`index` は宣言の順の位置で、名前付きの引数でも位置の対応表 `positions` の値を使う。
- 結果型は、番号 0 を `Bound(0)`、番号 j（1 ≤ j ≤ 引数の数）を `ArgSlot { call, index: 引数の数−j }` にする。生成判定関数の結果 `Boolean{r | … ConstructorIs(Bound(1), …)}` も、引数を `ArgSlot` に置き換えた結果型になる。
- 置換は `ITy::Refined` の述語と基、`Con`・`App` の型引数、`Fn` の引数・結果・失敗の型へ再帰する。入れ子の関数型の自分の引数の下での環境の持ち上げはまだ実装していない。
- 結果型の置換は、結果の篩が前の引数を参照する（`Bound(1)` 以上を含む）ときだけ行う。普通の結果型は今までの Fn の等号で結び、戻り値の Flow の診断の位置と文言を変えない。
- 置換した結果型は、呼び出しの結果の変数へ `Priority::Declared` の等号で結ぶ。通常の結果型は今までどおり Fn の等号の結果の欄で結ぶ。
- 結果型を置換する呼び出しでは、呼び出す値の関数性の等号は引数と結果の**基の型**で比べる。置換前の `Bound` と `ArgSlot` を同じ関数の型の等号で比べると、依存する篩の比較の断りに当たるためである。

## 4. 名前付きの引数・既定の値

- 位置の対応表 `positions` は、名前付きの引数を宣言の順の位置へ写す。`ArgSlot` の `index` と義務の `ValueCtxEntry::Arg` の `index` は、どちらもこの位置を使う。
- 先頭に挿入する引数（`inserted`）は位置 0 として扱い、後ろの引数の位置を一つずつずらす。（群 E の処置で直した: 今の構文の `Param` に既定の値の欄は無い。既定の値で省略された引数の話は、既定の値を構文へ足す単位まで起こらない。）

## 5. D-1 の断りの扱い

- 呼び出しの引数と結果は `ArgSlot` へ置換した。`ArgSlot` は呼び出しの位置で評価済みの引数を指すが、この単位では「呼び出しの位置で閉じた値」として扱わず、`Bound(i≥1)` と同じ自由な値のままにした。`Local` も同じである。
- そのため、依存する篩の型どうしを `Equal` で比べる形（依存する関数型の値の受け渡しなど）は、今までどおり `dependent refinement comparison reached type checking` で断る。呼び出しの引数・戻り値は Flow を基の型へ落として義務にするので、この断りには当たらない。
- 依存する篩の失敗の報告は、失敗した型の**両方**に自由な値を持つ篩型があるときだけ内部の断りにした。片側だけの「篩型と基の型」の食い違いは通常の E0401 のままである（前の単位の N-3 の補正）。

## 6. `bindParams` 相当の移し

- Lean の `bindParams` の `shiftV` に当たる、関数の引数の型を本体の文脈の番号へ移す処理は、この単位では入れていない。本体の引数の型は署名の相対の番号のまま使い、呼び出しの位置では `ArgSlot` へ置換する。
- 本体の中で引数の型を別の型へ渡す Flow は、行き先を基の型へ落として義務にするため、署名の相対の番号を本体の番号として比べることはない。`bindParams` 相当は、義務の述語を本体の文脈で確定する R10a.28 と、依存する引数を本体で使う R10b で要る。
- N-2 の依存する関数型の値の受け渡しは、`function g(f: function(n: Integer) -> Integer{r | r < n})` を別の関数へ渡す形で確かめた。型の等号で自由な値を持つ篩を比べるため、D-1 の断りのままである。

## 7. Lean と照らした点

- `C_App` の引数の型付けに対応させ、引数 i の期待の型の前の引数の番号を `ArgSlot` に置き換えた。結果型も同じ置換をした。
- `V_Fun`・`Tel.instTel` の同時の具体化に対して、`ArgSlot` の `index` は宣言の順の位置にした。名前付きの引数は、この位置へ写してから使う。
- `bindParams` の `shiftV` は未実装である。値の文脈の鎖には、呼び出しの引数を `Arg` として足すが、署名の番号を本体の番号へ移す処理は入れていない。

## 8. 途中の検査

すべてリポジトリの根で実行した。release_stack・`scripts/check.sh --level work` は実行していない。

### 8.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0。

### 8.2 足したテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::dependent_argument_expected_type_uses_arg_slots
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::call_argument_with_refinement_adds_obligation
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1500 filtered out; finished in 0.13s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1500 filtered out; finished in 0.57s
```

`new_forms_…` も実行した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_an_internal_error
```

結果: ok. 1 passed（2.34s）。

### 8.3 関係するまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 264 passed; 0 failed; 1 ignored; 0 measured; 1236 filtered out; finished in 44.41s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1442 filtered out; finished in 1.14s
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 1439 filtered out; finished in 1.44s
```

### 8.4 統合テスト

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
cargo test -p benitoite --test declarations
cargo test -p benitoite --test desugar_export
cargo test -p benitoite --test coverage_export
cargo test -p benitoite --test named_arguments
cargo test -p benitoite --test checked_args
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 73.03s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.75s
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.62s
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.87s
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.09s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.79s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.53s
```

参考として lib の全件も実行した。

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1479 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 103.11s
```

### 8.5 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 8.6 禁止した書き方の確認

```text
git diff 8c6627ddc3c3a7487018eabebe04da7836978250 -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

一致は 0 件であった。

## 9. test-audit の作成時の関門

### 9.1 `dependent_argument_expected_type_uses_arg_slots`

1. **守る契約**: 依存する引数 i の期待の型が、前の引数を宣言の順の `ArgSlot` へ置き換え、結果型も同じ置換を受けること。名前付きの呼び出しでも位置が変わらないこと。
2. **現実的な退行**: 置換しない、`index` を前の引数の逆順にする、結果型を置換しない、名前付きの位置を取り違える、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 呼び出しの期待型の `ArgSlot` を見るテストが無かった。
4. **差し込み口**: `calls::bind_parameter_for_test`・`bind_result_for_test` のテスト用の入口を使う（群 E の処置で直した）。型検査の公開の入口を広げず、置換の形だけを直接確かめるためである。

### 9.2 `call_argument_with_refinement_adds_obligation`

1. **守る契約**: 篩の引数へ値を渡す呼び出しが義務を作り、解く段が無い間は処理系の不具合で止まること。篩の無い引数の呼び出しは義務を作らずに通ること。
2. **現実的な退行**: Flow を義務なしで受ける、義務を作らない、篩の無い引数まで止める、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: 呼び出しの引数の義務のテストが無かった。
4. **差し込み口**: なし。`check_files` の診断を見る。

## 10. 計画からのずれと申し送り

1. **結果型の置換は、前の引数を参照する結果のときだけ行う。** 普通の結果型は今までの Fn の等号と戻り値の Flow の経路を保ち、戻り値の診断の位置と文言を変えないためである。
2. **結果型を置換する呼び出しの関数性の等号は、基の型で比べる。** 置換前の `Bound` と `ArgSlot` を同じ関数の等号で比べると、依存する篩の断りに当たるためである。
3. **`ArgSlot` と `Local` は自由な値のままにした。** 呼び出しの位置で閉じた値として扱うのは、義務を解く段と R10b の同時代入が入ってからにする。依存する関数型の値の受け渡しは D-1 の断りのままである。
4. **`bindParams` の `shiftV` 相当は入れていない。** 本体の引数の型は署名の相対の番号のままで、呼び出しの位置の `ArgSlot` 置換だけを入れた。R10a.28 と R10b で要る。
5. **既定の値で省略された引数の `ArgSlot` は、文脈に値が無い。**（群 E の処置で直した: 今の `Param` に既定の値の欄は無いので、この形は構文から作れない。）
6. **`call_argument_with_refinement_adds_obligation` は、義務の数を `TypeckOutput` ではなく診断で確かめる。** 出力への義務の確定は R10a.28 の範囲であり、この単位では篩の引数の呼び出しが止まることと、篩の無い呼び出しが通ることを確かめた。
7. **release_stack と `scripts/check.sh --level work` は実行していない。** 取りまとめが実行する。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 8c6627ddc3c3a7487018eabebe04da7836978250 --test golden --test spec_examples --test declarations --test desugar_export --test coverage_export --test named_arguments --test checked_args`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 230.63 秒・1819885568 バイト |
| ヒープの検査 | 対象外 |

取りまとめの点検: 実際のプログラムで、篩の引数への呼び出し（`f(5)`・`f(-1)`）が解く段に届いた `Refine`（処理系の不具合）で、群 D のレビューの D-1 の反例（`g` の中の `f(n: 0, x: x)`）が依存する篩の比較（処理系の不具合）で断られることを確かめた。篩を確かめずに受理する経路は無い。
