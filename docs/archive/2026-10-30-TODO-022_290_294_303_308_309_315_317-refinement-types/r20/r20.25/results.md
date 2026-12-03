# R20.25 探索の骨格（待ちの並びと枝）結果

## 基準

- 基準のコミット（B_WORK）: `3279ca43282427dd60f0bac274ca05343f98b33c`
- 作業ブランチ: `m014/r20.25`
- 変えたファイル:
  - `crates/benitoite/src/proof/mod.rs`（`pub mod search;` の一行）
  - 新 `crates/benitoite/src/proof/search/mod.rs`（探索の骨格と `#[cfg(test)] mod tests`）
  - 新 `crates/benitoite/src/proof/search/branch.rs`（待ち・事実の配列と取り消しの記録）
- git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git diff`・`git log` を使った。コミットと取り込みは取りまとめが行う。
- `<repo>` はこの作業ディレクトリを指す。
- 変えたファイルの SHA-256:
  - `search/mod.rs`: `f7d39f93e1c68f120ae7642ee143228d76d89e0a196708f53d88255714c01836`
  - `search/branch.rs`: `7cb92a130d4eb4ea6687d5bd1c7d086e1b162c7033412c7f0883af87a61809b8`
  - `proof/mod.rs`: `27f41b0ac8da0f705f2099e66810864d14a961a5087714c4ec97c0836b3af8ee`

## 実装の概要

- `proof::search::search` を、signatures.md 第15節の署名のまま足した。前提を `Pred.ofConjuncts (Φ.flatMap Pred.conjuncts)` に組み直し、結論の否定と連ねた述語を `normalize` で否定標準形にしてから、検査器の `CertificateKernel.refute` と同じ `consume`・`cases` の遷移で枝を進める。
- 枝の状態は `search/branch.rs` の一本の待ちの配列・事実の配列・取り消しの記録で持つ。枝ごとに待ちと事実を複製しない。`cases` は左の枝を閉じた後に印へ戻し、右の枝を用意する。
- 証明書の節は後置で作る。葉では事実の並びを先頭から一つずつ読み、係数が全て零で上端が負の線形式だけを根拠に `CloseLinear` を置く。連言・真・線形・原子は `consume` で進め、偽は検査器と同じくその場で枝を閉じる（証明書の `consume` の子は検査器が読まないので、木の規則を満たす節を置く）。選言は `cases` で左右の枝へ分ける。
- 閉じたときは `CertificateNode::Refute` を足し、`CertificateTree::set_root` で根を決めて届かない節が無いことを確かめる。開いた枝は `SearchResult::Open`、計上の停止は `SearchResult::Stopped` で返す。探索の中から検査器を呼んで「閉じたか」を決めることはしていない。
- 計上は `Phase::Search` で行う。入力の節の数は `pred_size`、連言の分解・組み直し・鍵の作成・正規化は既存の数える関数、枝の変更は `Cleanup::RollbackEntry` の予約、証明書の節は `CertificateTree::push_*` が数える。葉の走査は事実一つにつき `Operation::Node`、係数と上端の比較は `Operation::CompareWord` を、仕事の直前に数える。

## 完了条件

### 1. `proof::search::tests::constant_contradiction_is_closed`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::constant_contradiction_is_closed

running 1 test
test proof::search::tests::constant_contradiction_is_closed ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1654 filtered out; finished in 0.00s
```

前提 `0 ≤ −1`・結論 `false`。証明書は三つの `Consume` と一つの `CloseLinear`、及び根の `Refute` の五節である。`Cases` は 0、`CloseLinear` は 1 であることを、証明書の根から反証の節を辿って確かめている。

### 2. `proof::search::tests::disjunction_opens_both_branches`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::disjunction_opens_both_branches

running 1 test
test proof::search::tests::disjunction_opens_both_branches ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1654 filtered out; finished in 0.00s
```

前提 `(0 ≤ −1) ∨ (0 ≤ −2)`・結論 `false`。`Cases` は 1、`CloseLinear` は 2 であり、左右の枝の両方が自分の定数の矛盾で閉じている。左の枝だけを調べて止まる実装はこの数にならない。

### 3. `proof::search::tests::arithmetic_contradiction_is_open_before_group_f`

**達成（この段の期待どおり `Open`）。**

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::arithmetic_contradiction_is_open_before_group_f

running 1 test
test proof::search::tests::arithmetic_contradiction_is_open_before_group_f ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1654 filtered out; finished in 0.00s
```

前提 `x ≤ 0 ∧ 1 ≤ x`・結論 `false`。二つの事実の係数はどちらも零でないので、定数の矛盾だけを見る葉は閉じない。一変数の上下端の衝突は区間の速い経路の受け持ちであり、その経路が入った後は、この行の期待を `Proved`（閉じた証明書）へ移す。テストの期待のコメントにもそう書いた。

