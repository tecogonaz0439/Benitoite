# R20.29a 証明書の二段の組み立ての結果

## 基準

- 基準のコミット（B_WORK）: `f0beba10c28acac9d10cdc29cb84f742a7fed702`
- 作業ブランチ: `m014/r20.29a`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。
- 変えたファイル:
  - `crates/benitoite/src/proof/search/mod.rs`
  - `crates/benitoite/src/proof/search/atoms.rs`
  - `crates/benitoite/src/proof/arith/difference.rs`
- 変えたファイルの SHA-256:
  - `proof/search/mod.rs`: `2b0ce4211a20d8bd25b3418d6d2cba9e01ed3e730e20d9dfde4bc574331de735`
  - `proof/search/atoms.rs`: `f5d5b0da2b5d800493a5a8e5c82e028cdcc0217fcc0bf2dd0881908a83cbf04f`
  - `proof/arith/difference.rs`: `0b98bfd29090d417b546100e9383ce5ab18e680d2bdaa38982659e747b551d19`

## 実装の概要

- 探索の証明書を二段にした。探索の段は、線形の導出の期待する式を探索の鍵の位置で、`Split` の鍵を探索の鍵の位置で `CertificateTree` に記録する。全ての枝が閉じた後、`certificate_keys` で `Certificate.keys`（前提の鍵・結論の鍵・証明書の木の順の追加の鍵）の最終の鍵の表を作り、`assemble` が中間の位置を項に直して `KeyTable::lookup`（最初の構造一致）で最終の番号へ引く。密な `Linear` と `Split` の鍵の番号を持つ証明書を組み直す。
- 組み立ての段は、中間の節の読取り、項の引き当て、密な式の作成、最終の節の生成を数える。引けない項は 0 番や先頭の鍵で埋めず、`ProofStop::Malformed` で止める。
- R20.28・.29 の算術を許す条件（右の枝を調べていない `cases` の数 `later` が 0）を外した。全ての葉で区間と差分の経路を試す。幅は組み立ての段で最終の鍵の表に合わせる。
- `proof/search/atoms.rs` で RV-R20.E の所見 22〜25 を処置した。
  - 所見22: 対称の契機の条件 (2) を、推移の結論が枝を閉じうる場合（結論の二つの端を持つ負の等号の原子があるか、結論の否定が閉じて真）に限った。
  - 所見23: `float_leaf_applied` を、B12 の葉の第一引数（分割の値）が対象の値と構造で等しい葉だけを照らす形にした。
  - 所見24: つながる二つの compare の対の契機で、片方だけが値の決まった literal の対を許した（両方が値の決まった対は外したまま）。
  - 所見25: `is_decided` を `collect_triggers` の説明の前へ移し、`useful_b09_conclusion` の説明を実装に合わせた。
- 検査器（`proof/kernel/`）と Lean の `Certificate.check`・`CertificateKernel.check` の受理の条件は変えていない。したがって、受理の条件を外す変異の行はこの単位では足していない。組み立てた証明書は既存の検査器だけを入口にする。

## 完了条件

各完全名を `cargo test -p benitoite --lib -- --exact <名前>` で実行した。出力の `test result: ok. 1 passed` を写す。

### 1. `proof::search::tests::interval_close_does_not_ignore_later_leaf_keys`

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::interval_close_does_not_ignore_later_leaf_keys

test proof::search::tests::interval_close_does_not_ignore_later_leaf_keys ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1691 filtered out; finished in 0.01s
```

`(x ≤ 0 ∧ 1 ≤ x) ∨ len(s) ≤ −1` の左の枝を区間の経路が閉じ、右の枝の B03 の葉が後から鍵を足す。左の枝の導出の期待する式は短い幅で記録し、全ての枝が閉じた後に最終の鍵の表で組み立て直す。テストを `Closed` を返す側へ移し、`check_certificate` が受理することを確かめた。

### 2. `proof::search::tests::arithmetic_inside_cases_is_closed`

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::arithmetic_inside_cases_is_closed

test proof::search::tests::arithmetic_inside_cases_is_closed ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1691 filtered out; finished in 0.01s
```

表の行は次の三つである。比べる入口は Lean の `Certificate.check`（`proof::kernel::check_certificate`）。

