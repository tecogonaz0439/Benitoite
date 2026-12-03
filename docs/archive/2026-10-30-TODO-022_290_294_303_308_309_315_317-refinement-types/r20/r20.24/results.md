# R20.24 検査器の反例の表 結果

## 基準

- 基準のコミット（B_WORK）: `82a6dd611c584a4a4e65a2f963bd04e4914e8cb8`
- 作業ブランチ: `m014/r20.24`
- 変えたファイル:
  - `crates/benitoite/src/proof/kernel/mod.rs`（`#[cfg(test)] mod tests` の中だけ。61 行の表のテストと、その表の行の型・補助の関数を足した。処置その1で行 54 の入力と表の外の対照を直した）
  - `checker-cases.md`（行 54 の「前提・結論」と「証明書」、表の下の注。処置その1）
  - `r20.24/results.md`（この記録）
- git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git diff` を使った。コミットと取り込みは取りまとめが行う。
- `<repo>` はこの作業ディレクトリを指す。
- `mod.rs` の最終の SHA-256（処置その1の後）: `d64add4fc1c8e3f99b5b6c72620a361be7fd4b1313823fc2b607df46e902e2c4`

## 実装の概要

- `proof::kernel::tests::rejects_malformed_certificates` を足した。`checker-cases.md` の検査器の表の 61 行（行 1〜57・59〜62。行 58 は `decide` の行なので置かない）を、`CaseRow` の表として持つ。各行は入口（`from_parts`・`check_certificate`・`check_certificate_list`）・前提・結論・証明書の三つの配列・根・上限・期待を持つ。
- 行 1〜12 は `CertificateTree::from_parts` を直接呼び、返った `Malformation` を表の期待と比べる。行 13〜57・59〜62 は公開の `check_certificate` と `check_certificate_list` を `with_meter` で走らせ、`CheckFailure` を期待の形へ写す。証明書は公開の構築の関数（`CertificateTree::from_parts`・証明書の構成子）だけで作る。
- 行の番号の並び（1〜57・59〜62）と行数 61 を、テストの最初に確かめる。表の行を減らすとこの検査が落ちる。
- 行 52・53 の上限は、行 34 の使用数を先に測り、行 53 はその一つ手前にした（使用数の単純な等号ではなく、行 34 と同じ証明書を使う）。
- 行 54 は、処置その1で入力を左の枝が閉じる形に直した。下の「完了条件」と「処置その1（2026-11-13）」に書く。表の期待と行の番号・名前は変えていない。

## 完了条件

### `proof::kernel::tests::rejects_malformed_certificates`

**達成（処置その1の後）。** 61 行のすべてが通り、行 54 も表の期待 `S(CoefficientRepresentation)` と一致する。

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::tests::rejects_malformed_certificates

running 1 test
test proof::kernel::tests::rejects_malformed_certificates ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1648 filtered out; finished in 0.00s
```

処置その1の前は、行 54 が `Malformed(NotContradiction)` となって 60 行だけが通っていた。入力を左の枝が閉じる形に直した経緯と新しい入力は、末尾の「処置その1（2026-11-13）」に書く。

## 表の行の一覧（61 行）

入口の欄は `parts`（`CertificateTree::from_parts`）・`kernel`（`check_certificate`。Lean の `CertificateKernel.check`）・`list`（`check_certificate_list`。Lean の `Certificate.check`）である。行 54 は処置その1で入力を直し、通る。