### 4. `proof::search::tests::long_premise_list_is_searched_without_recursion`（長いテスト）

**達成。** 1,000,000 個の前提（最後だけ `0 ≤ −1`、残りは `0 ≤ 0`）を、上限 `u64::MAX` で探索した。入力の節の数（`pred_size` の合計）が前提の数以上であり、使用数がその入力の節の数以上であり、終わりの予約数が 0 であることを確かめている。証明書の節の数は前提の数の二倍以上で、`CloseLinear` は最後の一つの葉だけである。

```text
$ cargo test -p benitoite --lib -- --ignored --exact proof::search::tests::long_premise_list_is_searched_without_recursion

running 1 test
test proof::search::tests::long_premise_list_is_searched_without_recursion ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1654 filtered out; finished in 3.89s

real 3.99
user 3.83
sys 0.13
```

```text
$ cargo test -p benitoite --lib --features gc-stress -- --ignored --exact proof::search::tests::long_premise_list_is_searched_without_recursion

running 1 test
test proof::search::tests::long_premise_list_is_searched_without_recursion ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1654 filtered out; finished in 0.06s

real 17.12
user 30.88
sys 1.71
```

gc-stress では前提を 10,000 個に下げる（テストの中で `cfg!(feature = "gc-stress")` を見る）。上の gc-stress の出力は、gc-stress の構成をビルドした後の実行であり、外側の時間 17.12 秒にはビルドの 15.95 秒を含む。gc-stress の構成をビルドした後の再実行は、外側の時間が 0.13 秒、テストの内側が 0.04 秒であった。

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::search

running 6 tests
test proof::search::tests::long_premise_list_is_searched_without_recursion ... ignored, long: 1,000,000 個の前提を再帰なしで探索する
test proof::search::tests::constant_contradiction_is_closed ... ok
test proof::search::tests::disjunction_opens_both_branches ... ok
test proof::search::tests::false_todo_closes_the_branch ... ok
test proof::search::tests::arithmetic_contradiction_is_open_before_group_f ... ok
test proof::search::tests::disjunction_right_branch_does_not_see_the_left_facts ... ok

test result: ok. 5 passed; 0 failed; 1 ignored; 0 measured; 1649 filtered out; finished in 0.00s
```

## 完了条件の外に足したテスト

二つ足した。単位の完了条件には無いが、検査器と同じ遷移のうち完了条件の四つが通していない腕を守る。

- `proof::search::tests::false_todo_closes_the_branch`: 偽の待ちを読む `consume` が枝を閉じることを確かめる。検査器の `consume` の偽の腕と同じ振る舞いである。
- `proof::search::tests::disjunction_right_branch_does_not_see_the_left_facts`: 選言の右の枝を調べる前に、左の枝の変更を印へ戻すことを確かめる。左の枝の `0 ≤ −1` が右の枝の `0 ≤ 0` から見えると、右の枝も閉じて `Closed` になる。

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::false_todo_closes_the_branch

running 1 test
test proof::search::tests::false_todo_closes_the_branch ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1654 filtered out; finished in 0.00s

$ cargo test -p benitoite --lib -- --exact proof::search::tests::disjunction_right_branch_does_not_see_the_left_facts

running 1 test
test proof::search::tests::disjunction_right_branch_does_not_see_the_left_facts ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1654 filtered out; finished in 0.00s
```

## 検査器による受理の確認（補助、`<tmp>`）

探索の依存の境界（`proof::search` は `proof::kernel` を読まない）を保つため、リポジトリのテストからは検査器を呼んでいない。代わりに `<tmp>/r20_25_check` の小さなクレートから、公開の `search` と `kernel::check_certificate` を同じ入力で走らせ、閉じた証明書が検査器に受理されることを確かめた。`<tmp>/r20_25_check` は確認の後に削除した。

```text
constant: closed nodes=5 used=95 reserved=0 measures=ProofMeasures { input_nodes: 4, generated_constraints: 1, certificate_nodes: 5, appended_facts: 1, branches: 1 } check=Ok(()) check_used=66
disjunction: closed nodes=9 used=177 reserved=0 measures=ProofMeasures { input_nodes: 8, generated_constraints: 2, certificate_nodes: 9, appended_facts: 2, branches: 2 } check=Ok(()) check_used=125
false: closed nodes=4 used=58 reserved=0 measures=ProofMeasures { input_nodes: 2, generated_constraints: 0, certificate_nodes: 4, appended_facts: 0, branches: 1 } check=Ok(()) check_used=34
open: Open(Candidate { keys: [], reason: UnconstrainedAtom })
```