| 行 | 前提 | 結論 | 確かめたこと | 使用数 |
|---|---|---|---|---:|
| 場合分けの両方の枝 | `(x ≤ 0 ∧ 1 ≤ x) ∨ (y − z ≤ 0 ∧ z − y ≤ −1)` | `false` | 左の枝を区間、右の枝を差分が閉じる（`Derive` が 2 本） | 1,073 |
| Character の否定と符号位置 | `¬(a <char b) ∧ code(a) < code(b)` | `false` | B05 の葉の後の B11 の選言の左の枝を差分が閉じる | 39,742 |
| Character の等号の推移 | `x == y ∧ y == z` | `x == z` | 場合分けの左の枝の算術で閉じる | 135,211（既定の上限 100,000 を超える） |

三行目は `u64::MAX` では閉じるが、既定の上限 100,000 では `Stopped(StepsExhausted)`（使用数 100,000）になる。行 3 は閉じるので表に加え、既定の上限を超える事実をここに記録する。理由は、Character の等号の推移が String などより B09・B11 の葉を多く足し、場合分けの左の枝の算術に届くまでの使用数が既定の上限を超えるためである。行 1・2 は既定の上限の内で閉じる。各行で探索の結果が `Closed` であり、組み立てた証明書を `check_certificate` が受理することを確かめた。

### 3. `proof::search::tests::search_key_order_differs_from_tree_order`

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::search_key_order_differs_from_tree_order

test proof::search::tests::search_key_order_differs_from_tree_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1691 filtered out; finished in 0.00s
```

前提 `x ≤ 0 ∧ −x ≤ −1 ∧ y ≤ 5`、結論 `false` で、中間の証明書の探索の鍵の順を `[y, x, x]`、最終の鍵の順を `Certificate.keys` の `[x, x, y]` にした。`y ≤ 5` の導出の期待する式は探索の順で `[1, 0, 0]` であり、項で引き直さないと最終の `[0, 0, 1]` にならない。組み立てた証明書を `check_certificate` が受理することを確かめた。比べる入口は Lean の `Certificate.check`。

### 4. 既存の探索と算術のテストの全て

```text
$ cargo test -p benitoite --lib proof::search

test result: ok. 34 passed; 0 failed; 1 ignored; 0 measured; 1657 filtered out; finished in 0.05s

$ cargo test -p benitoite --lib proof::arith

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1686 filtered out; finished in 0.00s
```

`Closed` を期待する既存のテストは、いずれも `assert_checked` で `check_certificate` に通している。`proof::` 全体でも次を通した。

```text
$ cargo test -p benitoite --lib proof::

test result: ok. 117 passed; 0 failed; 7 ignored; 0 measured; 1568 filtered out; finished in 0.23s
```

## 所見 22〜25 の処置（別の節）

群 F のレビューで照らすため、所見ごとに分ける。

### 所見22（対称の契機の条件 (2)）

- 処置: `symmetry_trigger_is_useful` の条件 (2) を、推移の結論 `first == second` が枝を閉じうるときだけ働かせた。閉じうる条件は、同じ sort の負の等号の原子が二つの端を向きを問わず持つか、`closed_true(Not(first == second))` が真であることである（`transitivity_conclusion_is_useful`）。走査は事実を一つ読むごとに `Operation::Node` を数え、結論の述語の複製は `clone_term` と `Operation::Element` で数える。
- 表のテスト: `proof::search::tests::equality_does_not_expand_open_branches` に鎖 k = 3・星 k = 2・星 k = 3 の行を加え、`proof::search::tests::equality_chain_closes_within_budget` で閉じる鎖 k = 3 を確かめた。

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::equality_does_not_expand_open_branches

test proof::search::tests::equality_does_not_expand_open_branches ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1691 filtered out; finished in 0.00s

$ cargo test -p benitoite --lib -- --exact proof::search::tests::equality_chain_closes_within_budget

test proof::search::tests::equality_chain_closes_within_budget ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1691 filtered out; finished in 0.00s
```

| 行 | 使用数 | 上限（処置その2の +74%） | 結果 |
|---|---:|---:|---|
| String の鎖 k = 3（開いた枝） | 12,133 | 20,036 | `Open` |
| String の星 k = 2（開いた枝） | 214 | — | `Open` |
| String の星 k = 3（開いた枝） | 392 | 477 | `Open` |
| String の鎖 k = 3 `⊢ x3 == x0` | 29,783 | 48,760 | `Closed`・検査器が受理 |

処置の前の確認（RV-R20.E の処置の確認その3）の処置その3の値は、鎖 k = 3 が 210,607、星 k = 3 が 141,060、閉じる鎖 k = 3 が 216,334 であった。表の上限は処置その2の値（11,515・274・28,023）の +74% である。

### 所見23（`float_leaf_applied` の第一引数）

