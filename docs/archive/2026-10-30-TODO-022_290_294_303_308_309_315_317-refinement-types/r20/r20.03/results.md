# R20.03 係数の保存と部分演算の結果

2026-11-13。基準 B_WORK は `d02bc270014a2a47793a5d1fd81e0279eade611a`、ブランチは `m014/r20.03`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作はしておらず、コミット・checkout・branch・stash・reset を行っていない。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| 新 `crates/benitoite/src/proof/coefficient.rs` | `STORAGE_BITS`・`Binary`・`CoefficientFailure`・`binary`・`neg`・`store` と 2 件のテスト（498 行。うち本番は 1〜109 行、テストは 111〜498 行） |
| `crates/benitoite/src/proof/mod.rs` | `pub mod coefficient;` の一行（10 行） |

`crates/benitoite/src/proof/coefficient.rs` 以外のファイルは触っていない。`src/proof/mod.rs` の変更は署名の節の「宣言の一行」だけである。署名（型の欄・構成子・関数の引数と戻り値）は変えていない。

## 実装の概要

`CoefficientModel.storageBits` は 128 で、`i128` の値域は `CoefficientRepresented 128`（`−2^127 ≤ n < 2^127`）と一致する。したがって、保存済みの `i128` を受ける `binary` と `neg` では入力の範囲比較をせず、結果の表現可能性を固定幅演算のあふれとして検査する（設計書 01-12「篩の係数と基本操作の計上」。保存済みの固定幅の入力に同じ範囲比較を課す規範ではない）。

計上の粒度は次のとおりである。全ての公開の関数は計上器を受け取り、基本操作の直前に `work` を呼ぶ。上限が尽きたら、その操作を行わずに `Err(ProofStop::StepsExhausted)` を返す。

| 仕事 | 計上 |
|---|---|
| `Add`・`Sub`・`Mul`・`Divide` の固定幅演算一回 | その演算の `Operation` を一回（`work`） |
| `Negate` の固定幅演算一回 | `Operation::Negate` を一回（`work`） |
| 演算の失敗（あふれ・零除数・最小値/−1）の分類 | 数えない。失敗の後の比較は記録しない（設計書 01-12） |
| `store` の語の読取り | `WideInt::to_i128` が語ごとに `Operation::Element` を数える |
| `store` の表現外の判定（4 語を超える長さ） | 数えない（長さの O(1) の読み。signatures.md 第1.3節の 2） |

- `binary` は `i128` の `checked_add`・`checked_sub`・`checked_mul`・`checked_div_euclid` を使う。結果が収まらないときは内側の `Err(CoefficientFailure::NotRepresented)` を返し、外側の `Err` は steps の停止だけに使う。
- 除算はユークリッド除算である。零除数は `CoefficientFailure::ZeroDivisor`、`i128::MIN / −1` とあふれは `NotRepresented`。零除数と最小値/−1 の分類は、失敗した演算の後に読むだけなので steps に数えない。
- `neg` は `checked_neg` を使い、`i128::MIN` の負号を `NotRepresented` にする。
- `store` は `WideInt::to_i128` の結果が `None` なら `Err(ProofStop::CoefficientRepresentation)` を返す。steps の超過 (`StepsExhausted`) とは別の理由である。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test ... ok` も出力された。次の表は `test result` の行を写したものである。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 |
|---|---|---|---|---:|
| 1 | `proof::coefficient::tests::binary_matches_lean_coefficient_model` | `cargo test -p benitoite --lib -- --exact proof::coefficient::tests::binary_matches_lean_coefficient_model` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1567 filtered out; finished in 0.01s` | 0 |
| 2 | `proof::coefficient::tests::store_reports_representation_not_steps` | `cargo test -p benitoite --lib -- --exact proof::coefficient::tests::store_reports_representation_not_steps` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1567 filtered out; finished in 0.00s` | 0 |

単位の節の「途中の検査」は次のとおり。

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---:|---:|
| `cargo test -p benitoite --lib proof::coefficient` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1566 filtered out; finished in 0.00s` | 0 | 11 秒（コンパイルを含む） |

「長いテスト」の指定はないので、`#[ignore = "long: ..."]` と gc-stress の実行は無い。上限 `u64::MAX` を使う試験は、入口で止まらずに結果を返すことを `run_unlimited` が確かめている（停止したら panic する）。`store` の試験は上限を 0・3・4 にして、表現外と steps の超過を分けて確かめる。

## 表の形のテストの行

