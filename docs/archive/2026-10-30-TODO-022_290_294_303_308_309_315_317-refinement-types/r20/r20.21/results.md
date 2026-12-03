# R20.21 反証の検査器 結果

## 基準

- 基準のコミット（B_WORK）: `51920ab8183d9aa93d9ec3d46d7cf63632e48f11`
- 作業ブランチ: `m014/r20.21`
- 変えたファイル:
  - `crates/benitoite/src/proof/kernel/refute.rs`（本番の `refute` と九規則、テスト三件）
  - `crates/benitoite/src/proof/kernel/branch.rs`（前の単位の暫定の `#![allow(dead_code)]` を消した。非公開の読み出し `facts()` を足した）
- git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git diff` を使った。コミットと取り込みは取りまとめが行う。
- `<repo>` はこの作業ディレクトリを指す。

## 実装の概要

- `refute` は Lean の `CertificateKernel.refute` の九規則（`consume`・`cases`・`derive`・`split`・`closeLinear`・`closeAtom`・`discardTodo`・`discardFact`・`builtin`）を、.20 の `Branch` の待ちと事実の上に置いた。
- 証明書は平らな配列なので、節の番号を `walk` のループで辿る。Rust の再帰は使わない。子が一つだけの規則（`consume`・`derive`・`discardTodo`・`discardFact`・`builtin`）は後処理が無いため、節ごとの枠を積まずにそのまま続ける。二つの子を持つ規則（`cases`・`split`）だけが、左の枝を調べる前に `Continuation` を積み、左の枝が閉じたら `Branch::leave` と `NnfArena::truncate` で規則の入口へ戻してから右の枝を調べる（O018）。
- `consume` は `.truth` を捨て、`.falsity` で枝を閉じ、`.linear`・`.literal` を事実の末尾へ移し、`.and` を待ちの先頭で二つに分ける。`.or` と空の待ちは断る。
- `cases` は選言を左の節と右の節に分け、左右の枝をどちらも調べる。右の枝は左の枝の変更を戻した状態から始まる（兄弟の参照を作らない）。
- `derive` は `check_linear_step` に枝の事実の並びを渡し、結果の線形式を NNF の節にして事実へ足す。
- `split` は鍵の表の範囲を確かめ、左の枝に `Σ1·鍵[key] ≤ cut`、右の枝に `Σ(−1)·鍵[key] ≤ −(cut+1)` を足す。係数は `key_coefficients` で一要素ずつ数え、右の負号と `cut+1` は `coefficient::neg`・`coefficient::binary` で数える。保存幅の外は `CoefficientRepresentation` で止める。
- `closeLinear` は事実の線形式の全係数が零で上端が負のときだけ閉じる。係数の比較は一要素ずつ `Operation::CompareWord` で数える。`closeAtom` は二つの事実が同じ原子の正負のときだけ閉じる。
- `discardFact` は削除の前の位置で事実を取り出し、範囲外は `FactOutOfRange` で断る。`discardTodo` は空の待ちを `EmptyTodo` で断る。
- `builtin` は .19 の `check_raw` を呼び、事実の i 番目を `nnf_to_pred` で写した述語を返す（範囲外は `Ok(None)`）。葉の述語を正の極性で `normalize` して待ちの先頭へ足す。
- `ProofStop::Malformed` は `CheckFailure::Stopped(Malformed)` にせず、`Malformed(理由)` へ写す（署名 第7節）。`StepsExhausted` と `CoefficientRepresentation` は `Stopped` のまま返す。
- `refute` は入口の NNF の配列の長さを覚え、成功の経路では枝の状態と配列を入口へ戻す（戻す仕事も数える）。失敗の経路でも後始末を試み、失敗の理由を返す。

## 完了条件

### `proof::kernel::refute::tests::rules_match_lean_examples`

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::refute::tests::rules_match_lean_examples
running 1 test
test proof::kernel::refute::tests::rules_match_lean_examples ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1640 filtered out; finished in 0.00s
```