- 処置: `float_leaf_applied` は、B12 の葉の第一引数（分割の値）が `value` と構造で等しい葉だけを照らす。第一引数の比較ごとに `Operation::Node` を数える。幅は `predicate_has_float_class` で照らす。
- 表のテスト: `proof::search::tests::characters_subset_and_float_partition_close` に `+∞(y)` と `−∞(y)` の二行を加えた。

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::characters_subset_and_float_partition_close

test proof::search::tests::characters_subset_and_float_partition_close ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1691 filtered out; finished in 0.00s
```

| 行 | 前提 | 結果 |
|---|---|---|
| 別の値の `+∞` と四つの否定 | `+∞(y) ∧ y <f64 x ∧ ¬finite(x) ∧ ¬nan(x) ∧ ¬+∞(x) ∧ ¬−∞(x)` | `Closed`・検査器が受理 |
| 別の値の `−∞` と四つの否定 | 同じ形で `−∞(y)` | `Closed`・検査器が受理 |

処置の前の処置その3では、この二行は `Open`（5,860・6,202）であった。

### 所見24（値の決まった literal を前件にする推移）

- 処置: つながる二つの compare の対の契機で、片方だけが値の決まった literal で他方がそうでない対を許した。両方が値の決まった対は外したままにした。
- 表のテスト: `proof::search::tests::decided_literals_can_seed_transitivity` を加えた。

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::decided_literals_can_seed_transitivity

test proof::search::tests::decided_literals_can_seed_transitivity ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1691 filtered out; finished in 0.00s
```

| 行 | 前提 | 結論 |
|---|---|---|
| Decimal | `x < 1 ∧ 1 < 2` | `x < 2` |
| Float64 | `x < 1.0 ∧ 1.0 < 2.0` | `x < 2.0` |

どちらも `Closed` で、検査器が受理する。値の決まった literal だけを全ての契機から外す実装では `Open` になる。

### 所見25（説明のコメント）

`is_decided` を `collect_triggers` の説明の前に移した。`useful_b09_conclusion` の説明を「反射的な結論は、その否定が事実にあるときだけ足す」に直した。挙動は変えていない。

### 情報の項（Character の等号）

