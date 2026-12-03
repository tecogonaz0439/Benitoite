# R20 群 C の独立レビュー（RV-R20.C）の処置

2026-11-13。基準のコミット B_WORK は `bac719730`（ブランチ `m014/r20-c-fix`、R20 群 C のレビューの記録の取り込み）。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git show`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

読んだもの: RV-R20.C の全体、`r20/detail.md` 第4.0節（3「黙って弱める形を書かない」・5「実装の規約」）、`r20/signatures.md` 第1.3節・第13節・第14節・第21節、`proof/closed.rs`・`proof/linear_step.rs`・`proof/builtin/mod.rs`・`proof/builtin/schema.rs`・`proof/builtin/field.rs` の本番とテスト、Lean の `Observation.lean`・`BuiltinSchema.lean`・`FieldRelationSyntax.lean`・`LinearCombination.lean`（`Term.observe` の `.field`、`Observation.measure`、`Observation.keyCode?`・`mapKeys`・`decimalNormal`）。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/closed.rs` | 公開の五つの関数に `phase: Phase` を足し、`Phase::Search` の固定をやめた。`eval_pred` を Lean の `evalClosed` に合わせた。鍵の構築・比較を明示の積み重ねと byte・要素ごとの計上に変え、`normalize_decimal` に計上器を足した。`Term::Field` の射影と鍵の符号化の表の行を足した。`eval_term_in` の位置の積みを一位置ずつにした。 |
| `crates/benitoite/src/proof/builtin/schema.rs` | `candidates` に `phase: Phase` を足し、`FieldAtom`・`Measured` の腕を `builtin::field` の候補へ振り分けた。文書を「Lean と同じ集合を返す一つの入口」に直した。 |
| `crates/benitoite/src/proof/builtin/field.rs` | 公開の三つの関数と補助に `phase: Phase` を足した。`field_transfer` の引数を 8 から 7 に減らした（`[Pred; 2]`）。段の固定の文書を直した。 |
| `crates/benitoite/src/proof/builtin/mod.rs` | `check_raw` に `phase: Phase` を足し、一般の腕を `schema::candidates` 一つにした。`fact` の約束を `///` に書いた。段の記録の表の行を足した。 |
| `crates/benitoite/src/proof/linear_step.rs` | 計画の文書（`l30/detail.md`）を引く本番のコメントを、設計書 01-12 の節へ直した。 |
| `crates/benitoite/src/proof/nnf.rs` | テストの `eval_pred_with` の呼び出しに段を足した。 |
| `r20/r20-c-fix/results.md`（新規） | このファイル。 |

他の公開の型・関数の署名は変えていない。非公開の補助（`key_eq`・`key_cmp`・`compare_text`・`compare_bytes`・`compare_byte_slices`・`compare_constructors`・`constructors_equal`・`count_bytes`・`KeyTask`・`SlotKind`・`KeyCmpTask`）を足した。

## 所見ごとの処置

### 所見 1（中）鍵の比較と Decimal の正規化が可変長の仕事を一回の操作として数える

- `Key` の導出の `PartialEq`・`Ord` を使うのをやめ、`key_cmp`（明示の積み重ね）と `key_eq` を足した。鍵の節を一つ比べるごとに `Element`、固定幅の欄ごとに `CompareWord`、文字列・バイト列の byte ごとに `ReadByte` 二回と `CompareByte` 一回を数える。構成子の名前は、宣言された名前どうしは `CompareWord`、字面どうしは byte ごとに数える（`builtin::field` の `names_equal` と同じ数え方）。
- 鍵の構築（`key_of_term`・`key_slots` の置き換え）を `KeyTask` の明示の積み重ねにした。文字列・バイト列・構成子の字面の byte を `ReadByte` で数える。`Element` は位置ごとに数える。
- `distinct_keys`・`insert_unique`・`canonical_map` の `==` を `key_eq` に、`sort_keys`・`sort_pairs` の `cmp` を `key_cmp` にした。
- `normalize_decimal` に `phase` と計上器を足し、剰余と商の割り算の回ごとに `Divide` を数える（`Observation.decimalNormal`）。
- `eval_atom` の `ConstructorIs` の `found.eq(constructor)` を `constructors_equal` にした。
- `AssignmentSorts` の線形の走査を、固定幅の鍵（`TermVar`）の対応（`HashMap`）に変えた。要素を一つ入れるごとに `Element`、照会ごとに `CompareWord`（この走査と `check_sorts` の二回）を数える。出現ごとの線形の走査はしなくなった。
- テスト: `evaluation_counts_work_before_work` に「長い字面の集合」「入れ子の集合の並べ替え」「scale の大きい 0 の Decimal」の行を足し、使用数が字数・scale に比例することを確かめた。

