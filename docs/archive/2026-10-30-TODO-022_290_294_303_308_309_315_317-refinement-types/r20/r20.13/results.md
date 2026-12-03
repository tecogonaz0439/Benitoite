# R20.13 線形の導出の検査

2026-11-13。基準のコミット B_WORK は `1dc3185cdf9f95d7dbe3198762a98c796b666fc4`、ブランチは `m014/r20.13`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status`・`git show` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/linear_step.rs`（新規 607 行。`#[cfg(test)]` は 248 行目から） | 署名の第11節の `check_linear_step` と、その非公開の補助（`FactView`・`check_combine`・`check_round`・`linear_fact`・`copy_linear`・`width_of`・`malformed`・`checked_stop`）。完了条件の `combine_and_round_match_lean`（18 行の表）と、計上を確かめる `combine_counts_work_before_combining` |
| `crates/benitoite/src/proof/mod.rs`（1 行を足した） | `pub mod linear_step;` |

触ったファイルはこの 2 ファイルだけである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。公開の追加は署名にある `check_linear_step` だけで、テストのための差し込み口も足していない。

## 実装の概要

- `check_linear_step` は Lean の `LinearStep.check`（`R/LinearCombination.lean` 54〜60 行目）を写す。`Combine` は `linearCombination`（同 15〜23 行目）、`Round` は `.round` の腕（同 56〜60 行目）を検査する。
- `Combine` は、空和なら幅 `n` の零係数と上端 0 から始める。各項について、枝の事実の番号から NNF の節を引き、線形式を得て、乗数 `k` を掛けた係数列と上端を `WideInt` の積・和で足し込む。和は `i128` に切り詰めず、最後に期待する線形式を `WideInt` に写して `WideInt::compare` で比べる。保存幅に収まらない途中の値も切り詰めない。
- 乗数は `0 ≤ k` を、丸めの除数は `0 < d` を検査する。負の乗数を絶対値で受けず、除数 0・負を受けない。
- `Round` は `source.coefficients = expected.coefficients.map (d * ·)` を各位置で確かめ、`expected.bound = source.bound / d` を確かめる。Lean の `Int./` は正の除数で下方へ丸めるので、`−3/2 = −2` になるよう `checked_div_euclid` を使う（`l30/detail.md` 第3節の注記どおり。言語の整数除算の零方向の切捨てとは別である）。
- どちらの構成子も、確かめた後の結果は Lean の `LinearStep.result` と同じく `expected` の内容を写して返す。`expected` を計算した値で上書きせず、計算した和と一致したことを確かめてから写す。
- 拒否の理由は `checker-cases.md` 第4節の行に合わせた。事実の番号の範囲外は `FactOutOfRange`（行 21 と同じ扱い）、事実が線形でない場合は `WrongFactKind`（行 29）、負の乗数は `NegativeMultiplier`（行 26）、係数の列の幅の不一致は `LengthMismatch`（行 28）、期待との食い違いは `ExpectedMismatch`（行 27）、正でない除数は `NonPositiveDivisor`（行 30・31）、整除しない係数と下方へ丸めていない上端は `BadRounding`（行 32・33）。
- 計上は、事実を一つ結合するごとに `Operation::Node`、係数と結果の一要素を作るごとに `Operation::Element`、丸めの除算一回に `Operation::Divide` を、その仕事の直前に数える。積・和・語の比較は `WideInt` が語ごとの基本操作として数える。予約（`Ticket`）は作らないので、終わりの予約数は 0 になる。
- `ProofStop::Malformed` は `CheckFailure::Stopped` に入れず、`CheckFailure::Malformed` へ写す（署名 第7節の「`Stopped(Malformed)` は作らない」）。`WideInt` の不変条件が破れる場合（この関数の入力では起こらない）は `ExpectedMismatch` として断る。
- `unwrap`・`expect`・添字・`as` の数値変換・`todo!()`・`unsafe` は本番のコードで使っていない。テストのモジュールの中だけで `unwrap` と `.clone()` を使っている。

## 完了条件の結果

