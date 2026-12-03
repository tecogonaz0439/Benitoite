# R20.35 反例の実現の確認

## 基準

- 基準のコミット（B_WORK）: `f5a01a819c6ab5e80cb3ea6a4ecdaaeb05c4da56`
- 作業ブランチ: `m014/r20.35`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git diff` を使った。
- 変えたファイル:
  - `crates/benitoite/src/proof/realize.rs`（1,220 行。`realize` と補助の型・関数、`#[cfg(test)] mod tests` に 8 件のテスト）
- 変更量: `git diff --stat f5a01a819c6ab5e80cb3ea6a4ecdaaeb05c4da56 -- crates/benitoite/src/proof/realize.rs` は `955 insertions(+), 6 deletions(-)`。
- 触っていないファイル: `src/proof/arith/`、`src/proof/kernel/`、`src/proof/search/`、`src/proof/decide.rs`（未作成）、その他のソース。

## 実装の概要

`proof/realize.rs` に `pub fn realize` を足した。シグネチャは signatures.md 第17節のままである。

```rust
pub fn realize<S: ActionSink>(
    query: &LogicQuery,
    candidate: Candidate,
    meter: &mut StepMeter<'_, S>,
) -> Result<Result<Counterexample, Candidate>, ProofStop>
```

- 候補の鍵の項を、次の表の形だけ元の値へ写す。
  - 整数の sort の変数 → `Term::Integer(n)`。
  - `BytesLength` の変数 → 長さ n の bytes（各 byte は 0）。n < 0 は `NegativeMeasure`。
  - 同じ String の変数の `StringCharacters c` と `StringBytes b` → c 文字・b byte の文字列。c < 0 は `NegativeMeasure`、b < c と 4c < b は `StringLengthsInconsistent`。
  - `ListLength`・`MapSize`・`SetSize` の変数 → n = 0 のときだけ空の列・対応・集合。n ≠ 0 は `NonEmptyCollection`。
  - `CharacterCode` の変数 → 符号 n の文字。Unicode のスカラ値でなければ `InvalidCharacterCode`。
  - 欄の射影と他の形 → `UnsupportedKey`。鍵に現れず原子にだけ現れる変数 → `UnconstrainedAtom`。
- 文字列は UTF-8 の範囲（0 ≤ c ≤ b ≤ 4c）の内で、1・2・3・4 byte の文字を組み合わせて c 文字・b byte を正確に満たす具体の文字列にする。作った文字列の文字数と byte 数を返す前に数え直し、合わなければ `ProofStop::Malformed` で止める。
- 写した値を代入にして、`closed::eval_pred_with` で各前提を評価し、`Some(true)` でない前提（`None` を含む）は `PremiseNotTrue`、結論が `Some(false)` でなければ `GoalNotFalse` として候補を `Err` で返す。両方を満たしたときだけ `Ok(Counterexample)` を返す。
- 同じ変数に違う整数・bytes 長・列長などが来た候補は一つの値へ写せないので `UnsupportedKey`（文字列の二つの長さの食い違いは `StringLengthsInconsistent`）とした。文字列の長さが片方しか無い候補も `UnsupportedKey` とした。
- 計上は `Phase::Realize` で行う。鍵の読み、値の生成、代入の一組、文字列・bytes の各要素の生成、不変の値への写し、作った文字列の数え直しを一つずつ数える。値は結果として残る要素なので個別の予約は持たない（signatures.md 第1.3節の 4）。

## 完了条件

### 1. `proof::realize::tests::realized_integer_model_is_refuted`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::realize::tests::realized_integer_model_is_refuted

test proof::realize::tests::realized_integer_model_is_refuted ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1713 filtered out; finished in 0.00s
```

整数の変数をその整数へ写し、前提 `x ≤ 5` が真・結論 `x ≤ 2` が偽になる x = 3 を `Counterexample` として返すことを確かめる。対照として、x = 6（前提が偽）は `PremiseNotTrue`、x = 1（結論が真）は `GoalNotFalse` で `Unproved` になることも同じテストで確かめる。

### 2. `proof::realize::tests::negative_length_candidate_is_unproved`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::realize::tests::negative_length_candidate_is_unproved

test proof::realize::tests::negative_length_candidate_is_unproved ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1713 filtered out; finished in 0.00s
```

