# R10b.05 判定の接続と仮の符号 — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.05`、基準 B_WORK は
`6b16e10e577580c53157fa3baab466d0a8189fee`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git log`・`git show`・`git diff`・`git grep` は読むだけに
使った。

## 1. 読んだもの

- `r10b/detail.md` 第2.1節・第2.2節・第4.0節・第5節・第7節、`r10b/units.md` の冒頭と
  R10b.05 の節、`r10b/signatures.md` 第2節・第3節・第5節・第6節・第7節・第13節・第15節・
  第16節。
- `r20/signatures.md` 第18節・第19節、`r20/detail.md` 第6.1節・第6.2節。
- `src/typeck/context.rs` の `finish_refine_obligations`・`value_context_chain`、
  `src/typeck/refine_query.rs` の `leaf_query`・`site_query`・`value_query`・
  `function_limit`、`src/typeck/refine_value.rs`、`src/proof/query.rs` の
  `QueryError`・`StepLimit`、`src/proof/outcome.rs` の `Decision`・`ProofOutcome`、
  `src/proof/decide.rs` の入口、`src/typeck/generate.rs` の `add_refine_obligation_value`、
  `src/typeck/calls.rs` の `argument_flow`・`bind_parameter`・`bind_result`。
- `S/CheckSubtyping.lean` の `classify`・`LogicCertificate.check`、
  `S/CheckEntrypoints.lean` の `proofFailure`、`S/CheckInfer.lean` の `coerceExpr`。
- `r10b/r10b.03/results.md`、`r10b/sweep/README.md`・`expected.tsv`、`r10b/sweep/run.sh`。
- AGENTS.md「実装の規約」「テストの運用」、スキル `test-audit`。

## 2. 変えたファイル

`git diff --numstat 6b16e10e577580c53157fa3baab466d0a8189fee -- crates/benitoite/src
crates/benitoite/testdata docs/…/r10b/sweep` の出力である。

```text
4	0	crates/benitoite/src/diag/codes.rs
119	15	crates/benitoite/src/typeck/context.rs
2	0	crates/benitoite/src/typeck/mod.rs
273	2	crates/benitoite/src/typeck/refine_check.rs
12	10	crates/benitoite/src/typeck/tests.rs
295	0	crates/benitoite/src/typeck/tests/refine_check.rs
1	1	crates/benitoite/src/typeck/tests/refine_query.rs
73	30	crates/benitoite/src/typeck/tests/refinement.rs
1	1	crates/benitoite/testdata/types/refinement-pending-obligation.diag.json
25	25	docs/…/r10b/sweep/expected.tsv
```

| ファイル | 変えたこと |
|---|---|
| `src/diag/codes.rs` | E0474「the refinement condition is not satisfied」と E0475「the refinement condition could not be decided within the proof steps」を足した（signatures.md 第13節）。 |
| `src/typeck/refine_check.rs` | `RefineVerdict`・`RefineResult`・`check_outcome` を実装した。`leaf_verdict`（葉の判定の写し）と `classify_leaf`、`failure_verdict`、`ArgSlot` の参照の走査を足した。`decompose` は .07 のまま足していない。 |
| `src/typeck/mod.rs` | `TypeckOutput.refine_results: Vec<refine_check::RefineResult>` を足した。 |
| `src/typeck/context.rs` | `finish_refine_obligations` を判定へつないだ。`function_limit` で上限を作り、義務ごとに `check_outcome` を呼び、`refine_results` を `refine_obligations` と同じ番号で積む。E0474・E0475 は `reason.span` に義務ごとに一つ、E0473 は定義の位置に一つだけ出す。 |
| `src/typeck/tests/refine_check.rs` | 完了条件の八つの試験を足した。 |
| `src/typeck/tests.rs` | `new_forms_stop_type_checking_with_an_internal_error` を `new_forms_stop_type_checking_with_a_diagnostic` に改め、E0473 の行を E0474 にした。 |
| `src/typeck/tests/refinement.rs` | E0473 を期待していた試験のうち、この単位で結果が変わるものを Lean の規則で直した（第7節）。`sweep_counterexamples_are_rejected` を `sweep_counterexamples_use_lean_decisions` に改め、行ごとの判定を Lean で決めた。 |
| `src/typeck/tests/refine_query.rs` | `typeck_outcome_becomes_query` の期待を E0474 にした。 |
| `crates/benitoite/testdata/types/refinement-pending-obligation.diag.json` | `bind y: Integer{v \| 0 < v} <- x` は E0473 ではなく E0474（`reason.span` は RHS の `x`）になった。 |
| `r10b/sweep/expected.tsv` | `now` の 14 行と `moves_at`・`reason` の 11 行を直した（第9節）。 |

署名（引数・戻り値・欄・構成子）は signatures.md 第7節のとおりで、変えていない。
`check_outcome` の `variances` は .05 では使わないので `_variances` にした（.13 で
`data_variances` を渡す）。非公開の補助として `classify_leaf`・`failure_verdict`・
`references_missing_arg_slot`・`collect_ty_arg_slots`・`collect_pred_arg_slots`・
`collect_term_arg_slots`・`push_slot_terms` を足した。

## 3. 実装した形

- `check_outcome` は signatures.md 第7節の二つの経路を写す。
  - (1) 値の項の経路: `outcome.value` が `Some` で `to` の頂上が篩型 `{b | q}` で、
    `from` と `b` が構造の等号で等しいときだけ `value_query` を判定する。基の型への
    適合の葉は .05 ではこの等号そのものであり、問い合わせを作らない。`Proved` で
    なければ (2) を試す。
  - (2) 型の経路: `leaf_query` の `Leaf` だけを判定する。`NoRefinement` と
    `NeedsDecomposition` は経路なしである。
  - 経路 (2) の葉が判定されたときは、経路 (1) が `NotProved` でも (2) の
    `NotProved` を返す。どちらの経路も無い義務は `PendingDecomposition` を返す。
  - 値の項の問い合わせを作れないとき（`QueryError::OpenContext` と、変数の sort を
    引けない `IllSorted(UnboundVar)`）は、経路 (2) へ進まず `PendingDecomposition` に
    する。文脈を写せていない値を処理系の不具合（終了状態 3）にすると、名前付きの
    引数の並べ替えが終了状態 3 になるためである（第10節のずれ 1）。
  - `ArgSlot` の参照が義務の文脈の `Arg` の節に無い義務は、問い合わせを作る前に
    `PendingDecomposition` にする（原因 (b)。R10a の申し送り N-5）。
  - `Proved` だけを `Accepted` にし、`Refuted`・`Unproved`・`Unknown`・`Rejected` は
    `NotProved` にする（`leaf_verdict`）。`Accepted` はその義務の全ての葉が `Proved` の
    ときだけ作る。
- `finish_refine_obligations` は次のように判定を診断へ写す。
  - 上限は `refine_query::function_limit(&proof_steps, def, StepLimit::default_limit())`。
    `@proofSteps(n)` があればその値と元位置を使う。0 は構文解析が断るが、来たら
    処理系の不具合にする。
  - 選別（行き先に篩が無い義務を除く）は .13 まで今のままにした。
  - `Refuted`・`Unproved` は E0474、`Unknown`（steps の超過と係数の表現外）は E0475 を
    `reason.span` に一つずつ出す。反例・理由・使用数の文は付けない（R60）。
  - `Rejected`・`QueryFailed`・`Mismatch` は処理系の不具合（符号の無い `Internal`）に
    する。`Mismatch` は .05 では `decompose` が無いので作られないが、受理にも
    E0401 / E0402 にも写さずに止める腕を置いた。
  - `PendingDecomposition` は定義の位置に E0473 を一つだけ出す（義務ごとに同じ位置へ
    重ねない）。.14 でこの構成子と発行を無くす。
  - `refine_results` は `refine_obligations` の全体の中の番号（本体ごとの先頭を足した
    番号）で、全ての義務に一つずつ積む。複数の本体を続けて型検査しても番号が揃う。
- 空の `BindingMap` を `check_outcome` の `variances` に渡した。

## 4. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力の行をそのまま写す。

```text
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::annotation_with_matching_refinement_is_accepted
test typeck::tests::refine_check::annotation_with_matching_refinement_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1805 filtered out; finished in 0.07s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::literal_satisfying_refinement_is_accepted
test typeck::tests::refine_check::literal_satisfying_refinement_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1805 filtered out; finished in 0.07s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::literal_violating_refinement_is_e0474
test typeck::tests::refine_check::literal_violating_refinement_is_e0474 ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1805 filtered out; finished in 0.07s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::value_route_needs_base_fit
test typeck::tests::refine_check::value_route_needs_base_fit ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1805 filtered out; finished in 0.07s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::steps_exhausted_is_e0475
test typeck::tests::refine_check::steps_exhausted_is_e0475 ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1805 filtered out; finished in 0.07s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::only_proved_accepts
test typeck::tests::refine_check::only_proved_accepts ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1805 filtered out; finished in 0.00s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::results_align_with_obligations
test typeck::tests::refine_check::results_align_with_obligations ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1805 filtered out; finished in 0.07s
=== cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::named_reordered_slot_obligation_stays_pending
test typeck::tests::refine_check::named_reordered_slot_obligation_stays_pending ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1805 filtered out; finished in 0.07s
```

各項目の意味は次のとおりである。

| 完了条件 | 試験が写す Lean の規則 |
|---|---|
| `annotation_with_matching_refinement_is_accepted` | `coerceExpr` の `E_Sub` と `E_Refine`、`Ty.LeQ.refine` |
| `literal_satisfying_refinement_is_accepted` | `E_Refine` の `p.open t`（`0 < 3`） |
| `literal_violating_refinement_is_e0474` | `classify` が `.proved` にしない（`0 < 0`） |
| `value_route_needs_base_fit` | `E_Refine` の子の `E_Sub`（`Integer ≤ Integer{v \| 0 < v}`） |
| `steps_exhausted_is_e0475` | `classify` の `.unknown (.some .stepsExhausted)` |
| `only_proved_accepts` | `classify`・`Decision.isProved`・`LogicCertificate.check` |
| `results_align_with_obligations` | `refine_results` の対応と E0473 の有無（未接続の状態） |
| `named_reordered_slot_obligation_stays_pending` | `ArgSlot` の文脈不足（N-5）を拒否にする |

`only_proved_accepts` は `leaf_verdict` に `CertificateTree::new()` を含む五つの
`Decision` を渡す表であり、`Accepted` が `Proved` の行だけであること、他の四つが
`NotProved` であることを確かめる。

## 5. 途中の検査

```text
=== cargo test -p benitoite --lib typeck::tests::refine_check
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1797 filtered out; finished in 0.11s
=== cargo test -p benitoite --test golden
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 65.48s
```

あわせて lib の全件を実行し、`test result: ok. 1774 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 88.05s` を得た（変更した既存の試験を含む）。

## 6. 局所の検査

```text
=== cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.83s
=== cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.03s
=== cargo fmt --all -- --check
（差なし。終了 0）
```

## 7. E0473 を期待する既存の試験の旧と新の期待

旧と新の期待は、処理系の出力ではなく Lean の `coerceExpr` の `E_Refine`（値の項）、
`Ty.LeQ.refine`・`Ty.LeQ.introduce`（型の経路）、`classify`（結果の分類）を読んで
決めた。すべて拒否のままである（受理に移ったのは sweep の一行だけ。第9節）。

| 試験 | 入力の要点 | 旧 | 新 | 根拠 |
|---|---|---|---|---|
| `typeck::tests::new_forms_stop_type_checking_with_a_diagnostic`（旧名 `…_with_an_internal_error`） | `bind y: Integer{v \| 0 < v} <- x`（`x: Integer`） | E0473 | E0474 | `0 < x` は値の項の葉で証明できない |
| 同上 | `f(5)`（`f` の引数は `Integer{v \| 0 < v}`） | E0473 | E0474 | 引数は新しい変数へ束縛され、`0 < 5` の値の関係は .15 まで無い。型の経路の `0 < self` も証明できない |
| `typeck::tests::refine_query::typeck_outcome_becomes_query` | `return x`（結果 `Integer{v \| 0 < v}`、`x: Integer`） | E0473 | E0474 | `0 < x` は証明できない |
| `typeck::tests::refinement::dependent_refinement_comparison_is_not_structural`（前の二つの入力） | `f(n: 0, x: x)`、`f(n: n, value: value)` | E0473 | E0474 | `x < 0`・`r < n` は `ArgSlot` の値の関係が無いので証明できない |
| `typeck::tests::refinement::call_argument_with_refinement_adds_obligation` | `f(5)` | E0473 | E0474 | 同上 |
| `typeck::tests::refinement::refine_outcomes_contain_no_type_variables` | `bind y: Integer{v \| 0 < v} <- x` | E0473 | E0474 | 同上 |
| `typeck::tests::refinement::undecided_obligation_is_rejected_with_pending_code` | 入れ子の `List[Integer{v \| 0 < v}]` と、並べ替えた名前付き引数の二つの入力へ変えた | E0473 | E0473（入力だけ変更） | 前者は構造の分解（原因 (a)）、後者は `ArgSlot` の文脈不足（原因 (b)）で、どちらも未接続である |
| `typeck::tests::refinement::refine_obligation_context_records_evaluated_args` | `f(n: n, x: x)` | E0473 | E0474 | `x < n` は `ArgSlot` の値の関係が無いので証明できない |
| `typeck::tests::refinement::body_annotation_uses_local_value_ids` | `bind y: Integer{v \| v < x} <- 0` | E0473 | E0474 | `0 < x` は証明できない |
| `typeck::tests::refinement::refine_obligations_record_reasons_and_contexts` | 四行（bind・return・位置の引数・名前付き） | E0473（全行） | E0474・E0474・E0474・E0473 | 前三行は値の項の葉が偽、名前付きは `ArgSlot` の文脈不足 |
| `typeck::tests::refinement::body_parameter_types_refer_to_local_parameters` | `bind y: Integer{v \| 0 < v} <- 0` | E0473 | E0474 | `0 < 0` は偽 |
| `typeck::tests::refinement::body_result_type_refers_to_local_parameters` | `return x`（結果 `Integer{v \| v < n}`） | E0473 | E0474 | `x < n` は証明できない |
| `typeck::tests::refinement::lambda_parameter_types_refer_to_local_parameters` | `bind y: Integer{v \| 0 < v} <- 0` | E0473 | E0474 | `0 < 0` は偽 |
| `typeck::tests::refinement::refine_obligation_context_excludes_match_arm_bindings` | `bind y: Integer{v \| 0 < v} <- n` | E0473 | E0474 | `0 < n` は証明できない |
| `typeck::tests::refinement::arithmetic_pipe_and_resume_make_refine_obligations` | `(-x) \|> need`・`(x - x) \|> need`・`resume(-x)` | E0473 | E0474 | 行き先の `0 < self` は証明できない |
| `typeck::tests::refinement::sweep_counterexamples_use_lean_decisions`（旧名 `sweep_counterexamples_are_rejected`） | 24 行 | E0473（全行） | 22 行 E0473・1 行 E0474・1 行受理 | 入れ子は E0473、`n < v` の反例は E0474、`x <= x` は受理 |
| `crates/benitoite/testdata/types/refinement-pending-obligation.diag.json` | `bind y: … <- x`（`x: Integer`） | E0473（定義の位置） | E0474（RHS の `x`） | 値の項の葉が偽 |

`sweep_counterexamples_use_lean_decisions` の 24 行のうち、E0474 に変えた行は
「body annotation reads sorted local」（`bind y: Integer{v | n < v} <- n`。`n < n` は偽）、
受理に変えた行は「lambda result reads parameter」（`lambda(x: Integer) -> Integer{v | x <= v}
return x`。`x <= x` は真）である。

## 8. test-audit の作成時の関門の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   八つの試験は、型検査の公開の出力（`TypeckOutput.refine_results` と診断）で観察できる
   次の契約を守る。値の項の経路は、基の型への適合が構造の等号で確定する場合だけ
   `value_query` の葉を使い、`3` は受理し `0` は E0474 にする。E0475 は
   `@proofSteps(1)` の打ち切りを表す。`Accepted` は全ての葉が `Proved` のときだけ作る。
   `refine_results` は義務と同じ番号で一つずつ並び、`PendingDecomposition` の有無は
   E0473 の有無と一致する。名前付きの引数の並べ替えは未接続（E0473）であり、処理系の
   不具合にしない。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   `Unknown`・`Refuted`・`Rejected` を受理に使う。値の項の経路で基の型への適合を
   省く（`value_route_needs_base_fit` が落ちる）。`@proofSteps` を判定へ渡さない
   （`steps_exhausted_is_e0475` が落ちる）。`refine_results` を積まない、番号を本体ごとに
   0 から振り直す、`PendingDecomposition` と E0473 の対応を崩す
   （`results_align_with_obligations`）。`ArgSlot` の文脈不足を `QueryFailed` にする
   （`named_reordered_slot_obligation_stays_pending` が内部の誤りで落ちる）。値の項の
   経路の対象を `from` が基の型と等しい場合に限らない（`literal_violating…` が受理に
   なる）。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   既存の型検査の試験は、篩の義務が残る入力に対して仮の E0473 だけを期待しており、
   `refine_results` を読んでいなかった。`proof::outcome` の試験は `Decision.is_proved` と
   報告を確かめるが、`RefineVerdict` への写しや E0474・E0475 の診断は確かめていない。
   また、`@proofSteps` を型検査の義務の判定へ渡す経路と、義務ごとの結果の対応を確かめる
   試験は無かった。今回の試験は型検査の入口（`check_files`）と葉の分類の境界
   （`leaf_verdict`）に置いた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、
   注入のための引数）を要するか。**
   公開の API・フラグ・注入の引数は足していない。`leaf_verdict` は本番の
   `classify_leaf` が使う写しであり、試験のために作った関数ではない。公開の範囲は
   変えず、兄弟の試験モジュールから読めるように可視性を `pub(super)` にしただけである。
   `StepLimit` と `ProofOutcome` は既に公開されている。試験の入力は既存の
   `test_support::check_files` を使う。

## 9. r10b/sweep の `now` の更新と外れ 0

`bash 改造/r10b/sweep/run.sh target/debug/benitoite`（`now` の列。実行ファイルは
`<repo>/target/debug/benitoite`）の出力は `column=now`・`misses=0` である。終了状態 3 の
行は `cases/c09_record_field.bnt` の 1 件だけで、B_WORK と同じである。

### 9.1 `now`・`now_diagnostic` を直した行（14 行）

| 件 | 旧 | 新 | Lean の根拠 |
|---|---|---|---|
| `b02_trait_zero_top` | reject E0473 | reject E0474 | `Zero.zero()` の結果は `Integer` で、`0 < v` を満たさない |
| `c03_lambda_local` | reject E0473 | reject E0474 | 引数のリテラル `0` は `0 < 0` を満たさない |
| `c04_op_arg` | reject E0473 | reject E0474 | 操作の引数の `0` は満たさない |
| `c04b_op_pipe` | reject E0473 | reject E0474 | パイプで渡す `0` は満たさない |
| `c05_partial` | reject E0473 | reject E0474 | 部分適用の穴の型に `0` は適合しない |
| `c06_pipe_partial` | reject E0473 | reject E0474 | 同上 |
| `c06b_pipe_call` | reject E0473 | reject E0474 | パイプで渡す `0` は満たさない |
| `c07_trait_method_param` | reject E0473 | reject E0474 | メソッドの引数の `0` は満たさない |
| `g05_neg_resume_top` | reject E0473 | reject E0474 | `resume` の値 `-x` は正でない |
| `h01_range_call_lit` | reject E0473 | reject E0474 | 引数の `0` は満たさない |
| `h04_range_pipe` | reject E0473 | reject E0474 | パイプの `0` は満たさない |
| `h05_range_partial` | reject E0473 | reject E0474 | 部分適用の穴の `0` は満たさない |
| `t00_ident` | reject E0473 | accept `-` | `return x` の `0 < x` は文脈の事実から出る |
| `ext/j03_external_refined_param` | reject E0473 | reject E0474 | 引数の `-5` は `0 < v` を満たさない |

### 9.2 `moves_at`・`reason` を直した行（11 行）

`.05` で先頭の符号が変わらなかった行である。等しい型の入れ子の引数の義務が .05 では
E0473（未接続）として定義の位置に先に出るため、値の項の E0474 は先頭にならない。
.13 の構造の分解でその義務が受理されてから、値の項の E0474 か受理が先頭になる。

| 件 | 新しい `moves_at` | 理由に足したこと |
|---|---|---|
| `a08_ref_set` | `.13:reject E0474` | 参照の引数の入れ子の義務（等しい型）が .05 では E0473 として先に出る |
| `a09_ref_set_lit` | `.13:reject E0474` | 同上 |
| `a10_ref_set_ok` | `.13:accept` | 同じ理由で、両方の引数の義務が .13 で受理される |
| `b04_trait_neg_ref` | `.13:reject 未定` | 同じ理由。E0474 と E0705 のどちらが先頭かは Lean で決まらない |
| `c01_unwrapor` | `.13:reject E0474` | 参照の引数の入れ子の義務が先に出る |
| `c08_record_update` | `.13:reject E0474` | `Box[Integer{v \| 0 < v}]` の入れ子の義務（等しい型）が先に出る |
| `c08b_record_update_ref` | `.13:reject E0474` | 同上 |
| `e06_map_set` | `.13:reject E0474` | `m` の `Map` の入れ子の義務が先に出る |
| `f01_builder_lit` | `.13:reject E0474` | `ListBuilder` の入れ子の義務が先に出る |
| `f02_builder_neg` | `.13:reject E0474` | 同上 |
| `g04_neg_top_generic_pick` | `.13:reject E0474` | 参照の引数の入れ子の義務が先に出る |

`final`・`final_diagnostic` の列は変えていない。`now` が `accept` になった `t00` 以外は、
拒否のままである。

## 10. 終了状態 3 の件数

- `r10b/sweep` の `now` の終了状態 3 は `cases/c09_record_field.bnt` の 1 件で、B_WORK と
  同じである（`internal-listed` の行も 1 件）。
- `crates/benitoite/testdata/` のゴールデンは、`kind` が `internal` の診断も `.exit` が 3 の
  ファイルも 0 件であり、B_WORK と同じである。この単位で変えたゴールデンは
  `refinement-pending-obligation.diag.json` の 1 ファイルだけで、`.exit` は 2 のまま
  である。golden の全件が通るので、実際の終了状態も期待と一致している。

## 11. 共通の指示の 9 の grep の行

`git diff 6b16e10e577580c53157fa3baab466d0a8189fee -- crates/benitoite/src` に対する
`grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'`
の出力は無い（該当なし）。試験のモジュールの外に理由を書く行は無い。

