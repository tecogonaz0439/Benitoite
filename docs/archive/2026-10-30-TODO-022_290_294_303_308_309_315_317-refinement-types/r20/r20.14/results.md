# R20.14 閉じた評価（項の観測と比較）

2026-11-13。基準のコミット B_WORK は `bb520ab6765cda8a2ac8f90abdf1c75cb8dce08c`、ブランチは `m014/r20.14`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/closed.rs`（新規 2,212 行。`#[cfg(test)]` は 1,518 行目から） | 署名の第13節の `ClosedValue`・`eval_term`・`eval_pred`・`closed_true`・`same_closed_observation`・`eval_pred_with` と、その非公開の補助（項の巡回、観測の組み立て、measure、Decimal の桁合わせ、Float のビット列の比較、鍵の符号化、強い Kleene の三値、代入の sort の文脈）。完了条件の 3 件と、measure と計上を確かめるテスト 2 件 |
| `crates/benitoite/src/proof/mod.rs`（1 行を足した） | `pub mod closed;` |

触ったファイルはこの 2 ファイルだけである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。公開の追加は署名にある 6 項目だけで、テストのための差し込み口も足していない。

## 実装の概要

- `eval_term` は Lean の `Term.observe` を写す。変数は `None`、整数は `WideInt`、整数以外は観測した値を表す閉じた項を返す。列・対応・集合・データの位置は `Option<Term>` のまま組み立て、欠けた位置を `None` として残す。`Field` は受け手の構成子と位置、欄の sort を確かめ、`Measure` は `Observation.measure` の 7 種類、`Add`・`Neg`・`Scale` は両辺が整数のときだけ値を返す。項の `Add` の連なりは明示の積み重ね（`Vec`）で辿り、Rust のスタックを項の深さだけ使わない。
- `Observation.compare` は Character・Decimal・Float64・Float32・Boolean・String・Unit の 7 sort を写す。Decimal は `WideInt` の `mul_pow10` で `c * 10^t` と `d * 10^s` を正確に桁合わせし、`f64` へ変換しない。Float は元のビット列を読み、NaN は非等号だけを真にし、符号の違う 0 は等しいとする（Lean の `ieeeCompare`）。
- `eval_pred` は Lean の `Pred.evalWith` を写し、連言・選言・否定を強い Kleene の三値で評価する。評価できない側は `None` のまま残し、偽との連言・真との選言だけで結果を決める。`closed_true` は Lean の `Pred.closedTrue` と同じく、`eval_pred_with(pred, &[])` で `WF` と `Sorted` を確かめ、`some true` だけを成功とする。`same_closed_observation` は閉性を確かめてから両項を観測し、Float のビット列・Decimal の係数と scale・位置の欠け・構成子の字面を構造で比べる。
- `eval_pred_with` は Lean の `(predBind ν pred).evalClosed` に合わせ、代入の項が閉じていること、述語に残る変数がすべて代入にあること、置き換えた後の sort が通ることを確かめてから評価する。sort の文脈は代入の項の観測から作り、`proof::term::check_sorts` の数える検査を使う。
- 計上は、項と述語の節を一つ訪ねるごとに `Operation::Node`、位置と値の生成ごとに `Operation::Element`、文字列の文字の読取りごとに `Operation::ReadByte`、比較ごとに `Operation::CompareWord` を、その仕事の直前に数える。`WideInt` の語ごとの仕事は `WideInt` が数える。予約（`Ticket`）は作らないので、終わりの予約数は 0 になる。
- 段は署名に指定がないため `Phase::Search` に固定した。閉じた評価は判定の手続きの一部であり、探索・実現・検査のどこから呼ばれても同じ計上器で仕事の直前に数える。
- `unwrap`・`expect`・添字・`as` の数値変換・`todo!()`・`unsafe` は本番のコードで使っていない。テストのモジュールの中だけで `unwrap` と `.clone()` を使っている。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。外側の時間は `/usr/bin/time -p` の `real` である。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 1 | `proof::closed::tests::observations_match_lean_examples` | `cargo test -p benitoite --lib -- --exact proof::closed::tests::observations_match_lean_examples` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 0.00s` | 0 | 0.25 秒 |
| 2 | `proof::closed::tests::float_comparison_reads_bits` | `cargo test -p benitoite --lib -- --exact proof::closed::tests::float_comparison_reads_bits` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 0.00s` | 0 | 0.13 秒 |
| 3 | `proof::closed::tests::evaluation_failure_is_not_true` | `cargo test -p benitoite --lib -- --exact proof::closed::tests::evaluation_failure_is_not_true` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 0.00s` | 0 | 0.14 秒 |

### 完了条件 1 の内容（表の行）

`observations_match_lean_examples` は、Lean の `Pred.evalClosed` を入口として、次の 81 行を一件ずつ比べる。証明書の検査器（`Certificate.check`・`CertificateKernel.check`）は通さない。各行の比較の入口はテストの `lean` の欄にも書いた。

- `R/BuiltinLogicExamples.lean` の `closedComparisons` の 30 行。数値の 4 sort（Character・Decimal・Float64・Float32）×6 比較の 24 行は `closed_<sort>_<eq|ne|lt|le|gt|ge>`、真偽値・文字列・単位の 6 行は `closed_boolean_eq`・`closed_boolean_ne`・`closed_string_eq`・`closed_string_ne`・`closed_unit_eq`・`closed_unit_ne`。
- `R/BuiltinLogicExamples.lean` の `closedComparisonBoundaries` の 48 行。4 sort ×（同じ端点の 6 比較と逆向きの 6 比較）で、行の名前は `closed_boundary_equal` と `closed_boundary_reverse` を sort と比較ごとに繰り返す。
- `R/BuiltinLogicExamples.lean` の 116〜117 行目の NaN と符号の違う 0 の 2 行（`closed_float64_nan_eq_self`・`closed_float64_positive_zero_eq_negative_zero`）。
- `ProofReplayExamples.lean` の `rows` の `decimal` の 1 行（`closed_decimal_replay_example`。`79228162514264337593543950335` の scale 0 と 28 の比較が真）。

### 完了条件 2 の内容（表の行）

`float_comparison_reads_bits` は次の 12 行を比べる。入口は `Pred.evalClosed`。

| 行 | 期待 |
|---|---|
| `f64_eq_same_bits` | 同じビット列の倍精度は等しい |
| `f64_eq_zero_signs` | 符号の違う 0 は等しい |
| `f64_lt_zero_signs` | 符号の違う 0 は小さいとは言えない |
| `f64_eq_nan_payloads` | NaN 同士は等しくない |
| `f64_ne_nan_payloads` | NaN 同士は等しくないので非等号は真 |
| `f64_le_nan` | NaN の以下は偽 |
| `f64_ge_nan` | NaN の以上は偽 |
| `f32_eq_zero_signs` | 単精度でも符号の違う 0 は等しい |
| `f32_lt_zero_signs` | 単精度でも符号の違う 0 は小さいとは言えない |
| `f32_eq_nan_payloads` | 単精度の NaN 同士は等しくない |
| `f32_ne_nan_payloads` | 単精度の NaN 同士の非等号は真 |
| `f32_le_nan` | 単精度の NaN の以下は偽 |

### 完了条件 3 の内容

`evaluation_failure_is_not_true` は、変数を含む項の `eval_term` が `None` になること（`Add`・`Measure` の引数、sort の違う `Add` を含む）、開いた比較の `eval_pred` が `None`、`eval_pred_with` が `None`、`closed_true` が偽になることを確かめる。強い Kleene の三値が `Or(開いた比較, True)` を `Some(true)`、`And(False, 開いた比較)` を `Some(false)` とすることと、そのどちらも `closed_true` では偽になること（閉性の検査を通らない）を分けて確かめる。sort の合わない比較（Integer の `Compare`、Float64 の sort に Integer の項）が `None` になること、開いた項の `same_closed_observation` が偽、Float の `+0` と `-0` の観測が構造では一致しないことも確かめる。閉じた `True`・`False`・`Eq(1,1)` の `closed_true` の真偽も確かめる。

### 完了条件の外に足したテスト

| 完全名 | 内容 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---|---:|---:|
| `proof::closed::tests::measures_match_lean` | 7 つの measure（StringBytes・StringCharacters・ListLength・BytesLength・MapSize・SetSize・CharacterCode）。MapSize と SetSize の重複、Decimal の鍵の正規化、Float の鍵と sort の違う measure の評価不能を含む | `cargo test -p benitoite --lib -- --exact proof::closed::tests::measures_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 0.00s` | 0 | 0.19 秒 |
| `proof::closed::tests::evaluation_counts_work_before_work` | 項と述語の評価が可変長の仕事を各操作の直前に数え、上限を一つずつ下げた実行の記録が成功した操作の接頭辞になること。停止の理由、使用数、予約数 0 も確かめる | `cargo test -p benitoite --lib -- --exact proof::closed::tests::evaluation_counts_work_before_work` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 0.00s` | 0 | 0.09 秒 |

