# R20.02 一時の正確な整数 `WideInt` の結果

2026-11-13。基準 B_WORK は `0d0d6fa6f1cc20b921bcd24af5f7a47e285a0195`、ブランチは `m014/r20.02`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作はしておらず、コミット・checkout・branch・stash・reset を行っていない。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| 新 `crates/benitoite/src/proof/wide.rs` | `WideInt`（符号と `u32` の語の列）、語ごとに計上する算術、4 件のテスト（1173 行。うち本番は 1〜467 行、テストは 468〜1173 行） |
| `crates/benitoite/src/proof/mod.rs` | `pub mod wide;` の一行（9 行） |

`src/proof/wide.rs` 以外のファイルは触っていない。`src/proof/mod.rs` の変更は署名の節の「宣言の一行」だけである。他のモジュール（`coefficient` など）の宣言は足していない。

## 実装の概要

状態は「符号 `bool` と、下位から並べた `u32` の語の列」で持つ。上位の 0 の語を持たない正規形にしたので、導出した `PartialEq`・`Eq` が数の等号と一致する。0 は空の列で符号は正である。`i128::MIN` も `unsigned_abs` から 4 語（`[0, 0, 0, 0x8000_0000]`）として写し、切り詰めない。

計上の粒度は次の表のとおりである。全ての演算は語の演算の直前に `work` を呼び、上限が尽きたらその語を生成・加算せずに `Err(ProofStop::StepsExhausted)` を返す。

| 仕事 | 計上 |
|---|---|
| 語の読取り（`magnitude` の 1 語） | `Element` 1 |
| 語の生成（結果の 1 語を積む） | `Element` 1 |
| 1 語の加算（桁上げを含む一回） | `Add` 1 |
| 1 語の減算（借りを含む一回） | `Sub` 1 |
| 1 語どうしの積 | `Mul` 1 |
| 積を結果の語へ足す加算 | `Add` 1 |
| 桁上げを足す加算 | `Add` 1 |
| 1 語の比較 | `CompareWord` 1 |
| 負号・複製 | 語ごとに読取り `Element` と生成 `Element`（1 語あたり 2） |
| `zero`・`is_zero`・`is_negative`、`to_i128` の「4 語を超える」判定 | 計上しない（O(1) の読み。signatures.md 第1.3節の 2） |

- `from_i128` は語の生成を数える。`to_i128` は語の読取りを数え、符号を含めた範囲を検査して `Ok(None)` を返す。4 語を超える大きさは語を読まずに `None` にする（長さの O(1) の読みだけで、i128 に入らないと決まる）。
- `add` は符号が同じなら大きさの加算、違えば大きさの比較をはさんで減算する。`sub` は符号が違えば大きさの加算、同じなら比較をはさんで減算し、左が小さいときは結果の符号を反転する。
- `mul` は教科書式の語の積で、`u64` の積（`wrapping_mul`）と結果の語・桁上げの加算を数える。桁上げの伝播も語ごとに `Add` と `Element` を数える。結果は上位の 0 の語を取り除いて正規形にする（取り除くために読む語も `Element` で数える）。
- `neg` は語ごとの複製として数える（`Operation::Negate` は使わない。符号の反転は固定幅の語演算ではない）。0 の符号は正に保つ。
- `mul_pow10` は 10 の `WideInt` を作り、指数の回だけ `mul` を繰り返す。独立の指数の上限を置かないので、指数が大きいときは基本操作の上限で `StepsExhausted` になる。Decimal の桁合わせ（`decimalAligned`）を保存域で切り詰めない。
- `compare` は符号が違えば符号だけで決め、同じなら語を上位から比べる。正規形なので語の数が違えば長さだけで大小が決まり、その場合は語を読まない。
- 補助の `magnitude_add` の結果は上位の 0 の語を持たない（最上位の語が 0 なら必ず桁上げがある）ので、加算では正規化の読取りをしない。`magnitude_sub` と `mul` は正規化する。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test ... ok` も出力された。次の表は `test result` の行を写したものである。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 |
|---|---|---|---|---:|
| 1 | `proof::wide::tests::matches_i128_where_it_fits` | `cargo test -p benitoite --lib -- --exact proof::wide::tests::matches_i128_where_it_fits` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1565 filtered out; finished in 0.00s` | 0 |
| 2 | `proof::wide::tests::u64_max_square_needs_more_than_128_bits` | `cargo test -p benitoite --lib -- --exact proof::wide::tests::u64_max_square_needs_more_than_128_bits` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1565 filtered out; finished in 0.00s` | 0 |
| 3 | `proof::wide::tests::decimal_alignment_of_96_bit_coefficients` | `cargo test -p benitoite --lib -- --exact proof::wide::tests::decimal_alignment_of_96_bit_coefficients` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1565 filtered out; finished in 0.00s` | 0 |
| 4 | `proof::wide::tests::stops_before_the_operation_when_steps_run_out` | `cargo test -p benitoite --lib -- --exact proof::wide::tests::stops_before_the_operation_when_steps_run_out` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1565 filtered out; finished in 0.00s` | 0 |

単位の節の「途中の検査」は次のとおり。

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---:|---:|
| `cargo test -p benitoite --lib proof::wide` | `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.02s` | 0 | 1 秒 |

「長いテスト」の指定はないので、`#[ignore = "long: ..."]` と gc-stress の実行は無い。上限 `u64::MAX` を使う 1〜3 の試験は、入口で止まらずに結果を返すことを `run_unlimited` が確かめている（停止したら panic する）。4 の試験は上限を 0 から 51 まで一つずつ増やして走らせる。