`grep -rn 'E0473' crates/benitoite/src/typeck/context.rs` の出力は次の一行だけである。

```text
crates/benitoite/src/typeck/context.rs:991:                            crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0473);
```

これは `RefineVerdict::PendingDecomposition` の腕の中にあり、定義ごとに一度だけ出る。

## 12. 計画からのずれと申し送り

1. **未接続の問い合わせの扱い（受理を広げない側のずれ）。** `check_outcome` は、
   `QueryError::OpenContext` と `IllSorted(UnboundVar)` を `PendingDecomposition` に
   した。signatures.md 第7節は問い合わせの失敗を `QueryFailed`（処理系の不具合）と
   するが、この二つは文脈を写せていないだけの未接続であり、名前付きの引数の並べ替えや
   関数型の外側の値の参照を終了状態 3 にしてしまう。受理には使わず拒否（E0473）に
   するので、受理の範囲は Lean より狭い側にだけ動く。`dependent_function_argument_does_not_capture_outer_value`
   がこの扱いを確かめている。.13・.14 で文脈を写せるようになったら、この分岐を
   無くして `QueryFailed` に戻す。
2. **値の項の問い合わせを作れないときに経路 (2) へ進まない。** signatures.md 第7節は
   「`Proved` でなければ (2) を試す」とするが、値の項の問い合わせの作成が失敗した
   場合は経路 (2) へ進まず `QueryFailed` か `PendingDecomposition` を返す。受理を
   広げないための判断である。
