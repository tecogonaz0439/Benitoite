# R20.12 NNF から述語への写し

2026-11-13。基準のコミット B_WORK は `df029fe76dd17760b7f2c9db29fb42b236d9f3ca`、ブランチは `m014/r20.12`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/nnf.rs`（`#[cfg(test)]` は 690 行目から。全体 2,477 行） | 署名の第10.3節の `linear_to_pred`・`nnf_to_pred` と、その非公開の補助（`ToPredTask`）。完了条件の 3 件のテストと、計上を確かめるテスト 1 件。モジュールの `//!` コメントの追記 |

触ったファイルはこの 1 ファイルだけである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。公開の追加は署名にある `linear_to_pred`・`nnf_to_pred` だけで、テストのための差し込み口も足していない。

## 実装の概要

- `linear_to_pred` は Lean の `Linear.toPred`・`linearTerm` を写す。`le (linearTerm keys coefficients) (integer bound)` を作り、`linearTerm` は `add (scale c k) (...)` を右へ入れ子にした形にする。対を後ろから前へ畳む反復で組み立てるので、1,000,000 鍵でも Rust のスタックを積まない（設計書 02-01「関数の呼び出しと処理系のスタック」）。
- Lean の `linearTerm` はどちらかの列が尽きた時点で `integer 0` を返す。`linear_to_pred` も同じく短い方の長さで打ち切り、余った係数も鍵も使わない（`LinearizationExamples.lean` の `(Linear.mk [1,9] 2).toPred [.var 0]` と `(Linear.mk [1] 2).toPred [.var 0,.var 1]` がこの形の例である）。
- 係数 0 の対も省かない。Lean の `linearTerm` は 0 の係数にも `scale 0 k` を作るので、`scale 0 k` を残す（単位の「起こりやすい弱め方」の「係数 0 の項を省く」を書いていない）。
- 鍵は `proof::term` の数える複製 `clone_term` で写し、内容を落とさない。原子は `clone_pred` で写し、`Literal` の `negative` は `Pred::Not` にする。
- `nnf_to_pred` は Lean の `NNF.toPred` を写す。`Truth`・`Falsity`・`Linear`・`Literal`・`And`・`Or` の 6 構成子を全て明示し、`_ =>` の腕を置いていない。節の番号は `ToPredTask` の `Vec` で下り、`values` の `Vec` で組み立てるので、深い `And`・`Or` でも Rust のスタックを積まない。範囲外の番号は言語の規則の失敗ではないので `ProofStop::Malformed` で止める。
- 計上は、節を訪ねるごとに `Operation::Node`、項・述語の節を作るごとに `Operation::Element` を、その仕事の直前に数える。`linear_to_pred` の各対は「対の読み・鍵の複製（`Node` と `Element`）・`scale`・`add`」を、`nnf_to_pred` は節の訪問・述語の節の生成・`clone_pred`・`linear_to_pred` の計上を含む。どちらも予約（`Ticket`）を作らないので、終わりの予約数は 0 になる。
- `unwrap`・`expect`・添字・`as` の数値変換・`todo!()`・`unsafe` は本番のコードで使っていない。テストのモジュールの中だけで `unwrap` と `.clone()` を使っている。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。外側の時間は `/usr/bin/time -p` の `real` である。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 1 | `proof::nnf::tests::to_pred_matches_lean_encoding` | `cargo test -p benitoite --lib -- --exact proof::nnf::tests::to_pred_matches_lean_encoding` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 0.00s` | 0 | 0.10 秒 |
| 2 | `proof::nnf::tests::normalize_then_to_pred_matches_lean_shape` | `cargo test -p benitoite --lib -- --exact proof::nnf::tests::normalize_then_to_pred_matches_lean_shape` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 0.00s` | 0 | 0.08 秒 |
| 3 | `proof::nnf::tests::wide_linear_fact_is_encoded_without_recursion`（長いテスト・通常の構成） | `cargo test -p benitoite --lib -- --ignored --exact proof::nnf::tests::wide_linear_fact_is_encoded_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 1.31s` | 0 | 1.39 秒 |
| 4 | `proof::nnf::tests::wide_linear_fact_is_encoded_without_recursion`（長いテスト・gc-stress） | `cargo test -p benitoite --lib --features gc-stress -- --ignored --exact proof::nnf::tests::wide_linear_fact_is_encoded_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 0.03s` | 0 | 5.93 秒（feature のビルドを含む） |
| 5 | `proof::nnf::tests::to_pred_counts_work_before_building`（完了条件の外に足したテスト） | `cargo test -p benitoite --lib -- --exact proof::nnf::tests::to_pred_counts_work_before_building` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 0.00s` | 0 | 0.08 秒 |

### 完了条件 1 の内容（表の行）

`to_pred_matches_lean_encoding` は Lean の `LinearSyntax.linearTerm`・`LinearSyntax.Linear.toPred`・`CertificateSyntax.NNF.toPred` の符号化を、表の形で一件ずつ比べる。比べる入口は Lean の定義そのものであり、証明書の検査器（`Certificate.check`・`CertificateKernel.check`）は通さない。各行の `lean` の欄に Lean の宣言名又は `example` の式を書いた。

線形の行（入口は `LinearSyntax.Linear.toPred`、その `linearTerm`）:

| 行 | Lean の宣言名又は式 | 期待 |
|---|---|---|
| `zero_coefficient_kept` | `LinearSyntax.linearTerm`・`LinearSyntax.Linear.toPred`、`LinearizationExamples.lean` の `(Linear.mk [3,-1,0] 7).toPred [.var 0,.var 1,.var 0]` | `Le(Add(Scale(3,var 0), Add(Scale(-1,var 1), Add(Scale(0,var 0), Integer(0)))), Integer(7))` |
| `coefficients_longer_than_keys` | `LinearSyntax.linearTerm` の `(_, _) => .integer 0` の腕、`LinearizationExamples.lean` の `(Linear.mk [1,9] 2).toPred [.var 0]` | `Le(Add(Scale(1,var 0), Integer(0)), Integer(2))` |
| `keys_longer_than_coefficients` | 同じ腕、`LinearizationExamples.lean` の `(Linear.mk [1] 2).toPred [.var 0,.var 1]` | `Le(Add(Scale(1,var 0), Integer(0)), Integer(2))` |
| `empty_columns` | 同じ腕、`LinearSyntax.Linear.toPred` の `le` の腕 | `Le(Integer(0), Integer(-5))` |
| `composite_key_is_preserved` | `LinearSyntax.linearTerm` の `(k::ks, c::cs)` の腕、`Linearization.lean` の `linearize` が鍵にする data の値 | `Le(Add(Scale(2, DataValue("Box.Make", [5])), Integer(0)), Integer(7))` |

NNF の行（入口は `CertificateSyntax.NNF.toPred`）:

| 行 | Lean の宣言名又は式 | 期待 |
|---|---|---|
| `truth` | `NNF.toPred` の `.truth` の腕 | `True` |
| `falsity` | `NNF.toPred` の `.falsity` の腕 | `False` |
| `literal_positive` | `NNF.toPred` の `.literal` の腕（`negative = false`） | `ConstructorIs(DataValue("C", []), "C")` |
| `literal_negative` | `NNF.toPred` の `.literal` の腕（`negative = true`） | `Not(Member(Path, var 0, Top))` |
| `linear_zero_coefficient_kept` | `NNF.toPred` の `.linear` の腕、`LinearizationExamples.lean` の `(Linear.mk [3,-1,0] 7).toPred [.var 0,.var 1,.var 0]` | `Le(Add(Scale(3,var 0), Add(Scale(-1,var 1), Add(Scale(0,var 0), Integer(0)))), Integer(7))` |
| `and_of_linears` | `NNF.toPred` の `.and` の腕、`LogicNormalizationExamples.lean` の `cases28` の `(.eq (.var 0) (.integer 2), false)` の出力 | `And(Le(Add(Scale(1,var 0), Integer(0)), Integer(2)), Le(Add(Scale(-1,var 0), Integer(0)), Integer(-2)))` |
| `or_of_linears` | `NNF.toPred` の `.or` の腕、`cases28` の `(.or belowOne differentThree, false)` の出力 | `Or(Le(Add(Scale(1,var 0), Integer(0)), Integer(0)), Or(Le(Add(Scale(1,var 0), Integer(0)), Integer(2)), Le(Add(Scale(-1,var 0), Integer(0)), Integer(-4))))` |
| `and_inside_or` | `NNF.toPred` の `.and`・`.or` の腕、`cases28` の `(.and belowOne differentThree, true)` の出力 | `Or(Le(Add(Scale(-1,var 0), Integer(0)), Integer(-1)), And(Le(Add(Scale(1,var 0), Integer(0)), Integer(3)), Le(Add(Scale(-1,var 0), Integer(0)), Integer(-3))))` |

### 完了条件 2 の内容（表の行）

`normalize_then_to_pred_matches_lean_shape` は `normalize` の出力を `nnf_to_pred` で述語へ写し、`LogicNormalizationExamples.lean` の `cases28` が定める述語の形と比べる。比べる入口は `normalize` と `CertificateSyntax.NNF.toPred` の定義であり、証明書の検査器は通さない。

| 行 | Lean の宣言名又は式 | 正規化の極性 | 期待 |
|---|---|---|---|
| `eq_positive` | `cases28` の `(.eq (.var 0) (.integer 2), false)` と `NNF.toPred` の `.and` の腕 | 正 | `And(Le(1*var 0 ≤ 2), Le(-1*var 0 ≤ -2))` |
| `le_negative` | `cases28` の `(.le (.var 0) (.integer 2), true)` と `NNF.toPred` の `.linear` の腕 | 負 | `Le(-1*var 0 ≤ -3)` |
| `not_member` | `cases28` の `(.not membership, false)` と `NNF.toPred` の `.literal` の腕 | 正 | `Not(Member(Path, var 0, Top))` |
| `or_positive` | `cases28` の `(.or belowOne differentThree, false)` と `NNF.toPred` の `.or` の腕 | 正 | `Or(Le(1*var 0 ≤ 0), Or(Le(1*var 0 ≤ 2), Le(-1*var 0 ≤ -4)))` |
| `not_and_de_morgan` | `LogicNormalizationExamples.lean` の 62〜64 行目の `Not(And(belowOne, differentThree))` と `NNF.toPred` の `.and`・`.or` の腕 | 正 | `Or(Le(-1*var 0 ≤ -1), And(Le(1*var 0 ≤ 3), Le(-1*var 0 ≤ -3)))` |

### 完了条件 3 の内容（長いテスト）

`wide_linear_fact_is_encoded_without_recursion` は、鍵 1,000,000 個（gc-stress では 10,000 個）の線形式を `linear_to_pred` で述語へ写す。係数は偶数番目を 1、奇数番目を 0 にし、係数 0 の `scale` を省かないことを確かめる。結果の `add` の右の鎖を `while let` の反復で辿り、対の係数と鍵の番号が元の順に並ぶこと、最も深い節が `integer 0` であることを確かめる。上限は `u64::MAX` で走らせ、使用数が鍵の数以上であること（入口で止まった実行を成功としない）と、予約が 0 であることを確かめる。`#[ignore = "long: 1,000,000 鍵の線形式の述語への符号化"]` を作るときに付けている。