### 所見 2（中）`schema::candidates` が `fieldAtom`・`measured` に空の列を返す

- `schema::candidates` の `FieldAtom` の腕から `field::field_candidates`、`Measured` の腕から `field::measured_candidates`（引数が二項でなければ空）を呼ぶようにした。`closed`・`lengthNonnegative` の候補は空のまま（Lean の `_ => []`）。
- `check_raw` の一般の腕を `schema::candidates` だけを呼ぶ形に戻した。候補の入口は一つになった。
- `schema.rs` の冒頭と `candidates` の `///` を「Lean と同じ順と同じ集合を返す一つの入口」に直した。
- テスト: `candidates_include_field_atom_and_measured` を足し、`FieldAtom`（scalar の三引数・文字の四引数・Float の二引数・data の三引数・形の合わない引数）と `Measured`（閉じた二項・開いた二項）で、`schema::candidates` が `builtin::field` と同じ列を返すことを確かめた。

### 所見 3（中）欄の射影と鍵の符号化に表の行が無い

- `closed.rs` のテストに `field_projection_and_key_rows_match_lean` を足した。欄の射影の七行（構成子の一致、構成子の不一致、位置の範囲外、欠けた位置、結果の sort の不一致、非正規の名前 `#03`、位置の中の `i128` を超える整数）と、鍵の八行（集合の集合、同じ鍵の後の値、宣言された名前のデータの鍵、字面の名前 `#03` のデータの鍵、同じ構成子で欄が違うデータの鍵、Decimal の負の係数の正規化、Decimal の 0 の正規化、値の欠けた対応の大きさ）を、行ごとに Lean の宣言名と入口（`Pred.evalClosed`）をコメントに書いて並べた。レビューの 14 行に、比較の正しさを捕まえるデータの欄の 1 行を足した。
- `i128` を超える行は「Lean は `some true`、Rust は狭い側の `None`」と行のコメントに書いた。.42 の「Rust が Lean より狭い点」へ載せる（申し送り）。

### 所見 4（軽）`eval_term_in` が位置の並びを先に積み、早く返すと残りを数えずに捨てる

- `TermTask::Slots`・`MapSlots`・`Data` を、`term_is_closed` と同じ「一位置ずつ進める」形にした。位置を一つ進めるごとに `Element` を数え、全ての位置を訪ねる。表現外の整数は、子の観測を位置へ組み立てる時点で観測全体を `None` にし、捨てるのは数えた後の仕事だけである。数えていない仕事を積んで捨てる形は無くなった。
- `push_slot_tasks` を消した。

### 所見 5（軽）公開の `eval_pred` は `evalClosed` でなく `evalWith` である

- `eval_pred` を `eval_pred_with(pred, &[])` と同じ関門（`WF`・`Sorted`・`evalWith`）に変え、Lean の `evalClosed` に当てた。`eval_pred_with` は代入した後の `evalClosed`（評価は `evalWith`）であることを `///` とモジュールの文書に書いた。
- テスト: `closed_true_requires_some_true` に、`eval_pred` が閉じていない述語を `None` にする行を足した。`evalWith` の生の評価はテストの補助 `run_eval`（`eval_pred_in` を直接呼ぶ）で確かめる。

### 所見 6（軽）閉じた評価と葉の検査の段が `Search` に固定される

- `eval_term`・`eval_pred`・`closed_true`・`same_closed_observation`・`eval_pred_with`・`candidates`・`field_relation`・`field_candidates`・`measured_candidates`・`check_raw` に `phase: Phase` を計上器の前の引数として足し、`const PHASE` を消した。内部の補助も受け取った段で数える。
- テスト: `leaf_check_counts_in_the_given_phase` を足し、`check_raw` を `Phase::CheckCertificate` で呼んだときの `Work` の記録が全てその段になることを確かめた。
- 群 D の検査器は `Phase::CheckCertificate`、群 E の探索は `Phase::Search` を渡す（申し送り）。

### 所見 7（軽）文書と本番のコメントの小さな誤り

