# R20.36 判定の入口の結果

## 基準

- 基準のコミット（B_WORK）: `19b083e163b7903c4b9bb241854e7d2728fa50d9`
- 作業ブランチ: `m014/r20.36`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git diff`・`git log` を使った。
- 変えたファイル:
  - 新 `crates/benitoite/src/proof/decide.rs`（728 行。`decide`・`decide_recorded` と非公開の補助、`#[cfg(test)] mod tests` に 7 件のテスト）
  - `crates/benitoite/src/proof/mod.rs`（24 行。`pub mod decide;` の一行）
- 変更量: `git diff --stat 19b083e163b7903c4b9bb241854e7d2728fa50d9 -- crates/benitoite/src` は `crates/benitoite/src/proof/mod.rs | 1 +`、`1 file changed, 1 insertion(+)`。新 `decide.rs` は未追跡なので `git diff` に現れない（`git status --short` は `?? crates/benitoite/src/proof/decide.rs`）。
- 変えたファイルの SHA-256:
  - `proof/decide.rs`: `8cd2d0133776684ee49cef49fa21f5ee22fc7e4cab16ac224f3e0f3c8303ae74`
  - `proof/mod.rs`: `b5a6311a3febc82a43bb72949c33b6efe80755b77089c097f8c16fc3a3db0c98`
- 触っていないファイル: `src/proof/arith/`、`src/proof/kernel/`、`src/proof/search/`、`src/proof/realize.rs`、その他のソース。`proof/mod.rs` はモジュールの宣言の一行だけを足した。

## 実装の概要

`proof/decide.rs` に signatures.md 第18節の署名のまま `decide` と `decide_recorded` を置いた。

```rust
pub fn decide(query: &LogicQuery, limit: StepLimit) -> Result<ProofOutcome, QueryError>;
pub fn decide_recorded<S: ActionSink>(query: &LogicQuery, limit: StepLimit, sink: S)
    -> Result<(ProofOutcome, S), QueryError>;
```

どちらも `with_meter(limit.value, sink, ...)` で一つの計上器を作り、次の順に進む。

1. `Phase::Input` で入力の節を `pred_size` で数え、前提と結論の sort を `term::check_sorts` で確かめる。誤りは `QueryError::IllSorted`（Lean の `LeCertificate.check` の `p.Sorted Γ` に当たる条件）として返す。
2. 結論が `closed_true` なら、探索を走らせずに `closed` の葉一つ（`PreparedLeaf { lemma: BuiltinLemma::Closed, .. }`）と根を `Phase::WriteCertificate` で作り、`Phase::CheckCertificate` の検査器に通す。
3. 他は `search` を同じ計上器で走らせる。探索が閉じたら、同じ計上器で `kernel::check_certificate`（Lean の `CertificateKernel.check`）に通す。
4. 探索が開いた枝を返したら、同じ計上器で `realize` に候補を渡す。`Counterexample` になったときだけ `Refuted`、実現できなければ `Unproved`（理由は `realize` が返したもの）とする。
5. 結果は `Proved`・`Refuted`・`Unproved`・`Unknown`・`Rejected` の五つに分ける。steps の超過は `Unknown(StepsExhausted)`、係数の表現外は `Unknown(CoefficientRepresentation)` とし、両者を入れ替えない。検査器の拒否は `Rejected(Malformation)` とし、`Unknown` に丸めない。
6. `with_meter` の終わりに残った予約を破棄して使用数を確定し、`ProofOutcome` の `usage`・`limit`・`version`・`measures` を埋める。

量は `ProofMeasures` の五欄に分ける。入力の節の数はこの入口が数えた値（探索の入力の走査で二重にしない）、生成した制約・事実への追記・枝の数・最終の証明書の節の数は探索の値を写す。閉じた結論の経路では、生成・追記・枝は 0、最終の証明書の節は `closed` の葉の数（1）である。