## 表の形のテストの行

`matches_i128_where_it_fits` の行は次の 15 行である。各行で、左の値の往復（`from_i128` → `to_i128`）、左の負号、和、差、積、比較を `i128` の `checked_*` と `cmp` に照らす。`i128` に収まらない結果は `to_i128` の `Ok(None)` と一致しなければならない。

| 行 | left | right | 主に確かめること |
|---|---:|---:|---|
| `zero` | 0 | 0 | 0 の往復と四則、比較 Equal |
| `cancel` | 1 | −1 | 符号違いの和が 0、差が 2 |
| `word_carry` | 0xffff_ffff | 1 | 語をまたぐ桁上げ（和が 2^32） |
| `borrow_across_words` | 0x1_0000_0000 | −1 | 2 語の値と符号違いの和・差 |
| `add_overflows_the_storage` | `i128::MAX` | 1 | 和が `None`、差と積は収まる |
| `negate_overflows_the_storage` | `i128::MIN` | −1 | 往復が `i128::MIN`、負号が `None`、積が `None` |
| `negative_product` | −3_000_000_000 | 4_000_000_007 | 符号違いの和・差と負の積 |
| `small_square` | 0x7fff_ffff | 0x7fff_ffff | (2^31−1)^2 が収まる |
| `u64_square_exceeds_the_storage` | 0xffff_ffff_ffff_ffff | 0xffff_ffff_ffff_ffff | 積が `None`（符号付き 129 ビット） |
| `wide_negative` | −2^100 | 2^50 | 4 語と 2 語の和・差、積が `None` |
| `zero_times_min` | 0 | `i128::MIN` | `i128::MIN` の往復と 0 との和・差 |
| `subtract_across_words` | 0x1_0000_0000_0000_0000 | 1 | 2 語にまたがる差と桁上げ |
| `negative_difference` | 1 | 0x1_0000_0000_0000_0000 | 同符号で左が小さい差の符号反転 |
| `positive_difference_of_negatives` | −1 | −0x1_0000_0000_0000_0000 | 負どうしの差の符号反転 |
| `negative_sum` | 3 | −5 | 符号違いの和で右の符号が結果を決める |

Lean との対応は次のとおりである。証明書の検査器（`Certificate.check`・`CertificateKernel.check`）はこの単位では呼ばない。

- `u64_max_square_needs_more_than_128_bits` は `CoefficientModel.temporaryProduct (2^64−1) (2^64−1)` を数学の Int で `2^128 − 2^65 + 1` として比べる。期待する語は下位から `[0x1, 0x0, 0xffff_fffe, 0xffff_ffff]`。`CoefficientModel.save 128` に当たる判定は `to_i128` の `None` で確かめる。
- `decimal_alignment_of_96_bit_coefficients` は `ProofReplayExamples` の `decimal` の行（`(Observation.decimal 79228162514264337593543950335 0).compare .gt (.decimal 79228162514264337593543950335 28)`）を、`CoefficientModel.decimalAligned c s d t = (c*10^t, d*10^s)` と `decimal_compare` に照らす。c = d = 2^96−1、s = 0、t = 28 で、桁合わせの語は下位から `[0xf000_0000, 0xc1da_fd9e, 0xdfb0_31a1, 0x0fff_ffff, 0x3e25_0261, 0x204f_ce5e]`、比較は `Greater`、逆は `Less`、`to_i128` は `None`。

`stops_before_the_operation_when_steps_run_out` の操作列は 51 操作である。段は create、from 3、from 5、3+5、5×8、−40、8 と 40 の比較、3×10^2、8−40、destroy の 10 段で、各段の操作はテストの中に `Element`・`Add`・`Sub`・`Mul`・`CompareWord` まで書いた。上限 0〜51 の各回で、`LeanState::execute`（Lean の `execute` の写し）を同じ操作列に当てた停止した接頭辞と、計上器の使用数・予約数・残り・停止理由・記録した操作の種類と順序が一致することを確かめる。上限 1 の回は create が残り 2 を要するので止まり、使用数は上限より 1 小さい 0、残りは 1 になる。`with_meter` の後の予約数は全ての回で 0 である。

