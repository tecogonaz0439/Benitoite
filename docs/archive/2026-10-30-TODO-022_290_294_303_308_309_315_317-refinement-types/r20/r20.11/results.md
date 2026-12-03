# R20.11 否定標準形

2026-11-13。基準のコミット B_WORK は `37144f274b6c34c7f6133a20eac0b7a08498421a`、ブランチは `m014/r20.11`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/nnf.rs`（`#[cfg(test)]` は 535 行目から。全体 1,807 行） | 署名の第10.2節の `normalize` と、その非公開の補助（`NormalizeTask`・`normalize_bound`）。完了条件の 3 件のテスト。`use super::term::{clone_pred, clone_term}` の追加と、モジュールの `//!` コメントの追記 |

触ったファイルはこの 1 ファイルだけである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。公開の追加は署名にある `normalize` だけで、テストのための差し込み口も足していない。

## 実装の概要

- `normalize` は Lean の `normalize` と同じ 28 場合を写す。`True`・`False` は極性で入れ替え、`Eq` は `normalizeBound a b` と `normalizeBound b a` を（負なら `Or`、正なら `And`）で組み、`Le`・`Lt` は負のときに左右を入れ替えて上端を `-1` 又は `0` にする。`And`・`Or` は同じ極性で子へ下り、負のときは De Morgan で入れ替える。`Not` は極性だけを反転する。
- `Compare`・`FloatClass`・`DecimalRepresented`・`CharactersIn`・`Member`・`ConstructorIs` の 6 原子は、内容と符号を保って `Literal` にする。負の `Compare` を `Ge` へ書き換えず、未解決の対象所属も `False` に変えない。
- `Pred` の入れ子は `NormalizeTask` の `Vec` で下り、`values` の `Vec` で組み立てる。`Not` は待ちを積まずに子を反対の極性で訪ねるだけなので、1,000,000 段でも Rust のスタックを積まない。
- `normalizeBound` は Lean と同じく `linearize keys (.add a (.neg b))` を引く。`a`・`b` の複製は `proof::term` の `clone_term` で行い、作る `Neg` と `Add` の節にも `Operation::Element` を数える。線形化できないときは `Ok(None)` を返し、`Truth` へ置き換えない。
- 上端は Lean の `bound - c` を `proof::coefficient::binary(Binary::Sub, ...)` で求める。保存幅 `i128` の外は `ProofStop::CoefficientRepresentation` とし、steps の超過 (`StepsExhausted`) と混ぜない。
- 計上は、述語を一つ訪ねるごとに `Operation::Node`、配列の節を一つ作るごとに `Operation::Node`、項の節を一つ作るごとに `Operation::Element` を、その仕事の直前に数える。`normalize` は予約（`Ticket`）を作らないので、終わりの予約数は 0 になる。
- `match` は `Pred` の 14 構成子を全て明示し、`_ =>` の腕を置いていない。`unwrap`・`expect`・添字・`as` の数値変換・`todo!()`・`unsafe` は本番のコードで使っていない。
- `Ok(None)` のとき、それまでに作った節は配列に残る。呼ぶ側（枝）が入口の長さへ `truncate` で戻す約束を、関数の `///` とモジュールの `//!` に書いた。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。外側の時間は `/usr/bin/time -p` の `real` である。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 1 | `proof::nnf::tests::normalize_matches_lean_examples` | `cargo test -p benitoite --lib -- --exact proof::nnf::tests::normalize_matches_lean_examples` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.00s` | 0 | 0.10 秒 |
| 2 | `proof::nnf::tests::normalize_covers_twenty_eight_cases` | `cargo test -p benitoite --lib -- --exact proof::nnf::tests::normalize_covers_twenty_eight_cases` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.00s` | 0 | 0.10 秒 |
| 3 | `proof::nnf::tests::deep_negation_is_normalized_without_recursion`（長いテスト・通常の構成） | `cargo test -p benitoite --lib -- --ignored --exact proof::nnf::tests::deep_negation_is_normalized_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.20s` | 0 | 0.30 秒 |
| 4 | `proof::nnf::tests::deep_negation_is_normalized_without_recursion`（長いテスト・gc-stress） | `cargo test -p benitoite --lib --features gc-stress -- --ignored --exact proof::nnf::tests::deep_negation_is_normalized_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.00s` | 0 | 8.47 秒（feature のビルドを含む） |

