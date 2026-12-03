# R40.26 の実装結果

2026-11-20。基準 B_WORK は `07ebb09d1fde64ed7a633e811df1dff4e7653c18`、ブランチは `m014/r40.e` である。作業ディレクトリは `<repo>`（この枝の作業木）である。git の書き込み操作は行っていない。担当は Claude（Opus 5.5 のサブエージェント）。

## 結果と変更したファイル

届く範囲の計算（`StdlibBodies::Reachable`）は、R40 が足した本体・組込みと型クラスの辞書の経路を落としていなかった。`DESUGAR_ROOTS` と `collect` は変えていない。完了条件の試験に行を足しただけである。

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/pipeline.rs`（試験のモジュールだけ） | `cli_entry_checks_reachable_standard_bodies_only` を表の形（`ReachableRow`）に書き直し、既存の `List.map` の行に5行を足した。`list_function` を、モジュールを名前で一つに定める `standard_module`・`standard_function` と、実装を型クラスと型の名前で引く `standard_impl` に置き換えた（同名のモジュールが二つあれば失敗にする）。 |
| `r40/r40.26/results.md` | 本記録。 |

`src/typeck/reachable.rs` は変えていない（欠けが無かったため）。触るファイルの外の追随は無い。標準のソースは変えていないので、`gen_skill`・`stdlib_doc_examples`・標準の本体の全件の四件の名指し・`desugar_export` は対象外である。

### 足した行

各行は `check_reachable` に通し、誤りの診断が無いこと、名指しした宣言が飛ばされる・飛ばされないこと、その後の `desugar_checked`・`ir::check::check_program`（空）・`compile` が通ることを確かめる。全てを検査する入口（`check`）が何も飛ばさないことは、表の後に一度だけ確かめる（`All` の検査は標準の本体を全て検査するので、行ごとには繰り返さない）。

| 行 | 利用者のコード | 飛ばされないこと | 飛ばされること |
|---|---|---|---|
| `List.map`（既存） | `List.map` | `List.map`・`List.mapFrom` | `List.filter`・`List.filterFrom` |
| `Map.map`（完了条件） | `Map.fromList` と `Map.map` | `Map.map`・`Map.replaceValues`・`List.map`・`List.mapFrom` | `Map.filter`・`List.filter` |
| `NonEmptyList.map`（完了条件） | 別名 `NonEmptyList.NonEmptyList[Integer]` を引数の型に書いた関数で `NonEmptyList.map`、`main` で `NonEmptyList.fromList` | `NonEmptyList.map`・`NonEmptyList.fromList`・`List.map`・`List.mapFrom` | `NonEmptyList.head`・`List.filter`、実装 `Show[EmptyListError]` |
| `Range.getFrom`（完了条件） | `Range.checkIndex`、射影 `Range.indexValues` の列を `List.map` で写して `Range.getFrom`、失敗の枝で `Trait.Show.show(e)` | `Range.checkIndex`・`Range.indexValues`・`Range.getFrom`・`Range.getFront`・`List.map`、実装 `Show[IndexError]`（型クラスの辞書の経路） | `Range.indexValue`・`Range.checkLength`、実装 `Show[LengthError]` |
| `List.at`（目的の補い） | `List.at(xs: [10, 20], i: 1)` | `List.at`・`List.getFront` | `List.map` |
| `Property.stringOfLength`（目的の補い） | `Property.refineShrinker(base: Property.shrinkInteger(), narrow, widen)` と `Property.stringOfLength(minimum: 1, maximum: 3)` | `stringOfLength`・`listOfLength`・`listOfLengthFrom`・`integer`・`character`・`refineShrinker`・`refineSteps`・`shrinkInteger`・`integerSteps`・`Refinement.check` | `Property.listFrom`・`Property.check` |

`Map.replaceValues`・`Range.getFront`・`List.getFront`・`Refinement.check` は本体の無い組込みの宣言であり、`check_bodies` は本体のある関数だけを飛ばす候補にするので、「飛ばされない」の確かめは宣言が飛ばしの集合に入らないことである。組込みの宣言が脱糖とコード生成で使えることは、同じ行の `desugar_checked`・`compile` の成功が確かめる。

`Range.getFrom` の行は、最初は失敗の枝を `"${e}"` と書いたが、`IndexError` は文字列の埋め込みに使えない（E0422）。利用者のコードを `import Benitoite.Trait` と `Trait.Show.show(e)` に直した。受理の規則は変えていない。

目的の「14の判定」（群 C の R40.17〜.19・.37）は、全て本体の無い組込みの宣言（Float・Float32 の分類、`String.charactersIn`、`Scope.pathMatches`・`hostMatches`、`String.fromCharacters` の結果型）であり、飛ばしの対象にならないので行を足していない。

### 試験が退行を捕まえることの確かめ

`collect` の辞書を辿る箇所（`impls.push(*impl_decl);`）を一時的に `let _ = (&impls, impl_decl);` に変えて実行し、意図どおりに失敗することを確かめた後、元のファイルに戻した（`git diff --stat` で `reachable.rs` に差が無いことを確かめた）。

```
thread 'pipeline::tests::cli_entry_checks_reachable_standard_bodies_only' (2470834) panicked at crates/benitoite/src/pipeline.rs:602:13:
Range.getFrom: Range implement Show[IndexError] must be checked
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2157 filtered out; finished in 0.25s
```

## 完了条件

### 存在の確認

```
$ cargo test -p benitoite --lib -- --list | grep cli_entry_checks_reachable_standard_bodies_only
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
```

### 成功の確認

```
$ cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2157 filtered out; finished in 0.44s
```

完了条件の三つの行（`Map.map`・`NonEmptyList.map`・`Range.getFrom`）は、全てこの一件の中にある。

## 途中の検査

```
$ cargo test -p benitoite --lib -- pipeline::tests
test result: ok. 14 passed; 0 failed; 6 ignored; 0 measured; 2138 filtered out; finished in 3.58s
```

## 局所の検査

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 31.36s`（外側 31.4 秒） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 9.15s`（警告なし） |
| `cargo fmt --all -- --check` | 出力なし（差なし） |
| `cargo test -p benitoite --lib` | `test result: ok. 2125 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 121.37s`（外側 2 分 1.5 秒） |

lib の全件では、`runtime::io::http::tests` の6件も成功した（この環境ではソケットの操作が断られなかった）。sandbox の既知の失敗は0件である。ignored の33件は既存の長い試験などで、この単位で足した `#[ignore]` は無い。