`BytesLength` の候補 -1 を 0 に直さず、`Unproved(NegativeMeasure)` として鍵と値を保って返すことを確かめる。対照として、長さ 0 は空の bytes で実現する。

### 3. `proof::realize::tests::non_empty_list_is_not_realized`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::realize::tests::non_empty_list_is_not_realized

test proof::realize::tests::non_empty_list_is_not_realized ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1713 filtered out; finished in 0.00s
```

`ListLength` が 1 の候補を `Unproved(NonEmptyCollection)` とし、0 のときだけ空の列 `Term::ListValue(Vec::new())` で実現することを確かめる。

### 4. `proof::realize::tests::string_lengths_are_realized_within_utf8_bounds`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::realize::tests::string_lengths_are_realized_within_utf8_bounds

test proof::realize::tests::string_lengths_are_realized_within_utf8_bounds ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1713 filtered out; finished in 0.00s
```

`(c, b)` の行 `(0,0)`・`(1,1)`・`(1,4)`・`(2,2)`・`(2,5)`・`(3,12)` で、返った文字列の文字数と byte 数が c と b に正確に一致することを確かめる。範囲外の行 `(-1,0)` は `NegativeMeasure`、`(2,1)`・`(1,5)`・`(0,1)` は `StringLengthsInconsistent` で `Unproved` になる。

### 5. `proof::realize::tests::premise_false_under_realization_is_unproved`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::realize::tests::premise_false_under_realization_is_unproved

test proof::realize::tests::premise_false_under_realization_is_unproved ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1713 filtered out; finished in 0.00s
```

実現した x = 3 の下で前提 `10 ≤ x` が偽になる候補を `Unproved(PremiseNotTrue)` とする。整数の項への `charactersIn` のように評価が `None` になる前提も真とせず、`PremiseNotTrue` とすることを確かめる。

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::realize

running 8 tests
test proof::realize::tests::non_empty_list_is_not_realized ... ok
test proof::realize::tests::negative_length_candidate_is_unproved ... ok
test proof::realize::tests::map_set_and_character_measures_follow_the_table ... ok
test proof::realize::tests::realized_integer_model_is_refuted ... ok
test proof::realize::tests::unsupported_key_and_unconstrained_atom_are_unproved ... ok
test proof::realize::tests::premise_false_under_realization_is_unproved ... ok
test proof::realize::tests::candidate_satisfies_branch_linear_facts ... ok
test proof::realize::tests::string_lengths_are_realized_within_utf8_bounds ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 1706 filtered out; finished in 0.00s
```

参考として、`proof::` の全体も実行した。

```text
$ cargo test -p benitoite --lib proof::

test result: ok. 138 passed; 0 failed; 8 ignored; 0 measured; 1568 filtered out; finished in 0.29s
```

局所の検査（取りまとめの補足の三つ）。

```text
$ cargo build -p benitoite --all-targets

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s
exit=0
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.22s
exit=0
```