### `proof::kernel::refute::tests::extra_facts_cost_does_not_grow_with_branches`

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::refute::tests::extra_facts_cost_does_not_grow_with_branches
running 1 test
test proof::kernel::refute::tests::extra_facts_cost_does_not_grow_with_branches ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1640 filtered out; finished in 0.00s
```

### `proof::kernel::refute::tests::deep_certificate_is_checked_without_recursion`（長いテスト）

通常の構成。`consume` を 1,000,000 段つなぎ、上限は `u64::MAX`。結果は受理で、使用数が証明書の節の数（1,000,002）以上であることをテストが確かめる。

```text
$ cargo test -p benitoite --lib -- --ignored --exact proof::kernel::refute::tests::deep_certificate_is_checked_without_recursion
running 1 test
test proof::kernel::refute::tests::deep_certificate_is_checked_without_recursion ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1640 filtered out; finished in 0.45s
```

外側の時間は `real 0m0.565s`（`time` の出力）。

gc-stress の構成。テストは `cfg!(feature = "gc-stress")` で 10,000 段に下げる。

```text
$ cargo test -p benitoite --lib --features gc-stress -- --ignored --exact proof::kernel::refute::tests::deep_certificate_is_checked_without_recursion
running 1 test
test proof::kernel::refute::tests::deep_certificate_is_checked_without_recursion ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1640 filtered out; finished in 0.01s
```

外側の時間は `real 0m5.326s`（この構成のビルドを含む）。

### 表の行の一覧

`rules_match_lean_examples` の 27 行。各行の Lean の欄は、比べる宣言名と入口（`CertificateKernel.refute`）を書いた。

| # | 行の名前 | 確かめる受理・拒否 | Lean の出どころ |
|---:|---|---|---|
| 1 | `twice` | 三回の `consume`、`Combine` の `derive`、`CloseLinear` で受理 | `CertificateKernelExamples.twice` |
| 2 | `bad_twice` | 結合の係数を変えた証明書を `ExpectedMismatch` で拒否 | `CertificateKernelExamples.bad_twice_rejected` |
| 3 | `negative_length` | `Builtin`・`DiscardTodo`・`Consume`・`Derive` で受理 | `CertificateKernelExamples.negative_length_checked` |
| 4 | `combination` | 三つの事実の `Combine` で受理 | `LogicKernelExamples.combination` |
| 5 | `cases_both` | 左右の枝を `consume` して閉じ、受理 | `RefutationExamples` の `cases` |
| 6 | `cases_second_needed` | 右の枝だけが矛盾でないので `NotContradiction` | `RefutationExamples` の `cases` |
| 7 | `split_both` | 左右の枝で `Round` を使わずに閉じ、受理 | `LogicKernelExamples.split_both` |
| 8 | `split_second_needed` | 右の枝を閉じないので `NotContradiction` | `LogicKernelExamples.split_second_needed` |
| 9 | `split_key_out_of_range` | 鍵の表に無い鍵で `KeyOutOfRange` | `CertificateKernel.split` |
| 10 | `close_atom_opposite` | 同じ原子の正負で受理 | `RefutationExamples` の `closeAtom` |
| 11 | `close_atom_same_sign` | 両方とも正なので `WrongFactKind` | `RefutationExamples` の `closeAtom` |
| 12 | `close_atom_mismatch` | 原子が違うので `AtomMismatch` | `RefutationExamples` の `closeAtom` |
| 13 | `discard_fact_shifts` | 削除の後の番号 0 が矛盾を指し、受理 | `RefutationExamples` の `discardFact` |
| 14 | `discard_fact_old_index` | 削除の前の番号 1 は範囲外で `FactOutOfRange` | `RefutationExamples` の `discardFact` |
| 15 | `builtin_fact_reader_maps_position` | 事実の 0 番目を `nnf_to_pred` で写し、`sameObservation` の参照付きの葉を受理 | `BuiltinLogicExamples.checkRaw` |
| 16 | `builtin_fact_reader_out_of_range` | 範囲外の参照は `Ok(None)` を返し、`LeafRejected` | `BuiltinLogicExamples.checkRaw` |
| 17 | `round_odd` | 二つの `Round` と `Combine` で受理 | `LogicKernelExamples.odd_equality_rejected` |
| 18 | `round_wrong_floor` | 零方向へ丸めた上端を `BadRounding` で拒否 | `LogicKernelExamples.negative_floor` |
| 19 | `consume_on_or` | 選言を `consume` で読もうとして `WrongTodoShape` | `CertificateKernel.consume` |
| 20 | `discard_todo_empty` | 空の待ちを `DiscardTodo` で読もうとして `EmptyTodo` | `CertificateKernel.discardTodo` |
| 21 | `close_linear_nonzero` | 係数が零でないので `NotContradiction` | `CertificateKernel.closeLinear` |
| 22 | `close_linear_nonnegative` | 上端が負でないので `NotContradiction` | `CertificateKernel.closeLinear` |
| 23 | `consume_falsity_closes` | 偽を読むとその場で枝を閉じ、受理 | `CertificateKernel.consume` |
| 24 | `cases_wrong_shape` | 選言でない待ちに `cases` を当てて `WrongTodoShape` | `CertificateKernel.cases` |
| 25 | `cases_sibling_reference` | 右の枝から左の枝の事実を参照できず `FactOutOfRange` | `CertificateKernel.cases`（兄弟の独立） |
| 26 | `close_linear_out_of_range` | 事実の番号が範囲外で `FactOutOfRange` | `CertificateKernel.closeLinear` |
| 27 | `close_atom_out_of_range` | 原子の番号が範囲外で `FactOutOfRange` | `CertificateKernel.closeAtom` |

`extra_facts_cost_does_not_grow_with_branches` は、同じ消費の前置きの後に `cases` で二枝を閉じる反証と `discardTodo` で一枝を閉じる反証を、事実 1 個と 65 個で比べる。枝を一つ増やす費用（`used` の差）が事実の数によらず同じで、100 未満であることを確かめる。

### 変異の検査

受理の条件を外す変異で表が落ちることを、一つ確かめた。`Continuation::CasesRight` の `Branch::leave` と `NnfArena::truncate` を呼ばない写し（左の枝の変更を戻さない）で表を走らせると、`cases_second_needed` が `left: Ok(())`・`right: Err(Malformed(NotContradiction))` で落ちた。左の枝が足した矛盾の事実を右の枝が参照して、誤って受理したためである（`cases_sibling_reference` も同じ退行を捕まえる）。写しは元に戻し、`refute.rs` の SHA-256 が変異の前後で `0d3c18365dd935e45d17ca4a98838b045ba274255c7af89cd54ef762b078aaf2` と一致することと、表が再び通ることを確かめた。

```text
$ shasum -a 256 crates/benitoite/src/proof/kernel/refute.rs
0d3c18365dd935e45d17ca4a98838b045ba274255c7af89cd54ef762b078aaf2  crates/benitoite/src/proof/kernel/refute.rs
$ cargo test -p benitoite --lib -- --exact proof::kernel::refute::tests::rules_match_lean_examples
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1640 filtered out; finished in 0.01s
```

`deep_certificate_is_checked_without_recursion` の待ちは、`truth` と次の連言の対を 499,999 段積み、最も内側を `falsity ∧ falsity` にした。各段を連言と真の二回、最も内側を連言と偽の二回で消費するので、合計 1,000,000 回の `consume` になる。最も内側の偽で枝が閉じる。証明書の最後の `CloseLinear` は子として参照されるだけで、意味の上では実行されない。

## 単位の途中の検査

```text
$ cargo test -p benitoite --lib proof::kernel
running 5 tests
test proof::kernel::refute::tests::deep_certificate_is_checked_without_recursion ... ignored, long: consume を 1,000,000 段つないだ反証を再帰なしで検査する
test proof::kernel::branch::tests::enter_and_leave_restore_state ... ok
test proof::kernel::branch::tests::journal_entries_are_reserved_and_released ... ok
test proof::kernel::refute::tests::extra_facts_cost_does_not_grow_with_branches ... ok
test proof::kernel::refute::tests::rules_match_lean_examples ... ok

