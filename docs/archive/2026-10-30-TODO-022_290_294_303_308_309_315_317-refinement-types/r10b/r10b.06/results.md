# R10b.06 反例の実現で文字列の長さの片方を補う — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.06`、基準 B_WORK は
`8a275cf415682f26c75a59422970c04757fc4c20`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git log`・`git show`・`git diff`・`git grep` は読むだけに
使った。

## 1. 読んだもの

- `r10b/detail.md` 第2.1節・第4.0節、`r10b/units.md` の冒頭と R10b.06 の節、
  `r10b/signatures.md` 第12節。
- `r20/units.md` の R20.35、`r20/r20.42/correspondence.md` 第2.15節（`realize` は
  Lean に無い処理系の決定、J-R20-2 の案 B）。
- `src/proof/realize.rs` の `build_value`・`build_string`・`realize`・`realize_key`・
  `Realized::absorb`、`src/proof/decide.rs` の `outcome_table` と文字列の問い合わせ、
  `src/proof/steps.rs` の `work_many`・`with_meter`、`src/proof/outcome.rs` の
  `UnrealizedReason`・`Counterexample`。
- AGENTS.md「実装の規約」「テストの運用」、スキル `test-audit`。

## 2. 変えたファイル

`git diff --numstat 8a275cf415682f26c75a59422970c04757fc4c20 -- crates/benitoite/src
docs/…/r20/units.md` の出力である。

```text
116	18	crates/benitoite/src/proof/realize.rs
3	0	docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/units.md
```

| ファイル | 変えたこと |
|---|---|
| `src/proof/realize.rs` | `build_value` の `Realized::StringLengths` の腕で、`(Some(n), None)` と `(None, Some(n))` を `(n, n)` に補うようにした。負の n は今までどおり `NegativeMeasure`、両方 `None` は `UnsupportedKey` のまま。`build_string(n, n, meter)` が `a` を n 個並べた ASCII の文字列を作る。モジュール・`realize`・`Realized` の文書コメントを新しい規則に合わせた。既存試験 `unsupported_key_and_unconstrained_atom_are_unproved` から文字列の行を除き、完了条件の三つの試験を足した。 |
| `r20/units.md` | R20.35 の実現の表に、文字数と byte 数の片方だけのときの行を足し、2026-11-14 の設計者の決定（docs/todo の TODO-335 を「補う」）の日付と、補った値も閉じた評価で確かめ直すことを書いた。 |

署名（引数・戻り値・欄・構成子）は変えていない。新しい公開の関数・型は足していない。

## 3. 実装した形

- `build_value` の `Realized::StringLengths { characters, bytes }` は、まず
  `(characters, bytes)` を次のように決める。
  - `(Some(n), None)` と `(None, Some(n))`: `(n, n)` に補う。
  - `(Some(c), Some(b))`: 今までどおり `(c, b)`。
  - `(None, None)`: 今までどおり `UnsupportedKey`（`realize_key` は片方だけの
    `StringLengths` しか作らないので、実際には届かない）。
- 補った後の負の n は、既存の負の measure の検査で `NegativeMeasure` になる。
  `bytes < characters` と `4 * characters < bytes` の検査、UTF-8 の範囲の検査は
  そのまま通す。
- 補った `(n, n)` は既存の `build_string(n, n, meter)` へ渡す。文字数と byte 数が
  等しいので、この関数は `a` を n 個並べた ASCII の文字列を作る。確保する byte 数は
  `build_string` が確保の前に `work_many` で数えており、上限を超える n は確保の前に
  `StepsExhausted` で止まる。
- `realize` の流れは変えていない。作った値で前提を全て真・結論を偽に評価できた
  ときだけ `Counterexample` を返し、成り立たなければ今までどおり
  `PremiseNotTrue`・`GoalNotFalse` の `Unproved` にする。
- `unsupported_key_and_unconstrained_atom_are_unproved` は、欄の射影と、鍵に現れず
  原子にだけ現れる変数の二つの行だけにした（完了条件の「文字列の行を取り除いた形」）。

## 4. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力の行をそのまま写す。

```text
=== cargo test -p benitoite --lib -- --exact proof::realize::tests::unsupported_key_and_unconstrained_atom_are_unproved
test proof::realize::tests::unsupported_key_and_unconstrained_atom_are_unproved ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1808 filtered out; finished in 0.00s
=== cargo test -p benitoite --lib -- --exact proof::realize::tests::one_string_length_is_completed_with_ascii
test proof::realize::tests::one_string_length_is_completed_with_ascii ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1808 filtered out; finished in 0.00s
=== cargo test -p benitoite --lib -- --exact proof::realize::tests::completed_string_failing_recheck_is_unproved
test proof::realize::tests::completed_string_failing_recheck_is_unproved ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1808 filtered out; finished in 0.00s
=== cargo test -p benitoite --lib -- --exact proof::realize::tests::completed_string_respects_steps
test proof::realize::tests::completed_string_respects_steps ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1808 filtered out; finished in 0.00s
=== cargo test -p benitoite --lib -- --exact proof::decide::tests::outcome_table
test proof::decide::tests::outcome_table ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1808 filtered out; finished in 0.00s
```

`one_string_length_is_completed_with_ascii` の表の行は、文字数だけ 2 の候補と byte 数
だけ 2 の候補の二行で、どちらも `Counterexample` の値が `Term::String("aa")` になる
ことを確かめる。`completed_string_failing_recheck_is_unproved` は、文字数だけ 2 の
候補から作る `"aa"` の byte 数が 2 であることを使う二行（前提の失敗で
`PremiseNotTrue`、結論が偽にならず `GoalNotFalse`）を確かめる。
`completed_string_respects_steps` は、文字数だけ 2^50 の候補に上限 100,000 を与え、
`StepsExhausted` と `usage.used == limit`・`usage.reserved == 0` を確かめる。

## 5. 途中の検査

```text
=== cargo test -p benitoite --lib proof::realize
running 12 tests
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 1797 filtered out; finished in 0.00s
```

## 6. 局所の検査

```text
=== cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.20s
=== cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.95s
=== cargo fmt --all -- --check
（差なし。終了 0）
```

## 7. 設計書の反例の実現の記述

`grep -rn '候補不足\|反例の候補' docs/design` は出力なしで終了 1 だった。設計書に
該当する記述が無いので、設計書は変えていない（**該当なし**）。

## 8. test-audit の作成時の関門の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   `one_string_length_is_completed_with_ascii` は、`realize` が片方だけの長さの候補を
   `Counterexample` にし、割り当てがちょうど `"aa"`（文字数・byte 数ともに 2 の
   ASCII）になることを守る。`completed_string_failing_recheck_is_unproved` は、補った
   値でも閉じた評価をやり直し、前提を満たさない値は `PremiseNotTrue`、結論を偽に
   しない値は `GoalNotFalse` のまま `Unproved` にする不変条件を守る。
   `completed_string_respects_steps` は、確保の前に steps を数える資源の不変条件を守る。
   既存試験から文字列の行を除いたことは、欄の射影と制約の無い原子の契約を、新しい
   規則と矛盾しない形で残す。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   片方だけのときを `UnsupportedKey` のままにする（三つの新しい試験が落ちる）。
   欠けた方を 0 にする（`"aa"` でなく空文字列になるので
   `one_string_length_is_completed_with_ascii` が落ちる）。確保を先に行う（2^50 byte を
   確保しようとして `completed_string_respects_steps` が落ちるか、プロセスが落ちる）。
   補った後の閉じた評価を飛ばす（`completed_string_failing_recheck_is_unproved` が
   `Counterexample` を返して落ちる）。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   基準の `unsupported_key_and_unconstrained_atom_are_unproved` は、片方だけの長さを
   `UnsupportedKey` とすることを期待していた。`string_lengths_are_realized_within_utf8_bounds`
   と `proof::decide::tests::outcome_table` の文字列の行は、文字数と byte 数の両方を
   候補に持つ。片方だけの候補を反例にする契約、補った後の確かめ直し、片方だけの
   大きな n の steps を確かめる試験は無かった。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、
   注入のための引数）を要するか。**
   要しない。三つの試験は既存の `realize` と `with_meter`・`NoRecord`・
   `candidate_keys`・`logic_query` を使い、`build_value` は非公開のまま `realize` の
   入口から確かめる。公開の範囲、フラグ、注入の引数は変えていない。

## 9. 共通の指示の 9 の grep の行

```text
$ git diff 8a275cf415682f26c75a59422970c04757fc4c20 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+            let counterexample = result.expect("片方の長さ 2 の候補を実現できなかった");
```

この行は `#[cfg(test)] mod tests` の中（試験のモジュール）にある。試験のモジュールの
外に当たる行は無い。

