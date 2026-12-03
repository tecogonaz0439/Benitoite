# R20.37 入口の結果の表の結果

## 基準

- 基準のコミット（B_WORK）: `9c88d2c53d2c1c214312a503ed8edd1a891be750`
- 作業ブランチ: `m014/r20.37`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git diff` を使った。
- 変えたファイル:
  - `crates/benitoite/src/proof/decide.rs`（1,345 行。`#[cfg(test)] mod tests` だけを変えた。`outcome_table` と `representation_and_steps_are_distinct`、その補助）
- 変更量: `git diff --numstat 9c88d2c53d2c1c214312a503ed8edd1a891be750 -- crates/benitoite/src/proof/decide.rs` は `619	2`。追加は全て `mod tests` の中、削除の 2 行は `mod tests` の `use` の行を置き換えたものである。
- 変えたファイルの SHA-256: `proof/decide.rs` は `f642219bbd29e3af4c538a0c4df7316d5869b86d16c25d3456eef557e27e2b65`。
- 触っていないファイル: `src/proof/arith/`、`src/proof/kernel/`、`src/proof/search/`、`src/proof/realize.rs`、その他のソース。群 F の処置の確認が並行しているため、`proof/arith/` は読むだけにした。

## 実装の概要

`proof/decide.rs` の `mod tests` に、判定の入口の結果を `Decision` の構成子と理由で比べる表のテストを置いた。証明書・反例・候補の中身は比べない。結果から次の `ObservedDecision` を作り、行ごとの期待と比べる。

```rust
enum ObservedDecision {
    Proved,
    Refuted,
    Unproved(UnrealizedReason),
    Unknown(UnknownReason),
    Rejected(Malformation),
}
```

`outcome_table` の行は次の 12 行である。入口が `decide` の行は `decide` を通し、`CertificateKernel.check` に当たる検査器の受理だけが `Proved` を決める経路を確かめる。`Cases` の欄は証明書の `RefutationNode::Cases` の節の数である。

| # | 行 | 入口 | 入力 | 期待 |
|---:|---|---|---|---|
| 1 | 奇数 `2*x = 1` | `decide` | `2x ≤ 1 ∧ 1 ≤ 2x ⊢ false` | `Proved` |
| 2 | 負の床 | `decide` | `2x ≤ −3 ∧ −3 ≤ 2x ⊢ false` | `Proved` |
| 3 | 全枝の閉鎖 | `decide` | `(0 ≤ −1 ∨ 0 ≤ −2) ⊢ false` | `Proved` |
| 4 | 上限の不足 | `decide` | `x ≤ 5 ⊢ 2x ≤ 10`、上限 0 | `Unknown(StepsExhausted)`（使用数 0・予約数 0） |
| 5 | 同じ入力で上限を十分に | `decide` | 行 4 と同じ、上限 `u64::MAX` | `Proved` |
| 6 | 値依存の端点（`Proved`） | `decide` | `local + arg ≤ 1 ∧ 1 ≤ local ∧ 1 ≤ arg ⊢ false` | `Proved` |
| 7 | 値依存の端点（`Refuted`） | `decide` | `local + arg ≤ 5 ⊢ local + arg ≤ 2` | `Refuted`（反例の鍵に `Local` と `ArgSlot`） |
| 8 | `Member` の矛盾 | `decide` | `member(pa) ∧ ¬member(pa) ⊢ false` | `Proved` |
| 9 | 表現外 | `decide` | `(2^70+1)x + y ≤ 0 ∧ −(2^70−1)x + y ≤ −1 ⊢ false` | `Unknown(CoefficientRepresentation)` |
| 10 | 負の長さの候補 | `realize` | `BytesLength(x) ≤ −1`、候補 `BytesLength(x) = −1` | `Unproved(NegativeMeasure)` |
| 11 | 空でない列の候補 | `decide` | `1 ≤ ListLength(x) ⊢ false` | `Unproved(NonEmptyCollection)` |
| 12 | 無関係な `≠` 10 個 | `decide` | `x0 ≠ 0 ∧ … ∧ x9 ≠ 9 ∧ 0 ≤ −1 ⊢ false` | `Proved`、`Cases` 0 |