## test-audit の作成時の関門

問いは `SKILL.md` の文のまま写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。

| テスト | 問1 | 問2 | 問3 | 問4 |
|---|---|---|---|---|
| `matches_i128_where_it_fits` | 和・差・積・負号・比較・往復が `i128` の数学と一致し、`i128` に収まらない結果が `Ok(None)` になる（切り詰めない）こと | 符号の付け間違い、語をまたぐ桁上げ・借りの落ち、範囲外の結果を `Some` で返す切り詰め、負の比較の逆転、`i128::MIN` の写し漏れ | 新規のモジュールで既存のテストは無い。他の 3 件は特定の大きな値と上限の境界で、符号を混ぜた一般の算術の表ではない | なし。固定署名の公開 API だけを使い、テストのための引数・公開を足していない |
| `u64_max_square_needs_more_than_128_bits` | `(2^64−1)^2` の正確な 4 語と、符号付き 128 ビットの保存域に収まらないこと（`Ok(None)`） | 飽和・切り詰め（`i128::MAX` への丸め）、32×32 の積の桁上げの誤り、符号の誤り | 表の `u64_square_exceeds_the_storage` の行は `to_i128` の `None` と他の演算を見るが、積の語そのものは見ない。正確な語の持ち主はこのテストである | なし。`magnitude` は同じモジュールのテストから読むだけで、本番の差し込み口を足していない |
| `decimal_alignment_of_96_bit_coefficients` | `decimalAligned` の `(c*10^t, d*10^s)` を 96 ビットの最大係数と scale 28 で正確に計算し、比較と保存域の外を返すこと | 桁合わせの切り詰め・飽和、10 の冪の誤り、大きい桁の比較の符号の逆転 | 他のテストは `mul_pow10` と指数を持つ桁合わせを扱わない。Lean の `decimal` の行に対応する唯一のテストである | なし。固定署名の `mul_pow10` と `compare` を使う。桁合わせの語は同じモジュールのテストから `magnitude` を読んで確かめ、本番の差し込み口は足していない |
| `stops_before_the_operation_when_steps_run_out` | 全ての上限で、成功した操作の接頭辞・使用数・予約数・残り・停止理由・操作の種類が Lean の `execute` と一致し、停止した演算の結果を返さず、終わりの破棄で予約が 0 になること | 演算の後にまとめて計上する、上限を越えて続ける、失敗した操作を記録する、create の必要数を＋1 にする、rollback をしない、部分的な結果を返す、負号や語の生成を数えない | R20.01 の計上器のテストは合成の操作列を使い、`WideInt` の実際の操作列は通らない。他の 3 件は上限 `u64::MAX` で停止を起こさない | なし。Lean の `execute` の写しはテストの中だけに置き、`create`・`destroy`・`Ticket` は固定署名のまま使う |

4 件は独立した契約（一般の算術、128 ビットを超える正確な積、Decimal の桁合わせ、上限での停止と接頭辞）を一つずつ持つ。テストのためだけの本番のコードは無い。

## 共通の指示 9 の grep

指定されたコマンドは次である。`wide.rs` は未追跡なので `git diff` には現れず、追跡済みの差分（`mod.rs` の一行）にも一致する行が無いため、出力は 0 行で終了 1 だった。取り込みで `wide.rs` が追跡されると、下に挙げる 9 行が現れる。

```text
$ git diff 0d0d6fa6f1cc20b921bcd24af5f7a47e285a0195 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（出力なし。0 行）
```

新しいファイルは未追跡なので、同じ正規表現を `git diff --no-index -- /dev/null <ファイル>` に当てて確かめた。`mod.rs` は 0 行、`wide.rs` は 9 行で、全て `#[cfg(test)] mod tests`（468 行目から）の中にあった。テストのモジュールの外の行は無いので、理由を書く行も無い。

```text
$ git diff --no-index -- /dev/null crates/benitoite/src/proof/wide.rs | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
9 行
```

| 行 | 内容 | 場所 |
|---:|---|---|
| 782 | `u64::try_from(self.pending.len()).unwrap()` | テスト（`LeanState::reserved`） |
| 814 | `let mut next = self.clone();` | テスト（`LeanState::step` の Work） |
| 823 | `let mut next = self.clone();` | テスト（`LeanState::step` の Create） |
| 839 | `let mut next = self.clone();` | テスト（`LeanState::step` の Destroy） |
| 852 | `let mut state = self.clone();` | テスト（`LeanState::execute`） |
| 1081 | `let total = u64::try_from(expected.len()).unwrap();` | テスト（停止の試験） |
| 1113 | `let mid_len = usize::try_from(inside.used).unwrap();` | テスト（停止の試験） |
| 1117 | `mid_len + usize::try_from(inside.reserved).unwrap(),` | テスト（停止の試験） |
| 1120 | `let prefix = log.actions.get(..mid_len).unwrap();` | テスト（停止の試験） |

