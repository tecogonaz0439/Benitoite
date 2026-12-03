# R20.10 線形化

2026-11-13。基準のコミット B_WORK は `8077ed281ed7bd7793db404ff122672fd27fabee`、ブランチは `m014/r20.10`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/nnf.rs`（`#[cfg(test)]` は 309 行目から。全体 840 行） | 署名の第10.1節の `linearize`・`key_coefficients` と、その非公開の補助（`LinearTask`・`zero_coefficients`・`represented`）。完了条件の 3 件のテストと、明示の積み重ねを確かめる追加のテスト 1 件 |

触ったファイルはこの 1 ファイルだけである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。公開の追加は署名にある `linearize` と `key_coefficients` だけで、テストのための差し込み口も足していない。

## 実装の概要

- `linearize` は Lean の `linearize` と同じく、`Term` の 20 構成子のうち整数・加算・負号・整数倍の 4 形を線形式へ写し、残る 16 形（変数・文字・浮動小数点数 2 種・十進・真偽値・単位・文字列・列・バイト列・対応・集合・データ・対象・欄・measure）を鍵の表の最初の構造一致で引く。鍵に無ければ `Ok(None)` を返す。
- 項の子は `LinearTask` の `Vec` を積み重ねて辿る。左の子を先に処理するため、加算の待ちは右の子・左の子の順に積み、加算の仕上げは右の値・左の値の順に取り出す。
- 整数は長さ `keys.len()` の零の係数列と定数項に、加算は同じ位置の係数の和と定数項の和に、負号は各係数の `-1` 倍と定数項の負号に、整数倍は各係数と定数項の整数倍に写す。
- 係数の算術は `proof::coefficient` の `binary`・`neg` を使い、加算・乗算・負号をその都度数える。保存幅 `i128` の外に出る演算は `ProofStop::CoefficientRepresentation` とし、steps の超過 (`StepsExhausted`) と混ぜない。零除数はこの三つの演算では起こらないので、起きた場合は内部の不具合として `Malformed` を返す。
- 加算の左右の係数列の長さが違えば `Ok(None)` とする（Lean の `checkAffine`）。本実装では各係数列を常に `keys.len()` で作るので、この経路は通常は通らない。
- `key_coefficients` は Lean の `keyCoefficients` と同じく長さ `n` の列を返し、`key < n` なら位置 `key` を 1、他を 0 にする。範囲外の鍵番号を成功とみなさないのは `KeyTable::lookup`（Lean の `keyIndex`）の役割であり、この関数は Lean と同じく零の列を返す。
- 計上は、項を一つ訪ねるごとに `Operation::Node`、係数を一つ作るごとに `Operation::Element` をその仕事の直前に数える。加算・乗算・負号は `proof::coefficient` の一演算として数える。`linearize` は予約（`Ticket`）を作らないので、終わりの予約数は 0 になる。
- `match` は 20 構成子を全て明示し、`_ =>` の腕を置いていない。`unwrap`・`expect`・添字・`as` の数値変換・`todo!()`・`unsafe` は本番のコードで使っていない。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。外側の時間は `/usr/bin/time -p` の `real` である。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 1 | `proof::nnf::tests::linearize_matches_lean_examples` | `cargo test -p benitoite --lib -- --exact proof::nnf::tests::linearize_matches_lean_examples` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1600 filtered out; finished in 0.00s` | 0 | 6.17 秒（初回のビルドを含む） |
| 2 | `proof::nnf::tests::linearize_covers_all_twenty_term_forms` | `cargo test -p benitoite --lib -- --exact proof::nnf::tests::linearize_covers_all_twenty_term_forms` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1600 filtered out; finished in 0.00s` | 0 | 0.11 秒 |
| 3 | `proof::nnf::tests::linearize_reports_representation` | `cargo test -p benitoite --lib -- --exact proof::nnf::tests::linearize_reports_representation` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1600 filtered out; finished in 0.00s` | 0 | 0.09 秒 |

長いテストの指定はこの単位には無い。`--ignored` と gc-stress の実行はしていない。

### 完了条件 1 の内容（表の行）

`linearize_matches_lean_examples` は `R/LinearizationExamples.lean` の例を、`linearize` と `keyCoefficients` の入口で一件ずつ比べる。証明書の検査器（`Certificate.check`・`CertificateKernel.check`）は通さない。各行の Lean の宣言名（又は `example` の式）は次のとおりである。

| 行 | Lean の宣言名又は例 | 比べる入口 | 期待 |
|---|---|---|---|
| `constant` | `linearize [.integer 7, .var 0] (.integer 7) = some ([0,0],7)` | `linearize` | `Some(([0,0],7))` |
| `expression` | `expression := .add (.scale 3 (.var 0)) (.neg (.add (.var 1) (.integer 7)))` の例 | `linearize` | `Some(([3,-1,0],-7))` |
| `missing_key_empty` | `linearize [] (.var 0) = none` | `linearize` | `Ok(None)` |
| `missing_key_other` | `keyIndex [.var 0] (.var 1) = none` | `linearize`（同じ鍵の表で `.var 1` を引く） | `Ok(None)` |
| `duplicate_key` | `keyIndex [.var 0,.var 0] (.var 0) = some 0` | `linearize` | `Some(([1,0],0))`（後ろの重複は引かない） |
| `length` | `linearize [.var 0] (.var 0) = some ([1],0) ∧ ≠ some ([],0)` | `linearize` | `Some(([1],0))` で、長さ 0 の符号化ではない |
| `non_integer_key` | `linearize [.boolean true] (.boolean true) = some ([1],0)` | `linearize`（sort は検査しない） | `Some(([1],0))` |
| `integer_min` | 整数定数は鍵を引かず定数項に保存する | `linearize` | `Some(([], i128::MIN))` |
| `measure_key` | `measurements` の `.measure .listLength (.listValue [])` | `linearize`（同じ項を鍵にする） | `Some(([1],0))` |
| `field_key` | `fieldProgram`・`integerField`・`box` の `.field integerField box` | `linearize`（同じ項を鍵にする） | `Some(([1],0))` |
| `field_receiver_mismatch` | 同じ欄番号で受け手の項だけが違う | `linearize`（鍵の構造一致） | `Ok(None)` |
| `data_value_key` | `nonIntegers` の `.dataValue "C" []` | `linearize`（同じ項を鍵にする） | `Some(([1],0))` |

このテストは `keyCoefficients` の長さ 3・位置 1（`[0,1,0]`）、長さ 0、範囲外の鍵番号 `3`（`[0,0,0]`）も直接確かめる。長さ 3 の実行では `Operation::Element` を 3 回数え、予約が 0 であることも確かめる。

### 完了条件 2 の内容（20 形の一覧）

`linearize_covers_all_twenty_term_forms` は、線形式へ写す 4 形と、鍵として引く 16 形を別々の表で確かめる。16 形は同じ項を鍵に持つ表で `Some(([1],0))` を返し、鍵の無い表では `Ok(None)` を返すことまで確かめる。後者は「鍵が無い項を係数 0 にする」弱め方を捕まえる。

- 線形式へ写す 4 形: `integer`・`add`・`neg`・`scale`。
- 鍵として引く 16 形: `var`・`character`・`float64`・`float32`・`decimal`・`boolean`・`unit_value`・`string`・`list_value`・`bytes_value`・`map_value`・`set_value`・`data_value`・`target_value`・`field`・`measure`。

### 完了条件 3 の内容（表現外と steps の区別）

`linearize_reports_representation` は、保存幅 `i128` の外に出る 6 行を確かめる。行は `neg_min_bound`・`scale_max_bound`・`add_max_bound`・`add_max_coefficient`・`neg_min_coefficient`・`scale_min_coefficient` で、どの行も `Err(ProofStop::CoefficientRepresentation)` になる。飽和や折り返しで `Ok` にしない。

同じテストで、上限 0 の実行が `Err(ProofStop::StepsExhausted)` になり、表現の失敗と入れ替わらないことを確かめる。さらに、十分な上限の操作の記録を取り、上限を 0 から成功に要する数まで一つずつ増やした実行の記録が、その記録の接頭辞と一致すること、使用数が上限に等しいこと、予約が 0 のままであることを確かめる。使用数と上限の単純な等号だけを条件にしていない。

### 追加のテスト（完了条件の外）

`proof::nnf::tests::linearize_walks_deep_add_without_recursion` を足した。左へ 100,000 段入れ子にした `Add` を `linearize` が Rust のスタックを積まずに辿り、定数項と使用数を正しく返すことを確かめる。長いテストの指定ではないので `#[ignore]` は付けていない。実行結果は次のとおりである。