行 10 だけ入口が `realize` である。理由は「計画からのずれと申し送り」のずれ 1 に書く。`decide` の `Unproved` への写しは、同じ入口を通る行 11 で確かめる。

`representation_and_steps_are_distinct` は、行 9 と同じ問い合わせを上限 `u64::MAX` で走らせて `Unknown(CoefficientRepresentation)` になることを確かめ、上限なしの記録の最後の `Work { phase: Search, op: Mul }` の位置と、その直前までの予約の数から上限を作る。その上限では、その乗算を実行せずに `Unknown(StepsExhausted)` になり、成功した操作の接頭辞が上限なしの実行と一致し、残りの予約が全て破棄されることを確かめる。この実行では、乗算の位置は 436、直前の予約は 12、上限は 448、上限なしの使用数は 478、止まった実行の使用数は 448、接頭辞は 436 操作、後始末の破棄は 12 個であった。使用数と上限の単純な等号だけでなく、接頭辞と予約の状態を確かめている。

## 完了条件

各完全名を `cargo test -p benitoite --lib -- --exact <名前>` で実行した。

### 1. `proof::decide::tests::outcome_table`

**達成（行 10 の入口は計画と違う。ずれ 1 を見よ）。**

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::outcome_table

running 1 test
test proof::decide::tests::outcome_table ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1724 filtered out; finished in 0.01s
```

12 行を上の表のとおりに比べた。行 1・2・3・5・6・8・12 は `Proved`、行 4 は `Unknown(StepsExhausted)`、行 7 は `Refuted`、行 9 は `Unknown(CoefficientRepresentation)`、行 10 は `Unproved(NegativeMeasure)`、行 11 は `Unproved(NonEmptyCollection)` である。行 12 の `Cases` は 0 である。行 3 は、片方の枝でも開いていれば `Unproved` になるので、`Proved` で全枝の閉鎖を確かめる。行 4 は、上限 0 で使用数と予約数が 0 のまま steps で止まることも確かめる。行 7 は反例の鍵に `Local` と `ArgSlot` があることも確かめる。

### 2. `proof::decide::tests::representation_and_steps_are_distinct`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::representation_and_steps_are_distinct

running 1 test
test proof::decide::tests::representation_and_steps_are_distinct ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1724 filtered out; finished in 0.00s
```

同じ問い合わせが、上限 `u64::MAX` では `Unknown(CoefficientRepresentation)`、結合の乗算の直前で切る上限では `Unknown(StepsExhausted)` になることを確かめた。止まった実行の成功した操作の接頭辞は上限なしの実行の同じ接頭辞と一致し、予約は 0 で、残りの操作は予約の数だけの `Destroy` である。二つの理由を入れ替える・まとめる実装は、結果の比較で落ちる。

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::decide

running 9 tests
test proof::decide::tests::checker_refusal_is_rejected_not_unknown ... ok
test proof::decide::tests::closed_goal_uses_closed_leaf ... ok
test proof::decide::tests::ill_sorted_query_is_an_error ... ok
test proof::decide::tests::measures_separate_input_generated_and_final ... ok
test proof::decide::tests::checker_runs_after_search_with_same_meter ... ok
test proof::decide::tests::representation_and_steps_are_distinct ... ok
test proof::decide::tests::steps_exhausted_in_checker_is_unknown ... ok
test proof::decide::tests::accounted_rows_match_lean ... ok
test proof::decide::tests::outcome_table ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1716 filtered out; finished in 0.00s
```

参考として、`proof::` の全体も実行した。

```text
$ cargo test -p benitoite --lib proof::

test result: ok. 149 passed; 0 failed; 8 ignored; 0 measured; 1568 filtered out; finished in 0.21s
```

既存の 8 ignored は長いテストである。この単位は長いテストを指定されていないので、`#[ignore = "long: ..."]` のテストは足していない。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.59s
exit=0
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.33s
exit=0
```

```text
$ cargo fmt --all -- --check