## 10. 計画からのずれと申し送り

- 実装の計画からのずれは無い。片方だけの長さを同じ n で補い、`build_string(n, n)` で
  ASCII の文字列を作り、既存の閉じた評価で確かめ直す形にした。
- `units.md` の R10b.06 の手順 (3) は「既存の試験 `unsupported_key_and_unconstrained_atom_are_unproved`
  の文字列の部分を新しい期待へ直す」とあるが、同じ節の完了条件は「文字列の行を
  取り除いた形」とある。完了条件を正として文字列の行を取り除いた。片方だけの
  新しい期待は `one_string_length_is_completed_with_ascii` が持つ。古い
  `UnsupportedKey` の行を残すと新しい規則と矛盾するため、この二つは両立しない。
- `r20/units.md` の R20.35 は、単位の指示どおり実現の表と決定の日付だけを足した。
  R20.35 の「完了条件」の試験の一覧は変えていない。R10b.06 で足した三つの試験は
  この結果に記録した。R20.35 の一覧にも足すかは取りまとめが決める。
- `r10b/sweep/expected.tsv` は変えていない。この単位は受理・拒否と診断の符号を
  変えない（`Unproved` から `Refuted` に変わっても、型検査ではどちらも E0474 である）。
  台本の `now` の外れ 0 は取りまとめの確認に委ねる。
- 基準の試験 `string_lengths_are_realized_within_utf8_bounds` の両方の長さを持つ行は
  そのまま通る。`proof::decide::tests::outcome_table` の文字列の行（両方の長さを持つ
  2^50 と 2^63）も、この変更の影響を受けずに通る。

## 取りまとめの確かめ（2026-11-14）

- 第10節を読んだ。ずれは受け入れる。R20.35 の完了条件の一覧には足さない（この単位の三つの試験は本書に記録した）。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: detail.md 第7.2節の .06 の行の固定集合 `scripts/check.sh --level work --base 8a275cf415682f26c75a59422970c04757fc4c20 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally` は終了 0、115 秒（ビルドと台本を含む）、lib 1,777 件（ignored 32）。`--only` なしの dry-run の自動の選択は `tests_related` も含み、固定集合に無かったので、同節の規則に従って `--only tests_related` に Rust の単位と同じ 10 の `--test` を付けて実行した（終了 0、200 秒）。この実行で `random_programs` の `random_differential` も通った（R10b.03 の work で負荷のために上限を超えた試験。`r10b/r10b.03/results.md` の申し送りを閉じる）。