計上の段は、入力と sort の検査を `Phase::Input`、閉じた葉の生成を `Phase::WriteCertificate`、探索を `Phase::Search`、反例の実現を `Phase::Realize`、検査器を `Phase::CheckCertificate` とした。閉じた結論の評価と葉の述語の複製も `Phase::WriteCertificate` で数える。検査器の停止に `ProofStop::Malformed` は入らない約束だが、来たときは `Unknown` にせず `Rejected(Malformation::WrongTodoShape)` とした（内部の不変条件が破れたことを表すため）。この判断は「計画からのずれと申し送り」にも書く。

## 完了条件

### 1. `proof::decide::tests::checker_runs_after_search_with_same_meter`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::checker_runs_after_search_with_same_meter

running 1 test
test proof::decide::tests::checker_runs_after_search_with_same_meter ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1720 filtered out; finished in 0.00s
```

`x ≤ 5`・`2x ≤ 10` の問い合わせを、上限 `u64::MAX` と `ActionLog` で判定する。結果は `Proved` で、証明書の節の数が `measures.certificate_nodes` と一致し、終わりの予約数が 0 である。記録には `Phase::Search` の操作と `Phase::CheckCertificate` の操作が同じ計上器の順（探索の後）に現れ、使用数が記録した操作の数と一致する。探索が閉じた証明書を検査器に通さずに `Proved` にする実装、別の計上器で検査する実装は、このどれかで落ちる。

### 2. `proof::decide::tests::steps_exhausted_in_checker_is_unknown`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::steps_exhausted_in_checker_is_unknown

running 1 test
test proof::decide::tests::steps_exhausted_in_checker_is_unknown ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1720 filtered out; finished in 0.00s
```

上限なしの記録から、検査器の最初の操作の直前までの使用数と予約数の和を求める（作業は 1、生成は 2 を足す。破棄は和を変えない）。その値を上限にすると、探索の記録は上限なしの実行の同じ接頭辞になり、検査器の操作は一つも記録されず、結果は `Unknown(StepsExhausted)` になる。探索を最初から止める実装は接頭辞の一致で落ち、検査器を走らせずに `Proved` にする実装は結果の比較で落ちる。

### 3. `proof::decide::tests::measures_separate_input_generated_and_final`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::measures_separate_input_generated_and_final

running 1 test
test proof::decide::tests::measures_separate_input_generated_and_final ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1720 filtered out; finished in 0.00s
```

前提 `(0 ≤ −1) ∨ (0 ≤ −2)`・結論 `false` の判定で、`ProofMeasures` の五欄を `input_nodes: 8`・`generated_constraints: 2`・`certificate_nodes: 9`・`appended_facts: 2`・`branches: 2` と比べる。入力の欄が探索の数え直しで 16 になっていないこと、`certificate_nodes` が証明書の節の数と一致すること、使用数が入力の節の数以上であること、`usage.limit` と `limit.value` が一致することも確かめる。

### 4. `proof::decide::tests::closed_goal_uses_closed_leaf`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::closed_goal_uses_closed_leaf

running 1 test
test proof::decide::tests::closed_goal_uses_closed_leaf ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1720 filtered out; finished in 0.00s
```

結論 `1 ≤ 2` は閉じて真なので、証明書は `closed` の葉一つ（節の数 1、反証の節なし、引数と参照は空）になる。記録には探索と正規化の操作が無く、葉を書く段と検査器の段がある。量は入力 3・生成 0・最終 1・追記 0・枝 0 である。閉じた結論でも探索を走らせる実装、`Refute` の節で閉じる実装は落ちる。

### 5. `proof::decide::tests::ill_sorted_query_is_an_error`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::ill_sorted_query_is_an_error

