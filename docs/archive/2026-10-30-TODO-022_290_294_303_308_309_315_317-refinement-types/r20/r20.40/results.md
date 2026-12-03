# R20.40 上限の選択と報告の形の結果

## 基準

- 基準のコミット（B_WORK）: `3e4d0e5e204c4c4a946a15d32564e750a6cca95f`
- 作業ブランチ: `m014/r20.40`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git diff` を使った。
- 変えたファイル:
  - `crates/benitoite/src/proof/text.rs`（3 行 → 103 行）
  - `crates/benitoite/src/proof/query.rs`（279 行 → 332 行）
  - `crates/benitoite/src/proof/outcome.rs`（361 行 → 490 行）
  - `crates/benitoite/src/typeck/refine_query.rs`（294 行 → 312 行）
- 変えたファイルの SHA-256（作業末）:
  - `src/proof/text.rs`: `8c4c0f8d2aa8c83bfe3105c1ad5ce161b5dbd0a4e8f4f22cdeac585d4c484a99`
  - `src/proof/query.rs`: `b97e79379f26efbb19e4e4d47f08e2098869bc01e9fe592b9379e45342c09b22`
  - `src/proof/outcome.rs`: `16f3527594c78d577f82abb5dad0a859e5f331f71d118e11945d0b330cdf9447`
  - `src/typeck/refine_query.rs`: `28379279e0571012a89d8d873507269d6177c2bb518242c2057aaba339ec4330`
- 触っていないファイル: `src/proof/mod.rs`、`src/proof/steps.rs`、`src/proof/decide.rs`、`src/typeck/mod.rs`、`src/typeck/decls.rs`、`src/diag/`。

## 実装の概要

- `typeck::refine_query::function_limit` を署名の第19節の形で足した。`BindingMap<ProofSteps>` から宣言の束縛を鍵にして `ProofSteps` の値と元位置を引き、`StepLimit::for_function` へ `Some((value, span))` として渡す。指定が無ければ `None` を渡し、継承した上限と出どころをそのまま返す。0 の指定は既定値へ落とさず `QueryError::ZeroFunctionLimit` を返す。
- `proof::text` に、報告の種類（5）・会計の打ち切りの理由（2）・候補を実現できなかった理由（8）・上限の出どころ（5）の英語の説明を定数として置いた。`proof::outcome` と `proof::query` の enum に `text()` の公開の読み出しを足し、`proof::text` の `match` が全ての構成子を網羅する形にした。`diag::codes` は変えていない。
- `StepLimit::for_function` と `ProofOutcome::report` は R20.06 の時点で署名どおりに実装済みであった。この単位では振る舞いを変えず、完了条件のテストを足して、出どころを落とさないことと四項目を写すことを確かめた（ずれ 1）。
- 報告の四項目は `ProofOutcome::report` が `usage.used`・`usage.limit`・`limit.source`・`version` から写す。出どころは `LimitSource` のままで、関数の指定では `Function(Span)` を保つ。人向けの文は `LimitSource::text()` が返し、元位置は `Function` の欄を R60 が組み合わせる。

## 完了条件

### 1. `proof::query::tests::function_limit_overrides_inherited`

**達成。** `TypeckOutput.proof_steps` を渡す行を足した。型検査の出力の表から `ProofSteps { value: 25, span }` を引き、継承した `CommandLine` の上限を `Function(span)` で上書きすること、指定の無い関数は継承した値と出どころ（`CommandLine` と `Default`）を保つこと、0 の指定は `ZeroFunctionLimit` になることを確かめる。

```text
$ cargo test -p benitoite --lib -- --exact proof::query::tests::function_limit_overrides_inherited

running 1 test
test proof::query::tests::function_limit_overrides_inherited ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
```

### 2. `proof::outcome::tests::report_carries_four_step_items`（O152）

**達成。** 既定でない `LimitSource::Function(span())` を持つ結果から報告を作り、使用数 120・上限 250・出どころ `Function(span())`・版 `STEPS_VERSION` の四項目を写すことを確かめる。結果の種類は `Proved` である。`usage.limit` と `limit.value` が一致することも確かめる。

```text
$ cargo test -p benitoite --lib -- --exact proof::outcome::tests::report_carries_four_step_items

running 1 test
test proof::outcome::tests::report_carries_four_step_items ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
```

### 3. `proof::outcome::tests::every_reason_has_text`

**達成。** 報告の種類 5・打ち切りの理由 2・実現できなかった理由 8・上限の出どころ 5 の全ての構成子の文を列挙し、それぞれが空でなく、英語の ASCII で、前後に空白がなく、同じ集合の中で互いに異なることを確かめる。構成子を足すと `proof::text` の `match` がコンパイルの誤りになる。

```text
$ cargo test -p benitoite --lib -- --exact proof::outcome::tests::every_reason_has_text

running 1 test
test proof::outcome::tests::every_reason_has_text ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1735 filtered out; finished in 0.00s
```

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::query

running 2 tests
test proof::query::tests::var_sorts_answer_all_three_variable_forms ... ok
test proof::query::tests::function_limit_overrides_inherited ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1734 filtered out; finished in 0.00s
```