### 完了条件の外に足したテスト

`to_pred_counts_work_before_building` は、`linear_to_pred` と `nnf_to_pred` が可変長の仕事をその直前（又は最中）に数え、上限が尽きたときは成功した操作の接頭辞で止まることを確かめる。十分な上限の記録を取り、上限を 0 から成功に要する数まで一つずつ増やした実行の記録が接頭辞と一致すること、使用数が上限に等しく予約が 0 であることを確かめる。さらに、線形の写しが `5 × 対の数 + 3`、NNF の写しが 17 になること（計数を丸ごと省いた実装が自明に通らないこと）を、操作の内訳のコメント付きで確かめる。これは単位の完了条件ではないが、共通の指示の第1.3節「計上の規則」を新しい 2 つの公開の関数に適用したことを確かめるために足した。

## 局所の検査

| 検査 | 実行したコマンド | 出力・終了 |
|---|---|---|
| 途中の検査 | `cargo test -p benitoite --lib proof::nnf` | `test result: ok. 10 passed; 0 failed; 2 ignored; 0 measured; 1596 filtered out; finished in 0.05s`、終了 0 |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 14.80s`、終了 0 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished dev profile [unoptimized + debuginfo] target(s) in 9.65s`、終了 0 |
| 整形 | `cargo fmt --all -- --check` | 出力なし、終了 0（一度差が出たので `cargo fmt --all` で直してから確かめ直した） |