running 1 test
test proof::decide::tests::ill_sorted_query_is_an_error ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1720 filtered out; finished in 0.00s
```

次の三つの行を比べる。

| 行 | 問い合わせ | 期待 |
|---:|---|---|
| 1 | 前提 `Compare { sort: Float64, op: Lt, left: x(Integer), right: 0.0 }`・結論 `false`（checker-cases.md の行 58） | `Err(QueryError::IllSorted(Mismatch { expected: Float64, found: Integer }))` |
| 2 | 前提 `[]`・結論 `x(Integer) ≤ "x"` | `Err(QueryError::IllSorted(Mismatch { expected: Integer, found: String }))` |
| 3 | 前提 `[]`・結論 `x1 ≤ 0`（`x1` の sort がない） | `Err(QueryError::IllSorted(UnboundVar(Bound(1))))` |

sort を `x: Float64` に直した同じ前提は `Err` にならないことも確かめる。sort の検査を省く実装、誤りを `Unknown` の結果にする実装は落ちる。

### 6. `proof::decide::tests::accounted_rows_match_lean`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::accounted_rows_match_lean

running 1 test
test proof::decide::tests::accounted_rows_match_lean ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1720 filtered out; finished in 0.00s
```

`R/ProofReplayExamples.lean` の `accountedStop`・`accountedSuccess` に当たる行を、`R/CertificateKernelExamples.lean` の `premise`・`goal`（`x ≤ 5`・`2x ≤ 10`）で比べる。行の入口は Lean の `checkAccounted` であり、その再生は raw の `CertificateKernel.check`（`Certificate.check` ではない）。

| 行 | Lean の行（`rows` の名前） | 上限 | 期待 |
|---|---|---:|---|
| accountedStop | `ProofReplayExamples.accountedStop` | 0 | `Unknown(StepsExhausted)` |
| accountedSuccess | `ProofReplayExamples.accountedSuccess` | 上限なしの実行の `usage.used` | `Proved` |

十分な上限の行では、探索の証明書が Lean の `twice` と同じ `Combine [(0, 2), (1, 1)]`・`[0, 0] ≤ −1` で閉じること、`usage.limit` と `limit.value` が上限に一致すること、終わりの予約数が 0 であること、量が上限なしの実行と変わらないことも確かめる。

### 追加したテスト（完了条件の外）

`proof::decide::tests::checker_refusal_is_rejected_not_unknown` を足した。根の無い証明書を `checked_decision` に渡し、結果が `Rejected(Malformation::MissingRoot)` になること（`Unknown` に丸めないこと）を確かめる。五つの分類のうち拒否の経路は、完了条件の 6 件では通らないためである。

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::checker_refusal_is_rejected_not_unknown

running 1 test
test proof::decide::tests::checker_refusal_is_rejected_not_unknown ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1720 filtered out; finished in 0.00s
```

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::decide

running 7 tests
test proof::decide::tests::checker_refusal_is_rejected_not_unknown ... ok
test proof::decide::tests::closed_goal_uses_closed_leaf ... ok
test proof::decide::tests::ill_sorted_query_is_an_error ... ok
test proof::decide::tests::measures_separate_input_generated_and_final ... ok
test proof::decide::tests::checker_runs_after_search_with_same_meter ... ok
test proof::decide::tests::steps_exhausted_in_checker_is_unknown ... ok
test proof::decide::tests::accounted_rows_match_lean ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1714 filtered out; finished in 0.00s
```

参考として、`proof::` の全体も実行した。

```text
$ cargo test -p benitoite --lib proof::

test result: ok. 145 passed; 0 failed; 8 ignored; 0 measured; 1568 filtered out; finished in 0.21s
```

既存の 8 ignored は長いテストである。この単位は長いテストを指定されていないので、`#[ignore = "long: ..."]` のテストは足していない。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.71s
exit=0
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.40s
exit=0
```

```text
$ cargo fmt --all -- --check