- `string_member` の `///` を「Lean の `memberReady` と同じく、文字列からの所属は path と host だけを評価し、endpoint は評価不能とする」に直した。Rust は Lean より狭くないことと、`scope::Kind::Endpoint` の腕が届かないことも書いた。括弧の AGENTS.md の計上の話は消した。
- `linear_step.rs` の「`l30/detail.md` 第3節」、`schema.rs` の「J-R20-1 の決定」、`closed.rs` の「README の設計者の決定 2026-10-31」を、設計書 01-12 の該当の節（「閉じた述語の評価と捕捉」）へ直した。
- `check_raw` の `///` に `fact` の約束を書いた。範囲外の番号は `Ok(None)`、番号は枝の事実の並びの位置（Lean の `facts.map (NNF.toPred keys)` の i 番目）、写しの仕事は渡された計上器で数える。

### 所見 8（軽）`Key` と `key_of_term` が再帰で辿る

- 所見 1 の自前の比較と構築を明示の積み重ね（`KeyCmpTask`・`KeyTask`）で書いた。Rust のスタックを値の深さだけ使わない。
- `signatures.md` 第1.3節の 3 の一覧には `ClosedValue` が既にあった（RV-R20.C の印付き）。`Key` の `Drop` の連鎖は、ソースの入れ子の上限（`MAX_DEPTH` = 1000）に抑えられる。.43 の照合表の付表へ載せる（申し送り）。

### 所見 9（情報）Lean より多くを真にしないことの確認

- 実装の変更は無い。レビューの (a) の「位置の中の `i128` を超える整数」と `.42` の「Rust が Lean より狭い点」への記録を、所見 3 と「ずれと申し送り」に書いた。

## 実行した検査

| 検査 | コマンド | 出力の行 | 終了 |
|---|---|---|---:|
| 群 C の lib テスト | `cargo test -p benitoite --lib proof::` | `test result: ok. 63 passed; 0 failed; 5 ignored; 0 measured; 1568 filtered out; finished in 0.20s` | 0 |
| 長いテスト（既定） | `cargo test -p benitoite --lib proof:: -- --ignored` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1631 filtered out; finished in 5.79s`（`real 5.93`） | 0 |
| 長いテスト（gc-stress） | `cargo test -p benitoite --lib --features gc-stress proof:: -- --ignored` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1631 filtered out; finished in 0.05s`（`real 0.15`。gc-stress のビルドは前の実行で済んでいる） | 0 |
| 群 C の lib テスト（gc-stress） | `cargo test -p benitoite --lib --features gc-stress proof::` | 下の「gc-stress の全件」の行 | 0 |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 19.69s` | 0 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished dev profile [unoptimized + debuginfo] target(s) in 15.13s` | 0 |
| 整形 | `cargo fmt --all -- --check` | `cargo fmt --all` の後の実行は出力なし、終了 0 | 0 |

足したテストと関係するテストを単独で走らせた結果は次のとおりである（いずれも終了 0）。

| 完全名 | 出力の行 |
|---|---|
| `proof::closed::tests::field_projection_and_key_rows_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1635 filtered out; finished in 0.00s` |
| `proof::closed::tests::evaluation_counts_work_before_work` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1635 filtered out; finished in 0.00s` |
| `proof::builtin::tests::candidates_include_field_atom_and_measured` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1635 filtered out; finished in 0.00s` |
| `proof::builtin::tests::leaf_check_counts_in_the_given_phase` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1635 filtered out; finished in 0.00s` |
| `proof::closed::tests::closed_true_requires_some_true` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1635 filtered out; finished in 0.00s` |

20 分を超えたコマンドは無い。長いテストの 5 件は `proof::certificate::tests::long_chain_drops_without_recursion`・`proof::keys::tests::long_conjunction_is_walked_without_recursion`・`proof::nnf::tests::deep_negation_is_normalized_without_recursion`・`proof::nnf::tests::wide_linear_fact_is_encoded_without_recursion`・`proof::term::tests::deep_terms_are_walked_without_recursion` である。この処置で足したテストは長いテストではない（どれも 1 秒未満）。`scripts/check.sh --level work` は取りまとめが行うので、この処置では実行していない。

### gc-stress の全件

`cargo test -p benitoite --lib --features gc-stress proof::` は `test result: ok. 63 passed; 0 failed; 5 ignored; 0 measured; 1568 filtered out; finished in 0.05s`、`real 0.14`（ビルドは前の実行で済んでいる）で終了 0。

## 足したテストと test-audit

### `proof::closed::tests::field_projection_and_key_rows_match_lean`（新規、15 行）

