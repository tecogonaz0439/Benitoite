# R10a.01 篩の述語と項の型: 結果

## 基準

- B_WORK: `97f6d1dfed72462185e534f446496f7c5116894b`
- 作業ディレクトリ: `<repo>`（ブランチ `m014/r10a.01`）
- 実行の場所: リポジトリの根

## 作ったファイルと変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/types/refine.rs` | 新規。signatures.md 第1節の型だけを置き、`#[cfg(test)] mod tests` に二つのテストを置いた |
| `crates/benitoite/src/types/mod.rs` | `pub mod refine;` の一行だけを `pub mod builtin;` の次に足した |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a.01/results.md` | 新規。この記録 |

`refine.rs` には `impl Term`・`impl Pred`・`ValueEnv`・`SortCtx`・`SortError` を書いていない。`BinderName` だけは指示のとおり `PartialEq`・`Eq`・`Hash`・`PartialOrd`・`Ord` を手で書いた。

## 途中の検査

### `cargo build -p benitoite --all-targets`

- 終了状態: 0
- 出力の末尾: `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 1m 44s`
- 外側の時間: 約 1 分 44 秒

### `cargo test -p benitoite --lib -- --exact types::refine::tests::binder_names_do_not_affect_equality`

- 終了状態: 0
- 出力の写し:

```text
running 1 test
test types::refine::tests::binder_names_do_not_affect_equality ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1416 filtered out; finished in 0.00s
```

### `cargo test -p benitoite --lib -- --exact types::refine::tests::integer_constants_cover_all_widths`

- 終了状態: 0
- 出力の写し:

```text
running 1 test
test types::refine::tests::integer_constants_cover_all_widths ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1416 filtered out; finished in 0.00s
```

### `cargo clippy -p benitoite --lib --tests -- -D warnings`

- 終了状態: 0
- 出力の末尾: `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 34.90s`
- 外側の時間: 約 35 秒

### `cargo fmt -p benitoite -- --check`

- 終了状態: 0
- 出力: なし（差分なし）

### 依存の向きの検査

`grep -c 'crate::\(runtime\|external\|builtins\|cli\)' crates/benitoite/src/types/refine.rs`

- 出力: `0`
- 終了状態: 1（一致 0 件のため）
- 意味: `crate::runtime`・`crate::external`・`crate::builtins`・`crate::cli` を参照していない。

### `unwrap`・`as` の検査

`git diff 97f6d1dfed72462185e534f446496f7c5116894b -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'`

- 出力: なし
- 終了状態: 1（一致 0 件のため）。`mod.rs` の追加行にも該当はない。

`grep -nE '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)' crates/benitoite/src/types/refine.rs`

- 出力: なし
- 終了状態: 1（一致 0 件のため）。新しいファイルにも `unwrap`・`expect`・`as` の数値変換はない。

## test-audit の作成時の関門

問いは `detail.md` 4.0 の文をそのまま写す。

### `types::refine::tests::binder_names_do_not_affect_equality`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   `BinderName` の手書きの `PartialEq`・`Eq`・`Hash`・`PartialOrd`・`Ord` が、束縛名を型の等号・hash・順序に影響させないという契約を守る。名前の違う `BinderName` そのものと、`BinderName` を欄に含む `(BinderName, Pred)` の組の両方で、等号・hash・順序が名前で変わらないことを観察する。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
   `BinderName` の導出や手書きの実装が名前の文字列を比べる形に戻る（`PartialEq` が `self.0 == other.0`、`Hash` が文字列を書き込む、`Ord` が文字列の順序を返す）と、名前の違う値の等号・hash・`cmp`・`partial_cmp` が変わり、組の等号と hash も変わるので失敗する。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
   `types::refine` は新しいモジュールであり、`BinderName` を使う既存のテストも本番の型もまだない。この契約の持ち主の境界は新しい公開の型そのものなので、同じモジュールに主となるテストを一つ置いた。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。完了条件のテストの名前は、表の形のテストの一つの関数の名前でもよい（その場合、行の一覧を results.md に書く）。
   要さない。公開の型と `std` の hash の道具だけを使い、テストのためだけの公開・フラグ・ラッパー・引数を足していない。表の形のテストではない。

### `types::refine::tests::integer_constants_cover_all_widths`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   `Term::Integer` が `i128` を持ち、UnsignedInteger64 の最大値 `u64::MAX` と Integer64 の最小値 `i64::MIN` を、変換に失敗せず切り捨てずに一つの型で持てるという契約を守る。`i128::from` で作った値が、両端の十進の定数と等しいことを観察する。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
   `Term::Integer` の欄が `i64` や `u64` など narrower な型に変わる、`i128::from` の代わりに `as` などで切り捨てる、という退行があれば、`u64::MAX` または `i64::MIN` の側の値が十進の定数と一致しなくなり失敗する。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
   `types::refine` は新しいモジュールであり、`Term::Integer` の幅を確かめる既存のテストはない。この契約の持ち主の境界は `Term::Integer` の型そのものなので、同じモジュールに主となるテストを一つ置いた。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。完了条件のテストの名前は、表の形のテストの一つの関数の名前でもよい（その場合、行の一覧を results.md に書く）。
   要さない。公開の構成子と標準の変換だけを使っている。表の形のテストではない。

## 計画からのずれと申し送り

- 計画からのずれ: なし。signatures.md 第1節の型の形（構成子・欄の名前・型・順）を変えていない。触ったファイルも指示の三つだけである。
- 申し送り: なし。`cargo build`・二つの完全名のテスト・clippy・fmt はすべて通った。作業末の `scripts/check.sh --level work` は取りまとめが実行する。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 97f6d1dfed72462185e534f446496f7c5116894b --test golden`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 選んだ単位 | fmt・lint_default・lib_default・tests_related（golden）・source_rules・skill_generated・spec_tally |
| 終了状態 | 0（selected checks passed）。lib 1,395 件成功・22 件 ignored、golden 2 件成功 |
| 外側の時間・最大常駐量 | 168.35 秒・2,192,228,352 バイト |
| ヒープの検査 | 対象外。`runtime/heap`・`vm`・`builtins/iface.rs` を変えず、07-03「四水準の責任と例外」の例外の行に当たらない |
