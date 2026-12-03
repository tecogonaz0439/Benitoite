# R20.26 選言を展開する前の試行と捨てる規則の結果

## 基準

- 基準のコミット（B_WORK）: `c16d74b8be76bd52fa78db4ace37ad56bba0ab3d`
- 作業ブランチ: `m014/r20.26`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。
- 変えたファイル:
  - `crates/benitoite/src/proof/search/mod.rs`
  - `crates/benitoite/src/proof/search/branch.rs`
- 変えたファイルの SHA-256:
  - `search/mod.rs`: `50e057d41115aa00f2ea9c31a436d7b4d13b0152a2fc132496404d1e96560d75`
  - `search/branch.rs`: `5011f4d0869671e083a52ebf983105cf70eddbedfb7c7fa997faf1066a9fe003`

## 実装の概要

- 待ちの先頭が `NnfNode::Or` のとき、`cases` で両枝へ分ける前に二つの試行を行う。
  1. 今の事実だけで閉じられるかを `close_constant_fact` で試す。定数の矛盾が見つかれば、選言を読まずに `CloseLinear` を置いて枝を閉じる（Lean の `closeLinear` は待ちを読まない）。
  2. 選言を `discardTodo` で捨て、残りの待ちを検査器の `consume`・`discardTodo` と同じ遷移で進める試行（`discard_trial`）を行う。残りの選言も捨てる。事実へ足した位置だけを `close_constant_fact_at` で読み、定数の矛盾か偽の待ちがあれば、適用した遷移を後置の順に `consume`・`discardTodo` の節へ組み立てる。
- 第二の試行が閉じないときは `Branch::leave` で枝を印へ戻し、待ちの選言を復元してから `cases` で左右の枝へ分ける。
- 試行の仕事は戻す前も戻した後も計上器に残る。事実の追加は `appended_facts`・`generated_constraints` に累計として残る（`ProofMeasures` の「取り消したものを含む」の契約）。
- 閉じなかった試行の証明書の節は作らない。節は閉じたと分かった後にだけ作るので、届かない節が `CertificateTree::set_root` の到達性の検査に残らない。
- `search/branch.rs` には、試行が事実へ足す位置を求めるための O(1) の読み出し `fact_len` を足した。
- `close_constant_fact` を一つの事実を読む `close_constant_fact_at` に分け、葉の走査と試行が同じ数え方（事実一つに `Operation::Node`、係数と上端の比較に `Operation::CompareWord`）を使うようにした。
- テストの補助 `assert_checked` を `proof::search::tests` に置き、探索が閉じた証明書をすべて `check_certificate` に通すようにした。R20.25 の既存の閉じたテストにも適用した（長いテストを含む）。
- `discardFact` は Lean の `RefutationSyntax.lean` で読んだが、この単位の試行は待ちの先頭を捨てるだけで閉じるので使っていない。事実を消す規則は、後続の算術・補題の単位で必要になったときに使う。

## 完了条件

### 1. `proof::search::tests::unrelated_disequalities_are_not_expanded`

**達成。** 前提は無関係な `x_i ≠ i`（`i = 0..9`）十個と定数の矛盾 `0 ≤ −1` の連言、結論は `false`。各 `≠` は否定標準形で `x_i < i ∨ i < x_i` になる。定数の矛盾は連言の末尾にあるので、最初の選言を読んだ時点の事実だけでは閉じない。試行が選言を捨てて残りを進め、定数の矛盾を事実に移して閉じる。証明書の `Cases` は 0、`DiscardTodo` は 10、`CloseLinear` は 1 である。`check_certificate` も受理する。

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::unrelated_disequalities_are_not_expanded

running 1 test
test proof::search::tests::unrelated_disequalities_are_not_expanded ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1659 filtered out; finished in 0.00s
```

### 2. `proof::search::tests::needed_disjunction_is_still_expanded`

**達成。** 前提は `(0 ≤ −1 ∨ 0 ≤ −2) ∧ 0 ≤ 0 ∧ 0 ≤ 0`、結論は `false`。選言を捨てて残りの二つの事実を進めても定数の矛盾は無いので、試行は `Open` を返す。探索は枝を印へ戻して選言を復元し、`cases` で左右の枝を別々に閉じる。証明書の `Cases` は 1、`CloseLinear` は 2、`DiscardTodo` は 0 である。試行が足して取り消した二つの事実も `appended_facts` の累計に残る（この入力では 2 + 3 + 3 = 8 以上）。

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::needed_disjunction_is_still_expanded

running 1 test
test proof::search::tests::needed_disjunction_is_still_expanded ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1659 filtered out; finished in 0.00s
```

### 3. `proof::search::tests::failed_trial_is_counted`