入力の前提・結論と、探索の結果の三つ（定数の矛盾・選言・偽）は、検査器の入口 `check_certificate`（Lean の `CertificateKernel.check`）で `Ok(())` になった。この確認は単位の完了条件ではない。群 E の後の単位で、探索が作った証明書を検査器が受理することを表の行にする。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.12s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.88s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

20 分を超えたコマンドは無い。`scripts/check.sh --level work` は取りまとめが行うので、この単位では実行していない。

## test-audit の作成時の関門の四つの問い

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `constant_contradiction_is_closed` は、事実の定数の矛盾（係数が全て零で上端が負の線形式）だけで葉を閉じ、後置の順の `Consume` と `CloseLinear` を組み立てる契約を守る。
   - `disjunction_opens_both_branches` は、選言を `cases` で左右の枝に分け、両方の枝を閉じる契約を守る。左の枝だけで止まらないことを `Cases` 1・`CloseLinear` 2 で確かめる。
   - `arithmetic_contradiction_is_open_before_group_f` は、定数の矛盾でない一変数の上下端の衝突を閉じたとしない契約を守る。算術の段の後に `Proved` へ移す行である。
   - `long_premise_list_is_searched_without_recursion` は、長い前提の並びを Rust のスタックを積まずに辿り、入力の節の数以上の仕事を数え、最後の葉まで届く契約を守る。
   - `false_todo_closes_the_branch` は、偽の待ちを読む `consume` がその場で枝を閉じる契約を守る。
   - `disjunction_right_branch_does_not_see_the_left_facts` は、選言の右の枝が左の枝の事実を見ず、左の枝の変更を印へ戻してから右の枝を調べる契約を守る。
2. **どんな現実的な退行があれば、そのテストは失敗するか。**
   - 定数の矛盾の判定を外す、又は係数が零でない事実でも閉じるとする退行は、`constant_contradiction_is_closed` と `disjunction_opens_both_branches` が落ちる。
   - `cases` の右の枝を調べずに左の枝だけで `Cases` を組む退行は、`disjunction_opens_both_branches` が落ちる（`CloseLinear` が 1 になる）。
   - 定数の矛盾でない枝を `Closed` とする退行は、`arithmetic_contradiction_is_open_before_group_f` が落ちる。
   - 前提の並びを再帰で辿る、葉の走査を先頭で打ち切る、又は仕事を数えずに閉じる退行は、`long_premise_list_is_searched_without_recursion` が落ちる（長い入力でスタックを積むか、使用数が入力の節の数に届かない）。
   - 偽の待ちを真として捨てる退行は、`false_todo_closes_the_branch` が落ちる（事実が無いので `Open` になる）。
   - 選言の右の枝を調べる前に左の枝の変更を戻さない退行は、`disjunction_right_branch_does_not_see_the_left_facts` が落ちる（左の事実が見えて右の枝も閉じ、`Closed` になる）。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   - `proof::kernel::refute::tests` と `proof::kernel::tests` は検査器（`CertificateKernel.refute` と二つの入口）の受理・拒否を確かめるが、探索が証明書を組み立てる過程は読まない。`proof::search` はこの単位で新しく作ったモジュールであり、既存のテストは無い。探索の遷移と後置の組み立ての主となるテストは、この単位の六つ（完了条件の四つと、偽の待ち・右の枝の復帰を補う二つ）である。`search/branch.rs` の取り消しの記録は、選言の両枝を閉じるテストと、右の枝が左の事実を見ないテストが通している。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   - 要しない。テストは公開の `search` と `ProofMeasures`・`with_meter`、それに既存の証明書の型（`CertificateTree`・`CertIx`・`CertificateNode`・`RefutationNode`）だけを使う。テストのためのフラグ・ラッパー・注入の引数・公開の範囲は足していない。テストの補助（`run_search`・`closed_tree`・`refutation_counts`）は `#[cfg(test)] mod tests` の中だけにある。

## 共通の指示の 9 の grep

指定のコマンドは、新しく作ったファイルが未追跡なので差分に出ない。指定のコマンドの出力は 0 行（終了状態 1）である。

```text
$ git diff 3279ca43282427dd60f0bac274ca05343f98b33c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（出力なし。終了状態 1）
```

未追跡の新しい二つのファイルを同じ条件で補って確かめた。3 行あり、全て `src/proof/search/mod.rs` の `#[cfg(test)] mod tests` の中である。`unwrap`・`as` の変換・`clone` の行は無い。テストのモジュールの外の行は無い。