行は、欄の射影の `field_matches`・`field_constructor_mismatch`・`field_position_out_of_range`・`field_missing_position`・`field_result_sort_mismatch`・`field_non_canonical_constructor`・`field_integer_beyond_i128` と、鍵の `set_of_sets`・`map_key_keeps_later_value`・`data_key_declared_name`・`data_key_literal_name`・`data_same_constructor_different_fields`・`decimal_negative_normal`・`decimal_zero_normal`・`map_missing_value_size` である。

1. 守る振る舞い: Lean の `Term.observe` の `.field` の四つの条件（構成子の一致・位置の範囲・欠けた位置・結果の sort）と、`Observation.measure`・`Observation.keyCode?`・`decimalNormal`・`mapKeys` に当たる鍵の符号化。入口は `Pred.evalClosed`。
2. 失敗する退行: 四つの条件のどれかを外して観測を広げる、`#03` を `#3` と同一視する、`keyMapCodes` で後の値の置き換えを落とす、`keySlotCodes` で欄を鍵に入れない、`decimalNormal` を落とす、`mapKeys` で値の観測を要求する、といった変更で失敗する。
3. 既存のテストが捕まえない理由: `closed.rs` の既存の表は比較・Float・文字列・measure の行だけで、`Term::Field` と鍵の符号化の行を持たない。`measures_match_lean` は対応と集合の二行だけで、入れ子の鍵・データの名前・Decimal の正規化の行を持たない。持ち主の境界は `proof::closed` である。
4. 差し込み口: 要しない。公開の範囲・フラグ・本番のラッパーは足していない。行は既存の `eval_pred`・`eval_term` の入口を使う。

### `proof::closed::tests::evaluation_counts_work_before_work`（行を追加）

行は「長い字面の集合」（字数 16 と 4,096）、「入れ子の集合の並べ替え」（同じ字数で、内側の四つの字面は末尾だけが違う）、「scale の大きい 0 の Decimal」（scale 128 と 2,048）である。

1. 守る振る舞い: 鍵の構築・比較・並べ替えの byte ごとの計上と、`decimalNormal` の割り算ごとの計上が、入力の長さ・scale に比例すること。
2. 失敗する退行: 文字列の鍵を `Element` 一回で数える、比較や `sort_keys` を一回の `CompareWord` で数える、`normalize_decimal` を数えない、といった変更で、短い入力と長い入力の使用数が同じになり失敗する（この処置の前の形がまさにそうだった）。
3. 既存のテストが捕まえない理由: 既存の `check` は停止の接頭辞と使用数 == 上限を見るだけで、使用数が入力の大きさに比例することを見ない。`closed_walk_counts_slots_one_at_a_time` は位置の走査だけを見る。持ち主の境界は `proof::closed` の計上である。
4. 差し込み口: 要しない。既存の `with_meter` と `NoRecord` を使う。

### `proof::builtin::tests::candidates_include_field_atom_and_measured`（新規、7 行）

1. 守る振る舞い: 候補の入口が `schema::candidates` 一つであり、`fieldAtom`・`measured` について `builtin::field` と同じ列を返すこと（Lean の `BuiltinSchema.candidates` の腕）。
2. 失敗する退行: `schema::candidates` の `FieldAtom`・`Measured` を空の列に戻す、`check_raw` の一般の腕を二つの入口に分ける、引数の形の判定を変える、といった変更で失敗する。
3. 既存のテストが捕まえない理由: `candidates_b08_to_b12_match_lean_registry` と `field_atom_float_and_data_are_accepted` は `builtin::field` を直接呼び、`schema::candidates` の入口を通さない。`check_raw_matches_lean_registry` は `check_raw` の受理だけを見る。持ち主の境界は `proof::builtin::schema::candidates` である。
4. 差し込み口: 要しない。テストの補助 `run_candidates`・`run_field_candidates`・`run_measured_candidates` は公開の関数をそのまま使う。

### `proof::builtin::tests::leaf_check_counts_in_the_given_phase`（新規、1 行）

1. 守る振る舞い: `check_raw` が渡された段で数えること（`Phase::CheckCertificate` の仕事が `Phase::Search` として記録されないこと）。
2. 失敗する退行: `check_raw` が `Phase::Search` を固定する、内部の `closed_true`・`candidates` に段を渡さない、といった変更で失敗する。
3. 既存のテストが捕まえない理由: 既存の `run_check` は `NoRecord` で数え、段の記録を見ない。持ち主の境界は `proof::builtin::check_raw` である。
4. 差し込み口: 要しない。既存の `ActionLog` と `with_meter` を使う。