長いテストは `Not` を 1,000,000 段（gc-stress では 10,000 段）重ね、上限 `u64::MAX` で `Truth` に正規化されること、使用数が入力の述語の節の数（`depth + 1`）より大きいこと、予約が 0 であることを確かめる。入口で止まった実行を成功としていない。

### 完了条件 1 の内容（表の行）

`normalize_matches_lean_examples` は `R/LogicNormalizationExamples.lean` の `cases28` の 28 行と、その後の `example` を `normalize` の入口で一件ずつ比べる。証明書の検査器（`Certificate.check`・`CertificateKernel.check`）は通さない。各行の Lean の宣言名は `LogicNormalizationExamples.cases28`（以下「cases28」）と `example` の式である。

| 行 | Lean の宣言名又は例 | 極性 | 期待 |
|---|---|---|---|
| `truth_positive` | cases28 の `(.truth, false)` | 正 | `Truth` |
| `truth_negative` | cases28 の `(.truth, true)` | 負 | `Falsity` |
| `falsity_positive` | cases28 の `(.falsity, false)` | 正 | `Falsity` |
| `falsity_negative` | cases28 の `(.falsity, true)` | 負 | `Truth` |
| `eq_positive` | cases28 の `(.eq (.var 0) (.integer 2), false)` | 正 | `And(Linear [1] 2, Linear [-1] -2)` |
| `eq_negative` | cases28 の `(.eq (.var 0) (.integer 2), true)` | 負 | `Or(Linear [1] 1, Linear [-1] -3)` |
| `le_positive` | cases28 の `(.le (.var 0) (.integer 2), false)` | 正 | `Linear [1] 2` |
| `le_negative` | cases28 の `(.le (.var 0) (.integer 2), true)` | 負 | `Linear [-1] -3` |
| `lt_positive` | cases28 の `(.lt (.var 0) (.integer 2), false)` | 正 | `Linear [1] 1` |
| `lt_negative` | cases28 の `(.lt (.var 0) (.integer 2), true)` | 負 | `Linear [-1] -2` |
| `compare`（2 行） | cases28 の原子の行 | 正・負 | `Literal { atom: Compare{...Lt...}, negative }` |
| `float_class`（2 行） | cases28 の原子の行 | 正・負 | `Literal { atom: FloatClass{...NegativeZero...}, negative }` |
| `decimal`（2 行） | cases28 の原子の行 | 正・負 | `Literal { atom: DecimalRepresented(...), negative }` |
| `characters`（2 行） | cases28 の原子の行 | 正・負 | `Literal { atom: CharactersIn(...), negative }` |
| `member`（2 行） | cases28 の原子の行 | 正・負 | `Literal { atom: Member(...), negative }` |
| `constructor`（2 行） | cases28 の原子の行 | 正・負 | `Literal { atom: ConstructorIs(...), negative }` |
| `and_positive` | cases28 の `(.and belowOne differentThree, false)` | 正 | `And(Linear [1] 0, Or(Linear [1] 2, Linear [-1] -4))` |
| `and_negative` | cases28 の `(.and belowOne differentThree, true)` | 負 | `Or(Linear [-1] -1, And(Linear [1] 3, Linear [-1] -3))` |
| `or_positive` | cases28 の `(.or belowOne differentThree, false)` | 正 | `Or(Linear [1] 0, Or(Linear [1] 2, Linear [-1] -4))` |
| `or_negative` | cases28 の `(.or belowOne differentThree, true)` | 負 | `And(Linear [-1] -1, And(Linear [1] 3, Linear [-1] -3))` |
| `not_positive` | cases28 の `(.not membership, false)` | 正 | `Literal { atom: membership, negative: true }` |
| `not_negative` | cases28 の `(.not membership, true)` | 負 | `Literal { atom: membership, negative: false }` |

上の 28 行に加えて、同じファイルの `example` を確かめる。`not_and_de_morgan` は 62〜64 行の `Not(And(belowOne, differentThree))`、`bounds` は 75〜81 行の `And(Le(var 0, 2), Le(1, var 0))`、`affine` は 107〜110 行の `Eq(Add(var 0, 1), var 1)`（鍵 2 つ）、`unobserved_member` は 98〜101 行の `normalize [] membership`、`known_key_lt` と `unknown_key_lt` は 104〜105 行の既知・未知の鍵である。