**達成。** 前提は `false ∨ false` と 64 個の `0 ≤ 0`、結論は `false`。試行は選言を捨て、64 個の事実を一つずつ読んで係数と上端を比べるが、定数の矛盾が無いので閉じない。戻した後、`cases` の両枝は先頭の偽で閉じるので、残りの事実を読まない。したがって、探索全体で `Operation::CompareWord` を数えるのは試行の 64 回だけである。`ActionLog` の `CompareWord` が 64 回であり、使用数が記録した操作の数と一致することを確かめている。試行の仕事を数えずに捨てる実装は、この数を 0 にする。

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::failed_trial_is_counted

running 1 test
test proof::search::tests::failed_trial_is_counted ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1659 filtered out; finished in 0.00s
```

## 完了条件の外に足したテスト

- `proof::search::tests::discarded_disjunction_then_falsity_closes`: 選言を捨てた後の待ちの先頭が偽のとき、その場で閉じる。`Cases` 0、`DiscardTodo` 1。試行の偽の腕を通す。
- `proof::search::tests::discarded_disjunction_closes_at_the_appended_fact`: 選言の前に既に事実があり、試行が足した事実の位置（0 でない位置）で閉じる。`CloseLinear` の位置を取り違えないことを、検査器の受理で確かめる。

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::discarded_disjunction_then_falsity_closes

running 1 test
test proof::search::tests::discarded_disjunction_then_falsity_closes ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1659 filtered out; finished in 0.00s
```

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::discarded_disjunction_closes_at_the_appended_fact

running 1 test
test proof::search::tests::discarded_disjunction_closes_at_the_appended_fact ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1659 filtered out; finished in 0.00s
```

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::search

running 11 tests
test proof::search::tests::long_premise_list_is_searched_without_recursion ... ignored, long: 1,000,000 個の前提を再帰なしで探索する
test proof::search::tests::false_todo_closes_the_branch ... ok
test proof::search::tests::needed_disjunction_is_still_expanded ... ok
test proof::search::tests::constant_contradiction_is_closed ... ok
test proof::search::tests::arithmetic_contradiction_is_open_before_group_f ... ok
test proof::search::tests::disjunction_right_branch_does_not_see_the_left_facts ... ok
test proof::search::tests::discarded_disjunction_then_falsity_closes ... ok
test proof::search::tests::discarded_disjunction_closes_at_the_appended_fact ... ok
test proof::search::tests::disjunction_opens_both_branches ... ok
test proof::search::tests::failed_trial_is_counted ... ok
test proof::search::tests::unrelated_disequalities_are_not_expanded ... ok

test result: ok. 10 passed; 0 failed; 1 ignored; 0 measured; 1649 filtered out; finished in 0.00s
```

`proof` のモジュール全体（`cargo test -p benitoite --lib proof::`）も `85 passed; 0 failed; 7 ignored` で通った。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
（出力の末尾）
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.08s
終了状態: 0

$ cargo clippy -p benitoite --all-targets -- -D warnings
（出力の末尾）
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
終了状態: 0

$ cargo fmt --all -- --check
（出力なし）
終了状態: 0
```

再確認として、三つを続けて実行し、`cargo build exit: 0`・`cargo clippy exit: 0`・`cargo fmt exit: 0` を確かめた。

## 長いテスト（R20.25 の既存の長いテストに検査器を足したもの）

`proof::search::tests::long_premise_list_is_searched_without_recursion` の閉じた証明書も `check_certificate` に通すようにした。R20.25 の記録の 3.89 秒から、検査器の分だけ延びた（実行ごとに約 7〜9 秒。最後の実行は 7.10 秒）。

```text
$ cargo test -p benitoite --lib -- --ignored --exact proof::search::tests::long_premise_list_is_searched_without_recursion

running 1 test
test proof::search::tests::long_premise_list_is_searched_without_recursion ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1659 filtered out; finished in 7.10s

real 0m7.267s
```

```text
$ cargo test -p benitoite --lib --features gc-stress -- --ignored --exact proof::search::tests::long_premise_list_is_searched_without_recursion

running 1 test
test proof::search::tests::long_premise_list_is_searched_without_recursion ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1659 filtered out; finished in 0.09s