### `proof::closed::tests::closed_true_requires_some_true`（行を追加）

1. 守る振る舞い: 公開の `eval_pred` が Lean の `evalClosed` であり、閉じていない述語を `None` にすること。
2. 失敗する退行: `eval_pred` を `eval_pred_in` の生の評価に戻すと、`Or(True, Eq(Var 0, 0))` が `Some(true)` になり失敗する。
3. 既存のテストが捕まえない理由: `run_closed` は `eval_pred_with` を通り、`run_eval` は `eval_pred_in` を通る。`eval_pred` 自身の入口を見る行が無かった。持ち主の境界は `proof::closed::eval_pred` である。
4. 差し込み口: 要しない。

## 共通の指示の 9 の grep

`git diff bac719730 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'` の出力は 16 行である。全行を写す。

```text
+                vec![a.clone(), b.clone(), character('a')],
+                vec![a.clone(), b.clone(), character('a'), character('z')],
+                vec![a.clone(), b.clone()],
+                vec![a.clone(), b.clone(), text("C")],
+                vec![a.clone()],
+            let actual = run_candidates(&lemma, &arguments).unwrap();
+                    run_field_candidates(sort, constructors, &arguments).unwrap()
+                    [left, right] => run_measured_candidates(left, right).unwrap(),
+                        sorts.entries.insert(variable.clone(), sort);
+        .unwrap()
+        .unwrap()
+            .unwrap();
+            .unwrap(),
+            let set = Term::SetValue(vec![Some(item.clone()), Some(item)]);
+        let text_delta = u64::try_from(long_text - short_text).unwrap();
+        .unwrap()
```

テストのモジュールの外の行は `sorts.entries.insert(variable.clone(), sort);` の 1 行だけである。理由: `TermVar` は固定幅の enum（`Bound(u32)`・`Local(BindingId)`・`ArgSlot { call, node }`）であり、`clone` は固定幅の写しである。表への挿入は直前に `Operation::Element` で数えている。残る 15 行は `#[cfg(test)] mod tests` の中である（`unwrap` とテストの準備の `clone` であり、テストの失敗と行の準備に使う）。`as` の数値の変換は無い。

## ずれと申し送り

- **署名の改め**: `signatures.md` 第13節・第14節の `phase: Phase` と、`candidates` の入口の統一、`eval_pred` = `evalClosed` の対応に合わせた。他の公開の型・関数の署名は変えていない。
- **群 D（検査器）へ**: `check_raw`・`candidates`・`field_relation`・`field_candidates`・`measured_candidates`・`closed_true`・`same_closed_observation`・`eval_pred_with` には `Phase::CheckCertificate` を渡す。`eval_pred` は `evalClosed` であり、探索の葉の候補の生成は `Phase::Search` を渡す。R50 の操作列の照合では、段の印も比べる。
- **R50 へ**: `eval_pred` の意味が `evalWith` から `evalClosed` に変わった。閉じていない述語を評価したい読者は `eval_pred_with` を使う。
- **.42 へ**: `ClosedValue` の整数は `i128` に限る。位置の中の `i128` を超える整数は、Lean が `some true` でも Rust は `None` になる。`field_projection_and_key_rows_match_lean` の `field_integer_beyond_i128` の行に書いた。.42 の「Rust が Lean より狭い点」へ載せる。
- **.43 の照合表の付表へ**: (1) `AssignmentSorts` の照会は固定幅の鍵の対応で、出現ごとの走査をしない。挿入は `Element`、照会は `CompareWord` で数える。(2) `Key` の `Drop` の連鎖はソースの入れ子の上限（`MAX_DEPTH` = 1000）に抑えられる。(3) `HashMap` の照会の内部の hash の仕事は、固定幅の鍵の一つの照会として数えている。
- **.43 の反例の台本・群 D の入口**: この処置は受理の集合を変えない、という当初の記述は誤りである。`key_cmp` が等しいスカラーの鍵で比較を打ち切ったため、入れ子の鍵の大きさ（`setSize`・`mapSize`）が Lean より小さくなり、`closed`・`lengthNonnegative` の葉と閉じた評価に依る候補の受理が Lean より広がった（所見 10）。処置その2で比較を直し、受理を処置の前（`bac719730`）へ戻した。`eval_pred` の意味の変更は、本番でまだ呼ばれていない入口である。群 D の検査器の入口を足した後に `check_raw` の段の印を表の行で確かめる。
- **レビューの「狭い側」の記録**: `string_member` の endpoint は Lean でも評価不能であり、Rust は Lean より狭くない。r20.15 の results.md の「Lean より狭い側」の文はこの処置では直さない（保管された記録であり、本番の文書ではない）。本番の `///` は直した。
- **作業の範囲**: `scripts/check.sh --level work`・`--level change`・`release_stack` は実行していない。取りまとめが行う。