## 局所の検査

| 検査 | 実行したコマンド | 出力・終了 | 外側の時間 |
|---|---|---|---:|
| 途中の検査 | `cargo test -p benitoite --lib proof::closed` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1610 filtered out; finished in 0.00s`、終了 0 | 0.09 秒 |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 19.70s`、終了 0 | 19.77 秒 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 出力なし（最後の実行はキャッシュで `Finished dev profile [unoptimized + debuginfo] target(s) in 0.31s`）、終了 0 | 0.41 秒（初回は 12.82 秒） |
| 整形 | `cargo fmt --all -- --check` | 出力なし、終了 0（一度差が出たので `cargo fmt --all` で直してから確かめ直した） | 7.97 秒 |

20 分を超えたコマンドは無い。この単位に長いテストは無いので、07-03 の `#[ignore = "long: ..."]` は付けていない。

## test-audit（作成時の関門の四つの問い）

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

### `observations_match_lean_examples`

1. Lean の `Observation.compare`・`Pred.evalWith`・`Pred.evalClosed` が定める比較の真偽を守る。4 sort の 6 比較、Character・Decimal・Float の端点と逆向き、真偽値・文字列・単位の等号と非等号、NaN と符号の違う 0、Decimal の桁合わせを含む。
2. Decimal を `f64` で比べる、NaN の等号を真にする、符号の違う 0 を非等号にする、Float のビット列を値へ読み替える、Decimal の桁を逆にする、比較の種類を `fromEqLt` と違う順で読む、といった退行で失敗する。
3. `proof::coefficient` は `decimal_compare` の保存域の補題を、`proof::wide` は語の演算を確かめるが、観測から sort ごとの比較までの入口を持たない。持ち主の境界は `proof::closed` の公開の `eval_pred_with`（`evalClosed`）である。
4. 要しない。公開の `eval_pred_with` と既にある `with_meter` だけを使う。本番の公開の範囲・フラグ・ラッパー・注入の引数は足していない。