### 完了条件 2 の内容（28 場合の一覧）

`normalize_covers_twenty_eight_cases` は `Pred` の 14 構成子を両方の極性で正規化し、28 行を漏らさず訪ねる。行の一覧は次のとおりである（各行が正・負の 2 行になる）。

| 構成子 | 述語 | 正の期待 | 負の期待 |
|---|---|---|---|
| `truth` | `True` | `Truth` | `Falsity` |
| `falsity` | `False` | `Falsity` | `Truth` |
| `eq` | `Eq(var 1, 7)` | `And(Linear [0,1] 7, Linear [0,-1] -7)` | `Or(Linear [0,1] 6, Linear [0,-1] -8)` |
| `le` | `Le(var 1, 7)` | `Linear [0,1] 7` | `Linear [0,-1] -8` |
| `lt` | `Lt(var 1, 7)` | `Linear [0,1] 6` | `Linear [0,-1] -7` |
| `compare` | `Compare{Float64, Lt, NaN, 0}` | `Literal{atom, false}` | `Literal{atom, true}` |
| `float_class` | `FloatClass{Binary64, NegativeZero, -0.0}` | `Literal{atom, false}` | `Literal{atom, true}` |
| `decimal` | `DecimalRepresented(Decimal{123, 2})` | `Literal{atom, false}` | `Literal{atom, true}` |
| `characters` | `CharactersIn("abc", 'a', 'z')` | `Literal{atom, false}` | `Literal{atom, true}` |
| `member` | `Member{Path, var 0, Top}` | `Literal{atom, false}` | `Literal{atom, true}` |
| `constructor` | `ConstructorIs(DataValue("C", []), "C")` | `Literal{atom, false}` | `Literal{atom, true}` |
| `and` | `And(Lt(var 1, 7), Not(Eq(var 1, 3)))` | `And(Linear [0,1] 6, Or(Linear [0,1] 2, Linear [0,-1] -4))` | `Or(Linear [0,-1] -7, And(Linear [0,1] 3, Linear [0,-1] -3))` |
| `or` | `Or(Lt(var 1, 7), Not(Eq(var 1, 3)))` | `Or(Linear [0,1] 6, Or(Linear [0,1] 2, Linear [0,-1] -4))` | `And(Linear [0,-1] -7, And(Linear [0,1] 3, Linear [0,-1] -3))` |
| `not` | `Not(Eq(var 1, 3))` | `Or(Linear [0,1] 2, Linear [0,-1] -4)` | `And(Linear [0,1] 3, Linear [0,-1] -3)` |

このテストは上の 28 行に加えて、次を確かめる。

- 線形化できない `Eq`・`Le`・`Lt` が、空の鍵の表で両方の極性とも `Ok(None)` になる（`Truth` に置き換えない）。
- `Not(Not(Lt))` と `Not(Not(Not(Lt)))` が、極性の反転だけで正しい線形式になる。
- `Le(i128::MIN, 0)` の上端 `0 - i128::MIN` が `Err(ProofStop::CoefficientRepresentation)` になり、巻き戻して成功にしない。
- 計上は操作の直前に行う。十分な上限の記録を取り、上限を 0 から成功に要する数まで一つずつ増やした実行が、成功した操作の接頭辞と一致し、使用数が上限に等しく、予約が 0 のままであることを確かめる。使用数と上限の単純な等号だけを条件にしていない。

### 完了条件 3 の内容（深い `Not`）

`deep_negation_is_normalized_without_recursion` は `Not` を 1,000,000 段（gc-stress では 10,000 段）重ねた `Pred::True` を `normalize` する。偶数段なので負の極性は打ち消され、結果は `NnfIx(0)` の `Truth` 一つだけ、配列の長さは 1、使用数は入力の節の数（`depth + 1`）より大きい。予約は 0。`#[ignore = "long: 1,000,000 段の Not の正規化"]` を作るときに付けている。

## test-audit（作成時の関門の四つの問い）

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

### `normalize_matches_lean_examples`