| # | 行の名前 | 入口 | 期待 |
|---:|---|---|---|
| 1 | `parts_forward_refutation` | parts | `Expected::Malformed(Malformation::ForwardChild)` |
| 2 | `parts_future_refutation` | parts | `Expected::Malformed(Malformation::ForwardChild)` |
| 3 | `parts_forward_certificate` | parts | `Expected::Malformed(Malformation::ForwardChild)` |
| 4 | `parts_forward_equality` | parts | `Expected::Malformed(Malformation::ForwardChild)` |
| 5 | `parts_shared_certificate` | parts | `Expected::Malformed(Malformation::SharedChild)` |
| 6 | `parts_shared_equality` | parts | `Expected::Malformed(Malformation::SharedChild)` |
| 7 | `parts_shared_refutation` | parts | `Expected::Malformed(Malformation::SharedChild)` |
| 8 | `parts_unreachable_certificate` | parts | `Expected::Malformed(Malformation::UnreachableNode)` |
| 9 | `parts_cross_reference_refutation` | parts | `Expected::Malformed(Malformation::CrossReferenceOutOfRange)` |
| 10 | `parts_cross_reference_equality` | parts | `Expected::Malformed(Malformation::CrossReferenceOutOfRange)` |
| 11 | `parts_shared_equality_across_nodes` | parts | `Expected::Malformed(Malformation::SharedChild)` |
| 12 | `parts_missing_root` | parts | `Expected::Malformed(Malformation::MissingRoot)` |
| 13 | `kernel_missing_root` | kernel | `Expected::Malformed(Malformation::MissingRoot)` |
| 14 | `list_use_out_of_range` | list | `Expected::Malformed(Malformation::ReferenceOutOfRange)` |
| 15 | `list_use_mismatch` | list | `Expected::Malformed(Malformation::UsePredicateMismatch)` |
| 16 | `list_use_accepted` | list | `Expected::Accept` |
| 17 | `kernel_consume_on_or` | kernel | `Expected::Malformed(Malformation::WrongTodoShape)` |
| 18 | `kernel_cases_on_linear` | kernel | `Expected::Malformed(Malformation::WrongTodoShape)` |
| 19 | `kernel_cases_right_branch` | kernel | `Expected::Malformed(Malformation::NotContradiction)` |
| 20 | `kernel_cases_sibling_reference` | kernel | `Expected::Malformed(Malformation::FactOutOfRange)` |
| 21 | `kernel_close_linear_future_fact` | kernel | `Expected::Malformed(Malformation::FactOutOfRange)` |
| 22 | `list_discard_todo_empty` | list | `Expected::Malformed(Malformation::EmptyTodo)` |
| 23 | `kernel_discard_fact_out_of_range` | kernel | `Expected::Malformed(Malformation::FactOutOfRange)` |
| 24 | `kernel_discard_fact_old_index` | kernel | `Expected::Malformed(Malformation::FactOutOfRange)` |
| 25 | `kernel_discard_fact_shifted_index` | kernel | `Expected::Accept` |
| 26 | `kernel_combine_negative_multiplier` | kernel | `Expected::Malformed(Malformation::NegativeMultiplier)` |
| 27 | `kernel_combine_expected_bound` | kernel | `Expected::Malformed(Malformation::ExpectedMismatch)` |
| 28 | `kernel_combine_width` | kernel | `Expected::Malformed(Malformation::LengthMismatch)` |
| 29 | `kernel_combine_literal_fact` | kernel | `Expected::Malformed(Malformation::WrongFactKind)` |
| 30 | `kernel_round_zero_divisor` | kernel | `Expected::Malformed(Malformation::NonPositiveDivisor)` |
| 31 | `kernel_round_negative_divisor` | kernel | `Expected::Malformed(Malformation::NonPositiveDivisor)` |
| 32 | `kernel_round_not_divisible` | kernel | `Expected::Malformed(Malformation::BadRounding)` |
| 33 | `kernel_round_toward_zero` | kernel | `Expected::Malformed(Malformation::BadRounding)` |
| 34 | `kernel_round_and_combine_accepted` | kernel | `Expected::Accept` |
| 35 | `kernel_split_key_out_of_range` | kernel | `Expected::Malformed(Malformation::KeyOutOfRange)` |
| 36 | `kernel_split_right_branch` | kernel | `Expected::Malformed(Malformation::NotContradiction)` |
| 37 | `kernel_close_linear_nonzero` | kernel | `Expected::Malformed(Malformation::NotContradiction)` |
| 38 | `kernel_close_linear_nonnegative_bound` | kernel | `Expected::Malformed(Malformation::NotContradiction)` |
| 39 | `kernel_close_atom_mismatch` | kernel | `Expected::Malformed(Malformation::AtomMismatch)` |
| 40 | `kernel_close_atom_same_sign` | kernel | `Expected::Malformed(Malformation::WrongFactKind)` |
| 41 | `kernel_close_atom_accepted` | kernel | `Expected::Accept` |
| 42 | `kernel_builtin_wrong_candidate` | kernel | `Expected::Malformed(Malformation::LeafRejected)` |
| 43 | `kernel_builtin_references_not_empty` | kernel | `Expected::Malformed(Malformation::LeafRejected)` |
| 44 | `kernel_builtin_accepted` | kernel | `Expected::Accept` |
| 45 | `list_closed_leaf_unused_arguments` | list | `Expected::Accept` |
| 46 | `list_substitute_eq_hyp_is_le` | list | `Expected::Malformed(Malformation::EqProofRejected)` |
| 47 | `list_substitute_list_position` | list | `Expected::Malformed(Malformation::RewritePosition)` |
| 48 | `list_substitute_set_snapshot_position` | list | `Expected::Malformed(Malformation::RewritePosition)` |
| 49 | `list_substitute_goal_mismatch` | list | `Expected::Malformed(Malformation::GoalMismatch)` |
| 50 | `list_substitute_accepted` | list | `Expected::Accept` |
| 51 | `list_substitute_boolean_equality` | list | `Expected::Accept` |
| 52 | `kernel_steps_limit_zero` | kernel | `Expected::Stopped(ProofStop::StepsExhausted)` |
| 53 | `kernel_steps_one_below_usage` | kernel | `Expected::Stopped(ProofStop::StepsExhausted)` |
| 54 | `kernel_split_cut_overflow` | kernel | `Expected::Stopped(ProofStop::CoefficientRepresentation)` |
| 55 | `list_legacy_six` | list | `Expected::Accept` |
| 56 | `kernel_legacy_six_flattened` | kernel | `Expected::Malformed(Malformation::WrongTodoShape)` |
| 57 | `kernel_legacy_six_decomposed` | kernel | `Expected::Accept` |
| 59 | `list_same_observation_data` | list | `Expected::Accept` |
| 60 | `list_constructor_apart` | list | `Expected::Accept` |
| 61 | `list_constructor_apart_same_name` | list | `Expected::Malformed(Malformation::LeafRejected)` |
| 62 | `list_constructor_apart_arbitrary_names` | list | `Expected::Accept` |