（出力なし。0 行）
exit=0
```

20 分を超えたコマンドは無い（最も長い `cargo build -p benitoite --all-targets` の出力の時間が 17.59s）。

## test-audit の作成時の関門

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `outcome_table` は、判定の入口が五つの結果を構成子と理由で区別するという契約を守る。行ごとの契約は次のとおりである。
     - 行 1・2: FM と丸め（負の無限大の向き）が線形の矛盾を閉じ、検査器が受理したときだけ `Proved` になる。
     - 行 3: 選言の左右の枝を全て閉じたときだけ `Proved` になる。片方の枝が開いていれば `Unproved` になる。
     - 行 4・5: 同じ問い合わせで、上限が不足すれば `Unknown(StepsExhausted)`、十分なら `Proved` になる。上限を結果の格上げに使わない。行 4 は使用数 0・予約数 0 で止まることも確かめる。
     - 行 6・7: 値依存の端点（`Local`・`ArgSlot`）でも算術が閉じ、閉じないときは元の型に属する具体値で反例を実現したときだけ `Refuted` になる。`Refuted` と `Unproved` を混ぜない。
     - 行 8: `Member` は原子として扱い、正負の矛盾を `CloseAtom` で閉じる。
     - 行 9: 保存幅を超える係数は `Unknown(CoefficientRepresentation)` であり、steps の超過と混ぜない。
     - 行 10・11: 実現できない候補は `Unproved` で、理由を `NegativeMeasure`・`NonEmptyCollection` として保つ。反例と呼ばない。
     - 行 12: 無関係な `≠` は選言を展開せず、`Cases` 0 で閉じる。
   - `representation_and_steps_are_distinct` は、同じ問い合わせの二つの `Unknown` の理由を区別し、steps の停止が成功した操作の接頭辞と予約の状態で Lean の `execute` と一致するという契約を守る。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - 結果を `is_proved` だけで比べる、又は `Proved` 以外を `Proved` にする実装は、行 4・7・9・10・11 で落ちる。
   - `StepsExhausted` と `CoefficientRepresentation` を入れ替える・まとめる実装は、行 4・9 と `representation_and_steps_are_distinct` で落ちる。
   - `Refuted` と `Unproved` を入れ替える、実現の理由を `UnconstrainedAtom` のままにする実装は、行 7・10・11 で落ちる。
   - 丸めを零方向にする、負の床を閉じない、FM の消去を止める実装は、行 1・2 で落ちる。
   - 全枝を閉じない実装は行 3 で落ちる。無関係な `≠` を展開する実装は行 12 の `Cases` の数で落ちる。
   - `Local`・`ArgSlot` を実現しない、又は反例の鍵を整数の変数だけにする実装は、行 6・7 で落ちる。
   - `Member` の原子の矛盾を閉じない実装は、行 8 で落ちる。
   - 上限を見ずに仕事を続ける、予約を残す、接頭辞を変える実装は、行 4 の使用数・予約数と `representation_and_steps_are_distinct` の接頭辞・破棄の数の比較で落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   - `proof::arith` の試験は `close_branch` を直接呼び、算術の結果（`ArithOutcome`）までを見る。入力の sort の検査・探索・実現・検査器を通した五分類は見ない。
   - `proof::search` の試験は `SearchResult` までを見て、`decide` の五分類をしない。`unrelated_disequalities_are_not_expanded` は探索の `Cases` 0 を見るが、判定の入口の `Decision` と `Cases` の数は見ない。
   - `proof::realize` の試験は `realize` を直接呼び、負の長さ・空でない列の理由を見る。`decide` の `Unproved` への写しは見ない。値依存の端点の `Refuted`（`Local`・`ArgSlot`）は無い。
   - `proof::kernel` の試験は証明書の受理・拒否を直接見る。入口が探索の後に同じ計上器で検査器を走らせ、受理だけを `Proved` にする順は見ない。
   - R20.36 の 7 件は、計上器・検査器の順・入力の sort・閉じた葉・五つの量・上限 0 と十分な上限を見るが、`Refuted`・`Unproved`・二つの `Unknown` の理由を一つの表で比べない。無関係な `≠` の行も無い。
   - したがって、五分類の構成子と理由の取り違えは、既存の試験では落ちない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   要さない。本番のコードは変えていない。テストは公開の `decide`・`decide_recorded`・`realize` と公開の型（`LogicQuery`・`VarSorts`・`StepLimit`・`Decision`・`ProofOutcome`・`Candidate`・`UnrealizedReason`・`ActionLog` など）だけを使う。`Row`・`Entry`・`count_cases`・`reservations_before` などの補助は `#[cfg(test)] mod tests` の中だけにある。フラグ・ラッパー・テスト専用の引数・公開の範囲の拡大はしていない。行 10 だけは、探索が負の長さを閉じるため `realize` の入口をテスト側で呼び、`decide` の事後処理と同じ形で `Decision` を作る。これは本番の差し込み口ではなく、計画の行の入力が探索と両立しないことによるテスト側の入口である（ずれ 1）。