### `float_comparison_reads_bits`

1. Float の比較が元のビット列を読み、Lean の `ieeeCompare` と同じに NaN と符号の違う 0 を扱うことを守る。倍精度と単精度の両方を含む。
2. `f64` や `f32` の値へ変換して比べる、NaN を通常の順序で比べる、+0 と -0 を別の値にする、NaN の非等号を偽にする、といった退行で失敗する。
3. `proof::closed` の `observations_match_lean_examples` は Float の端点の比較を含むが、NaN の仮数の違いと単精度の NaN・0 の符号を独立した行にしていない。`proof::wide` はビット列を扱わない。持ち主の境界は `proof::closed` の公開の `eval_pred_with`。
4. 要しない。公開の `eval_pred_with` と `with_meter` だけを使う。

### `evaluation_failure_is_not_true`

1. 評価できない項を 0・空・真に変えないことを守る。変数を含む項、sort の違う項、開いた述語、閉性の検査を通らない述語、代入の像が閉じていない述語、開いた観測の照合を含む。
2. 変数を 0 にする、`Measure` の失敗を 0 にする、評価不能の `Or` を真にする、`closed_true` が `Some(false)` と `None` のどちらも真にする、`same_closed_observation` が開いた項を比べる、といった退行で失敗する。
3. `proof::term` は等号・複製・sort の検査を確かめるが、閉じた評価の失敗と `closed_true` の境界を持たない。`proof::linear_step` は線形の検査の失敗を確かめるが、述語の観測の失敗を確かめない。持ち主の境界は `proof::closed` の公開の `eval_term`・`eval_pred`・`eval_pred_with`・`closed_true`・`same_closed_observation`。
4. 要しない。公開の関数と `with_meter` だけを使う。