3. **E0473 は定義ごとに一つ。** signatures.md 第7節の「定義の位置（今と同じ）」と
   B_WORK の振る舞いに合わせ、義務ごとではなく定義ごとに一度だけ出した。E0474・E0475
   は義務ごとに `reason.span` に出す。
4. **`Mismatch` は .05 では作られない。** `decompose` を .07 まで足さないためである。
   `check_outcome` は `RefineVerdict::Mismatch` を返しうる型だけを持ち、`context.rs` は
   それを処理系の不具合にする。.13 で `Mismatch` を E0401 / E0402 と重ねない処理を
   足す。
5. **反例の台本の予測のずれ。** `moves_at` が `.05` の 25 行のうち 11 行は、先頭の
   符号が .05 では変わらなかった（第9.2節）。等しい型の入れ子の義務が先に E0473 と
   なるためで、`moves_at` を .13 に直し、`reason` にその理由を足した。14 行は
   `now` を実測（E0474 と受理）に直した。`final` は変えていない。
6. **申し送り（.13）。** `finish_refine_obligations` の `check_outcome` に
   `data_variances` を渡し、`PendingDecomposition` の原因 (a)（構造の分解）を
   `decompose` で置き換える。値の項の経路の基の型への適合も `decompose(from, b)` に
   する。`Mismatch` を既存の E0401 / E0402 と重ねない扱いを足す。