test result: ok. 4 passed; 0 failed; 1 ignored; 0 measured; 1636 filtered out; finished in 0.00s
```

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.06s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Checking benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.04s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

20 分を超えたコマンドは無い。`scripts/check.sh --level work` は取りまとめが行うので、この単位では実行していない。

## test-audit の作成時の関門の四つの問い

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `rules_match_lean_examples` は、`CertificateKernel.refute` の九規則の受理・拒否が Lean の例と一致することを守る。`CertificateKernelExamples` の `twice`・`badTwice`・`negativeLength`、`LogicKernelExamples` の `combination`・`split_both`・`split_second_needed`・`negative_floor`・`odd_equality_rejected` と、二つのファイルに反証の例が無い規則（`cases`・`closeAtom`・`discardFact`）は `RefutationExamples` と `checker-cases.md` の行で補った。`builtin` の二行は、`check_raw` に渡す事実が枝の i 番目を `nnf_to_pred` で写したものであることと、範囲外で `Ok(None)` を返すことを守る。
   - `extra_facts_cost_does_not_grow_with_branches` は、枝の状態を枝ごとに複製しないという O018 の計算量の契約を守る。
   - `deep_certificate_is_checked_without_recursion` は、長い証明書を Rust の再帰なしで検査し、上限 `u64::MAX` で受理し、使用数が節の数以上であることを守る。
2. **どんな現実的な退行があれば、そのテストは失敗するか。**
   - 表の各行は、右の枝を調べない、左右の枝の間で事実を戻さない、範囲外の番号を丸める、`check_raw` の偽を無視する、葉の述語を正規化しない、`discardFact` の後の番号を詰めない、`split` の右の上端を `−(cut+1)` にしない、`closeLinear` の係数か上端の条件を落とす、いずれかで落ちる。たとえば `cases_sibling_reference` は、左右の間で `Branch::leave` を呼ばない退行で `Ok` になり、期待の `FactOutOfRange` と食い違う。
   - `extra_facts_cost_does_not_grow_with_branches` は、`cases` の入口で事実の並びを複製する退行（又は `discardTodo` との差が事実の数に比例する退行）で落ちる。
   - `deep_certificate_is_checked_without_recursion` は、節ごとに Rust の再帰を積む退行でスタックを使い果たすか、入口で止まる退行で使用数が節の数より少なくなって落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   - この単位の前に `refute` の本体が無く、九規則を組み合わせるテストも無かった。`branch.rs` の二件は枝の状態の復帰と予約だけを確かめ、`keys.rs`・`linear_step.rs`・`builtin/mod.rs` のテストはそれぞれ鍵・線形の一段・葉の検査の契約を確かめるが、規則の振り分けと枝の復帰を組み合わせない。`certificate.rs` のテストは証明書の木の形だけを確かめる。
   - `derive` の内部の拒否（負の乗数・幅の不一致・線形でない事実・正でない除数）は `proof::linear_step::tests::combine_and_round_match_lean` が主となるテストであり、この表では重複して置かない（一つの契約に主となるテストを一つ置く）。`builtin` の候補の集合と参照の形は `proof::builtin::tests::check_raw_matches_lean_registry` が主となるテストである。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   - 要しない。テストは公開の `refute` と既存の公開の型（`CertificateTree`・`NnfArena`・`KeyTable`）をそのまま呼ぶ。フラグ・ラッパー・注入の引数は足していない。`Branch::facts()` は本番の `refute` が `check_linear_step` の引数のために使う非公開の読み出しであり、テストのためだけの差し込み口ではない。

## 共通の指示の 9 の grep

```text
$ git diff 51920ab8183d9aa93d9ec3d46d7cf63632e48f11 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
```

出力は 35 行である。全行を写す。

```text
+        result.unwrap().unwrap()
+        result.unwrap()
+            let formula = and(premise.clone(), not(goal.clone()));
+                .unwrap()
+                .unwrap();
+            combine_refutations(2, twice_terms.clone(), linear(vec![0, 0], -1));
+            RefutationNode::Derive(split_left_step.clone(), RefIx(0)),
+                goal: cases_goal.clone(),
+                premise: split_premise.clone(),
+                goal: split_goal.clone(),
+                goal: atom_goal.clone(),
+                refutations: atom_refutations.clone(),
+                goal: atom_goal.clone(),
+                refutations: atom_refutations.clone(),
+                premise: discard_premise.clone(),
+                goal: discard_goal.clone(),
+                premise: builtin_premise.clone(),
+                goal: builtin_goal.clone(),
+            .unwrap();
+            .unwrap();
+            let left = arena.push(NnfNode::Falsity, CHECK, meter).unwrap();
+            let right = arena.push(NnfNode::Falsity, CHECK, meter).unwrap();
+            let mut start = arena.push(NnfNode::Or(left, right), CHECK, meter).unwrap();
+                    .unwrap();
+                    .unwrap();
+        let mut previous = u32::try_from(refutations.len()).unwrap() - 1;
+            previous = u32::try_from(refutations.len()).unwrap() - 1;
+            let left = arena.push(NnfNode::Falsity, CHECK, meter).unwrap();
+            let right = arena.push(NnfNode::Falsity, CHECK, meter).unwrap();
+            let truth = arena.push(NnfNode::Truth, CHECK, meter).unwrap();
+            let mut start = arena.push(NnfNode::And(left, right), CHECK, meter).unwrap();
+                    .unwrap();
+            let mut refutations = Vec::with_capacity(usize::try_from(consumes).unwrap() + 1);
+            .unwrap()
+            .unwrap();
```

35 行は全て `crates/benitoite/src/proof/kernel/refute.rs` の `#[cfg(test)] mod tests`（517 行目以降）の中である。テストのモジュールの外の行は無い。