## 単位の途中の検査

```text
$ cargo test -p benitoite --lib proof::kernel

running 13 tests
test proof::kernel::refute::tests::deep_certificate_is_checked_without_recursion ... ignored, long: consume を 1,000,000 段つないだ反証を再帰なしで検査する
test proof::kernel::branch::tests::enter_and_leave_restore_state ... ok
test proof::kernel::branch::tests::journal_entries_are_reserved_and_released ... ok
test proof::kernel::eq::tests::integer_equality_cannot_rewrite_list_element ... ok
test proof::kernel::eq::tests::integer_equality_cannot_rewrite_set_snapshot ... ok
test proof::kernel::tests::public_entry_flattens_premises ... ok
test proof::kernel::eq::tests::eq_proof_matches_lean_examples ... ok
test proof::kernel::refute::tests::extra_facts_cost_does_not_grow_with_branches ... ok
test proof::kernel::refute::tests::rules_match_lean_examples ... ok
test proof::kernel::tests::entries_match_lean_replay_rows ... ok
test proof::kernel::tests::steps_exhausted_is_not_malformed ... ok
test proof::kernel::tests::rejects_malformed_certificates ... FAILED
test proof::kernel::eq::tests::rewrite_position_counts_each_position ... ok

test result: FAILED. 11 passed; 1 failed; 1 ignored; 0 measured; 1636 filtered out; finished in 0.01s
```

失敗はこの単位で足した表の行 54 だけである。他の 11 件は通る。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.41s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.69s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

20 分を超えたコマンドは無い。`scripts/check.sh --level work` は取りまとめが行うので、この単位では実行していない。