| 完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| `proof::nnf::tests::linearize_walks_deep_add_without_recursion` | `cargo test -p benitoite --lib -- --exact proof::nnf::tests::linearize_walks_deep_add_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1600 filtered out; finished in 0.05s` | 0 | 0.13 秒 |

## test-audit（作成時の関門の四つの問い）

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

### `linearize_matches_lean_examples`

1. Lean の `LinearizationExamples` が定める `linearize` と `keyCoefficients` の像を守る。定数項が鍵を引かないこと、加算・整数倍・負号が同じ位置の係数と定数項を合成すること、鍵の無い項が `none` になること、重複した鍵では最初の位置を使うこと、raw の線形化が sort を検査しないこと、measure と欄の鍵が構造の一致で決まること、`keyCoefficients` の長さと 1 の位置を含む。
2. 定数項を鍵で引く、鍵の無い項を係数 0 にする、重複した鍵の後ろの位置を引く、加算の係数位置を入れ替える、負号や整数倍の符号・係数を落とす、欄番号だけで欄の鍵を一致させる、`keyCoefficients` の 1 の位置や長さを誤る、といった退行で失敗する。
3. `proof::keys` のテストは鍵の表の構築と最初の構造一致を確かめるが、項から係数列への写像は確かめない。`proof::term` のテストは構造の等号と hash を確かめるが、線形化は持たない。`proof::coefficient` のテストは固定幅の演算だけを確かめる。Lean の例を Rust の `linearize` に写したテストは無かった。
4. 要しない。公開の `linearize`・`key_coefficients`・`KeyTable::from_keys` と、既にある `with_meter`・`ActionLog`・`StepUsage` だけを使う。本番の公開の範囲・フラグ・ラッパー・注入の引数は足していない。