補助の grep:

```text
$ grep -rnE 'proof::(search|arith|realize|decide)' crates/benitoite/src/proof/kernel
（出力なし。終了状態 1）
$ grep -rnF pending.extend crates/benitoite/src/proof/kernel
（出力なし。終了状態 1）
$ grep -n '\.clone()' crates/benitoite/src/proof/kernel/*.rs
（14 行。全て `refute.rs` の `#[cfg(test)] mod tests` の中）
```

## 計画からのずれと申し送り

1. **`branch.rs` も変えた。** 依頼の「触るファイル」は `refute.rs` だけだが、取りまとめの補足が「`refute` から枝の状態を使う呼び出し側を入れたら `#![allow(dead_code)]` を消す」と指示したので、前の単位の許可とその説明を消した。消した後に未使用の項目は残らなかった（`cargo build -p benitoite --all-targets` と clippy が通る）。あわせて、`check_linear_step` に枝の事実の並びを `&[NnfIx]` で渡すため、非公開の `pub(super) fn facts(&self) -> &[NnfIx]` を足した。事実を毎回の導出で `Vec` に写して数える形は、Lean が同じ並びを渡すのに無い可変長の仕事を足すので避けた。共通の指示の「非公開の補助の関数と型は自由に足してよい」の範囲と考えるが、ファイルの範囲を越えるので報告する。
2. **誤りの経路の後始末。** `refute` は成功の経路では `Branch::leave` と `NnfArena::truncate` の停止を返すが、規則の拒否・計上の停止で終わる経路では後始末を試みたうえで元の失敗を返し、後始末の停止は捨てる（受理へは進まない）。`ProofStop::Malformed` は `CheckFailure::Stopped(Malformed)` にせず、枝の状態なら `WrongTodoShape`、正規化なら `NormalizeFailed`、事実の写しなら `FactOutOfRange` へ写す。より適切な `Malformation` があれば .24 で決めてほしい。
3. **計上の割り当て。** `closeLinear` は係数一つの比較を `Operation::CompareWord`、`split` の右の係数の負号を `Operation::Negate`、`cut+1` とその負号を `Operation::Add`・`Operation::Negate` で数える。`split` の左右の係数は `key_coefficients` が一要素ずつ `Operation::Element` で数える。`refute` の入口の待ち `[start]` は `Branch::push_todo` で作るので、`Cleanup::RollbackEntry` の生成と破棄が Lean の引数には無い 2 回ずつとして加わる。.43 の照合表の付表に載せてほしい。
4. **表の Lean の出どころ。** 完了条件が名指しした `CertificateKernelExamples.lean` と `LogicKernelExamples.lean` に反証の証明書が無い規則（`cases`・`closeAtom`・`discardFact`）は、`RefutationExamples.lean` と `checker-cases.md` の行で補った。`builtin` の事実の入口の二行は `BuiltinLogicExamples.checkRaw` の `sameObservation` の参照付きの腕に当たる。行ごとの Lean の欄とコメントに、比べる宣言名と `CertificateKernel.refute` の入口を書いた。
5. **`derive` の内部の拒否は重複して置かない。** 負の乗数・幅の不一致・線形でない事実・正でない除数は `proof::linear_step::tests::combine_and_round_match_lean` が主となるテストであり、この表の `derive` の行（受理・`ExpectedMismatch`・`BadRounding`）と合わせて読む。受理の条件を外す変異は、どちらかのテストで落ちる。
6. **`refute` の後の配列。** `refute` は入口の NNF の配列の長さへ戻す。.23 の `check_certificate_list` は、正規化した開始の節を `refute` の入口より前に作るので、その節は戻されない。呼ぶ側が同じ配列を使い回すときの前提として申し送る。
7. **文書との食い違い。** units.md の当該の節、signatures.md 第12.1節、Lean の `RefutationSyntax.lean` の `CertificateKernel.refute`・`splitLeft`・`splitRight` は、この実装の範囲で一致している。写しと文書の食い違いは見つからなかった。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 1,151 秒。
- 点検: 9 規則は Lean の `CertificateKernel.refute`（`RefutationSyntax.lean` 65 行目）と同じ振り分けで、`builtin` は `check_raw`（参照された事実を `nnf_to_pred` で写す）の後に葉の述語を負でない極性で正規化して todo の先頭へ足し、`derive` は段の検査の後に結果を事实の末尾へ足す。拒否・停止の経路は後始末を試みて元の失敗を返し、受理へ進まない。`branch.rs` の暫定の `#![allow(dead_code)]` は消えた（ずれの 1 は補足の指示どおり）。
- 完了条件の 3 件（長いテストは `--ignored` 0.45 秒と gc-stress）を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base 51920ab8183d9aa93d9ec3d46d7cf63632e48f11 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 96.01 秒。lib は `1611 passed; 0 failed; 30 ignored`。