## 共通の指示の 9 の grep

```text
$ git diff 9c88d2c53d2c1c214312a503ed8edd1a891be750 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+                    .expect("判定の入口の問い合わせの検査が通らなかった");
+                    realize(&row.query, candidate.clone(), meter)
+                let decision = match result.expect("反例の実現が steps で止まった") {
+            .expect("Local の sort");
+            .expect("ArgSlot の sort");
+            .expect("path の sort");
+                .expect("整数の sort");
+            .expect("x の sort");
+            .expect("y の sort");
+            .expect("列の sort");
+            .expect("bytes の sort");
+            .expect("保存幅を超える結合の乗算が記録に無い");
+        let boundary_steps = u64::try_from(boundary_index).expect("操作の数が u64 に収まる");
+        let limit_value = boundary_steps.checked_add(reserved).expect("上限");
+            u64::try_from(cleanup.len()).expect("破棄の数");
```

出力は 15 行である（終了状態 0）。全て `#[cfg(test)] mod tests`（255 行目から）の中である。テストのモジュールの外の一致は無い。追加した行に `as` による数値の変換は無く、`.unwrap()` も無い。`.clone()` は `Candidate` のテスト側の複製 1 行だけで、本番の証明の仕事を数えない。`expect` はテストの失敗又は問い合わせの前提の検査に使っている。

## 計画からのずれと申し送り

- **ずれ 1（負の長さの行の入口）**: 計画の行は「負の長さの候補は `Unproved`（理由 `NegativeMeasure`）」を `decide` の表の行として求めている。しかし、現在の探索は線形式に現れる measure の鍵に B03（`measureNonnegative`）の葉を足し、`0 ≤ BytesLength(x)` を枝の事実にする。`BytesLength(x) ≤ −1` はその事実と区間・FM の経路で閉じるので、`decide` は `Proved` を返し、`NegativeMeasure` の候補を実現の段へ渡さない。負の値が整数の割当に残るには、measure の鍵に負の上端があり、かつ下の端が無いことが要るが、B03 が常に下の端 0 を足すため、その形は探索の健全な閉鎖と両立しない。
  - 試した入力（一時の試験で確認し、最終の差分からは消した）: `BytesLength(x) ≤ −1`、`2·BytesLength(x) ≤ −1`、`StringCharacters(x) ≤ −1` は、いずれも B03 の `0 ≤ measure` と区間・FM の経路で `Proved` になった。`Pred::Compare { sort: Integer, op: Lt, ... }` は入口の sort の検査で `Err(IllSorted(ComparisonNotAllowed { sort: Integer, op: Lt }))` になり、負の長さの原子としては問い合わせにならない。`Pred::Eq`・`Pred::Le`・`Pred::Lt` の measure は線形式に落ちるので、同じ B03 の経路になる。
  - 処置: 行 10 だけ `realize` の入口で候補を渡し、`Err(candidate)` を `Decision::Unproved(candidate)` に写して理由を比べた。`decide` の `Unproved` への写しは、同じ入口を通る行 11（空でない列）で確かめている。
  - 判断: 実装の誤りではなく、計画の行の入力が探索の閉鎖と両立しない計画の誤りである。期待を `Proved` に書き換えたり、行を削除したりはしていない。計画の持ち主に、(a) 行 10 の入口を `realize` と明記する、(b) 探索から届く別の入力に替える、(c) 行を外す、のどれにするかを判断してほしい。`NegativeMeasure` の理由そのものは `proof::realize::tests::negative_length_candidate_is_unproved` が既に確かめている。
