# R20.23 証明書の検査器の入口 結果

## 基準

- 基準のコミット（B_WORK）: `f8e76dcfbad840d8b70a5e7b9b10dd9cf75474b5`
- 作業ブランチ: `m014/r20.23`
- 変えたファイル:
  - `crates/benitoite/src/proof/kernel/certificate.rs`（新規。`check_certificate`・`check_certificate_list` と非公開の補助）
  - `crates/benitoite/src/proof/kernel/mod.rs`（`mod certificate;` と `pub use certificate::{check_certificate, check_certificate_list};` の数行、および `#[cfg(test)] mod tests` の表のテスト）
- git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git diff` を使った。コミットと取り込みは取りまとめが行う。
- `<repo>` はこの作業ディレクトリを指す。
- 最終の SHA-256:
  - `certificate.rs` は `6fdc12325f70ed14eb3cf3c304d355655136b2ef140b2050ef5daf86cb7eb373`
  - `mod.rs` は `07de2f9fd3e001d529c7c70eb64ef22f31edb41ff02126a1a424a14b4e9f0530`
  - 変異の検査は `certificate.rs` を 23 通り書き換えるたびに元へ戻し、最後に上の SHA-256 と一致することを確かめた。

## 実装の概要

- `check_certificate_list` は Lean の `Certificate.check` の 7 場合（`use`・`leaf`・`substitute`・`consume`・`cases`・`discard`・`refute`）を、証明書の節の明示の積み重ね（`Vec<Task>`）で検査する。前提の列は先頭への追加を O(1) で行う参照の鎖にし、`consume` は `p::q::rest`、`cases` は左 `p::rest`・右 `q::rest`、`discard` は `rest` を子へ渡す。左の枝を先に調べる Lean の `&&` の順を保つ。
- `check_certificate` は Lean の `CertificateKernel.check`（`LogicCertificate.result` が使う入口）である。前提を `Pred.ofConjuncts` してから `Pred.conjuncts` で分ける処理を、各前提の `conjuncts` を左から並べる形で行う（`Pred.conjuncts (Pred.ofConjuncts ps) = ps.flatMap Pred.conjuncts`）。`check_certificate_list` は分解しない。
- `substitute` は Lean と同じ順に、`pred_eq goal (p.open u)`、`check_eq`、`rewrite_position`、子の `p.open t` を確かめる。`rewrite_position` の `Ok(false)` は `Malformation::RewritePosition` へ写す。`check_eq` の不合格は `EqProofRejected`、配列に無い等号の番号は `CrossReferenceOutOfRange` のまま通す（.22 の申し送り）。
- `refute` は現在の前提を `Pred.ofConjuncts (Φ.flatMap Pred.conjuncts)` へ組み直し、`Certificate.keys`（前提の鍵 ++ 結論の鍵 ++ 反証の鍵）を作り、`normalize keys (.and premise (.not goal)) false` の開始の節で `refute` を呼ぶ。反証の鍵は `refutation_keys` で反証の部分木だけから作る（Lean の `(Certificate.refute r).keys premise goal`。木全体の `certificate_keys` ではない）。NNF の配列は `.refute` の呼び出しごとに作り、外へ出さない。
- 計上は、証明書の節を一つ読むごとに `Operation::Node`、前提の鎖の節を一つ作るごとに `Operation::Element`、`use` の番号の走査を一つ進めるごとに `Operation::Node` を、その仕事の直前に数える。項と述語の比較・複製・`open`・正規化・反証は、それぞれの関数が自分の仕事を数える。計上の停止は `CheckFailure::Stopped` で返し、`ProofStop::Malformed` を停止の理由に入れない。
- 失敗の理由は `checker-cases.md` に合わせた。`use` の範囲外は `ReferenceOutOfRange`、`use` の述語の違いは `UsePredicateMismatch`、葉と置換の結論の違いは `GoalMismatch`、葉の raw の不合格は `LeafRejected`、`consume`・`cases`・`discard` の形は `WrongTodoShape`、根が無いときは `MissingRoot`、配列をまたぐ参照は `CrossReferenceOutOfRange`、正規化できないときは `NormalizeFailed`。

## 完了条件

### `proof::kernel::tests::entries_match_lean_replay_rows`

`R/ProofReplayExamples.lean` と `R/CertificateKernelExamples.lean` の linear・alteredLinear・measure・boolean を `CertificateKernel.check` の行として `check_certificate` に、substitute と legacySix を `Certificate.check` の行として `check_certificate_list` に通す。表は 32 行（下の一覧）。accountedStop・accountedSuccess は計上器を入力に取る `decide` の行なので、この表に置かず .36 へ送る。

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::tests::entries_match_lean_replay_rows

running 1 test
test proof::kernel::tests::entries_match_lean_replay_rows ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1647 filtered out; finished in 0.01s
```