- `x == y ∧ y == z ⊢ x == z`（Character）: `u64::MAX` で 135,211 で閉じる。既定の上限 100,000 では `Stopped(StepsExhausted)`（使用数 100,000）。行 3 として `arithmetic_inside_cases_is_closed` の表に加えた。
- `x == y ∧ z == y ⊢ x == z`（Character）: `u64::MAX` で 133,623 で閉じる。既定の上限 100,000 では `Stopped(StepsExhausted)`（使用数 100,000）。行 3 の向き違いであり、表には加えずここに記録する。閉じるが既定の上限を超える理由は、B05・B11 の葉と場合分けの左の枝の算術の組合せの費用である（処置その3の情報の項と同じ原因）。
- `x == y ∧ ¬(y == y) ∧ z ≤char 'b' ⊢ false`（String の等号の否定と Character の literal）: `u64::MAX` で 95,952 で閉じる。既定の上限 100,000 の内で閉じる。検査器が受理する。
- どれも検査器が受理する証明書になることを `check_certificate` で確かめた（行 3 は表のテスト、向き違いと Character の literal の形は上の測定で確認した）。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `interval_close_does_not_ignore_later_leaf_keys` は、後に葉の鍵を足す枝があっても、探索が検査器に拒否される証明書を `Closed` として返さないこと（組み立ての段で幅と番号を直すこと）を守る。
   - `arithmetic_inside_cases_is_closed` は、場合分けの両方の枝で区間・差分の経路が閉じること、B05 の後の B11 の選言の左の枝で差分が閉じること、Character の等号の推移が閉じることを守る。
   - `search_key_order_differs_from_tree_order` は、探索の鍵の順と `Certificate.keys` の順が違っても、項で引き直して密な形にすれば検査器が受理することを守る。
   - `equality_does_not_expand_open_branches` は、対称の条件を推移の結論が閉じうる場合に限ることで、開いた鎖・星が既定の上限の内で止まり、k = 3 の使用数が処置その2の +74% 以内であることを守る。
   - `equality_chain_closes_within_budget` は、閉じる鎖 k = 3 が 48,760 未満で閉じ、検査器が受理することを守る。
   - `characters_subset_and_float_partition_close` の二行は、B12 の別の値を対象にした葉を適用済みと誤認せず、`+∞(y)`・`−∞(y)` の形が閉じることを守る。
   - `decided_literals_can_seed_transitivity` は、片方だけが値の決まった literal の B09 の対が推移の前件になり、Decimal・Float64 の形が閉じることを守る。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - 組み立ての段を呼ばない、又は最終の鍵の表で項を引き直さないと、`interval_close_does_not_ignore_later_leaf_keys` は `LengthMismatch` で失敗し、`search_key_order_differs_from_tree_order` は `ExpectedMismatch` で失敗する。引けない項を 0 番や先頭の鍵で埋めると、期待する式が変わって検査器が `ExpectedMismatch` で拒否する。
   - 所見22 の条件 (2) を元に戻すと、鎖 k = 3・星 k = 3 の使用数が上限を超えて `equality_does_not_expand_open_branches` が落ち、閉じる鎖 k = 3 も `equality_chain_closes_within_budget` の上限を超える。
   - 所見23 の第一引数の比較を外すと、`+∞(y)`・`−∞(y)` の二行が `Open` になり、`characters_subset_and_float_partition_close` が落ちる。
   - 所見24 の片方だけの対を許さないと、Decimal・Float64 の行が `Open` になり、`decided_literals_can_seed_transitivity` が落ちる。
   - `later == 0` の条件を戻すと、`arithmetic_inside_cases_is_closed` の Character の行と `interval_close_does_not_ignore_later_leaf_keys` が `Open` になる。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   - 既存の探索のテストは、定数の矛盾・原子の矛盾・`later == 0` の葉で閉じるか、`Open` を期待する。後に葉の鍵を足す枝がある葉で算術を閉じる形は無く、幅の食い違いを捕まえない。
   - 既存の等号のテストは String の k = 2 と Character の `x == y` だけで、鎖・星の k = 3 の使用数を見ない。所見22 の閉包の費用はここで初めて現れる。
   - 既存の Float のテストは同じ値の分類だけで、`+∞(y)` と別の値 `x` の否定の分類を組み合わせない。所見23 の適用済みの誤認はここで初めて現れる。
   - 値の決まった literal を前件にする推移は、既存の `decided_literals_do_not_seed_other_lemmas` が「他の補題の契機にしない」側だけを守り、B09 の対の前件になる側を守らない。
   - 主となるテストは、組み立ての幅・番号（`interval_close_does_not_ignore_later_leaf_keys` と `search_key_order_differs_from_tree_order`）、場合分けの中の算術（`arithmetic_inside_cases_is_closed`）、対称の費用（`equality_does_not_expand_open_branches` と `equality_chain_closes_within_budget`）に一つずつ置いた。似た形は表の行にした。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   要さない。`assemble`・`dense_*`・`copy_lemma`・`copy_leaf` は `search` の非公開の関数で、本番の `run` がそのまま使う。`search_key_order_differs_from_tree_order` は同じモジュールのテストから `assemble` を直接呼ぶ。公開の署名は変えていない。テストの補助（`derive_steps`・`builtin_count` など）は `#[cfg(test)] mod tests` の中だけにある。

## 共通の指示の 9 の grep

```text
$ git diff f0beba10c28acac9d10cdc29cb84f742a7fed702 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+                copied.push(constructor.clone());
+                    and(positive_y, comparison.clone()),
+                        and(not_finite.clone(), not_nan.clone()),
+                        and(not_positive.clone(), not_negative.clone()),
+            string_chain.clone(),
+            string_star_two.clone(),
+                le(x.clone(), int(0)),
+                le(Term::Neg(Box::new(x.clone())), int(-1)),
+            le(y.clone(), int(5)),
+            KeyTable::from_keys(vec![y, x.clone(), x], PHASE, meter).expect("中間の鍵の表")
+                .expect("閉鎖の計上")
+                .expect("閉鎖の節");
+                .expect("導出の計上")
+                .expect("導出の節");
+                .expect("導出の計上")
+                .expect("導出の節");
+                    .expect("遷移の計上")
+                    .expect("遷移の節");
+                .expect("証明書の計上")
+                .expect("証明書の節");
+                .expect("根の計上")
+                .expect("根の決定");
+            assemble(&premise, &goal, &intermediate, &search_keys, meter).expect("組み立て")
+                decimal_one.clone(),
+                decimal_two.clone(),
+                float_one.clone(),
+                float_two.clone(),
+                compare(sort.clone(), Comparison::Lt, var(0), one.clone()),
+                compare(sort.clone(), Comparison::Lt, one, two.clone()),
```