20 分を超えたコマンドは無い。

## test-audit（作成時の関門の四つの問い）

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

### `to_pred_matches_lean_encoding`

1. Lean の `linearTerm`・`Linear.toPred`・`NNF.toPred` が定める述語の形（右へ入れ子にした `add`、`scale`、末尾の `integer 0`、`le`）を守る。係数 0 の項を省かないこと、列の長さが違うときに短い方で打ち切ること、原子の否定を `Not` にすること、複合の鍵を複製しても内容を落とさないことを含む。
2. 係数 0 の項を省く、`add` を左へ入れ子にする、末尾の `integer 0` を落とす、長い方の列まで符号化する、`Literal` の符号を無視する、鍵の複製で `DataValue` の欄を落とす、`Truth` と `Falsity` を取り違える、といった退行で失敗する。
3. `proof::nnf` の既存のテストは `NnfArena` の `push`・`truncate`、`linearize`、`normalize` を確かめるが、`Linear`・`NNF` から述語を作るテストを持たない。`linearize_matches_lean_examples` は係数の列までで、述語の形を確かめない。`proof::keys` は鍵の表を、`proof::term` は複製と等号を確かめるが、符号化の形は確かめない。持ち主の境界は `proof::nnf` の公開の `linear_to_pred`・`nnf_to_pred` である。
4. 要しない。公開の `linear_to_pred`・`nnf_to_pred`・`KeyTable::from_keys`・`NnfArena::push` と、既にある `with_meter`・`ActionLog` だけを使う。本番の公開の範囲・フラグ・ラッパー・注入の引数は足していない。