完了条件は `proof::linear_step::tests::combine_and_round_match_lean` の 1 件である。実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。外側の時間は `/usr/bin/time -p` の `real` である。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 1 | `proof::linear_step::tests::combine_and_round_match_lean` | `cargo test -p benitoite --lib -- --exact proof::linear_step::tests::combine_and_round_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1609 filtered out; finished in 0.00s` | 0 | 0.13 秒 |
| 2 | `proof::linear_step::tests::combine_counts_work_before_combining`（完了条件の外に足したテスト） | `cargo test -p benitoite --lib -- --exact proof::linear_step::tests::combine_counts_work_before_combining` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1609 filtered out; finished in 0.00s` | 0 | 0.16 秒 |

### 完了条件 1 の内容（表の行）

`combine_and_round_match_lean` は Lean の `LinearStep.check`（`linearCombination` を呼ぶ）を入口として、`R/RefutationExamples.lean` の 13〜32 行目の `example`（宣言名は無い。受理の対照は `combine_refutes_at`・`odd_refutes_at` が同じ段を使う）と `R/LinearCombination.lean` の腕を、表の形で一件ずつ比べる。`Certificate.check`・`CertificateKernel.check` は通さない。各行の `lean` の欄にも、比べる Lean の行と入口を書いた。

`Combine`（`n = 1`、事実は `L(1; 0)`・`L(−1; −1)` の 2 件。行 10・11 だけ事実と幅が違う）:

| 行 | Lean の出どころ | 期待 |
|---|---|---|
| `combine_empty_sum` | `RefutationExamples.lean` 14 行目、`linearCombination` の `[]` の腕 | 受理 `L(0; 0)` |
| `combine_one_term` | 同 15 行目 | 受理 `L(1; 0)` |
| `combine_zero_multiplier_then_one_term` | 同 16 行目（零乗数を省かない） | 受理 `L(−1; −1)` |
| `combine_multiple_terms` | 同 17 行目、`combine_refutes_at`（82 行目）の `addBoth` | 受理 `L(0; −1)` |
| `combine_negative_multiplier` | 同 18 行目、`linearCombination` の `0 ≤ k`（checker-cases 行 26） | `M(NegativeMultiplier)` |
| `combine_fact_out_of_range` | 同 19 行目（`facts[2]?` が none） | `M(FactOutOfRange)` |
| `combine_expected_width` | 同 20 行目、`linearCombination` の長さの条件（checker-cases 行 28） | `M(LengthMismatch)` |
| `combine_expected_coefficient` | `LinearStep.check` の `decide`（期待式の係数の改竄） | `M(ExpectedMismatch)` |
| `combine_expected_bound` | 同 21 行目（checker-cases 行 27） | `M(ExpectedMismatch)` |
| `combine_key_width` | 同 22 行目（`n = 2`、事実の幅 1） | `M(LengthMismatch)` |
| `combine_wrong_fact_kind` | `NNF.linear?` が none の腕（checker-cases 行 29） | `M(WrongFactKind)` |

`Round`（`n = 1`、事実は行ごとに違う）:

| 行 | Lean の出どころ | 期待 |
|---|---|---|
| `round_negative_bound_floors` | `RefutationExamples.lean` 26 行目、`odd_refutes_at`（87 行目）の `.round 0 2`（−3/2 = −2） | 受理 `L(1; −2)` |
| `round_bound_toward_zero` | 同 27 行目（零方向の丸めは拒否。checker-cases 行 33） | `M(BadRounding)` |
| `round_coefficient_not_divisible` | 同 28 行目（checker-cases 行 32） | `M(BadRounding)` |
| `round_zero_divisor` | 同 29 行目（checker-cases 行 30） | `M(NonPositiveDivisor)` |
| `round_negative_divisor` | 同 30 行目（checker-cases 行 31） | `M(NonPositiveDivisor)` |
| `round_fact_out_of_range` | 同 31 行目（`facts[1]?` が none） | `M(FactOutOfRange)` |
| `round_expected_width` | `LinearStep.check` の `expected.coefficients.length = n` の条件 | `M(LengthMismatch)` |

### 完了条件の外に足したテスト

`combine_counts_work_before_combining` は、`check_linear_step` が可変長の仕事を各操作の直前に数え、上限が尽きたときは成功した操作の接頭辞で止まることを確かめる。十分な上限の操作の記録を取り、上限を 0 から成功に要する数まで一つずつ増やした実行の記録がその接頭辞と一致すること、停止の理由が `CheckFailure::Stopped(ProofStop::StepsExhausted)` であること、使用数が上限に等しく予約が 0 であることを確かめる。使用数と上限の単純な等号だけを条件にしていない（共通の指示の第7節）。成功に要する上限では記録が全体と一致することも確かめる。これは単位の完了条件ではないが、共通の指示の第1.3節「計上の規則」を新しい公開の関数に適用したことを確かめるために足した。

## 局所の検査

| 検査 | 実行したコマンド | 出力・終了 |
|---|---|---|
| 途中の検査 | `cargo test -p benitoite --lib proof::linear_step` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1608 filtered out; finished in 0.00s`、終了 0（外側 0.09 秒） |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 20.01s`、終了 0（外側 20.09 秒） |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished dev profile [unoptimized + debuginfo] target(s) in 13.07s`、終了 0（外側 13.17 秒） |
| 整形 | `cargo fmt --all -- --check` | 出力なし、終了 0 |