## test-audit の作成時の関門の四つの問い

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `rejects_malformed_certificates` は、`checker-cases.md` の検査器の表の各入力に対する受理・拒否・停止が、行ごとに指定した入口で表の期待と一致することを守る。木の規則（子が先・一度だけ・届く・配列をまたぐ範囲・根）を `from_parts` で、仮定の使用、反証の枝、線形の導出、分枝と閉鎖、登録済みの補題、等号と置換、steps と表現外、二つの入口、構成子の名前を、それぞれの入口で確かめる。対照の 13 行が受理を、拒否の 45 行と停止の 3 行が拒否と停止を確かめる。
2. **どんな現実的な退行があれば、そのテストは失敗するか。**
   - `from_parts` の子の番号・一度だけの参照・届く節・配列をまたぐ参照・根の検査を外す（行 1〜12）、`use` の範囲と述語の比較を外す（14・15）、`consume`・`cases`・`discardTodo` の形と子の検査を外す（17〜24）、`derive` の負の乗数・幅・期待・事実の種類の検査を外す（26〜29）、丸めの除数・整除・上端の検査を外す（30〜33）、`split` の鍵の範囲と右の枝を調べない（35・36）、`closeLinear` の係数と上端・`closeAtom` の原子と符号を外す（37〜41）、葉の候補と参照の条件を外す（42〜45）、等号の `.hyp`・`refl` と書き換えの位置・結論の一致を外す（46〜51）、計上の停止を `Malformed` に写す（52・53）、構成子の名前の候補を外す（59〜62）と、それぞれの行が落ちる。行 54 は、左の枝が閉じた後に右の枝の `cut+1` を保存する経路で `S(CoefficientRepresentation)` に止まることを確かめる。処置その1の後は 61 行すべてが通る。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   - `.23` の `entries_match_lean_replay_rows` は Lean の再生の 32 行を入口で確かめるが、`checker-cases.md` の全行は持たない。`proof::kernel::refute::tests` は反証の九規則を `CertificateKernel.refute` の入口で、`proof::kernel::eq::tests` は等号と位置を、`proof::certificate::tests` は木の規則を、それぞれ直接確かめる。行 26〜33（入口での線形の導出の誤り）、42〜44（入口での葉）、52・53（入口の上限）、59〜62（構成子の名前）は、どの既存のテストも `checker-cases.md` の行として通していない。`checker-cases.md` の表の主となるテストはこの 1 本である。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   - 要しない。テストは公開の `check_certificate`・`check_certificate_list`・`CertificateTree::from_parts`・証明書の構成子と、既存の `with_meter` だけを呼ぶ。テストのためだけのフラグ・ラッパー・注入の引数・公開の範囲は足していない。`CaseRow`・`Entry::Parts`・補助の関数は `#[cfg(test)] mod tests` の中だけにある。

## 共通の指示の 9 の grep