### `normalize_then_to_pred_matches_lean_shape`

1. `normalize` の出力を `nnf_to_pred` で写した述語が、`cases28` の期待（極性、De Morgan、等号・不等号の上端、原子の符号）と同じ形になることを守る。2 つの公開の関数を続けて通す契約である。
2. `nnf_to_pred` が子の順を入れ替える、`Not` を原子ではなく節全体に付ける、`linear_to_pred` の上端の符号を誤る、正規化の極性を写し損なう、といった退行で失敗する。
3. `normalize_matches_lean_examples` は NNF の配列の形までを確かめ、述語への写しを確かめない。`to_pred_matches_lean_encoding` は `Linear`・`NNF` の各構成子を別々に確かめるが、`normalize` の出力を続けて通す契約を持たない。
4. 要しない。公開の `normalize`・`nnf_to_pred` と既にある `with_meter` だけを使う。

### `wide_linear_fact_is_encoded_without_recursion`

1. 1,000,000 鍵の線形式を、Rust のスタックを積まずに述語へ写せることを守る。右の鎖の係数と鍵の順、係数 0 を省かないこと、最も深い節が `integer 0` であること、使用数が入力の鍵の数以上であること（上限 `u64::MAX` で入口に止まらないこと）を含む。
2. `linearTerm` を再帰で書く、対を前から積んで深さの分の複製を作る、右の鎖の順を逆にする、係数 0 を省く、計上を省く、といった退行で失敗する。とくに再帰の実装はスタックの超過で失敗する。
3. 既存の長いテストは `normalize` の深い `Not`、`linearize` の深い `Add`、連言の分解と組み直し、証明書の鎖を扱うが、広い `Linear` を述語へ写すテストを持たない。小さな表のテストだけでは、再帰で書いた `linear_to_pred` が通ってしまう。
4. 要しない。長いテストは `#[ignore = "long: ..."]` を付け、gc-stress では鍵を 10,000 個に下げる（07-03「長い対象と方針の自己検査」）。

### `to_pred_counts_work_before_building`