```text
$ cargo test -p benitoite --lib proof::outcome

running 6 tests
test proof::outcome::tests::every_reason_has_text ... ok
test proof::outcome::tests::report_carries_four_step_items ... ok
test proof::outcome::tests::unknown_reasons_are_exactly_two ... ok
test proof::outcome::tests::report_borrows_without_copying ... ok
test proof::outcome::tests::only_proved_is_proved ... ok
test proof::outcome::tests::report_has_no_certificate_indices ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 0.00s
```

`typeck/refine_query.rs` を触ったので、既存の写しの試験も走らせた。

```text
$ cargo test -p benitoite --lib typeck::tests::refine_query

running 9 tests
test typeck::tests::refine_query::assume_appends_carrier_facts_and_refinement_leaves ... ok
test typeck::tests::refine_query::unrefined_target_is_not_a_query ... ok
test typeck::tests::refine_query::carrier_facts_match_lean ... ok
test typeck::tests::refine_query::structured_target_needs_decomposition ... ok
test typeck::tests::refine_query::open_context_is_rejected ... ok
test typeck::tests::refine_query::annotation_obligation_becomes_query ... ok
test typeck::tests::refine_query::argument_slot_context_is_sorted ... ok
test typeck::tests::refine_query::carrier_facts_bound_integer8 ... ok
test typeck::tests::refine_query::typeck_outcome_becomes_query ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1727 filtered out; finished in 0.08s
```

長いテスト（`#[ignore = "long: ..."]`）は作っていない。`gc-stress` の構成で大きさを下げるテストも無い。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.77s
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.56s
```

```text
$ cargo fmt --all -- --check
EXIT:0
```

## test-audit の作成時の関門の四つの問い

### `proof::query::tests::function_limit_overrides_inherited`

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** `StepLimit::for_function` と `typeck::refine_query::function_limit` が、関数の `@proofSteps` の値と元位置を継承した上限より優先すること、指定の無い関数では継承した上限の値と出どころ（`CommandLine`・`Default`）を保つこと、0 の指定を既定値へ落とさず `ZeroFunctionLimit` にすること。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。** 関数の指定を無視して継承値を返す、出どころを `Function(span)` にしない、指定の無い関数で出どころを `Default` に取り違える、0 を `Ok` で返す、`ProofSteps` の表の引き当てを逆にする、値と元位置を取り違える、のいずれかで失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。** 既存の `function_limit_overrides_inherited` は `StepLimit::for_function` だけを直接呼び、型検査の出力の `ProofSteps` の表からの引き当てを見ていなかった。`typeck::tests::refine_query` にも `function_limit` の試験は無い。この単位で主となる試験に `TypeckOutput.proof_steps` の行を足した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 要さない。`TypeckOutput::default()` と公開の `proof_steps` は既存の型検査の出力であり、`function_limit` は署名の第19節が定める公開の関数である。フラグ・ラッパー・テスト専用の引数は足していない。

### `proof::outcome::tests::report_carries_four_step_items`（O152）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** `ProofOutcome::report` が、使用数・上限・出どころ・計上の版の四項目を結果から写すこと。出どころは既定ではなく関数の指定（`Function(Span)`）であり、値を写すときに落とさないこと。報告は証明書の節の番号を持たないこと（後半は既存の `report_has_no_certificate_indices` が主となる試験である）。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。** 報告の `source` を常に `Default` にする、`used` と `limit` を取り違える、`version` を別の定数にする、`report` が `limit.value` と `usage.limit` のどちらかを誤って選ぶ、出どころを落として値だけを返す、のいずれかで失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。** 既存の `report_has_no_certificate_indices` は `LimitSource::Default` の結果だけを使い、全ての欄を名指しした `ProofReport` と比べる。出どころが常に `Default` になる退行はこの既存の試験を通ってしまう。`report_borrows_without_copying` は反例の参照だけを見る。非既定の出どころを写す契約はこの単位で主となる試験を置いた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 要さない。`ProofOutcome` と `ProofReport` の既存の公開の欄と `report` だけを使う。フラグ・ラッパー・テスト専用の引数は足していない。

### `proof::outcome::tests::every_reason_has_text`

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 報告の種類・打ち切りの理由・実現できなかった理由・上限の出どころの全ての構成子に、空でない英語の短い説明があること。同じ集合の中で文が重複しないこと。英語であることを ASCII で確かめ、コメントや実装の字面が混ざらないようにすること。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。** 定数を消す、空の文にする、日本語の文にする、二つの理由に同じ文を割り当てる、`match` の腕を別の理由の文へ写す、のいずれかで失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。** `proof::text` は R20.01 で `//!` だけの空のファイルとして置かれ、R20.06 でも文を足していない。理由の文を読む公開の入口が無く、この契約を確かめる試験は存在しなかった。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** フラグ・ラッパー・テスト専用の引数は要さない。ただし、`ReportKind::text`・`UnknownReason::text`・`UnrealizedReason::text`・`LimitSource::text` の四つの公開の読み出しを足した。これは R60 が人向けの報告を組み立てるための本番の入口であり、テスト専用の差し込み口ではない。署名の第20節の「公開の関数 101」に対する増加なので、ずれ 2 として報告する。