### `linearize_covers_all_twenty_term_forms`

1. `Term` の 20 構成子の分類（4 形を線形式へ、16 形を鍵へ）と、鍵の無い 16 形が `Ok(None)` になることを守る。構成子の取りこぼしと、鍵の無い項を係数 0 にする弱め方を捕まえる。
2. `Add`・`Neg`・`Scale` を鍵の経路へ落とす、16 形のどれかを `_ =>` で未知のまま受理する、鍵の無い 16 形に零の係数を返す、新しい構成子を足したときに分類を忘れる、といった退行で失敗する。
3. `proof::keys` の `term_linear_keys` は鍵の並びを確かめるが、`linearize` の 20 形の分類は確かめない。`proof::term` の等号のテストは構成子ごとの等号を確かめるが、線形化の分類は持たない。`proof::nnf` の既存のテストは `NnfArena` の操作だけを確かめていた。
4. 要しない。表の行は公開の `linearize` と既にある `KeyTable::from_keys` だけを使う。

### `linearize_reports_representation`

1. 保存幅の外の係数・定数項が `CoefficientRepresentation` で止まること、steps の超過と混ぜないこと、上限が尽きたときに成功した操作の接頭辞だけを残すこと（Lean の `execute` の停止と同じ）を守る。
2. あふれを飽和・折り返し・`Ok(None)`・`Ok(Some)` にする、`CoefficientRepresentation` と `StepsExhausted` を入れ替える、上限を見ずに演算してから引く、`work` を数えずに結果だけを返す、予約を残す、といった退行で失敗する。
3. `proof::coefficient` のテストは固定幅の演算の成功・失敗を確かめるが、`linearize` がその失敗をどの停止理由へ写すかは確かめない。`proof::steps` のテストは計上器の停止の接頭辞を確かめるが、`linearize` の操作列は持たない。`linearize` の表現外の停止を確かめるテストは無かった。
4. 要しない。上限を変えた `with_meter` の実行と `ActionLog` だけを使い、本番に試験用の分岐や引数を足していない。

### `linearize_walks_deep_add_without_recursion`

1. 深い `Add` の連なりを、Rust のスタックを積まずに辿るという実装の不変条件と、深い入力でも定数項と使用数が正しいことを守る。
2. 明示の積み重ねを再帰へ戻す退行で、スタックのあふれか結果の不一致として失敗する。定数項の合成を途中で落とす退行でも失敗する。
3. `proof::term` の深い入力のテストは `term_eq`・`term_hash`・`clone_term`・`pred_size`・`open`・`check_sorts` を確かめるが、`linearize` の深い入力を確かめない。`proof::nnf` の既存のテストは深い入力を扱っていなかった。
4. 要しない。公開の `linearize` と既にある `with_meter` だけを使う。

## 共通の指示 9 の grep

指定されたコマンドは次である。作業ディレクトリの根から当てた。B_WORK は `8077ed281ed7bd7793db404ff122672fd27fabee` である。