20 分を超えたコマンドは無い。

## test-audit（作成時の関門の四つの問い）

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

### `combine_and_round_match_lean`

1. Lean の `linearCombination` と `LinearStep.check` が定める受理・拒否の別を守る。空和の零係数、一項と複数項の非負結合、零乗数を省かないこと、負の乗数の拒否、事実の範囲外と線形でない事実の拒否、係数の列の幅の一致、期待する係数と上端の一致、正の除数、各係数の整除、負の上端の下方への丸め（−3/2 = −2）を含む。
2. 負の乗数を絶対値で受ける、零乗数の項を落とす、期待式を計算した値で上書きする、期待の上端を零方向で丸める、`source.coefficients = expected.coefficients.map (d * ·)` の向きを逆にする、幅の検査を省く、事実の種類を検査しない、といった退行で失敗する。
3. `proof::nnf` は `linearize`・`normalize`・述語への写しを、`proof::certificate` は証明書の型と木の規則を確かめるが、`check_linear_step` の受理・拒否を確かめるテストを持たない。`proof::nnf` の `linearize_matches_lean_examples` は係数の列までで、結合と丸めの検査を通さない。持ち主の境界は `proof::linear_step` の公開の `check_linear_step` である。
4. 要しない。公開の `check_linear_step`・`NnfArena::push` と、既にある `with_meter`・`ActionLog` だけを使う。本番の公開の範囲・フラグ・ラッパー・注入の引数は足していない。

### `combine_counts_work_before_combining`

1. 共通の指示の第1.3節「可変長の仕事は各基本操作の直前に数え、上限が尽きたらその操作を行わずに止まる」を、`check_linear_step` について守る。上限を一つずつ下げた実行の記録が成功した操作の接頭辞になり、停止の理由が steps の超過であり、使用数が上限に等しく予約が残らないことを確かめる。
2. 計数を丸ごと省く、一部の操作を数えない、上限を見ずに処理してから数える、予約を残す、といった退行で失敗する。成功に要する数が 1 以下になる実装も `full_used > 1` で失敗する。
3. `proof::steps` のテストは計上器そのものを確かめるが、`check_linear_step` の操作列は持たない。`proof::nnf` の `to_pred_counts_work_before_building` は別の関数の計上を確かめる。持ち主の境界は `proof::linear_step` の公開の `check_linear_step` である。
4. 要しない。公開の `check_linear_step` と既にある `with_meter`・`ActionLog` だけを使う。

## 共通の指示 9 の grep

実行したコマンド:

```text
git diff 1dc3185cdf9f95d7dbe3198762a98c796b666fc4 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
```

出力は 0 行（終了 1）であった。新しい `linear_step.rs` は未追跡なので、`git diff` には現れない。同じ正規表現を新規ファイルの全体へ当てて確かめた。