```text
$ git diff 82a6dd611c584a4a4e65a2f963bd04e4914e8cb8 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+            &[eq(scale(2, x.clone()), int(1))],
+                premises: vec![or(le(x.clone(), int(0)), le(int(1), x.clone()))],
+                goal: le(x.clone(), int(0)),
+                        middle: x.clone(),
+                        predicate: Box::new(le(x.clone(), int(0))),
+                        left: Box::new(x.clone()),
+                        right: Box::new(y.clone()),
+                        predicate: Box::new(le(x.clone(), int(0))),
+                        left: Box::new(x.clone()),
+                        right: Box::new(y.clone()),
+                        predicate: Box::new(le(x.clone(), int(0))),
+                        left: Box::new(x.clone()),
+                        right: Box::new(y.clone()),
+                premises: vec![le(x.clone(), int(0))],
+                goal: le(x.clone(), int(0)),
+                premises: vec![le(x.clone(), int(0))],
+                goal: le(x.clone(), int(0)),
+                premises: vec![le(x.clone(), int(0))],
+                goal: le(x.clone(), int(1)),
+                premises: vec![le(x.clone(), int(0))],
+                goal: le(x.clone(), int(0)),
+                premises: vec![or(le(x.clone(), int(0)), le(y.clone(), int(0)))],
+                premises: vec![le(x.clone(), int(0))],
+                premises: vec![or(le(int(0), int(-1)), le(x.clone(), int(5)))],
+                premises: vec![or(le(int(0), int(-1)), le(x.clone(), int(0)))],
+                premises: vec![le(x.clone(), int(0))],
+                premises: vec![le(x.clone(), int(0))],
+                premises: vec![le(int(0), int(-1)), le(x.clone(), int(0))],
+                premises: vec![le(int(0), int(-1)), le(x.clone(), int(0))],
+                premises: vec![le(x.clone(), int(0)), le(int(1), x.clone())],
+                premises: vec![le(x.clone(), int(0)), le(int(1), x.clone())],
+                premises: vec![le(x.clone(), int(0)), le(int(1), x.clone())],
+                premises: vec![le(x.clone(), int(0)), member(x.clone())],
+                premises: vec![le(scale(2, x.clone()), int(1))],
+                premises: vec![le(scale(2, x.clone()), int(1))],
+                premises: vec![le(scale(3, x.clone()), int(1))],
+                premises: vec![le(scale(2, x.clone()), int(-3))],
+                premises: vec![eq(scale(2, x.clone()), int(1))],
+                premises: vec![le(x.clone(), int(0))],
+                    le(int(1), scale(2, x.clone())),
+                    le(scale(2, x.clone()), int(1)),
+                premises: vec![le(x.clone(), int(-1))],
+                premises: vec![member(x.clone()), not(member(y.clone()))],
+                premises: vec![member(x.clone()), member(x.clone())],
+                premises: vec![member(x.clone()), not(member(x.clone()))],
+                premises: vec![le(measure(x.clone()), int(-1))],
+                            predicate: le(int(1), measure(x.clone())),
+                            arguments: vec![x.clone()],
+                premises: vec![le(measure(x.clone()), int(-1))],
+                            predicate: le(int(0), measure(x.clone())),
+                            arguments: vec![x.clone()],
+                premises: vec![le(measure(x.clone()), int(-1))],
+                            predicate: le(int(0), measure(x.clone())),
+                            arguments: vec![x.clone()],
+                    arguments: vec![x.clone()],
+                premises: vec![le(x.clone(), y.clone()), le(int(0), x.clone())],
+                goal: le(int(0), y.clone()),
+                        predicate: Box::new(le(int(0), x.clone())),
+                        left: Box::new(x.clone()),
+                        right: Box::new(y.clone()),
+                    eq(x.clone(), y.clone()),
+                    le(int(0), measure(list(vec![Some(x.clone())]))),
+                goal: le(int(0), measure(list(vec![Some(y.clone())]))),
+                        predicate: Box::new(le(int(0), measure(list(vec![Some(x.clone())])))),
+                        left: Box::new(x.clone()),
+                        right: Box::new(y.clone()),
+                    eq(x.clone(), y.clone()),
+                    le(int(0), set_snapshot(x.clone())),
+                goal: le(int(0), set_snapshot(y.clone())),
+                        predicate: Box::new(le(int(0), set_snapshot(x.clone()))),
+                        left: Box::new(x.clone()),
+                        right: Box::new(y.clone()),
+                premises: vec![eq(x.clone(), y.clone()), le(x.clone(), int(0))],
+                goal: le(y.clone(), int(1)),
+                        predicate: Box::new(le(x.clone(), int(0))),
+                        left: Box::new(x.clone()),
+                        right: Box::new(y.clone()),
+                premises: vec![eq(x.clone(), y.clone()), le(x.clone(), int(0))],
+                goal: le(y.clone(), int(0)),
+                        predicate: Box::new(le(x.clone(), int(0))),
+                        left: Box::new(x.clone()),
+                        right: Box::new(y.clone()),
+                premises: vec![eq(scale(2, x.clone()), int(1))],
+                premises: vec![eq(scale(2, x.clone()), int(1))],
+                premises: vec![le(x.clone(), int(0))],
（終了状態 0）
```

85 行はすべて `crates/benitoite/src/proof/kernel/mod.rs` の `#[cfg(test)] mod tests` の中で、表の行の入力を組み立てるための `clone` である。`unwrap`・`expect`・`as` の変換の行は無い。テストのモジュールの外の行は無い。

## 検査器の独立性の grep

```text
$ cd crates/benitoite && grep -rnE 'proof::(search|arith|realize|decide)|super::super::(search|arith|realize)' src/proof/kernel
（出力なし。終了状態 1）
```

0 行である。

## 計画からのずれと申し送り