### `measures_match_lean`

1. Lean の `Observation.measure` の 7 種類の値を守る。String のバイト数と文字数、List・Bytes の長さ、Map と Set の重複を除いた大きさ、Character の符号位置、Decimal の鍵の正規化を含む。
2. 文字数をバイト数にする、Map/Set の重複を数える、Decimal の鍵を正規化しない、Float の鍵を符号化する、sort の違う measure を 0 にする、といった退行で失敗する。
3. `proof::closed` の比較のテストは measure を通さない。`types::refine` は `Measure` の形を定めるが、値からの計算を持たない。持ち主の境界は `proof::closed` の公開の `eval_term` の measure の腕。
4. 要しない。公開の `eval_term` と `with_meter` だけを使う。

### `evaluation_counts_work_before_work`

1. 共通の指示の第1.3節「可変長の仕事は各基本操作の直前に数え、上限が尽きたらその操作を行わずに止まる」を `eval_term`・`eval_pred` について守る。上限を一つずつ下げた実行の記録が成功した操作の接頭辞になり、停止の理由が steps の超過で、使用数が上限に等しく予約が残らないことを確かめる。
2. 計数を丸ごと省く、一部の操作を数えない、上限を見ずに処理してから数える、予約を残す、といった退行で失敗する。成功に要する数が 1 以下になる実装も `full_used > 1` で失敗する。
3. `proof::steps` のテストは計上器そのものを確かめるが、`closed` の操作列を持たない。`proof::nnf`・`proof::linear_step` の計上のテストは別の関数を確かめる。持ち主の境界は `proof::closed` の公開の `eval_term`・`eval_pred`。
4. 要しない。公開の関数と既にある `with_meter`・`ActionLog` だけを使う。

## 共通の指示 9 の grep

実行したコマンド:

```text
git diff bb520ab6765cda8a2ac8f90abdf1c75cb8dce08c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
```

出力は 0 行（終了 1）であった。新しい `closed.rs` は未追跡なので、`git diff` には現れない。同じ正規表現を新規ファイルの全体へ当てて確かめた。

```text
git diff --no-index -- /dev/null crates/benitoite/src/proof/closed.rs | grep -nE '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
```

出力の行（21 行。すべて `#[cfg(test)] mod tests`（1,518 行目から）の中である）:

```text
+            .unwrap()
+            .unwrap()
+            .unwrap()
+            .unwrap()
+                    pred: compare(sort.clone(), op.clone(), left.clone(), right.clone()),
+                    pred: compare(sort.clone(), op.clone(), left.clone(), left.clone()),
+                    pred: compare(sort.clone(), op.clone(), right.clone(), left.clone()),
+            run_term(&Term::Add(Box::new(open.clone()), Box::new(integer(1)))),
+            run_term(&Term::Measure(Measure::StringBytes, Box::new(open.clone()))),
+        let open_compare = compare(Sort::Float64, Comparison::Eq, open.clone(), open.clone());
+            .unwrap()
+        let open_or_true = Pred::Or(Box::new(open_compare.clone()), Box::new(Pred::True));
+        let false_and_open = Pred::And(Box::new(Pred::False), Box::new(open_compare.clone()));
+            .unwrap()
+            .unwrap()
+            .unwrap()
+            .unwrap(),
+            .unwrap()
+            .unwrap()
+            .unwrap()
+                Box::new(string_term.clone())
```

テストのモジュールの外の行は無いので、理由を書く行も無い。本番のコードは `usize::try_from`・`u32::try_from`・`u64::try_from`・`i128::try_from` を使い、`as` の数値変換・`unwrap`・`expect`・`clone` を使っていない。

## 計画からのずれと申し送り