## 共通の指示の 9 の grep

```text
$ git diff 3e4d0e5e204c4c4a946a15d32564e750a6cca95f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+            function_limit(&output.proof_steps, def, inherited).unwrap(),
+            function_limit(&output.proof_steps, no_attribute, inherited).unwrap(),
+            function_limit(&output.proof_steps, no_attribute, default).unwrap(),
```

3 行。全て `crates/benitoite/src/proof/query.rs` の `#[cfg(test)] mod tests` の中である。本番のコードに `unwrap`・`expect`・`as` の数値の変換・`.clone()` は無い。

## 計画からのずれと申し送り

1. **`StepLimit::for_function` と `ProofOutcome::report` は既に完成していた。** 基準のコミットで R20.06 の実装がそのまま残っており、署名の第8節・第6節の形を満たしていた。この単位では振る舞いを変えず、完了条件の試験だけを足した。`StepLimit::for_function` の変更は無い。
2. **公開の読み出しを四つ足した（要確認）。** `proof::text` は署名の第1.1節のとおり非公開の `mod text;` のままにした。定数を非公開のまま R60 から読めるようにするため、`ReportKind::text`・`UnknownReason::text`・`UnrealizedReason::text`・`LimitSource::text` を公開の読み出しとして足した。署名の第20節の「公開の関数 101」は 105 になる。署名の型の欄・構成子・既存の関数の引数と戻り値は変えていない。取りまとめが公開の範囲の拡大を許さないと判断するなら、`proof::text` を公開のモジュールにして定数を公開する形（モジュールの公開の範囲が変わる）か、R60 が読み出しを足す形へ直す必要がある。
3. **`proof` の試験が `typeck` を読む（.41 の grep と両立しない。要判断）。** `function_limit_overrides_inherited` は単位の指示どおり `TypeckOutput.proof_steps` を渡すため、`#[cfg(test)] mod tests` の中で `crate::typeck::{ProofSteps, TypeckOutput}` と `crate::typeck::refine_query::function_limit` を読む。本番の `proof` は `typeck` を読まない（モジュールの依存は変えていない）。しかし .41 の依存の境界の grep は `src/proof` 全体を走査するので、この 2 行が当たり 0 にならない。

   ```text
   $ grep -rnE 'crate::(runtime|external|builtins|cli|typeck|ir|vm|bytecode|refinterp|pipeline|resolve|syntax|modules|diag|prelude)' crates/benitoite/src/proof
   crates/benitoite/src/proof/query.rs:177:    use crate::typeck::refine_query::function_limit;
   crates/benitoite/src/proof/query.rs:178:    use crate::typeck::{ProofSteps, TypeckOutput};
   ```

   .40 の完了条件（`TypeckOutput.proof_steps` を渡す行）と .41 の grep 0 は両立しない。取りまとめが、.41 の grep をテストのモジュールだけ除く形に直すか、.40 の試験の置き場（完全名）を変えるかを決める必要がある。この単位では .40 の完了条件を優先した。
4. **上限の出どころの文は種類だけを返す。** `LimitSource::Function(Span)` の `text()` は「関数の `@proofSteps` の指定」を返し、元位置は `Span` の欄が持つ。R60 は文と元位置を組み合わせて表示する。
5. **`diag::codes` は変えていない。** 理由の説明は `proof::text` に置いた（2026-11-14 の取りまとめの補足）。
6. **申し送り（R60）**: 人向けの報告は `ProofOutcome::report` の四項目と `ReportKind::text`・`UnknownReason::text`・`UnrealizedReason::text`・`LimitSource::text` を使える。`LimitSource::Function` の元位置は `Span` から取り、`ReportKind::Rejected` の詳細（`Malformation`）は人向けの報告へ出さない（O152・D36）。
7. **申し送り（取りまとめ）**: 作業末の work（`scripts/check.sh --level work`）は共通の指示の 10 のとおり取りまとめが行う。この単位では `cargo build -p benitoite --all-targets`・`cargo clippy -p benitoite --all-targets -- -D warnings`・`cargo fmt --all -- --check` を走らせ、全て通った。統合ターゲットに `crate::proof` の読者が無いことは detail.md 第7.1節にある。反例の台本 87 件は .40 の取り込みの後に取りまとめが走らせる。

## 取りまとめの判断と作業末の検査

- ずれ 2（公開の読み出しを 4 つ足し、公開の関数が 101 から 105 になる）は受け入れた。読み出しだけで受理に関わらない。.43 の照合表で数える。
- ずれ 3（完了条件のテストが `crate::typeck` を読み、.41 の依存の境界の grep と両立しない）は、依存の境界を本番のコードに対して確かめると決め、units.md の R20.41 の手順 (1) をテストのモジュールの行を除いて 0 に直した（設計者の不在中の委任により推す案で決めた）。
- work: `scripts/check.sh --level work --base 3e4d0e5e204c4c4a946a15d32564e750a6cca95f --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`。
- DeepSeek の所要: 499 秒、出力 63,405 トークン（キャッシュの読み 9,122,432）。