```text
$ git diff 8077ed281ed7bd7793db404ff122672fd27fabee -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+        Term::TargetValue(scope::Target::Path(scope::Path::parse("/").unwrap()))
+        Term::Field(reference.clone(), Box::new(receiver))
+                vec![measure(Measure::ListLength, empty_list.clone())],
+                vec![field(&reference, box_five.clone())],
+            let table = key_table(vec![term.clone()]);
+            u64::try_from(full_log.len()).unwrap(),
+            let prefix = usize::try_from(limit).unwrap();
```

`crates/benitoite/src/proof/nnf.rs` の `#[cfg(test)]` は 309 行目にあり、上の 7 行はすべてテストのモジュールの中（355・368・538・545・696・792・805 行目）にある。テストのモジュールの外の行は無いので、理由を書く行は無い。本番のコードでは `as` の数値変換も `clone` も `unwrap` も使っていない。

## 局所の検査

| 検査 | 実行したコマンド | 出力 | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| 途中の検査 | `cargo test -p benitoite --lib proof::nnf` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 0.05s` | 0 | 0.15 秒 |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 29.58s`（警告なし） | 0 | 29.65 秒 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.47s`（警告なし） | 0 | 0.63 秒 |
| fmt | `cargo fmt --all -- --check` | 出力なし（途中で `cargo fmt --all` を一度実行した） | 0 | 9.47 秒 |

## 計画からのずれと申し送り

- **完了条件の外に深い入力のテストを 1 件足した。** `linearize_walks_deep_add_without_recursion` である。単位の完了条件は 3 件のまま変えていない。実装が項の子を明示の積み重ねで辿ることを、深い `Add` で確かめるためである。長いテストの指定ではないので `#[ignore]` は付けず、100,000 段で 0.05 秒である。取りまとめが不要と判断すれば外してよい。
- **計上の割り当てを .43 の照合表で確かめてほしい。** 項の訪問を `Node`、係数一つ（`key_coefficients` の列、整数の零列、加算・負号・整数倍の結果の列）を `Element`、係数の加算・乗算・負号を `proof::coefficient` の一演算として数えた。定数項は要素ではないので `Element` を数えていない。`KeyTable::from_keys` の位置の数え方（.09）に合わせたが、`linearize` の結果の列の生成を `Element` とするかは .43 で確かめるのがよい。
- **表現外の扱いを .30・.43 で確かめてほしい。** 今の実装は、加算・乗算・負号の各演算の結果が `i128` の外に出た時点で `CoefficientRepresentation` を返す。Lean の `linearize` は `Int` で最後まで計算するので、途中の値が保存幅を超えても後の演算で戻る入力（例: 大きな整数倍をしてから打ち消す）では、Lean は成功し得る。署名の「係数の表現外は Err(CoefficientRepresentation)」と、保存幅に収める時点をどこにするかは、正確な一時域（`WideInt`）を使うかを含めて、係数の単位（.02・.03）と .43 の判断に委ねる。今回は署名の文に従い、演算ごとに表現を検査した。
- **`key_coefficients` の範囲外の鍵番号。** Lean の `keyCoefficients` は範囲外の番号でも長さ `n` の零の列を返し、範囲外を成功とみなさないのは `keyIndex` の役割である。この区別を実装し、テストにも長さ 3・鍵 3 の行を置いた。
- 署名の変更は無い。見込みの 30〜45 分の範囲で終えた。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 461 秒。
- 点検: 4 形（整数・加算・負号・整数倍）と残り 16 形の鍵の引き当ては Lean の `linearize`（`Linearization.lean`）と同じ場合分けで、鍵が無ければ `None`、長さの照合は `checkAffine` と同じ。負号は係数を `(-1) * ·`、定数を `-x` で作る（Lean と同じ）。`key_coefficients` は範囲外の番号でも零の列を返す（Lean の `keyCoefficients`）。
- 取りまとめの判断（ずれの 3、委任により推す案で決めた）: 途中の演算が `i128` の外に出た時点で `CoefficientRepresentation` を返す形を受け入れる。Lean は `Int` で最後まで計算するので、途中で幅を超えて後で戻る入力では Lean が成功しうるが、処理系の結果は `Unknown` になるだけで、Lean より多くを受理しない（完全性の差であり健全性の差ではない）。正確な一時域（`WideInt`）で途中を計算するかは .30（算術の接続）と .43 の照合表で決める。
- 深い `Add` の 100,000 段のテスト（`linearize_walks_deep_add_without_recursion`、0.05 秒）は、明示の積み重ねで辿る契約を守るので残す。
- 完了条件の 3 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base 8077ed281ed7bd7793db404ff122672fd27fabee --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 100.54 秒。lib は `1574 passed; 0 failed; 27 ignored`。