1. Lean の `LogicNormalizationExamples` が定める 28 出力を守る。定数と極性の入れ替え、等号・不等号の境界、6 原子の内容と符号、`And`・`Or` の De Morgan、`Not` の反転、線形化できない鍵の拒否を含む。
2. 極性を取り違える、等号の二つの不等式を `And` と `Or` で入れ替える、上端の `bound - c` の符号を誤る、負の `Compare` を `Ge` に書き換える、原子の複製で内容を落とす、線形化の失敗を `Truth` にする、といった退行で失敗する。
3. `proof::nnf` の既存のテストは `NnfArena` の `push`・`truncate` と `linearize` を確かめるが、`normalize` は持たない。`proof::keys` は鍵の表、`proof::term` は構造の等号と複製を確かめるが、正規化の 28 場合を確かめない。Lean の例を Rust の `normalize` に写したテストは無かった。
4. 要しない。公開の `normalize`・`NnfArena` と、既にある `KeyTable::from_keys`・`with_meter`・`ActionLog`・`StepUsage` だけを使う。本番の公開の範囲・フラグ・ラッパー・注入の引数は足していない。

### `normalize_covers_twenty_eight_cases`

1. `Pred` の 14 構成子 × 2 極性の 28 場合を漏らさず訪ねること、原子を内容と符号のまま `Literal` にすること、線形化できない比較を `Ok(None)` で断ること、steps の停止が成功した操作の接頭辞になることを守る。
2. 構成子を `_ =>` で未知のまま受理する、新しい構成子を足したときに分類を忘れる、負の `Compare` を別の比較にする、`Member` を `False` にする、線形化の失敗を `Truth` にする、計上を操作の後にする・上限を見ずに処理する、といった退行で失敗する。
3. `normalize_matches_lean_examples` は Lean の 28 行を写すが、構成子の網羅そのものは数えない。このテストは 14 構成子の両極性を数え、線形化の失敗・深い `Not`・表現外・steps の接頭辞を同じ入口で確かめる。`proof::steps` のテストは計上器だけを確かめ、`normalize` の操作列は持たない。
4. 要しない。表の行は公開の `normalize` と既にある `with_meter`・`ActionLog` だけを使う。

### `deep_negation_is_normalized_without_recursion`

1. 深い `Not` の入れ子を Rust のスタックを積まずに正規化するという不変条件と、深い入力でも結果・使用数・予約が正しいことを守る。
2. 明示の積み重ねを再帰へ戻す退行で、スタックのあふれか結果の不一致として失敗する。極性の反転を途中で落とす退行でも失敗する。
3. `proof::term` の深い入力のテストは `term_eq`・`term_hash`・`clone_term`・`pred_size`・`open`・`check_sorts` を確かめるが、`normalize` の深い `Not` を確かめない。`proof::nnf` の既存のテストは深い入力を扱っていなかった。
4. 要しない。公開の `normalize` と既にある `with_meter` だけを使う。

## 共通の指示 9 の grep

指定されたコマンドは次である。作業ディレクトリの根から当てた。B_WORK は `37144f274b6c34c7f6133a20eac0b7a08498421a` である。

```text
$ git diff 37144f274b6c34c7f6133a20eac0b7a08498421a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+            atom: atom.clone(),
+                    pred: atom.clone(),
+            pred: conj(below.clone(), different.clone()),
+            pred: conj(below.clone(), different.clone()),
+            pred: disj(below.clone(), different.clone()),
+            pred: disj(below.clone(), different.clone()),
+            pred: negate(membership.clone()),
+            pred: negate(membership.clone()),
+            &negate(conj(below.clone(), different)),
+        let and_pred = conj(lt_pred.clone(), negate(Pred::Eq(var(1), int(3))));
+        let or_pred = disj(lt_pred.clone(), negate(Pred::Eq(var(1), int(3))));
+                eq_pred.clone(),
+                le_pred.clone(),
+                lt_pred.clone(),
+                compare.clone(),
+                category.clone(),
+                decimal.clone(),
+                characters.clone(),
+                membership.clone(),
+                constructor.clone(),
+                and_pred.clone(),
+                or_pred.clone(),
+                not_pred.clone(),
+                pred: pred.clone(),
+        let double = negate(negate(lt_pred.clone()));
+        let full_used = u64::try_from(full_log.len()).unwrap();
+            let prefix = usize::try_from(limit).unwrap();
```