7. **申し送り（.14）。** 原因 (b)（`ArgSlot` の文脈不足）を全引数の同時代入で無くし、
   `RefineVerdict::PendingDecomposition` と E0473 の発行を撤去する。到達 0 件を
   コンパイルで確かめる。
8. **申し送り（.15）。** 引数の値の関係（L-R10b.a）が入るまで、引数の位置のリテラルは
   `f(5)` のような正の値でも E0474 になる（Lean は受理する）。これは Lean より狭い側で
   あり、.15 で値の関係を足すと受理に移る。sweep の `c03` などは `final` が拒否なので
   影響しないが、`.15` の完了条件で確かめる。
9. **文言。** E0474・E0475 の文言は signatures.md 第13節の仮の文であり、R60 で見直す。

## 取りまとめの確かめ（2026-11-14）

- 第12節のずれを読んだ。どれも受け入れる（1・2 は受理を広げない側。1 の分岐は .13・.14 で `QueryFailed` に戻す）。受理は `leaf_verdict` が `Proved` の葉だけで作ることを差分で確かめた。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base 6b16e10e577580c53157fa3baab466d0a8189fee --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs`。終了 1、外側の時間 306 秒（ビルドと台本を含む）。lib 1,774 件（ignored 32）と関係する統合試験は通った。`skill_generated` だけが落ちた（E0474・E0475 を足したのに、同梱の Skill の `references/diagnostics.md` を作り直していなかった）。検査が生成した出力（E0474・E0475 の二節。E0473 は既に載っている）を取り込み、`--only skill_generated` を走らせ直して通った。