```text
$ cargo fmt --all -- --check

（出力なし）
exit=0
```

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `realized_integer_model_is_refuted`: 整数の候補がその整数の反例になり、前提が偽の候補・結論が真の候補は反例にならないという契約。
   - `negative_length_candidate_is_unproved`: 負の bytes 長を 0 に直さず `NegativeMeasure` の `Unproved` にし、0 の長さだけを空の bytes で実現する契約。
   - `non_empty_list_is_not_realized`: 要素の型が問い合わせに無い空でない列を反例にせず、0 の長さだけを空の列で実現する契約。
   - `string_lengths_are_realized_within_utf8_bounds`: `0 ≤ c ≤ b ≤ 4c` の内で c 文字・b byte を正確に満たす文字列を作り、範囲外を `Unproved` にする契約。
   - `premise_false_under_realization_is_unproved`: 実現の下で偽になる前提と、評価が `None` の前提を真としない契約。
   - `unsupported_key_and_unconstrained_atom_are_unproved`（追加）: 欄の射影、片方だけの文字列長、原子にだけ現れる変数を実現しない契約。
   - `map_set_and_character_measures_follow_the_table`（追加）: 対応・集合は 0 のときだけ空にし、文字の符号は Unicode のスカラ値だけを受ける契約。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - 候補を評価せずに `Counterexample` にする、または `None` の前提を真とすると、1 と 5 が落ちる。
   - 負の長さを 0 に丸めると 2 が落ちる。
   - 空でない列を空の列として実現すると 3 が落ちる。
   - 文字列を常に ASCII で作る、b を無視する、4c < b を通すと 4 が落ちる。
   - 欄の射影を項の評価で通す、文字列長の片方だけで文字列を作る、鍵に無い変数に既定値を与えると、追加の 2 件が落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   これまで `proof::realize` にあったのは候補の組み立て（`candidate_from_model`）のテストだけで、`realize` を呼ぶテストは無かった。探索のテストは `SearchResult::Open` の候補までを見て、反例か候補不足かの判定を見ない。したがって、実現の規則の退行はどれも既存のテストでは落ちない。
4. **本番のコードが必要としない差し込み口を要するか。**
   要さない。テストは既存の `pub fn realize` と公開の型（`LogicQuery`・`VarSorts`・`Candidate`・`UnrealizedReason`）だけを使い、テストのためのフラグ・ラッパー・注入の引数を足していない。`build_string`・`build_value` などの補助は非公開のままである。

## 共通の指示 9 の grep

```text
$ git diff f5a01a819c6ab5e80cb3ea6a4ecdaaeb05c4da56 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
```

出力は 42 行である。

```text
+            realized.insert(variable.clone(), value);
+            vars.insert(TermVar::Bound(*index), sort.clone())
+                .expect("問い合わせの sort");
+        (result.expect("実現の確認が steps で止まった"), usage)
+        let counterexample = result.expect("整数の反例を実現できなかった");
+            vec![le(length.clone(), int(-1))],
+        let (result, _) = run_realize(&query, candidate_keys(vec![(length.clone(), -1)]));
+            vec![(length.clone(), -1)],
+            vec![le(length.clone(), int(0))],
+        let counterexample = result.expect("空の bytes を実現できなかった");
+            vec![le(length.clone(), int(1))],
+        let (result, _) = run_realize(&query, candidate_keys(vec![(length.clone(), 1)]));
+            vec![le(length.clone(), int(0))],
+        let counterexample = result.expect("空の列を実現できなかった");
+                    Pred::Eq(characters_key.clone(), int(characters)),
+                    Pred::Eq(bytes_key.clone(), int(bytes)),
+                    (characters_key.clone(), characters),
+                    (bytes_key.clone(), bytes),
+            let counterexample = result.expect("UTF-8 の範囲内の長さを実現できなかった");
+                u64::try_from(text.chars().count()).expect("文字数"),
+                u64::try_from(characters).expect("期待の文字数"),
+                u64::try_from(text.len()).expect("byte 数"),
+                u64::try_from(bytes).expect("期待の byte 数"),
+                    Pred::Eq(characters_key.clone(), int(characters)),
+                    Pred::Eq(bytes_key.clone(), int(bytes)),
+                    (characters_key.clone(), characters),
+                    (bytes_key.clone(), bytes),
+            vec![le(field.clone(), int(0))],
+            vec![le(characters.clone(), int(2))],
+            vec![le(map_size.clone(), int(0))],
+        let (result, _) = run_realize(&query, candidate_keys(vec![(map_size.clone(), 0)]));
+        let counterexample = result.expect("空の対応を実現できなかった");
+            vec![le(map_size.clone(), int(1))],
+            vec![le(set_size.clone(), int(0))],
+        let (result, _) = run_realize(&query, candidate_keys(vec![(set_size.clone(), 0)]));
+        let counterexample = result.expect("空の集合を実現できなかった");
+            vec![le(set_size.clone(), int(1))],
+            vec![le(code.clone(), int(65))],
+        let (result, _) = run_realize(&query, candidate_keys(vec![(code.clone(), 65)]));
+        let counterexample = result.expect("文字の符号を実現できなかった");
+                vec![le(code.clone(), int(invalid))],
+            let (result, _) = run_realize(&query, candidate_keys(vec![(code.clone(), invalid)]));
```