出力は 27 行である。差分行はすべて `crates/benitoite/src/proof/nnf.rs` の `#[cfg(test)]`（535 行目）から始まる `mod tests` の中にあり、テストのモジュールの外の行は無いので理由を書く行は無い。本番のコードでは `as` の数値変換も `clone` も `unwrap` も使っていない。

## 局所の検査

| 検査 | 実行したコマンド | 出力 | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| 途中の検査 | `cargo test -p benitoite --lib proof::nnf` | `test result: ok. 7 passed; 0 failed; 1 ignored; 0 measured; 1596 filtered out; finished in 0.06s` | 0 | 0.15 秒 |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 15.93s`（警告なし） | 0 | 15.93 秒 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 11.70s`（警告なし） | 0 | 11.70 秒 |
| fmt | `cargo fmt --all -- --check` | 出力なし（途中で `cargo fmt --all` を一度実行した） | 0 | 3.41 秒 |

## 計画からのずれと申し送り

- **完了条件の外にテストを足していない。** 完了条件の 3 件の名前と数は変えていない。Lean の `cases28` の後の `example`、28 場合の網羅、線形化の失敗、深い `Not`、表現外、steps の接頭辞は、上の 2 件のテストの中の行・検査として置いた。
- **`Ok(None)` のときの配列の後始末を .21 に申し送る。** `normalize` は線形化の失敗で `Ok(None)` を返すとき、それまでに作った節を配列に残す。枝が入口の長さへ `truncate` で戻す約束を関数のコメントに書いた。.21 の `refute` が枝の入口の長さを保存し、`Ok(None)` の後に戻すことを確かめてほしい。`normalize` 自身に `truncate` を足すと、失敗の後始末にも steps を要し、Lean の `none` の意味と計上が変わるため、この単位では足していない。
- **上端の表現外の扱いを .43 で確かめてほしい。** `normalizeBound` の `bound - c` は `i128` の固定幅で計算し、外に出たら `CoefficientRepresentation` で止める。Lean は `Int` で計算するので、`0 - i128::MIN` のような入力では Lean が成功し、処理系は `Unknown` になる。これは Lean より多くを受理しない差（完全性の差）であり、健全性の差ではない。`WideInt` を使うかは .43 の判断に委ねる。
- **計上の割り当てを .43 の照合表で確かめてほしい。** 述語の訪問と配列の節の生成を `Node`、`normalizeBound` が作る `Neg`・`Add` の項の節を `Element`、原子の複製は `proof::term::clone_pred` の数え方に従う。`Eq` の二つの `normalizeBound` と `And`/`Or` の節の生成を重ねて数えるが、操作の直前に数える規則は守っている。
- **`normalize_matches_lean_examples` は `cases28` の 28 行を構造で比べる。** この単位では `NNF.toPred`（.12）がまだ無いので、述語へ写して比べず、`NnfArena` の節を読んで `NNF` の木と比べた。.12 の `to_pred_matches_lean_encoding` が述語の側の比較を担う。
- 署名の変更は無い。見込みの 60〜90 分の範囲で終えた。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 511 秒。
- 点検: `normalize` の 28 場合（`Eq`・`Le`・`Lt` の極性ごとの上端と左右、`And`・`Or` の極性での入れ替え、`Not` の極性の反転、残り 6 構成子の `literal`）と `normalize_bound`（`linearize (a + (-b))` の定数を右辺へ移す）は、Lean の `normalize`・`normalizeBound`（`LogicNormalization.lean` 11・15 行目）と同じ。線形化の失敗は `Ok(None)` で、`truth` に置き換えない。組み直しの取り出しの失敗は `Malformed`（受理しない側）。
- 申し送りの受け入れ: `Ok(None)` の後の配列の長さの戻しは .21 の `refute` の枝の入口で確かめる。`bound - c` の固定幅の表現外は `Unknown`（R20.10 と同じく Lean より狭い側）で、.30・.43 で決める。
- 完了条件の 3 件（長いテストは `--ignored` 0.27 秒と gc-stress 0.02 秒）を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base 37144f274b6c34c7f6133a20eac0b7a08498421a --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 105.20 秒。lib は `1576 passed; 0 failed; 28 ignored`。