- 単位の目的は「項の側」であるが、署名の 6 項目が同じファイルにあり、完了条件 3 が `eval_pred`・`closed_true` の境界を確かめるため、述語の評価・`closed_true`・`same_closed_observation`・`eval_pred_with` も実装した。`Pred` の原子のうち FloatClass・DecimalRepresented・CharactersIn・ConstructorIs と、対象の値の Member は実装済みである。文字列の値からの対象の解析（Lean の `stringMember`・`parseTargetInput`）は、`types::scope` に対象の字面の解析器が無いため、まだ `None` を返す。次の単位（.15）でこの文字列の経路と、原子・三値・閉性の専用のテストを足す必要がある。
- `Member` の対象の値の判定は `Range::fits_kind`・`Range::matches_kind` を使う。Lean の `memberReady` が確かめる対象の `WF`、範囲の `WF`、スナップショットの解決は、Rust の `Term::TargetValue` が起点を持たず、`Range` が閉じた範囲だけを持つため、今の型では読む欄が無い。相対形の範囲を篩型に置かない規則（`types::refine` の `Pred::Member`）の下では同じ結果になる。
- `ClosedValue::Term(Term)` は `i128` を超える整数を位置の中に表せない。列・対応・集合・データの位置に `i128` を超える整数の観測が入るときは、保存域へ切り詰めずにその観測全体を `None` にした。`WideInt` のまま位置へ置ける形が要るなら、`ClosedValue` の形を変える必要がある（署名の変更になるので、この単位では変えていない）。
- 署名に段（`Phase`）の引数が無いため、`eval_term`・`eval_pred`・`closed_true`・`same_closed_observation`・`eval_pred_with` の仕事を `Phase::Search` で数える。検査の段・実現の段から呼ぶときに段を分ける必要があるなら、署名に段を足す判断が要る。
- 完了条件 1 の行は 81 行（`closedComparisons` の 30、`closedComparisonBoundaries` の 48、NaN と 0 の 2、decimal の 1）にした。単位の文の「`R/ClosedEvaluation.lean` の例」は、同じファイルを import する `BuiltinLogicExamples.lean` の NaN と符号の違う 0 の例で確かめた。
- 完了条件の外に `measures_match_lean` と `evaluation_counts_work_before_work` を足した。7 つの measure は単位の目的にあり、計上は共通の指示の第1.3節と「計上の省略」の禁止による。
- 拒否の理由や `ProofStop` の追加は無い。評価不能は `None`（又は `Ok(false)`）で表し、`Malformed` は内部の対応が崩れたときだけ返す。
- この単位に長いテストは無い。07-03 の `#[ignore = "long: ..."]` は付けていない。
- 作業末の第7節の work は共通の指示の補足により取りまとめが行う。この単位では途中の検査、完了条件の完全名、足したテスト、`cargo build -p benitoite --all-targets`・`cargo clippy -p benitoite --all-targets -- -D warnings`・`cargo fmt --all -- --check` を実行した。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 962 秒。
- 点検: 評価できない項・述語は `None`（`closed_true` は偽）で、真へ倒す腕は無い（本番の `Ok(true)` は `term_is_closed` の走査の終わりだけ）。Decimal は桁合わせを `WideInt` で比べ、Float は bits で比べる。
- 取りまとめの判断（委任により推す案で決めた）: (1) 文字列の値から対象を読む `Member` の経路（Lean の `stringMember`・`parseTargetInput`）が `None` を返す形は、Lean より狭い側なので受け入れ、.15 で `types::scope` の解析で Lean と同じ結果を出せるかを確かめさせる。(2) `memberReady` の対象・範囲の `WF` とスナップショットの解決は、今の `Term::TargetValue`・`Range` に欄が無く、相対形の範囲を篩型に置かない規則の下で同じ結果になるので受け入れる。(3) 位置の中の `i128` を超える整数の観測を `None` にする形は Lean より狭い側なので受け入れる。(4) 段の引数が署名に無いので `Phase::Search` で数える形は、.43 の照合表で段を分けるかを決める。
- 点検で見つけた形（.15 へ直させる）: `term_is_closed` などは位置の並びを `pending.extend(items.iter().flatten())` で数えずに積み、`Var` で早く返すと残りを数えずに捨てる。中身の無い位置も数えない。RV-R20.B の所見1・10 と同じ形である。
- 完了条件の 3 件と足した 2 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base bb520ab6765cda8a2ac8f90abdf1c75cb8dce08c --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 106.31 秒。lib は `1586 passed; 0 failed; 29 ignored`。