### `proof::kernel::tests::public_entry_flattens_premises`

legacySix の前提 `[truth ∧ (truth ∨ truth)]` を `check_certificate_list` に渡すと受理され、`check_certificate` に渡すと前提が `[truth ∨ truth]` に分解されて先頭の `Consume` が `Or` に当たり `M(WrongTodoShape)` になる。分解の後の前提に合う証明書（先頭の `Consume` を外したもの）は `check_certificate` でも受理される。分解の後の列を直接 `check_certificate_list` に渡しても受理される。

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::tests::public_entry_flattens_premises

running 1 test
test proof::kernel::tests::public_entry_flattens_premises ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1647 filtered out; finished in 0.00s
```

### `proof::kernel::tests::steps_exhausted_is_not_malformed`

正しい証明書を上限 0 で走らせると `Stopped(StepsExhausted)` になり、`Malformed` にはならない。上限を使用数より 1 小さくしても同じ理由で止まる。逆に、規則に合わない証明書は上限が十分なら `Malformed(ReferenceOutOfRange)` になり、`Stopped` にならない。

```text
$ cargo test -p benitoite --lib -- --exact proof::kernel::tests::steps_exhausted_is_not_malformed

running 1 test
test proof::kernel::tests::steps_exhausted_is_not_malformed ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1647 filtered out; finished in 0.00s
```

### grep の条件

```text
$ cd crates/benitoite && grep -rnE 'proof::(search|arith|realize|decide)' src/proof/kernel
（出力なし。終了状態 1）
```

0 行である。

## 表の行の一覧（`entries_match_lean_replay_rows` の 32 行）

入口の欄は `kernel`（`check_certificate`。Lean の `CertificateKernel.check`）と `list`（`check_certificate_list`。Lean の `Certificate.check`）である。Lean の欄には、行ごとに比べる入口を書く。

| # | 行の名前 | 入口 | 確かめる受理・拒否 | Lean の出どころ（入口） |
|---:|---|---|---|---|
| 1 | `linear` | kernel | `twice` を受理 | `ProofReplayExamples.linear`（`CertificateKernel.check`） |
| 2 | `alteredLinear` | kernel | 係数を変えた `badTwice` を拒否（`ExpectedMismatch`） | `ProofReplayExamples.alteredLinear`（`CertificateKernel.check`） |
| 3 | `measure` | kernel | `negativeLength` を受理 | `ProofReplayExamples.measure`（`CertificateKernel.check`） |
| 4 | `boolean` | kernel | `booleanLeaf` を受理 | `ProofReplayExamples.boolean`（`CertificateKernel.check`） |
| 5 | `substitute` | list | `replacing` を受理 | `ProofReplayExamples.substitute`（`Certificate.check`） |
| 6 | `legacySix` | list | `legacySix.embed` を受理 | `ProofReplayExamples.legacySix`（`Certificate.check`） |
| 7 | `use_accepted` | list | 前提の位置を使う `Use(0)` を受理 | `Certificate.check` の `.use` |
| 8 | `use_out_of_range` | list | `Use(3)` を拒否（`ReferenceOutOfRange`） | `.use` の `Φ[i]?` が none |
| 9 | `use_mismatch` | list | 結論と違う前提を使う `Use(0)` を拒否（`UsePredicateMismatch`） | `.use` の `predEq` |
| 10 | `leaf_goal_mismatch` | list | 結論と違う葉を拒否（`GoalMismatch`） | `.leaf` の `predEq` |
| 11 | `leaf_raw_rejected` | kernel | 結論は同じで raw が通らない葉を拒否（`LeafRejected`） | `CertificateKernel.check .truth ….leaf = false`（`checkRaw`） |
| 12 | `substitute_goal_mismatch` | list | `p.open u` が結論と違う置換を拒否（`GoalMismatch`） | `.substitute` の `predEq goal (p.open u)` |
| 13 | `substitute_eq_rejected` | list | `le` を `hyp` で読む等号を拒否（`EqProofRejected`） | `checker-cases` 行 46、`EqProof.checkRaw` の `.hyp` |
| 14 | `substitute_rewrite_position` | list | 列の要素を整数の等号で書き換える置換を拒否（`RewritePosition`） | `checker-cases` 行 47、`RewritePosition` |
| 15 | `substitute_child_rejected` | list | 子の証明書が `p.open t` と合わない置換を拒否（`UsePredicateMismatch`） | `.substitute` の子 |
| 16 | `consume_order` | list | `And(And(p,q),r)` を `p`・`q`・`r` の順に分ける `Consume(Consume(Use(0)))` を受理 | `.consume` の `p::q::rest` |
| 17 | `consume_wrong_head` | list | `Or` の先頭を `Consume` して拒否（`WrongTodoShape`） | `.consume` の `_ => false` |
| 18 | `consume_child_rejected` | list | `Consume` の子が合わないと拒否（`UsePredicateMismatch`） | `.consume` の子 |
| 19 | `cases_branches` | list | 左に `p`、右に `q` を渡す `Cases` を受理（右は `And` を `Consume` して読む） | `.cases` の左右の枝 |
| 20 | `cases_wrong_head` | list | `And` の先頭を `Cases` して拒否（`WrongTodoShape`） | `.cases` の `_ => false` |
| 21 | `cases_right_rejected` | list | 左が閉じ、右が閉じない `Cases` を拒否（`UsePredicateMismatch`） | `.cases` の `left && right` |
| 22 | `discard_drops_head` | list | 先頭を落として子を読む `Discard` を受理 | `.discard` の `_::rest` |
| 23 | `discard_empty` | list | 空の列の `Discard` を拒否（`WrongTodoShape`） | `.discard` の `[] => false` |
| 24 | `discard_child_rejected` | list | `Discard` の子が合わないと拒否（`UsePredicateMismatch`） | `.discard` の子 |
| 25 | `kernel_legacySix_flattened` | kernel | legacySix を拒否（`WrongTodoShape`。前提が `[truth ∨ truth]` に分解される） | `checker-cases` 行 56（`CertificateKernel.check`） |
| 26 | `kernel_decomposed` | kernel | 分解の後の前提に合う証明書を受理 | `checker-cases` 行 57（`CertificateKernel.check`） |
| 27 | `kernel_flattens_conjunction` | kernel | 前提の連言を分解して `Use(0)` を受理 | `CertificateKernel.check` の `p.conjuncts` |
| 28 | `list_keeps_conjunction` | list | 前提の連言を分解せず `Use(0)` を拒否（`UsePredicateMismatch`） | `Certificate.check` の前提の列 |
| 29 | `missing_root_list` | list | 根の無い木を拒否（`MissingRoot`） | `checker-cases` 行 13 |
| 30 | `missing_root_kernel` | kernel | 根の無い木を拒否（`MissingRoot`） | `checker-cases` 行 13 |
| 31 | `refute_list_rebuilds_conjunction` | list | 前提を `And` のまま受け、`.refute` が連言を組み直して受理 | `LogicKernelExamples.combination`（`Certificate.check` の `.refute`、反証は `CertificateKernel.refute`） |
| 32 | `refute_rebuild_drops_truth` | list | `.refute` の組み直しが `truth` を落とし、矛盾する線形の事実で閉じることを受理 | `Conjunction.lean` の `Pred.conjuncts`（`Certificate.check` の `.refute`） |

7〜24・27〜32 行は、受理の条件を一つずつ落とすと落ちる対照である（下の変異の表）。31・32 行は `.refute` の連言の組み直しの対照である。`1`〜`6` 行が Lean の再生の行であり、`25`・`26` 行が二つの入口の違いの行である。

## 変異の検査

受理の条件を一つずつ外す 23 通りの変異で、表の行か `steps_exhausted_is_not_malformed` が落ちることを確かめた。各変異の後で `certificate.rs` を元へ戻し、SHA-256 が `6fdc12325f70ed14eb3cf3c304d355655136b2ef140b2050ef5daf86cb7eb373` に一致することを確かめた。落ちたテストは全て `cargo test -p benitoite --lib -- --exact <名前>` の `test result: FAILED` である。

| 変異 | 落ちたテスト |
|---|---|
| `use` の範囲外を受理にする | `entries_match_lean_replay_rows`（8 行） |
| `use` の述語の比較を外す | 同上（9 行） |
| `leaf` の結論の比較を外す | 同上（10 行） |
| `leaf` の raw の検査を外す | 同上（11 行） |
| `substitute` の `p.open u` の比較を外す | 同上（12 行） |
| `substitute` の `check_eq` を外す | 同上（13 行） |
| `substitute` の `rewrite_position` を外す | 同上（14 行） |
| `substitute` の子を調べない | 同上（15 行） |
| `consume` の先頭の形の検査を外す | 同上（17 行） |
| `consume` の `p::q` の順を入れ替える | 同上（16 行） |
| `consume` の子を調べない | 同上（18 行） |
| `cases` の先頭の形の検査を外す | 同上（20 行） |
| `cases` の右の枝に左の待ちを渡す | 同上（19 行） |
| `cases` の右の子を調べない | 同上（21 行） |
| `discard` の空の検査を外す | 同上（23 行） |
| `discard` で先頭を落とさない | 同上（22 行） |
| `discard` の子を調べない | 同上（24 行） |
| `refute` を呼ばない | 同上（2 行） |
| 反証の鍵を足さない | 同上（3 行） |
| 反証の組み直しで `truth` を落とさない | 同上（32 行） |
| `check_certificate` の分解を外す | 同上（25 行。27 行も同じ条件で落ちる） |
| 根の無い木を `CertIx(0)` として読む | 同上（29 行。30 行も同じ条件で落ちる） |
| `StepsExhausted` を `Malformed` に写す | `steps_exhausted_is_not_malformed` |

`.refute` の「正規化が `None` を返したら拒否する」腕は、`Certificate.keys` が同じ式の項から作られるので入口からは `None` に届かない（防御の腕）。この腕を外す変異を作れる表の行は無い。このことは下の「計画からのずれと申し送り」に書く。

## 単位の途中の検査

```text
$ cargo test -p benitoite --lib proof::kernel