`binary_matches_lean_coefficient_model` は 29 行である。各行で、`CoefficientModel.binary`（Add・Sub・Mul・Divide）又は `CoefficientModel.neg` の結果と、数えた固定幅演算を比べる。証明書の検査器（`Certificate.check`・`CertificateKernel.check`）はこの単位では呼ばない。

| 行 | 演算 | a | b | 期待 | 数えた演算 | Lean の宣言・行 |
|---|---|---|---:|---:|---|---|
| `coefficient_max` | Add | `i128::MAX` | 0 | `Ok(i128::MAX)` | `Add` | `CoefficientModel.save 128 (2^127−1)`（`ProofReplayExamples` の `coefficient`） |
| `add_min_plus_one` | Add | `i128::MIN` | 1 | `Ok(i128::MIN + 1)` | `Add` | `CoefficientModel.binary 128 .add` |
| `add_max_plus_one` | Add | `i128::MAX` | 1 | `Err(NotRepresented)` | `Add` | `CoefficientModel.binary 128 .add` |
| `add_min_minus_one` | Add | `i128::MIN` | −1 | `Err(NotRepresented)` | `Add` | `CoefficientModel.binary 128 .add` |
| `add_word_carry` | Add | 0x7fff_ffff_ffff_ffff | 1 | `Ok(0x8000_0000_0000_0000)` | `Add` | `CoefficientModel.binary 128 .add` |
| `sub_max_minus_max` | Sub | `i128::MAX` | `i128::MAX` | `Ok(0)` | `Sub` | `CoefficientModel.binary 128 .sub` |
| `sub_max_minus_minus_one` | Sub | `i128::MAX` | −1 | `Err(NotRepresented)` | `Sub` | `CoefficientModel.binary 128 .sub` |
| `sub_min_minus_one` | Sub | `i128::MIN` | 1 | `Err(NotRepresented)` | `Sub` | `CoefficientModel.binary 128 .sub` |
| `sub_borrow` | Sub | 0x1_0000_0000 | 1 | `Ok(0xffff_ffff)` | `Sub` | `CoefficientModel.binary 128 .sub` |
| `mul_max_times_one` | Mul | `i128::MAX` | 1 | `Ok(i128::MAX)` | `Mul` | `CoefficientModel.binary 128 .mul` |
| `mul_min_times_one` | Mul | `i128::MIN` | 1 | `Ok(i128::MIN)` | `Mul` | `CoefficientModel.binary 128 .mul` |
| `mul_minus_one_times_min` | Mul | −1 | `i128::MIN` | `Err(NotRepresented)` | `Mul` | `CoefficientModel.binary 128 .mul` |
| `mul_zero_times_min` | Mul | 0 | `i128::MIN` | `Ok(0)` | `Mul` | `CoefficientModel.binary 128 .mul` |
| `mul_minus_one_times_minus_one` | Mul | −1 | −1 | `Ok(1)` | `Mul` | `CoefficientModel.binary 128 .mul` |
| `representation_u64_square` | Mul | `u64::MAX` | `u64::MAX` | `Err(NotRepresented)` | `Mul` | `CoefficientModel.save 128 (temporaryProduct u64max u64max) = none`（`ProofReplayExamples` の `representation`） |
| `negative_divisor` | Divide | −3 | −2 | `Ok(2)` | `Divide` | `CoefficientModel.binary 128 .divide (−3) (−2)`（`ProofReplayExamples` の `negativeDivisor`） |
| `divide_positive_by_negative` | Divide | 3 | −2 | `Ok(-1)` | `Divide` | `CoefficientModel.binary 128 .divide` |
| `divide_negative_by_positive` | Divide | −3 | 2 | `Ok(-2)` | `Divide` | `CoefficientModel.binary 128 .divide` |
| `divide_positive_by_positive` | Divide | 3 | 2 | `Ok(1)` | `Divide` | `CoefficientModel.binary 128 .divide` |
| `divide_by_zero` | Divide | 5 | 0 | `Err(ZeroDivisor)` | `Divide` | `CoefficientModel.binary 128 .divide` |
| `divide_zero_by_zero` | Divide | 0 | 0 | `Err(ZeroDivisor)` | `Divide` | `CoefficientModel.binary 128 .divide` |
| `divide_min_by_minus_one` | Divide | `i128::MIN` | −1 | `Err(NotRepresented)` | `Divide` | `CoefficientModel.binary 128 .divide` |
| `divide_min_by_one` | Divide | `i128::MIN` | 1 | `Ok(i128::MIN)` | `Divide` | `CoefficientModel.binary 128 .divide` |
| `divide_zero_by_minus_one` | Divide | 0 | −1 | `Ok(0)` | `Divide` | `CoefficientModel.binary 128 .divide` |
| `divide_max_by_minus_one` | Divide | `i128::MAX` | −1 | `Ok(-i128::MAX)` | `Divide` | `CoefficientModel.binary 128 .divide` |
| `neg_max` | Neg | `i128::MAX` | — | `Ok(-i128::MAX)` | `Negate` | `CoefficientModel.neg 128 (2^127−1)` |
| `neg_min_plus_one` | Neg | `i128::MIN + 1` | — | `Ok(i128::MAX)` | `Negate` | `CoefficientModel.neg 128` |
| `neg_zero` | Neg | 0 | — | `Ok(0)` | `Negate` | `CoefficientModel.neg 128` |
| `neg_min` | Neg | `i128::MIN` | — | `Err(NotRepresented)` | `Negate` | `CoefficientModel.neg 128 (2^127)` |