- テストのモジュールの外の行は `copied.push(constructor.clone());` の 1 行だけである。理由: 構成子の名前 `ConName` の写しは、宣言された番号か `Arc<str>` の参照数の増加で定数時間であり、長さに比例する仕事ではない。列の要素は一つずつ `Operation::Element` で数えてから写している。
- 残りの行は全て `#[cfg(test)] mod tests` の中である（`search/mod.rs` の `search_key_order_differs_from_tree_order`・`characters_subset_and_float_partition_close`・`decided_literals_can_seed_transitivity`・`equality_does_not_expand_open_branches` のテスト）。
- `as` の数値の変換は、テストのモジュールを含めて出力に無い。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.49s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.11s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

参考として `cargo test -p benitoite --lib` を実行し、`1661 passed; 0 failed; 31 ignored`（外側の時間 88.24 秒）だった。

## 計画からのずれと申し送り

- **ずれ 1（中間の形の持ち方）**: 単位の目的は、探索の段で線形の導出と `Split` を「鍵を項（`Term`）で指す中間の形」で記録し、期待する式を「項 → 係数」の疎な形で持つとする。実装は、`close_branch` の公開の署名（`keys: &KeyTable` と `tree: &mut CertificateTree`）を変えない制約のため、探索の段では `CertificateTree` の節に探索の鍵の位置（`u32`）を記録し、全ての枝が閉じた後の組み立ての段で、探索の鍵の表から項を引き、最終の鍵の表を `KeyTable::lookup` で引いて密な形にする。項を指す中間の形は組み立ての段で作る。最終の証明書が `Certificate.keys` の順の番号を持つ点と、引けない項を埋めない点は単位の目的のとおりである。公開の署名は変えていない。
- **ずれ 2（`premise` の複製）**: `assemble` が前提の鍵を作り直すため、`and premise (not goal)` へ入れる前提を `clone_pred` で複製し、元の前提を組み立ての段まで残す。複製の仕事は数えている。
- **ずれ 3（`search_key_order_differs_from_tree_order` の作り方）**: 現在の探索は葉の鍵を証明書の木の前置の順に足すので、自然な問い合わせでは探索の鍵の順と最終の鍵の順が違わない。テストは、探索の鍵の順を `[y, x, x]` にした中間の証明書を `CertificateTree` で組み、`assemble` を通して検査器に通す。探索の段の鍵の順が最終と違う場合の組み立ての契約を直接確かめる。
- **ずれ 4（Character の行 3 の既定の上限）**: `x == y ∧ y == z ⊢ x == z` は `u64::MAX` で 135,211 を要し、既定の上限 100,000 では `Stopped(StepsExhausted)` になる。単位の指示に従い、行 3 は表に加え、既定の上限を超える事実と使用数をここに記録する。向き違いの `x == y ∧ z == y ⊢ x == z` は 133,623 で、同じく既定の上限を超えるので表に加えず記録した。
- **申し送り 1（検査器の変異の行）**: 検査器（`proof/kernel/`）の受理の条件は変えていないので、変異で落ちる新しい行は足していない。組み立ての段は既存の検査器の受理だけを入口にする。受理の条件を変える作業（後の単位）では、条件ごとの行を `checker-cases.md` の形で足す必要がある。
- **申し送り 2（`Split` の項の引き当て）**: 組み立ての段は `Split` の鍵も項で引き直す。探索は現在 `Split` を作らないが、後の整数の分枝（.33）が作るときに同じ経路で番号が決まる。
- **申し送り 3（長いテスト）**: この単位が指定する長いテストは無い。既存の `long_premise_list_is_searched_without_recursion` は `#[ignore]` のままで、局所の検査では走らせていない（上限は `u64::MAX` で、組み立ての追加の仕事も数える）。
- **食い違いの報告**: 写しと文書の間に、この単位の完了条件を妨げる食い違いは見つからなかった。上のずれ 1 は、単位の目的の文言と、`close_branch` の署名を変えない制約の間の実装上の選択である。

## 取りまとめの確かめと判断

- ずれ 1（中間を探索の鍵の表の位置で記録する）は、公開の署名を変えない制約による選択として受け入れた。探索の鍵の表の巻き戻しの後に、記録した位置が別の項を指す経路がないかを、群 F のレビューの重点にする。
- ずれ 4（Character の等号の推移が 135,211 で既定の上限を超える）は、群 F のレビューで .42 か .43 の付表に載せるかを決める。

## 作業末の検査（取りまとめ）

- work: `scripts/check.sh --level work --base 4b8b7b7caa7c29173cfe0b4240f23814f83ad293 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 231 秒。lib は `1661 passed; 0 failed; 31 ignored`。
- DeepSeek の所要: 1,386 秒、出力 125,630（キャッシュの読み 36,492,032） トークン。