checks.md 第2節の work は、補足に従い取りまとめが行う（未実施）。

## test-audit の四つの問い

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

CLI の入口（`check_reachable`）が、利用者の本体から届く標準の本体（非公開の補助、別名の先の List の本体、Range の射影、篩付きの生成器と縮小器、型クラスの辞書で選ぶ実装を含む）を検査し、届かない本体を飛ばし、飛ばした後も脱糖・IR の検査・コード生成が通るという契約を守る（設計書 02-05「検査の単位と手順」）。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

`collect` が辞書・式の参照を辿らなくなる（上の確かめで `Show[IndexError]` の行が失敗した）、標準の本体が新しい非公開の補助や別のモジュールの本体を呼ぶようになったのに届く範囲が追わない（脱糖かコード生成が飛ばした本体を参照して失敗する）、性能の対策を戻して全てを `All` で検査する（各行の「飛ばされること」の確かめが失敗する）、の三つで失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

全てを検査する入口の試験（`StdlibBodies::All` の四件）は飛ばしを通らないので、届く範囲の欠けを捕まえない。既存の届く範囲の試験は `List.map` の一行だけで、R40 が足した `Map.map` から非公開の組込みへの経路、別名の先、Range の射影と辞書、Property の篩付きの生成器を通らなかった。新しい試験は作らず、既存の一件を表の形にして行を足し、準備の処理（入口・診断・飛ばしの確かめ・後段）を `assert_reachable_row` に一つにまとめた。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

要さない。`check_reachable`・`desugar_checked`・`compile` と `TypeckOutput::skipped_bodies` は既存のもので、試験のモジュールの補助の関数だけを足した。

一件の所要は 0.44 秒であり、深い入れ子・長いリストを含まないので、gc-stress の構成での大きさの調整と長い試験の判断は要らない。

## 共通の指示の 10 の grep

```
$ git diff 07ebb09d1fde64ed7a633e811df1dff4e7653c18 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
+        let first = found.next().expect(module);
+        &program.asts[usize::try_from(first.id.0).unwrap()]
+            .unwrap_or_else(|| panic!("{module}.{name}"))
+            .unwrap_or_else(|| panic!("{module}: implement {class}[{target}]"))
+        assert!(all.program.unwrap().types.skipped_bodies.is_empty());
```

5行とも `pipeline::tests`（`#[cfg(test)]` の試験のモジュール）の中であり、試験の失敗を panic で表す。`unwrap_or_else` は値を補わず panic するので、事実も義務も落とさない。試験のモジュールの外の行は無い。

## 計画からのずれと申し送り

- 完了条件の三行に加え、目的に挙がった `List.at` と Property の新しい生成器・縮小器の行を足した。型クラスの辞書の経路は `Range.getFrom` の行の `Show[IndexError]` で確かめた。
- 「Range の射影の本体」は、`getFrom` に渡す列を作る公開の射影 `Range.indexValues` の本体と読んだ（`tests/refinement_domains.rs` の受理の行と同じ形）。`getFrom` の本体が使うレコードの射影 `CheckedIndex.index` は宣言の本体でなく、飛ばしの対象にならない。読み方が計画の意図と違えば、行の名指しを直す。
- 届く範囲の欠けは見つからず、`DESUGAR_ROOTS` と `collect` は変えていない。
- 作業の開始時、ルートの空きは 21 GiB だった（30 GB を下回っている）。他の作業木で cargo が動いているため、片付けはしていない。