real 0m14.877s
```

`gc-stress` の構成の最初のビルドは 37.81 秒だった。上の外側の 14.877 秒は、その後の変更を含む再ビルドとテストの時間である。テストの内側は 0.09 秒である。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   - `unrelated_disequalities_are_not_expanded`: 無関係な選言を展開せず、既知の連言の矛盾で閉じるという O020 の観察可能な振る舞い。証明書の `Cases` が 0、`DiscardTodo` が 10 であることと、検査器の受理。
   - `needed_disjunction_is_still_expanded`: 捨てる試行が閉じないときに枝を戻して `cases` で展開するという不変条件。`Cases` 1、`CloseLinear` 2、`DiscardTodo` 0 と、取り消した事実が累計に残ること。
   - `failed_trial_is_counted`: 閉じなかった試行の仕事を計上器に残すという計上の契約。`CompareWord` 64 回と、使用数が記録した操作の数に一致すること。
   - `discarded_disjunction_then_falsity_closes`・`discarded_disjunction_closes_at_the_appended_fact`: 試行の偽の腕と、足した事実の位置の契約。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
   - `unrelated_disequalities_are_not_expanded`: 選言をすぐ `cases` で展開する実装（R20.25 の遷移）は `Cases` を 2^10 程度に増やす。捨てた選言の節を記録し忘れる実装は `DiscardTodo` を 0 にする。証明書を組み立て損なう実装は検査器が断る。
   - `needed_disjunction_is_still_expanded`: 失敗した試行の変更を戻し忘れる実装は、選言が待ちから消えたまま進み、探索が閉じないか、検査器が断る。捨てた選言を `cases` で展開しない実装は `Cases` を 0 にする。
   - `failed_trial_is_counted`: 試行を別の計上器で走らせる、又は `CompareWord` を数えずに読む実装は、この数を 0（又は 64 未満）にする。試行を行わずに `cases` へ進む実装も、両枝が偽で閉じるので 0 になる。
3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。
   - `disjunction_opens_both_branches` は閉じる選言の両枝を確かめるが、無関係な選言と後ろの定数の矛盾の組合せを確かめない。`false_todo_closes_the_branch` は葉の偽を確かめるが、選言を捨てた試行の偽を確かめない。`constant_contradiction_is_closed` は葉の定数の矛盾を確かめるが、選言の前の試行を確かめない。試行の仕事を `ActionLog` で数えるテストは無い。いずれも探索の公開の入口 `search` の境界で、新しい危険（選言の展開順・戻し・計上）に固有である。似た準備は `run_search`・`closed_tree`・`assert_checked` にまとめ、個々のテストで繰り返していない。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。
   - 要さない。テストは `search`・`with_meter`・`ActionLog`・`check_certificate` と、同じモジュールのテスト専用の補助だけを使う。本番に足したのは非公開の `fact_len` と試行の関数で、テストのための公開の範囲・フラグ・注入の引数は無い。境界は探索の公開の入口 `search` のままである。

## 共通の指示の 9 の grep

```text
$ git diff c16d74b8be76bd52fa78db4ace37ad56bba0ab3d -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+            usize::try_from(rest_count).expect("事実の数が usize に収まらない"),
+            u64::try_from(log.actions.len()).expect("操作の数が u64 に収まらない"),
```

二行はどちらも `#[cfg(test)] mod tests` の `failed_trial_is_counted` の中である。本番のコードの行には理由を書く必要が無い。`refutation_counts` の既存の `expect` は基準のコミットから変わっていないので、追加の行に出ない。

## 計画からのずれと申し送り

- 単位の完了条件は三つである。三つとも上のとおり通した。加えて、試行の偽の腕と足した事実の位置を通す二つのテストを足した。どちらも新しい遷移の独立した契約を守り、本番のための差し込み口を要さない。
- 群 E の共通の指示にある `assert_checked` を R20.25 の `proof::search::tests` に置き、閉じた証明書をすべて検査器に通すようにした。R20.25 の結果にはこの検査が無かったので、ここで補った。長いテストの時間は 3.89 秒から約 7〜9 秒（通常の構成）に延びた。gc-stress の内側は 0.09 秒である。
- `discardFact` は読んだが使っていない。この単位の試行は待ちの先頭（選言と、残りの選言）を捨てるだけで閉じる。事実を消す規則は、算術の候補や補題の適用で必要になったときに使う。
- 試行の (1) と (2) が読む閉鎖は、この段では定数の矛盾（係数が全て零で上端が負）と偽の待ちだけである。算術の段（群 F）が入った後は、同じ試行の入口で区間・差分・Fourier–Motzkin の閉鎖も試す。R20.25 の `arithmetic_contradiction_is_open_before_group_f` の期待は、そのときに `Proved` へ移す（テストのコメントに書いてある）。
- 検査器（`proof::kernel`）は変えていない。受理の条件を外す変異の表も、この単位では足していない。探索は検査器を呼んで閉じたかを決めず、テストの中だけで `check_certificate` を呼ぶ。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 1,266 秒（基準は `c16d74b8b`。取りまとめが群 D を閉じた san_benito `ac54a530b` を合わせてから検査した）。
- 点検: 待ちの先頭が選言のとき、今の事実だけで閉じる試行と、捨てて残りを進める試行を、仕事を数えたまま戻してから `cases` で展開する。捨てた選言を戻し、試行の回数に上限を置かない。grep の `expect` の 2 行はテストのモジュールの中。
- 完了条件の 3 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。`proof::search` は `10 passed; 1 ignored`。
- work: `scripts/check.sh --level work --base ac54a530b1c27eba3de62d40c5c4d16a85471b9e --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 115.68 秒。lib は `1631 passed; 0 failed; 31 ignored`。