- **行 54 の食い違い（処置その1で解決。表の期待は変えていない）。** `checker-cases.md` の行 54 は `[x ≤ 0]`・`false` の二回の `Consume` の後、`Split { key: 0, cut: i128::MAX, .. }` で `S(CoefficientRepresentation)` を期待する。現在の `src/proof/kernel/refute.rs` は `Split` の節で左の事実 `x ≤ i128::MAX` だけを足し、右の事実の `−(cut+1)`（`split_right`）は左の枝が閉じた後に続き（`Continuation::SplitRight`）で計算する。`[x ≤ 0]` の左の枝の事実は `x ≤ 0` と `x ≤ i128::MAX` だけで、どちらも x の係数が +1 であり、非負の乗数の結合では係数を 0 にできない。したがって左の枝は `CloseLinear` で閉じず、右の枝の `cut+1` のあふれに届かない。実測は `Malformed(NotContradiction)` であった。これは拒否であり、Lean より多くを受理する方向の差ではない。差は停止の理由（`Stopped` か `Malformed` か）だけである。処置その1で、左の枝が閉じる入力に表とテストを直し、`S(CoefficientRepresentation)` を通した（末尾の節）。
- 直し方の候補（処置その1で候補2を採った）:
  1. `refute.rs` の `Split` の腕で `split_right` も先に計算する（Lean の `split` が左右の事実を両方作るのに合わせる）。行 54 は通るが、計上の順と、左の枝が閉じない入力での停止の理由が変わる。
  2. `checker-cases.md` の行 54 の前提か証明書を、左の枝が閉じてから右の枝のあふれに届く入力へ直す（例えば前提を `x ≥ i128::MAX + 1` にする）。表の期待はそのままで、狙った `cut+1` の検査に届く。ただし表の入力を変えるので、取りまとめの判断が要る。
- 表の行 54 を消す・`#[ignore]` を付ける・期待を実装の出力に合わせる、のどれもしていない。処置その1で入力を直し、最終のテストは 61 行すべて緑である。`scripts/check.sh --level work` の `lib_default` は、処置の後で通る（取りまとめが実行する）。
- 処置その1の前は行 54 以外の 60 行が通り、処置の後は 61 行すべてが通る（上の実行）。表の行数 61 と番号の並び 1〜57・59〜62 はテストの最初に確かめている。
- 行 48 は `l30/detail.md` 第1節「入口で判明した不足」2 の Set の snapshot の例を、`Term::SetValue` の要素の位置と `Measure::SetSize` で表した。整数の等号で要素の位置を書き換える `Substitute` が `M(RewritePosition)` になることを確かめる。
- 行 59〜62 の `v` は `Term::Var(TermVar::Local(BindingId(7)))`、`#12`・`#13` は `ConName::from_text("#12")`・`ConName::from_text("#13")` で表した。`ConName::from_text` は正規の `#<n>` を宣言された名前にするので、Lean の `ConName.declared` と同じ字面になる。
- 行 52・53 の上限は、行 34 と同じ証明書を `u64::MAX` で走らせた使用数から作った。行 53 はその一つ手前であり、表の「行 34 を通したときの使用数より 1 小さい値」に当たる。
- `.23` の `entries_match_lean_replay_rows` は残した。この単位の表は `checker-cases.md` の 61 行の主となるテストであり、`.23` の表は Lean の再生の 32 行の主となるテストである。行の重なりはあるが、確かめる契約が違う。
- 長いテスト（`#[ignore = "long: ..."]`）は単位が指定していないので作っていない。表は 61 行で 0.01 秒である。
- 署名の型の欄・構成子・関数の引数と戻り値は変えていない。変えたのは `#[cfg(test)] mod tests` の中だけである。

## 処置その1（2026-11-13）

取りまとめの判断（候補2）により、`refute.rs` は変えず、`checker-cases.md` の行 54 と `rejects_malformed_certificates` の行 54 の入力だけを、左の枝が閉じてから右の枝の `cut+1` に届く形に直した。期待 `S(CoefficientRepresentation)` と行の番号・名前はそのままである。

### 行 54 の新しい入力