テストのモジュールの外の行は一つだけである。

- `realized.insert(variable.clone(), value);`: `TermVar` の複製である。`TermVar` は `Bound(u32)`・`Local(BindingId)`・`ArgSlot { call, index }` の固定幅の鍵で、`Term`・`Pred` のような可変長の木を写さない。証拠の外の複製として計上しない（`proof::closed` の `AssignmentSorts` も同じく固定幅の鍵を数えない）。`Term`・`Pred`・`WideInt` などの導出の `clone` はテストの外で使っていない。

## 計画からのずれと申し送り

- **鍵の重複**: 同じ変数に違う値を与える候補（線形化が重複した鍵の列を独立の変数として扱うために起こりうる）は、一つの値へ写せないので `UnsupportedKey` とした。文字列の二つの長さの食い違いだけは `StringLengthsInconsistent` とした。単元の表は重複の場合を名指ししていないため、実装の判断として記録する。
- **文字列の長さの片方だけの候補**: `StringCharacters` と `StringBytes` の両方が鍵に無い場合は具体の文字列を作らない（`UnsupportedKey`）。表の「同じ String の変数の StringCharacters c と StringBytes b」を両方揃った場合に限る読みに従った。
- **負の列・対応・集合の長さ**: 表の「n = 0 のときだけ」に従い、負の値も `NonEmptyCollection` とした（`NegativeMeasure` は bytes と文字列の負の長さに使う）。負の値を 0 に直す経路は無い。
- **追加のテスト**: 完了条件の 5 件に加え、表の残りの行（対応・集合・文字の符号）と、欄の射影・片方の文字列長・原子にだけ現れる変数のために 2 件を足した。完了条件の 5 件はすべて上のとおりに通っている。
- **.36 への申し送り**: `realize` はまだ `decide`（.36）から呼ばれていない。探索が返す候補の `reason` は `UnconstrainedAtom` のままなので、.36 は `realize` の結果で `Refuted`・`Unproved`（理由は実現の側の値）を選ぶこと。.36 の `outcome_table` が期待する「負の長さの候補は `Unproved(NegativeMeasure)`」「空でない列の候補は `Unproved(NonEmptyCollection)`」は、この単位の `realize` で満たせることをテストで確かめた。
- **計上の粒度**: 値の生成と不変の値への写し、文字列の数え直しを `Phase::Realize` で数える。値は結果として残る要素なので個別の予約を作らない（signatures.md 第1.3節の 4）。探索・算術・検査器の計上は変えていない。
- **触らない約束**: `proof/arith/` と `proof/kernel/` は変更していない。署名の型・引数・戻り値も変えていない。証明書の検査器の受理の条件も変えていないので、受理の条件ごとの変異の表はこの単位では足していない。
- **既存テストの扱い**: `candidate_satisfies_branch_linear_facts` は .34 の候補の組み立てのテストとしてそのまま残した。新しい 7 件を足したので、`proof::realize` のテストは 8 件になった。
- **長いテスト**: この単位は長いテストを指定されていないので、`#[ignore = "long: ..."]` のテストは足していない。

## 作業末の検査（取りまとめ）

- 計上の外の複製の `TermVar` は、番号・束縛の番号・ノードと位置だけの固定幅の値であることを取りまとめが確かめた（`types/refine.rs`）。
- work: `scripts/check.sh --level work --base f5a01a819c6ab5e80cb3ea6a4ecdaaeb05c4da56 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`。
- DeepSeek の所要: 762 秒、出力 89,138 トークン（キャッシュの読み 12,693,760）。