running 12 tests
test proof::kernel::refute::tests::deep_certificate_is_checked_without_recursion ... ignored, long: consume を 1,000,000 段つないだ反証を再帰なしで検査する
test proof::kernel::branch::tests::enter_and_leave_restore_state ... ok
test proof::kernel::branch::tests::journal_entries_are_reserved_and_released ... ok
test proof::kernel::eq::tests::integer_equality_cannot_rewrite_list_element ... ok
test proof::kernel::eq::tests::integer_equality_cannot_rewrite_set_snapshot ... ok
test proof::kernel::tests::public_entry_flattens_premises ... ok
test proof::kernel::eq::tests::eq_proof_matches_lean_examples ... ok
test proof::kernel::refute::tests::extra_facts_cost_does_not_grow_with_branches ... ok
test proof::kernel::tests::steps_exhausted_is_not_malformed ... ok
test proof::kernel::tests::entries_match_lean_replay_rows ... ok
test proof::kernel::refute::tests::rules_match_lean_examples ... ok
test proof::kernel::eq::tests::rewrite_position_counts_each_position ... ok

test result: ok. 11 passed; 0 failed; 1 ignored; 0 measured; 1636 filtered out; finished in 0.03s
```

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
   Compiling benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 23.33s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Checking benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.76s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

20 分を超えたコマンドは無い。`scripts/check.sh --level work` は取りまとめが行うので、この単位では実行していない。

## test-audit の作成時の関門の四つの問い

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `entries_match_lean_replay_rows` は、二つの入口の受理・拒否が Lean の `Certificate.check` と `CertificateKernel.check` の例と一致することを守る。7 場合のそれぞれについて、`use` の範囲と述語、葉の結論と raw、置換の四条件、連言の順と形、選言の左右の枝、破棄の空と子、反証の鍵と正規化を、受理の行と対照の行で確かめる。
   - `public_entry_flattens_premises` は、`check_certificate` が前提を `conjuncts` で分解し、`check_certificate_list` が分解しないという入口の契約を守る。legacySix の受理・`WrongTodoShape`・分解の後の証明書の受理を同時に確かめる。
   - `steps_exhausted_is_not_malformed` は、計上の停止が `Stopped(StepsExhausted)` であり、`Malformed` と混ざらないことを守る。
2. **どんな現実的な退行があれば、そのテストは失敗するか。**
   - 受理の条件を一つ外す退行（範囲の検査、述語の比較、葉の raw、等号、書き換えの位置、子の検査、連言の順、選言の枝、破棄、反証の鍵、入口の分解、根の検査）は、上の変異の表のそれぞれの行で落ちる。
   - `StepsExhausted` を `Malformed` に写す退行は `steps_exhausted_is_not_malformed` で落ちる。逆に `Malformed` を `Stopped` に写す退行も、表の拒否の行（`Expected::Malformed(..)`）で落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   - この単位の前に検査器の入口が無かった。`proof::kernel::refute::tests` は反証の九規則を、`proof::kernel::eq::tests` は等号と位置を、`proof::keys::tests` は連言の分解と鍵の列を、`proof::certificate::tests` は木の規則を確かめる。どれも 7 場合の入口と、二つの入口の分解の違いを確かめない。
   - 一つの契約には主となるテストを一つ置いた。7 場合の受理・拒否は `entries_match_lean_replay_rows`、二つの入口の違いは `public_entry_flattens_premises`、停止の区別は `steps_exhausted_is_not_malformed` に置いた。下位の関数（`check_eq`・`rewrite_position`・`refute`・`check_raw`）の契約は、それぞれの既存のテストが主であり、この単位では重ねて置いていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   - 要しない。テストは公開の `check_certificate`・`check_certificate_list`・`CertificateTree::from_parts`・証明書の構成子と、既存の `with_meter` だけを呼ぶ。テストのためだけのフラグ・ラッパー・注入の引数・公開の範囲は足していない。前提の鎖と結論の配列は非公開の補助であり、テストから直接は触らない。

## 共通の指示の 9 の grep

新規の `certificate.rs` は未追跡なので `git diff <B_WORK>` には入らない。まず指示のコマンドをそのまま実行した結果を写し、次に同じ正規表現を二つの変更ファイルへ当てた結果を写す。

```text
$ git diff f8e76dcfbad840d8b70a5e7b9b10dd9cf75474b5 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+        result.expect("木の構築が止まった").expect("木の規則")
+            predicate: boolean_apart.clone(),
+            predicate: compare_goal.clone(),
+            predicate: Box::new(source.clone()),
+                premises: vec![premise.clone()],
+                goal: goal.clone(),
+                refutations: twice_refutations.clone(),
+                premises: legacy_premises.clone(),
+                certificates: legacy_certificates.clone(),
+                certificates: vec![CertificateNode::Use(1), le_substitute.clone()],
+                certificates: vec![CertificateNode::Use(1), le_substitute.clone()],
+                premises: legacy_premises.clone(),
（終了状態 0）
```

```text
$ grep -nE '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))' crates/benitoite/src/proof/kernel/certificate.rs crates/benitoite/src/proof/kernel/mod.rs
crates/benitoite/src/proof/kernel/mod.rs:116:        result.expect("木の構築が止まった").expect("木の規則")
crates/benitoite/src/proof/kernel/mod.rs:248:            predicate: boolean_apart.clone(),
crates/benitoite/src/proof/kernel/mod.rs:256:            predicate: compare_goal.clone(),
crates/benitoite/src/proof/kernel/mod.rs:266:            predicate: Box::new(source.clone()),
crates/benitoite/src/proof/kernel/mod.rs:353:                premises: vec![premise.clone()],
crates/benitoite/src/proof/kernel/mod.rs:354:                goal: goal.clone(),
crates/benitoite/src/proof/kernel/mod.rs:355:                refutations: twice_refutations.clone(),
crates/benitoite/src/proof/kernel/mod.rs:413:                premises: legacy_premises.clone(),
crates/benitoite/src/proof/kernel/mod.rs:416:                certificates: legacy_certificates.clone(),
crates/benitoite/src/proof/kernel/mod.rs:494:                certificates: vec![CertificateNode::Use(1), le_substitute.clone()],
crates/benitoite/src/proof/kernel/mod.rs:506:                certificates: vec![CertificateNode::Use(1), le_substitute.clone()],
crates/benitoite/src/proof/kernel/mod.rs:674:                premises: legacy_premises.clone(),
（終了状態 0）
```

12 行はすべて `mod.rs` の `#[cfg(test)] mod tests`（14 行目から）の中である。テストのモジュールの外の行は無い。`expect` は木の構築の失敗を panic で表すため、`clone` は表の行の入力を組み立てるためのものである。`certificate.rs` には 0 行である。