各行は、結果に加えて `usage.used == 1`、`usage.reserved == 0`、記録した操作が上表の「数えた演算」一回だけであることを確かめる。零除数の行も、試みた除算一回を数え、失敗の後の分類の比較は数えない。表の後に、上限 0 で `binary` と `neg` が外側の `StepsExhausted` を返し、使用数 0・記録なしになることも確かめる（計上器の停止を捨てて結果を返す実装を捕まえる）。

## `store` の試験

`store_reports_representation_not_steps` は、次の値と上限で `store` の結果と使用数を確かめる。

| 値 | 語数 | 上限 | 結果 | 使用数 | 確かめること |
|---|---:|---:|---|---:|---|
| `i128::MAX` | 4 | 4 | `Ok(i128::MAX)` | 4 | 上端の保存と語の読取り |
| `i128::MIN` | 4 | 4 | `Ok(i128::MIN)` | 4 | 下端の保存と `i128::MIN` の復元 |
| 0 | 0 | 0 | `Ok(0)` | 0 | 0 は語を持たない |
| `(2^64−1)^2 = 2^128 − 2^65 + 1` | 4 | 4 | `Err(CoefficientRepresentation)` | 4 | 4 語を読んでから表現外と判定する |
| 同上 | 4 | 3 | `Err(StepsExhausted)` | 3 | 読めた接頭辞で steps の超過になる |
| `(2^127−1) × 16` | 5 | 0 | `Err(CoefficientRepresentation)` | 0 | 長さだけで表現外と決まり、steps と混ざらない |
| `−(2^127+1)` | 4 | 4 | `Err(CoefficientRepresentation)` | 4 | 負の側の表現外を符号で読み違えない |

4 語の表現外の値は、上限 4 では表現の理由、上限 3 では steps の理由になる。2 行の対照により、`CoefficientRepresentation` と `StepsExhausted` を入れ替えたりまとめたりしていないことを確かめる。負の側の表現外は、4 語を読んだ後の符号を含む範囲の検査で拒否される。5 語の値は `WideInt::to_i128` が語を読まずに `Ok(None)` を返す経路（長さの O(1) の読み）を通る。

## test-audit の作成時の関門

問いは `SKILL.md` の文のまま写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。

| テスト | 問1 | 問2 | 問3 | 問4 |
|---|---|---|---|---|
| `binary_matches_lean_coefficient_model` | `binary` と `neg` の結果が Lean の `CoefficientModel.binary`・`neg` と一致すること。加減乗のあふれ、除算のユークリッド性、零除数と最小値/−1 の区別、各呼び出しが固定幅演算を一回だけ数えること | 切り捨て除算（`−3 / −2` が 1、`−3 / 2` が −1 になる）、零除数を 0 として続ける、あふれを飽和・折り返しで返す、最小値/−1 を受理する、計上器の停止を捨てて結果を返す、演算を数えない、失敗の後の比較を数える | 新規のモジュールで既存のテストは無い。`wide.rs` の試験は `WideInt` の語の算術を確かめるが、`i128` の係数の部分演算は通らない。境界の近い行は表にまとめ、この契約の主となるテストを一つにした | なし。固定署名の公開 API と `with_meter`・`ActionLog` だけを使い、テストのための引数・公開を足していない |
| `store_reports_representation_not_steps` | `store` が保存幅の外を `CoefficientRepresentation` で返し、steps の不足を `StepsExhausted` のまま区別すること。語の読取りを数え、長さだけで決まる経路では読まないこと | `None` を `StepsExhausted` 又は `Ok(0)` にする、5 語の値を上限 0 で steps の停止にする、語の読取りを数えない、4 語の表現外を受理する、`i128::MIN` を取り違える | `WideInt::to_i128` の試験は `Ok(None)` を確かめるが、`store` の `ProofStop` の理由は通らない。`binary` の表は内側の `CoefficientFailure` を見ており、外側の `CoefficientRepresentation` と `StepsExhausted` の区別はこのテストが主である | なし。固定署名の `store`・`WideInt`・`with_meter` だけを使う。5 語の値も公開の `mul` で作る |