- 前提: `[-x ≤ i128::MIN + 1, x ≤ −1]`（鍵の列 `[x, x]`、幅 2）。facts は `L(-1, 0; i128::MIN + 1)` と `L(1, 0; -1)`。
- 証明書: 四回の `Consume` の後 `Split { key: 0, cut: i128::MAX, left: Derive(Combine { terms: [(0, 1), (1, 1)], expected: L(0, 0; i128::MIN) }, CloseLinear(3)), right: CloseLinear(0) }`。
- 左の枝: `Split` が `x ≤ i128::MAX` を足した後、二つの前提を結合して `0 ≤ i128::MIN` を作り、`CloseLinear(3)` で閉じる。上端を直接 `i128::MIN` にする述語は正規化の途中で保存幅を外れるので、`-x ≤ i128::MIN + 1` と `x ≤ -1` の `Combine` で作った。
- 右の枝: 左が閉じた後に `Continuation::SplitRight` が `−(cut+1)` を作るところで `cut+1` が `i128` を超え、`S(CoefficientRepresentation)` で止まる。

`refute.rs` の `Split` の腕は Lean の `split`（`left ... && right ...`）と同じ順のままである。直したのは、左の枝が閉じない入力だった表とテストの側である。

### 確かめた結果

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::tests::rejects_malformed_certificates

running 1 test
test proof::kernel::tests::rejects_malformed_certificates ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1648 filtered out; finished in 0.00s
```

```text
$ cargo test -p benitoite --lib proof::kernel

running 13 tests
test proof::kernel::refute::tests::deep_certificate_is_checked_without_recursion ... ignored, long: consume を 1,000,000 段つないだ反証を再帰なしで検査する
test proof::kernel::branch::tests::enter_and_leave_restore_state ... ok
test proof::kernel::branch::tests::journal_entries_are_reserved_and_released ... ok
test proof::kernel::eq::tests::integer_equality_cannot_rewrite_list_element ... ok
test proof::kernel::eq::tests::integer_equality_cannot_rewrite_set_snapshot ... ok
test proof::kernel::tests::public_entry_flattens_premises ... ok
test proof::kernel::eq::tests::eq_proof_matches_lean_examples ... ok
test proof::kernel::refute::tests::extra_facts_cost_does_not_grow_with_branches ... ok
test proof::kernel::refute::tests::rules_match_lean_examples ... ok
test proof::kernel::tests::entries_match_lean_replay_rows ... ok
test proof::kernel::tests::steps_exhausted_is_not_malformed ... ok
test proof::kernel::tests::rejects_malformed_certificates ... ok
test proof::kernel::eq::tests::rewrite_position_counts_each_position ... ok

test result: ok. 12 passed; 0 failed; 1 ignored; 0 measured; 1636 filtered out; finished in 0.01s
```

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.18s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.40s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

### 対照の行

表の外に、同じ前提・同じ証明書で `cut` だけを `i128::MAX - 1` にした対照を足した。表の行数 61 は変えていない。`cut+1 = i128::MAX` は保存幅に収まるので、`split_right` は `-x ≤ -i128::MAX` を足す。左の枝は同じく `0 ≤ i128::MIN` で閉じ、右の枝の `CloseLinear(0)` は先頭の事実 `-x ≤ i128::MIN + 1` の係数が 0 でないので `M(NotContradiction)` になる。`S(CoefficientRepresentation)` ではない。テストでは `split_cut_rows(i128::MAX - 1)` を表の外で組み、`Expected::Malformed(Malformation::NotContradiction)` を確かめる。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。本体 741 秒、処置その1 397 秒（別の新しいセッション）。
- 本体は行 54 だけが期待と食い違い、期待を書き換えずに報告した。取りまとめの判断（委任）: Lean の `split` は `left && right` で、左の枝が閉じなければ右の事実を作らないので、実装（`refute.rs`、変更なし）は Lean の順のまま、checker-cases.md の行 54 の入力を左の枝が閉じて右の枝の `cut+1` の表現外に届く形へ直した。対照（`cut = i128::MAX - 1` で表現外にならない）を表の外に置いた。
- 完了条件を取りまとめが実行し直し、`test result: ok. 1 passed`（61 行）。`proof::` は `75 passed; 6 ignored`。
- work: `scripts/check.sh --level work --base 82a6dd611c584a4a4e65a2f963bd04e4914e8cb8 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally,release_stack`（群 D の最後なので release_stack を足した。detail.md 第7.2節）。`selected checks passed`、外側の時間 373.49 秒（Lean の build と重なった）。lib は `1619 passed; 0 failed; 30 ignored`、release_stack は `10 passed`。