## 計画からのずれと申し送り

- テストは完了条件の完全名（`proof::kernel::tests::…`）に合わせて `kernel/mod.rs` の `#[cfg(test)] mod tests` に置いた。実装は `kernel/certificate.rs` に置き、`kernel/mod.rs` から `pub use` する。どちらも単位の「触るファイル」の範囲である。
- `.refute` の鍵は `refutation_keys` で反証の部分木だけから作った。Lean の入れ子の `.refute` は `(Certificate.refute r).keys premise goal` を読むので、木全体の `certificate_keys` を使うと外側の `Substitute` などの追加の鍵が混ざり、Lean より多くを受理しうる。`certificate_keys` はこの単位では呼んでいない。
- `.refute` の「正規化が `None` を返したら拒否する」腕は、`Certificate.keys` が同じ式（前提の鍵・結論の鍵・反証の鍵）から作られ、式の原子の項が必ず鍵に入るので、入口からは `None` に届かない。防御の腕として残し、変異で落とせる表の行は置いていない。受理を広げる腕ではない。
- `substitute` の `check_eq` は署名が `&[Pred]` なので、現在の前提の列を `proof::term::clone_pred` で写して渡す。写しは節ごとに数える。前提の鎖の節の生成（`Operation::Element`）と `use` の番号の走査（`Operation::Node`）は Lean の検査器自身は数えない仕事だが、Rust の計上器の契約として数えた。上限を尽くさない限り受理・拒否は Lean と同じである。
- `.refute` の NNF の配列は呼び出しごとに作り、外へ出さない。.21 の申し送りの「開始の節が `refute` の入口の長さへ戻されない」は、同じ配列を呼ぶ側が使い回す場合の話であり、この入口は配列を公開しないので当たらない。
- 単位の完了条件が「accountedStop・accountedSuccess は .36 の `decide` の行へ送る」と定めるので、この単位の表には置いていない。.36 で `decide` の計上の行として確かめること。
- 長いテスト（`#[ignore = "long: ..."]`）は単位が指定していないので作っていない。表のテストは 32 行で 0.01 秒、停止のテストも 0.00 秒である。
- 次への申し送り: R20.24 の `proof::kernel::tests::rejects_malformed_certificates` は `checker-cases.md` の 61 行をこの入口で通す。この単位の実装は行 13〜15・45〜51・55〜57 の期待（`MissingRoot`・`ReferenceOutOfRange`・`UsePredicateMismatch`・受理・`EqProofRejected`・`RewritePosition`・`GoalMismatch`・`WrongTodoShape`・停止）に合わせてある。行 1〜12 は `CertificateTree::from_parts` の木の規則であり、この入口は木の規則を再検査しない（`from_parts`・`set_root` が検査する）。
- 取りまとめへの確認: 完了条件の三つのテストと grep、build・clippy・fmt は上のとおり実行した。`scripts/check.sh --level work` は実行していない。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 2,734 秒。
- 点検: 二つの入口（`check_certificate_list` = Lean の `Certificate.check`、`check_certificate` = `CertificateKernel.check`）を置き、入れ子の `refute` の鍵は反証の部分木から作る（Lean の `(Certificate.refute r).keys premise goal`。木全体の鍵を使うと Lean より多くを受理しうる点を担当が避けた）。根は `set_root`・`from_parts` でしか決まらず、それらが木の規則を検査するので、入口は根の無い木を `MissingRoot` で断る。`proof::kernel` から探索のモジュールを読む行は 0。
- 完了条件の 3 件と grep（0 行）を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base f8e76dcfbad840d8b70a5e7b9b10dd9cf75474b5 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 110.55 秒。lib は `1618 passed; 0 failed; 30 ignored`。