2 件は独立した契約（固定幅の部分演算の結果と計上、保存の理由の区別）を一つずつ持つ。テストのためだけの本番のコードは無い。

## 共通の指示 9 の grep

指定されたコマンドは次である。`coefficient.rs` は未追跡なので `git diff` には現れず、追跡済みの差分（`mod.rs` の一行）にも一致する行が無いため、出力は 0 行で終了 1 だった。

```text
$ git diff d02bc270014a2a47793a5d1fd81e0279eade611a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（出力なし。0 行）
```

新しいファイルは未追跡なので、同じ正規表現を `git diff --no-index -- /dev/null <ファイル>` に当てて確かめた。`mod.rs` は 0 行、`coefficient.rs` も 0 行だった。

```text
$ git diff --no-index -- /dev/null crates/benitoite/src/proof/coefficient.rs | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（出力なし。0 行）
```

本番のコードにもテストにも `.unwrap()`・`.expect()`・`as` の数値変換・`.clone()` は無い。テストのモジュールの外の行も無いので、理由を書く行も無い。

## 局所の検査

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---:|---:|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 14.01s` | 0 | 15 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 6.22s` | 0 | 7 秒 |
| `cargo fmt --all -- --check` | （出力なし） | 0 | 3 秒 |

`cargo fmt --all -- --check` は `cargo fmt --all` で整形した後に実行し、上のとおり終了 0 を確かめた。

## 計画からのずれと申し送り

1. 単位の完了条件は 2 件だが、`neg` の境界は `binary` と同じ固定幅の部分演算の契約なので、`binary_matches_lean_coefficient_model` の表に `Neg` の 4 行を入れた。テストを 3 件に増やさず、2 件の完了条件のまま `CoefficientModel.binary` と `neg` の両方を覆う。
2. 計上は「固定幅演算一回につき一操作」とした。`binary` は演算の前に `Add`・`Sub`・`Mul`・`Divide` を一回数え、`neg` は `Negate` を一回数える。零除数と最小値/−1 の失敗を分類する `b == 0` の比較は、失敗した演算の後に読むだけなので数えない（設計書 01-12「停止した後の比較・加算・生成は記録しない」）。この粒度を .43 の全実作業との照合で使う。
3. `store` は 4 語を超える値を語の読取りなしで `CoefficientRepresentation` にする。長さの O(1) の読みだけで決まるので計上の省略に当たらない（signatures.md 第1.3節の 2）。4 語以下は全ての語を読んでから範囲を検査する。
4. 単位の節の「手順」の除算は `i128::checked_div_euclid` で実装した。零除数は `checked_div_euclid` の `None` を `b == 0` で分類する。`3 / (−2) = −1`、`(−3) / (−2) = 2`、`(−3) / 2 = −2` を表の行で確かめた。
5. 長いテスト、`#[ignore]`、gc-stress、heap、形式化の検査はこの単位の指定に無いので実施していない。共通の指示の 10 の作業末の work（`scripts/check.sh --level work`）は取りまとめが行うため、この単位では実行していない。
6. 署名（型の欄・構成子・関数の引数と戻り値）は変えていない。触ったファイルは「触るファイル」の二つだけである。`mod.rs` の宣言は `coefficient` の一行だけを足した。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（DeepSeek Harness、新しいセッション）。外側の時間 469 秒。
- 点検: `CoefficientRepresented 128` は `-(2^127) ≤ n < 2^127` で `i128` の値域と一致する（`CoefficientModel.lean` 6 行目）。Lean の `Int` の `/` はユークリッド除算（`Int.ediv`）で、`checked_div_euclid` と一致する。零除数は `b == 0` を先に見て `ZeroDivisor` に分け、他の失敗は `NotRepresented`、収まらない保存は `ProofStop::CoefficientRepresentation` で steps の超過と分かれる。検査を弱める形は無い。
- 完了条件の 2 件を取りまとめが実行し直し、各 `test result: ok. 1 passed` を得た。
- work: `scripts/check.sh --level work --base d02bc270014a2a47793a5d1fd81e0279eade611a --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。終了 0、外側の時間 101.30 秒。lib は `1546 passed; 0 failed; 22 ignored`。`tests_related` は第7.1節の理由で外した。