## 取りまとめの検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 1,445 秒。
- 点検: 本番のコードに段の固定（`const PHASE`・`Phase::Search`）は残っていない（テストのモジュールの `const SEARCH` だけ）。
- work: `scripts/check.sh --level work --base bac7197300f5024cc066b384671d184040fd263e --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 115.69 秒。lib は `1607 passed; 0 failed; 29 ignored`。

## 処置その2（2026-11-13）

RV-R20.C の「処置の確認（2026-11-13）」の所見 10〜13 を処置した。公開の型・関数の署名は変えていない。git の書き込み（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git show`・`git diff`・`git status` を使った。基準のコミットは `ae140c06a`、処置の前の比較の相手は `bac719730` である。

### 変えた箇所

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/closed.rs` | `key_cmp` の `Integer`・`Character`・`Boolean`・`Decimal` の腕を、値が違うときだけ順序を決める形にした。366〜368 行のコメント、`key_cmp`・`compare_constructors` の `///` を直した。`field_projection_and_key_rows_match_lean` に sort の関門を通らない入口の 2 行と、先頭が等しい入れ子の鍵の 7 行を足した。 |
| `crates/benitoite/src/proof/builtin/schema.rs` | `same_observation` の `///` の data の空の名前の根拠を、01-12 ではなく Lean の `BuiltinSchema.observationAtom` の `.data` の腕にした。 |
| `r20/r20-c-fix/results.md` | 所見 4 の「残りの位置は…積まずに捨てる」と、「この処置は受理の集合を変えない」を直した。この節を足した。 |
| `r20/signatures.md` | 第13節の `eval_pred` のコメントを、Lean の `evalClosed` であることに合わせた（署名は変えていない）。 |

本番の振る舞いを変えたのは `key_cmp` の 4 つの腕だけである。ほかはコメントとテスト、記録である。

### 所見 10（重）先頭の等しいスカラーで比較を打ち切る

- 四つの腕を、値が違うときだけ `decided` を置く形にした。`Decimal` は係数が違えば係数で決め、係数が等しければ scale を比べ、scale も等しければ決めずに次の待ちへ進む。
- 他の腕を読んだ。`Unit` は決めず、`String`・`Bytes` は `compare_text`・`compare_bytes` が等しいときに `None` を返し、`List`・`Set` は `Slots`、`Map` は `Pairs`、`Data` は `Constructors` と `Slots` を積む。`Constructors` は `Some(Equal)` を続行として扱う。同じ誤りは四つの腕だけだった。
- 処置の前との比較: 処置の前の `key_of_term`・`canonical_set`・`canonical_map` を、テストのモジュールに `OldKey`（導出の `PartialEq`・`Ord`）として写した。鍵の符号化を持つ 39 の項（整数・文字・真偽・単位・文字列・バイト列・Decimal・列・集合・対応・データ。先頭が等しい列・データ・対応と、Decimal の scale の行を含む）の全ての組 1,521 組について、現在の `eval_term(Measure::SetSize, {a, b})` と、鍵を `[a, b]` とする対応の `MapSize` を走らせ、`OldKey` の等号から求めた期待（等しければ 1、違えば 2）と比べた。処置の後は 3,042 件すべて一致した。誤りを一時的に戻すと、`ListValue([1, 2])` と `ListValue([1, 3])` の組で現在 1、処置の前 2 となって落ちた。一時的なテストは確認の後に消した。
- 文字列・バイト列の並べ替えの順序は長さを先に比べるため Lean の `sortCodes` と違うが、等しい鍵の同値類は処置の前と同じで、集合・対応の大きさはその同値類だけで決まる。比較の方法は、この同値類が一致することを確かめる形にした。

### 所見 11（中）sort の一致と先頭が等しい鍵の行