```text
git diff --no-index -- /dev/null crates/benitoite/src/proof/linear_step.rs | grep -nE '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
```

出力の行（14 行）:

```text
+                facts: pair.clone(),
+                facts: pair.clone(),
+                facts: pair.clone(),
+                facts: pair.clone(),
+                facts: pair.clone(),
+                facts: pair.clone(),
+                facts: pair.clone(),
+                facts: pair.clone(),
+                facts: pair.clone(),
+                facts: pair.clone(),
+            let arena = arena(row.facts.clone());
+                .map(|index| NnfIx(u32::try_from(index).unwrap()))
+        let full_used = u64::try_from(full_log.actions.len()).unwrap();
+            let prefix = usize::try_from(limit).unwrap();
```

すべて `crates/benitoite/src/proof/linear_step.rs` の `#[cfg(test)] mod tests`（248 行目から）の中の行である。テストのモジュールの外の行は無いので、理由を書く行も無い。本番のコードは `usize::try_from`・`u32::try_from` を使い、`as` の数値変換・`unwrap`・`expect`・`clone` を使っていない。

## 計画からのずれと申し送り

- 完了条件の `combine_and_round_match_lean` に加えて、計上を確かめる `combine_counts_work_before_combining` を足した。根拠は共通の指示の第1.3節と、単位の「計上の省略」の禁止である。完了条件の項目はすべて実行して確かめている。
- 表の行は Lean の `RefutationExamples.lean` 13〜32 行目の 15 例をすべて含み、完了条件の「期待式の改竄」を係数と上端に分け、「長さの不一致」を `Combine` の期待の幅・`Combine` の事実の幅・`Round` の期待の幅に分け、`WrongFactKind` の行を足した。18 行である。
- 拒否の理由は `checker-cases.md` 第4節の行に合わせた。事実の番号の範囲外は、`checker-cases.md` の `closeLinear` の行 21 と同じ `FactOutOfRange` とした。`LinearStep` の範囲外の行は表に無いが、`refute` の `derive` が同じ扱いをする前提である。後の単位（.22・.23）で `derive` を実装するときに、この理由を変える必要があれば報告する。
- 幅の変換が失敗する環境（64 ビットでない）は `LengthMismatch` とした。この固定幅の処理系では起こらない。
- `Round` の `source.coefficients` の幅が期待と違う場合は、Lean の係数の等号が偽になるので `BadRounding` とした。期待の係数の列の幅が `n` と違う場合は `LengthMismatch` とした。
- `ProofStop::Malformed` を `CheckFailure::Stopped` に入れないため、`checked_stop` は `ExpectedMismatch` へ写す。`WideInt` の不変条件が破れる場合だけに起こり、この関数の入力では起こらない。
- `signatures.md` の第11節は「確度: 確かめた」のままであり、署名を変えていない。`R/LinearCombination.lean` の `linearCombination`・`LinearStep.check`・`LinearStep.result` と `R/RefutationExamples.lean` を読んで形を照らし、この単位のテストで一致を確かめた。
- この単位に長いテストは無い。07-03 の `#[ignore = "long: ..."]` は付けていない。
- 作業末の第7節の work は共通の指示の補足により取りまとめが行う。この単位では途中の検査、完了条件の完全名、足したテスト、`cargo build -p benitoite --all-targets`・`cargo clippy -p benitoite --all-targets -- -D warnings`・`cargo fmt --all -- --check` を実行した。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 482 秒。
- 点検: `Combine` は Lean の `linearCombination`（負の乗数・事実の種類・幅を断り、和を正確な整数 `WideInt` で求め、`expected` と係数・上端の全てを比べる）、`Round` は `LinearStep.check` の `round`（`0 < d`、`source = expected × d`、上端はユークリッド除算、幅 n）と同じ条件で受理する。`expected` を計算した値で上書きしない。`Malformed` は `Stopped` に入れず `ExpectedMismatch` に写す（拒否の側）。
- 完了条件と足したテストを取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base 1dc3185cdf9f95d7dbe3198762a98c796b666fc4 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 107.95 秒。lib は `1581 passed; 0 failed; 29 ignored`。