- **ずれ 2（`Cases` の数え方）**: 行 12 の `Cases` は、証明書の根の `Refute` から反証の節を明示の積み重ねで辿り、`RefutationNode::Cases` を数えた。探索の証明書の根は `Refute` だけであり、証明書の節の `Cases` は現れない（`proof::search` の `refutation_counts` と同じ読み）。振る舞いは変えていない。
- **ずれ 3（`representation_and_steps_are_distinct` の上限）**: 上限を直に書かず、上限なしの記録の最後の `Work { phase: Search, op: Mul }` の位置と、その直前までの予約の数から作った。`create` は使用数と予約数を一つずつ増やし、`work` は使用数＋予約数＋1 が上限以下でだけ数えるので、予約の数を足さない上限では乗算より前に止まる。接頭辞と予約の状態を確かめる形にしたのは、共通の指示の「使用数と上限の単純な等号でなく、成功した操作の接頭辞と予約の状態」に従うためである。
- **申し送り 1（行 10 の重なり）**: 行 10 の `NegativeMeasure` の理由は `proof::realize` の既存の試験と重なる。入口の写しの契約は行 11 が主となり、行 10 は計画の表の行を保つために残した。計画の持ち主が行 10 を外すなら、`decide` の `Unproved` の写しは行 11 で足りる。
- **申し送り 2（長いテスト）**: この単位は長いテストを指定されていない。`#[ignore = "long: ..."]` のテストは足していない。
- **申し送り 3（群 F）**: `proof/arith/` は読むだけで、書き換えていない。群 F の処置の確認が並行しているので、表現外の入力は R20.31 の新しい入力（`(2^70+1)x + y ≤ 0` と `−(2^70−1)x + y ≤ −1`）を使った。
- **食い違いの報告**: 写しと文書の間に、完了条件を妨げる食い違いは上のずれ 1 だけである。依頼文の写しと `units.md` の行の文言は一致している。

## 参考にした Lean の宣言

- `R/ProofContract.lean` の `checkAccounted`・`checkAccounted_stopped`・`checkAccounted_proved`（計上の後に raw の再生を行う順）。
- `R/Surface/CheckSubtyping.lean` の `classify`（`proved`・`stopped .malformed` を拒否、`stopped` の他の理由を `unknown` に写す五分類）。
- `R/CertificateKernel.lean` の `CertificateKernel.check`（検査器の raw の受理）と、`R/CertificateKernelExamples.lean` の検査の例。
- `R/ProofReplayExamples.lean` の `accountedStop`・`accountedSuccess`（上限 0 と十分な上限の行）。

## 作業末の検査（取りまとめ）

- 共通の指示の 10 の work は取りまとめが実行する。この単位では実行していない（依頼の補足「取りまとめからの補足」）。
- 内部の不具合を `Rejected(Malformation::WrongTodoShape)` に寄せた .36 の判断は、この単位では変えていない。

## 取りまとめの判断

- ずれ 1（負の長さの行は `decide` から届かない）: 担当の扱い (a)（行 10 は `realize` の入口で確かめ、`decide` の `Unproved` への写しは行 11 で確かめる）を受け入れた。B03 が長さを 0 以上とする事実を足すのは設計どおりの健全な振る舞いである。units.md の R20.37 の行に入口を書き足した（設計者の不在中の委任により推す案で決めた）。

## 作業末の検査（取りまとめ）

- work: `scripts/check.sh --level work --base 9c88d2c53d2c1c214312a503ed8edd1a891be750 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`。
- DeepSeek の所要: 1,224 秒、出力 120,273 トークン（キャッシュの読み 26,932,096）。