- 足した行は 9 行である。欄の射影は `field_result_sort_mismatch_eval_term`（`eval_term(Field(String, D{7}))` が `None`）と `field_result_sort_mismatch_same_closed_observation`（`same_closed_observation(Field(String, D{7}), 7)` が偽）で、どちらも `check_sorts` を通らない入口である。Lean の宣言は `Term.observe` の `.field` と `BuiltinSchema.sameClosedObservation`。
- 鍵の行は `set_of_lists_equal_prefix`（`{[1,2],[1,3]}` が 2）、`set_of_lists_equal_prefix_character`（先頭の `Character` が等しい列）、`set_of_maps_equal_boolean_key`（先頭の `Boolean` の鍵が等しい対応）、`set_of_data_equal_prefix_fields`（同じ構成子で第二の欄だけが違うデータ）、`set_of_maps_equal_key_prefix_value`（同じ鍵で後の値だけが違う対応）、`set_of_lists_equal_prefix_decimal`（係数と scale が等しい Decimal の後ろが違う列）、`set_of_lists_equal_prefix_decimal_scale`（係数が等しく scale が違う Decimal を含む列）である。Lean の宣言は `Observation.keyCode?` の `keySlotCodes`・`keyMapCodes`。
- 誤りを戻して確かめた。`key_cmp` の四つの腕を処置の前の形に戻すと、`cargo test -p benitoite --lib proof::closed::tests::field_projection_and_key_rows_match_lean -- --exact` は `set_of_lists_equal_prefix` で `left: Some(1)`、`right: Some(2)` となって落ちた。sort の一致を外す変異（`sort == reference.result` を常に真にする）でも、`field_result_sort_mismatch_eval_term` で `left: Some(Integer(WideInt { negative: false, magnitude: [7] }))`、`right: None` となって落ちた。どちらも元に戻し、同じテストが通ることを確かめた。

### 所見 12（軽）コメントの不正確

- `closed.rs` の 366〜368 行を「位置は一つずつ数えて訪ねる。表現外の整数は組み立ての時点で観測全体を評価不能にし、捨てるのは数えた後の仕事だけである」に直した。
- `key_cmp` の `///` を「二つの鍵を全順序で比べる。…長さを先に比べるので、導出の `Ord` の辞書式の順とは違う。この順序は正規形の並べ替えと等号の判定にだけ使い、順序そのものは Lean の `sortCodes` と一致させない」に直した。`compare_constructors` の `///` からも「導出の `Ord` と同じ順序」を外し、字面は長さを先に比べることを書いた。
- `schema.rs` の `same_observation` の `///` は、01-12 に記述の無い空の名前の `constructorIs` の根拠を、Lean の `BuiltinSchema.observationAtom` の `.data` の腕に替えた。

### 所見 13（情報）記録の食い違い

- `results.md` の所見 4 の文と、「この処置は受理の集合を変えない」を直した。受理の集合は、所見 10 の退行により Lean より広がっていた。処置その2はそれを処置の前へ戻す。
- `signatures.md` 第13節の `eval_pred` のコメントを「Lean の `evalClosed`（強い Kleene の三値）。閉じていない述語は `None`。」に直した。
- レビューが指摘した検査記録（`R20.C-fix1-check.log` が work の 4 行だけだったこと）は、この処置では復元していない。この節には、この処置で実行したコマンドの出力だけを記す。

### 実行した検査