（出力なし。0 行）
exit=0
```

共通の指示の 10 の作業末の work（`scripts/check.sh --level work`）は取りまとめが行うため、この単位では実行していない（依頼の補足「取りまとめからの補足」）。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `checker_runs_after_search_with_same_meter`: 探索が閉じた証明書を、探索と同じ計上器の検査器が受理したときだけ `Proved` になるという契約。探索の段と検査器の段が一つの記録に順に現れ、使用数が記録の数と一致すること。
   - `steps_exhausted_in_checker_is_unknown`: 検査器の計上が尽きたときに `Proved` にせず `Unknown(StepsExhausted)` にし、探索の接頭辞を変えないという契約。
   - `measures_separate_input_generated_and_final`: 入力の節・生成した制約・最終の証明書の節・事実への追記・枝の数が別の欄に数えられ、入力が二重にならないという契約。
   - `closed_goal_uses_closed_leaf`: 閉じて真の結論を、探索を走らせずに `closed` の葉一つで証明するという契約。
   - `ill_sorted_query_is_an_error`: 前提と結論の sort を問い合わせの sort で検査し、誤りを判定の結果ではなく `QueryError::IllSorted` で返すという契約。
   - `accounted_rows_match_lean`: Lean の `accountedStop`・`accountedSuccess` と同じく、計上が先に走り、上限 0 では打ち切り、十分な上限では証明するという契約。
   - `checker_refusal_is_rejected_not_unknown`: 検査器の拒否を `Unknown` に丸めないという契約。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - 検査器を走らせずに `Proved` にする、検査器に別の計上器を与える → 1 が落ちる（検査器の操作が記録に現れない、又は使用数と記録の数が合わない）。
   - 検査器の計上の停止を `Proved` にする、探索を最初から止める → 2 が落ちる。
   - 入力の節を探索の数え直しで二重にする、五つの量を同じ欄にまとめる → 3 が落ちる。
   - 閉じた結論でも探索する、`Refute` の節で閉じる → 4 が落ちる。
   - sort の検査を省く、誤りを `Unknown` にする → 5 が落ちる。
   - 上限 0 を `Proved` にする、十分な上限でも止まる、使用数と上限を一致させない → 6 が落ちる。
   - 拒否を `Unknown` にする → 追加のテストが落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   - 検査器のテスト（`proof::kernel::tests`）は、証明書と計上器を与えられた raw の受理・拒否を確かめる。入口で計上器を作って探索し、その後に同じ計上器で検査する順を見ない。
   - 探索のテストは `SearchResult` までを確かめ、検査器を呼ばない。反例の実現のテストは `realize` を直接呼び、探索の `Open` から `Refuted`・`Unproved` への分類を見ない。
   - sort と上限のテストは `VarSorts`・`StepLimit` 単体を確かめ、`decide` が `QueryError::IllSorted` を返すことや、`usage.limit` と `limit.value` の一致を見ない。
   - 五つの `ProofMeasures` の欄を一つの `decide` の呼び出しで比べるテストは無い。したがって、入力の二重計上や欄の取り違えは既存のテストでは落ちない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   要さない。テストは公開の `decide`・`decide_recorded` と公開の型（`LogicQuery`・`VarSorts`・`StepLimit`・`Decision`・`ProofMeasures`・`ActionLog` など）を使う。追加の拒否のテストだけは、本番の経路も使う同じモジュールの非公開の `checked_decision` を呼ぶ。フラグ・ラッパー・テスト専用の引数・公開の範囲の拡大はしていない。

## 共通の指示 9 の grep

```text
$ git diff 19b083e163b7903c4b9bb241854e7d2728fa50d9 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'