```text
$ grep -nE '\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\)' crates/benitoite/src/proof/search/mod.rs crates/benitoite/src/proof/search/branch.rs
crates/benitoite/src/proof/search/mod.rs:487:        let certificate = tree.certificate(CertIx(0)).expect("証明書の根の節が無い");
crates/benitoite/src/proof/search/mod.rs:495:            match tree.refutation(index).expect("反証の節が無い") {
crates/benitoite/src/proof/search/mod.rs:633:        let capacity = usize::try_from(count).expect("前提の数が usize に収まらない");
（終了状態 0）
```

## 依存の境界の確認

検査器が探索を読まないことと、探索が処理系の他の段を読まないことを、次の二つの `grep` で確かめた。どちらも 0 行（終了状態 1）である。

```text
$ cd crates/benitoite && grep -rnE 'proof::(search|arith|realize|decide)|super::super::(search|arith|realize)' src/proof/kernel
（出力なし。終了状態 1）

$ grep -rnE 'crate::(runtime|external|builtins|cli|typeck|ir|vm|bytecode|refinterp|pipeline|resolve|syntax|modules|diag|prelude)' crates/benitoite/src/proof/search
（出力なし。終了状態 1）
```

## 計画からのずれと申し送り

- **完了条件の外に足したテスト**: `false_todo_closes_the_branch` と `disjunction_right_branch_does_not_see_the_left_facts`。偽の待ちの遷移と、選言の右の枝へ移る前の枝の復帰を守る独立した契約であり、完了条件の四つを弱めない。行を減らしていない。
- **開いた枝の候補**: この段は算術を持たないので、`SearchResult::Open` の `Candidate` は空の鍵と `UnrealizedReason::UnconstrainedAtom` を返す。割当を作れない鍵を 0 で埋める形は書いていない。群 G の候補の割当（.34）と実現の確認（.35）が、この候補を枝の線形式の割当に置き換える。
- **`sorts` の引数**: 署名を変えないため `search` は `sorts` を受けるが読まない。前提と結論の sort の検査は判定の入口（.36）が行う。`let _ = sorts;` で未使用を明示している。
- **鍵の表**: この段の証明書は `consume`・`cases`・`closeLinear` だけなので、追加の鍵が無い。したがって鍵は前提の線形の鍵と結論の線形の鍵だけで作り、検査器の `Certificate.keys` と同じ並びになる。後の単位で `derive`・`split`・`builtin` の節を足すときは、証明書の追加の鍵を鍵の表へ含める必要がある。
- **`SearchResult::Stopped` の `Malformed`**: 証明書の節の番号の変換や木の規則の失敗など、探索の側の不変条件が破れたときは `Stopped(ProofStop::Malformed)` を返す。通常の入力では届かない。単位の完了条件の入力では `Malformed` を返していない。
- **検査器の受理の確認**: `<tmp>` の小さなクレートで三つの閉じた証明書が `check_certificate` に受理されることを確かめた。リポジトリのテストからは依存の境界を保つため検査器を呼んでいない。群 E の後の単位で、受理を表の行にする。
- **共通の指示の 9 の grep**: 指定の `git diff` は未追跡の新しいファイルを見ない。指定のコマンドの 0 行と、新しいファイルの 3 行（全てテスト）を分けて記録した。取りまとめが数え直すときは、`git diff` だけでなく新しいファイルも同じ条件で見る必要がある。
- **work の検査**: 取りまとめの補足により、`scripts/check.sh --level work` はこの単位では実行していない。局所の `cargo build`・`cargo clippy`・`cargo fmt` だけを実行した。
- **次の単位への引き継ぎ**: .28 は `arithmetic_contradiction_is_open_before_group_f` の期待を、テスト名 `arithmetic_contradiction_is_closed` の行へ移す。.36 は `ProofMeasures` の `input_nodes`・`generated_constraints`・`certificate_nodes`・`appended_facts`・`branches` を、探索の計上と検査器の計上で別々に扱う。上の `<tmp>` の出力の値は、この段の目安である。
- **signature の変更**: 署名の型の欄・構成子・関数の引数と戻り値は変えていない。変えたのは `proof/mod.rs` の一行と、新しい二つのファイルだけである。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 1,221 秒。群 D の処置その1（`3279ca432`）を基準に、別の作業木で行った。
- 点検: 探索は検査器を呼ばず、検査器と同じ遷移（consume・cases）で枝を進めて後置の順に節を作る。開いた枝は `Open` で止め、閉じたとしない。候補の鍵を 0 で埋めない。
- 完了条件の 4 件（長いテストは `--ignored` 7.58 秒と gc-stress 0.04 秒）を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base 3279ca43282427dd60f0bac274ca05343f98b33c --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 145.40 秒。lib は `1624 passed; 0 failed; 31 ignored`。