| 検査 | コマンド | 出力の行 | 終了 |
|---|---|---|---:|
| 群 C の lib テスト | `cargo test -p benitoite --lib proof::` | `test result: ok. 63 passed; 0 failed; 5 ignored; 0 measured; 1568 filtered out; finished in 0.22s` | 0 |
| 長いテスト（既定） | `cargo test -p benitoite --lib proof:: -- --ignored` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1631 filtered out; finished in 5.70s`（`real 5.83`） | 0 |
| 長いテスト（gc-stress） | `cargo test -p benitoite --lib --features gc-stress proof:: -- --ignored` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1631 filtered out; finished in 0.07s`（`real 36.93`。機能のビルドを含む） | 0 |
| 群 C の lib テスト（gc-stress） | `cargo test -p benitoite --lib --features gc-stress proof::` | `test result: ok. 63 passed; 0 failed; 5 ignored; 0 measured; 1568 filtered out; finished in 0.06s`（`real 0.22`） | 0 |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 45.79s` | 0 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished dev profile [unoptimized + debuginfo] target(s) in 33.09s` | 0 |
| 整形 | `cargo fmt --all -- --check` | `cargo fmt --all` の後の実行は出力なし、終了 0 | 0 |
| 足した行のテスト | `cargo test -p benitoite --lib proof::closed::tests::field_projection_and_key_rows_match_lean -- --exact` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1635 filtered out; finished in 0.00s` | 0 |
| 処置の前との比較（一時的） | `cargo test -p benitoite --lib proof::closed::tests::temporary_pre_fix_key_comparison -- --exact` | 処置の後は `1 passed`、誤りを戻すと `1 failed`（`set of ListValue([1, 2]) and ListValue([1, 3])` で `left: Some(1)`、`right: Some(2)`）。一時的なテストは後に消した | 0 / 失敗（意図した確認） |
| 誤りを戻した表（所見 10） | 上の表のテスト | `row set_of_lists_equal_prefix` で `left: Some(1)`、`right: Some(2)` となって失敗。元に戻した後に成功 | 失敗（意図した確認） |
| 変異 M4（sort の一致を外す） | 上の表のテスト | `row field_result_sort_mismatch_eval_term` で `left: Some(Integer(WideInt { negative: false, magnitude: [7] }))`、`right: None` となって失敗。元に戻した後に成功 | 失敗（意図した確認） |

20 分を超えたコマンドは無い。長いテストの 5 件は `proof::certificate::tests::long_chain_drops_without_recursion`・`proof::keys::tests::long_conjunction_is_walked_without_recursion`・`proof::nnf::tests::deep_negation_is_normalized_without_recursion`・`proof::nnf::tests::wide_linear_fact_is_encoded_without_recursion`・`proof::term::tests::deep_terms_are_walked_without_recursion` である。`scripts/check.sh --level work` などの共通の検査は取りまとめが行うので、この処置では実行していない。

### 足したテストの行と test-audit

足したのは `proof::closed::tests::field_projection_and_key_rows_match_lean` の 9 行（欄の射影 2、鍵 7）であり、新しいテストは足していない。テストの件数は 63 のままである。

1. 守る振る舞い: Lean の `Term.observe` の `.field` の結果の sort の条件と、`Observation.keyCode?` の `keySlotCodes`・`keyMapCodes` が、先頭のスカラーが等しい入れ子の鍵でも後ろの要素を比べること。入口は `eval_term`・`same_closed_observation`・`Pred.evalClosed`。
2. 失敗する退行: 射影の腕の `sort == reference.result` を外す、`key_cmp` の四つの腕で等しいときにも比較を決める、等しい先頭で比較を打ち切る、といった変更で失敗する。実際に sort の一致を外す変異と、四つの腕を戻す変異で落ちることを確かめた。
3. 既存のテストがその失敗を捕まえない理由: 既存の `field_result_sort_mismatch` の行は `check_sorts` で先に `None` になるため射影の腕を通らない。既存の鍵の行は、先頭の要素が違う組（`data_same_constructor_different_fields` は `[1]` と `[2]`）だけを持つ。`measures_match_lean` の集合・対応の行も、先頭が等しく後ろが違う入れ子の鍵を持たない。
4. 差し込み口: 要しない。既存の `run_term`・`with_meter`・`NoRecord` と、公開の `eval_term`・`same_closed_observation` を使う。本番の公開の範囲・フラグ・ラッパーは足していない。

### 申し送り

- `key_cmp` の順序は、文字列・バイト列・構成子の字面で長さを先に比べる。正規形の並べ替えと等号の判定にだけ使い、Lean の `sortCodes` の順序そのものとは一致させない。集合・対応の大きさと等号は、処置の前と同じ同値類になる。
- 処置の前との比較に使った一時的なテストは残っていない。一時的な印も残っていない。
- 所見 10 の修正は受理の集合を Lean より広げない。処置の前（`bac719730`）の受理へ戻す。
- 群 D の検査器と探索が `key_cmp` を直接使うことはない。集合・対応の鍵の大きさと正規化を通してだけ使う。

## 取りまとめの検査（処置その2、2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 581 秒。
- 点検: `key_cmp` の 4 つの腕は値が違うときだけ比較の結果を決め、等しければ次の要素へ進む。
- `cargo test -p benitoite --lib proof::` は `63 passed; 5 ignored`、長いテスト 5 件は通常 5.64 秒・gc-stress 0.05 秒で通過。
- work: `scripts/check.sh --level work --base ae140c06ad380f54fda9a41e31ff7028189989b3 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 106.68 秒。lib は `1607 passed; 0 failed; 29 ignored`。