1. 共通の指示の第1.3節「可変長の仕事は各基本操作の直前に数え、上限が尽きたらその操作を行わずに止まる」を、2 つの新しい公開の関数について守る。上限を一つずつ下げた実行の記録が成功した操作の接頭辞になり、使用数がその数に等しく、予約が残らないことを確かめる。
2. 計数を丸ごと省く（成功に要する数が 0 になる）、一部の操作を数えない、上限を見ずに処理してから数える、予約を残す、といった退行で失敗する。使用数と上限の単純な等号だけを条件にしていない。
3. `push_truncate_counts_nodes_and_elements` と `normalize_covers_twenty_eight_cases` は `NnfArena` と `normalize` の計上を確かめるが、`linear_to_pred`・`nnf_to_pred` の操作列は持たない。`proof::steps` のテストは計上器だけを確かめる。
4. 要しない。公開の関数と既にある `with_meter`・`ActionLog`・`StepUsage` だけを使う。

## 共通の指示 9 の grep

実行したコマンド:

```text
git diff df029fe76dd17760b7f2c9db29fb42b236d9f3ca -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
```

出力の行（14 行）:

```text
+                keys: vec![box_five.clone()],
+            let table = key_table(row.keys.clone());
+                Ok(row.expected.clone()),
+            let table = key_table(row.keys.clone());
+            let arena = nnf_arena(row.nodes.clone());
+                Ok(row.expected.clone()),
+                disj(below.clone(), different.clone()),
+            assert_eq!(converted, Ok(expected.clone()), "{name}（Lean: {lean}）");
+        let full_used = u64::try_from(full_log.len()).unwrap();
+            5 * u64::try_from(line.coefficients.len()).unwrap() + 3,
+            let prefix = usize::try_from(limit).unwrap();
+        let full_used = u64::try_from(full_log.len()).unwrap();
+            let prefix = usize::try_from(limit).unwrap();
+        let capacity = usize::try_from(count).unwrap();
```

すべて `crates/benitoite/src/proof/nnf.rs` の `#[cfg(test)] mod tests`（690 行目から）の中の行である。テストのモジュールの外の行は無いので、理由を書く行も無い。本番のコードは `usize::try_from`・`u32::try_from` を使い、`as` の数値変換・`unwrap`・`expect` を使っていない。

## 計画からのずれと申し送り

- 完了条件の 3 件に加えて、計上を確かめる `to_pred_counts_work_before_building` を足した。根拠は共通の指示の第1.3節と、単位の「計上の省略」の禁止である。完了条件の項目はすべて実行して確かめている。
- `linear_to_pred` は、対を前から積む `Vec` を経ず、後ろから畳む反復で組み立てた。深さに比例する中間の複製を作らず、Rust のスタックも積まない。署名と Lean の形は変えていない。
- 列の長さが違うときの打ち切りは、署名が `Result<Pred, ProofStop>` で `Option` を持たないため、Lean の `linearTerm` の `(_, _) => integer 0` に合わせた。この関数は係数の長さと鍵の長さの一致を検査しない。呼ぶ側（後の単位の算術・探索）は、`linearize` が返す `keys.len()` と同じ長さの係数を渡す前提を保つ必要がある。
- `signatures.md` の第10.3節は「確度: 未確定（第21節の 9）」のままである。`LinearSyntax.lean` の `linearTerm`・`Linear.toPred` と `CertificateSyntax.lean` の `NNF.toPred` を読んで形を照らし、この単位の実装とテストで一致を確かめた。確度の欄の更新は取りまとめに委ねる（この単位では `signatures.md` を編集していない）。
- 作業末の第7節の work は共通の指示の補足により取りまとめが行う。この単位では途中の検査、完了条件の各完全名、長いテスト 2 構成、`cargo build -p benitoite --all-targets`・`cargo clippy -p benitoite --all-targets -- -D warnings`・`cargo fmt --all -- --check` を実行した。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 612 秒。
- 点検: `nnf_to_pred`・`linear_to_pred`・`linear_term` は Lean の `NNF.toPred`（`CertificateSyntax.lean` 36 行目）・`Linear.toPred`・`linearTerm`（`LinearSyntax.lean` 18・22 行目）と同じ形で、係数 0 の項も省かない。長さが違うときの末尾の `integer 0` は Lean の `linearTerm` の `(_, _) => .integer 0` と同じ。広い線形式は後ろから畳む反復で組み立てる。
- 完了条件の 3 件（長いテストは `--ignored` 1.27 秒と gc-stress 0.01 秒）と足したテストを取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base df029fe76dd17760b7f2c9db29fb42b236d9f3ca --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 100.06 秒。lib は `1579 passed; 0 failed; 29 ignored`。