本番のコードには `.unwrap()`・`.expect()`・`as` の数値変換・`.clone()` は無い。`Vec` は `push`・`get`・`get_mut` で扱い、添字を使わない。

## 局所の検査

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---:|---:|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 13.89s` | 0 | 14 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 5.86s` | 0 | 6 秒 |
| `cargo fmt --all -- --check` | （出力なし） | 0 | 3 秒 |

`cargo fmt --all -- --check` は最初に `wide.rs` の折り返しの差を出したので、`cargo fmt --all` で直してから同じコマンドを再実行し、上のとおり終了 0 を確かめた。

## 計画からのずれと申し送り

1. 減算は `Operation::Sub` で数えた。単位の節の手順は「語の加算・乗算・比較は `Add`・`Mul`・`CompareWord`」と書くが、署名の `sub` と Lean の `Operation.Sub` に合わせて `Sub` を一語一回数える。加算・乗算・比較の対応は変えていない。
2. `neg` は `Operation::Negate` を使わず、語ごとの読取りと生成（`Element` 2／語）で数えた。単位の節の「負号・複製を語ごとに数える」に従い、符号の反転そのもの（固定幅の語演算ではない）は別に数えない。
3. 乗算の 1 語の組は「積 `Mul`、結果の語への加算 `Add`、桁上げの加算 `Add`」の 3 操作とし、加算・減算は桁上げ・借りを含む 1 語の演算を 1 回と数えた。この粒度の表をこの結果に残したので、R50 の全実作業との照合で使える。
4. `mul_pow10` は 10 を指数の回だけ掛ける。独立の指数の上限を置かないので、指数が大きいときは基本操作の上限で `StepsExhausted` になる。Decimal の scale 28 はこの経路で計算する。大きな指数の停止を確かめる長いテストは、単位の節が指定していないので作っていない。
5. `to_i128` は 4 語を超える大きさを語の読取りなしで `Ok(None)` にする（長さの O(1) の読みだけで i128 に入らないと決まる）。この「読まずに決める」点は、計上の省略に見えないかの確認対象として申し送る。4 語以下は全ての語を読んでから範囲を検査する。
6. 表の `matches_i128_where_it_fits` は 11 行から 15 行に増やした。増やした 4 行（`subtract_across_words`・`negative_difference`・`positive_difference_of_negatives`・`negative_sum`）は、`sub` の同符号・左が小さい腕と `add` の右が負の腕を覆うためである。行を減らす・期待を弱める変更はしていない。
7. 実装の確認のために、2〜3 語の値の積 200 組を `u128` の計算と比べる一時のテストを `wide.rs` の中で走らせ、一致を確かめた後に削除した。成果物には残していない。
8. 共通の指示の 10 の作業末の work（`scripts/check.sh --level work`）と long・gc-stress・heap・形式化の検査は、単位の節の指定がなく、取りまとめが行うため実施していない。完了条件の 4 件、途中の検査、`cargo build -p benitoite --all-targets`、`cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` だけを実施した。
9. 署名（型の欄・構成子・関数の引数と戻り値）は変えていない。触ったファイルは「触るファイル」の二つだけである。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（DeepSeek Harness、新しいセッション）。外側の時間 819 秒。
- 点検: 全ての公開の演算が計上器を受け取り、語の読取り・生成・加算・減算・乗算・比較をその演算の直前に数える。結果を飽和・切り詰める形は無く、収まらない値は `to_i128` の `Ok(None)` になる。数えない `==`・`clone` は本番のコードに無い。`decimal_alignment_of_96_bit_coefficients` の期待の語は、`(2^96 − 1) × 10^28` を Python で計算した値と一致した。係数は `ProofReplayExamples.lean` の `decimal` の行と同じ。
- 申し送りの 1〜5 は受け入れる。5（4 語を超える大きさを読まずに `None`）は長さの読み出しだけで決まるので、計上の省略に当たらない。乗算の結果の領域の 0 埋め（`vec![0u32; length]`）は数えないが、長さは既に数えた二つの入力の語の数の和で抑えられる。
- 完了条件の 4 件を取りまとめが実行し直し、各 `test result: ok. 1 passed` を得た。
- work: `scripts/check.sh --level work --base 0d0d6fa6f1cc20b921bcd24af5f7a47e285a0195 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。終了 0、外側の時間 107.37 秒。lib は `1544 passed; 0 failed; 22 ignored`。`tests_related` は第7.1節の理由で外した。