（出力なし。終了状態 1。一致 0 行）
```

新 `decide.rs` は未追跡なので、上の `git diff` には現れない。同じ正規表現を新しいファイルにも当てた。

```text
$ grep -nE '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))' crates/benitoite/src/proof/decide.rs
297:        sorts.insert(TermVar::Bound(0), Sort::Integer).unwrap();
311:        decide(query, limit).expect("問い合わせの検査が通らなかった")
316:        decide_recorded(query, limit, ActionLog::default()).expect("問い合わせの検査が通らなかった")
377:            first_search.expect("探索の操作") < first_checker.expect("検査器の操作"),
385:            u64::try_from(log.actions.len()).expect("操作の数")
400:                        found.push((terms.clone(), expected.clone()));
447:            .expect("検査器の操作が記録に無い");
627:                    premises: vec![float_premise.clone()],
668:            .unwrap();
```

一致は 9 行で、全て `#[cfg(test)] mod tests`（255 行目から）の中である。テストのモジュールの外の一致は無い。`as` による数値の変換は無い。テストのモジュールの外では `usize::try_from`・`u32::try_from` を使い、`Term`・`Pred` の複製は `clone_pred`・`clone_term` を使っている。

## 計画からのずれと申し送り

- **入力の節の数え直し**: `search` は .25 から入力の節を `pred_size` で数え、`measures.input_nodes` に足す。この単位の入口も入力の節を数えるので、同じ入力をもう一度走査する。両方の走査を計上器で数えたうえで、`measures.input_nodes` には入口が数えた値を一度だけ記録し、探索の `input_nodes` は写さない（O025 の「入力・生成・最終を区別する」を守るため）。使用数には二度の走査が入る。将来、探索の入力の走査を入口の値で置き換えるなら、探索の側の変更が要る。
- **`ProofStop::Malformed` の分類**: 検査器の停止に `Malformed` は入らない約束（`kernel::certificate` の `stopped`）だが、探索・実現・検査器の内部の不変条件が破れて `ProofStop::Malformed` が来たときは、`Unknown` に丸めず `Rejected(Malformation::WrongTodoShape)` とした。五分類の拒否を表す既存の構成子に写すための判断である。より適切な `Malformation` の構成子が要るなら、署名の変更になるので設計者に相談する。
- **閉じた結論の評価の段**: `closed_true` と葉の述語の複製を `Phase::WriteCertificate` で数えた。閉じた結論の判定は探索の前の仕事であり、`Phase::Search` ではない。段の割り当ては署名の七つの段の範囲である。
- **`Decide` の再公開**: `proof::decide::decide` をモジュールの関数として公開し、`proof` の根からの再公開（`pub use`）はしていない。署名は `proof/decide.rs` の関数を指すためである。
- **.37 への申し送り**: `outcome_table` は、この単位で入れた `realize` の接続（`Refuted`・`Unproved`）と `Unknown(CoefficientRepresentation)` の行を、`Decision` の構成子と理由で比べられる。`decide` の署名と五分類はこの単位で固定した。
- **長いテスト**: この単位は長いテストを指定されていないので、`#[ignore = "long: ..."]` のテストは足していない。
- **食い違いの報告**: 依頼文の写しと `units.md`・`detail.md`・`signatures.md` の間に、完了条件を妨げる食い違いは見つからなかった。

## 参考にした Lean の宣言

- `R/ProofContract.lean` の `checkAccounted`・`checkAccounted_stopped`・`checkAccounted_proved`・`ProofContract.Accepted`（計上の後に raw の再生を行う順）。
- `R/Surface/CheckSubtyping.lean` の `classify`（`proved`・`stopped .malformed` を拒否、`stopped` の他の理由を `unknown` に写す五分類）。
- `R/CertificateKernelExamples.lean` の `premise`・`goal`・`twice`、`R/ProofReplayExamples.lean` の `accountedStop`・`accountedSuccess` の行。

## 作業末の検査（取りまとめ）

- 内部の不具合を `Rejected(Malformation::WrongTodoShape)` に寄せた点は、群 G のレビューで分類の名前と意味が合うかを見る。
- work: `scripts/check.sh --level work --base 19b083e163b7903c4b9bb241854e7d2728fa50d9 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`。
- DeepSeek の所要: 722 秒、出力 81,833 トークン（キャッシュの読み 14,679,040）。
