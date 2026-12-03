# R20.33 整数の分枝の結果

## 基準

- 基準のコミット（B_WORK）: `c0ec46b57132b72a7df05586da5c9ebb5e2eb3d1`
- 作業ブランチ: `m014/r20.33`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。
- 変えたファイル:
  - `crates/benitoite/src/proof/arith/integer.rs`（732 行）
  - `crates/benitoite/src/proof/arith/mod.rs`（1399 行）
  - 新 `crates/benitoite/src/proof/arith/rational.rs`（554 行）
- 変えたファイルの SHA-256:
  - `proof/arith/integer.rs`: `a69c18c2425700a8e88bcc3b2432aba7f35bd9503c65f841d39c8236dd57b2f8`
  - `proof/arith/mod.rs`: `4a8a8ff3feeff3e499f8083fd19f9e0ebd5870682b2e3f9cf70c65b02b1e7fa8`
  - `proof/arith/rational.rs`: `504d713e0110cbe5189151885e10d4044f50a81d6db7e13ffeb0e856c9235098`

## 実装の概要

- 枝の算術の流れを `attempt_branch` にまとめた。区間・差分・Fourier–Motzkin の順に試し、どれも閉じなければ `integer::analyse` に渡す。`close_branch` はその結果が `Split` なら `integer::branch_and_bound` で左右の枝を解き、両方が閉じたとき `Split` の節を返す。
- 新 `rational.rs` に、`i128` の分子と正の分母を持つ既約の有理数と、消去の段の記録からの後ろ向きの代入を置いた。分母を払う乗算・加算・減算・除算・負号・比較は固定幅の一操作として数え、保存幅の外は `ProofStop::CoefficientRepresentation` で止める。浮動小数点は使わない。消した鍵を後ろから順に選び、両側の端があれば下端の最大を、片側だけならその端から 1 だけ外を取る。鍵の係数が 0 の行は飛ばし、位置は一つずつ数えて進める。
- `integer::analyse` は、全ての上端が非負なら零の割当をそのまま返す（係数に 0 を掛けるので全ての事実を満たす。上端を一つずつ確かめることが割当の確認である）。そうでなければ有理数の解を選び、同じ項が重複する鍵の位置には最初の位置の値を写す（線形化は同じ項の最初の位置に係数を置くので、重複した位置の列は零である）。全て整数なら、返す前に全ての事実を一つずつ確かめる。保存幅を超えて確かめられない候補は返さない。小数の鍵があれば、最初の小数の鍵の切り下げ `cut` を切断点にする。
- 分枝の事実は Lean の `CertificateKernel.split`（`R/RefutationSyntax.lean`）と同じく、左が `鍵 ≤ cut`、右が `−鍵 ≤ −(cut+1)` である。両方の枝で区間・差分・消去・整数の判断をやり直す。枝の事実は元の事実と祖先の分枝の事実を写して作り、枝の後で取り消す。写す仕事と取り消す仕事も一要素ずつ数える。
- 閉じた枝の証明書は一時の `CertificateTree` に積み、全ての枝が閉じたときだけ現れる木へ写す（子の番号は写した先の番号へ直す）。途中の枝が整数の割当を返したら、一時の木は捨てる。届かない節を現れる木に残さないためである。
- 分枝の深さの上限は置かない。止まるのは steps の上限と係数の表現外だけである。`integer::branch_and_bound` は分枝の数だけ再帰する（深さは分枝の段数であり、定数の上限ではない）。
- 検査器（`proof/kernel/`・`proof/linear_step.rs`）の受理の条件は変えていない。作った `Split`・`Derive`・`CloseLinear` の証明書は既存の `check_certificate` だけを入口にする。

## 完了条件

各完全名を `cargo test -p benitoite --lib -- --exact <名前>` で実行した。出力の `test result: ok. 1 passed` を写す。

### 1. `proof::arith::tests::branch_and_bound_closes_integer_gap`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::branch_and_bound_closes_integer_gap

test proof::arith::tests::branch_and_bound_closes_integer_gap ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1704 filtered out; finished in 0.00s
```

`x + y ≤ 1 ∧ 1 ≤ x + y ∧ x − y ≤ 0 ∧ y − x ≤ 0` は x = y = 1/2 という有理数の解だけを持ち、係数の最大公約数はどれも 1 なので丸めも働かない。テストは、区間・差分・消去のどれも閉じないこと（`assert_fast_paths_do_not_close` と `fm::close_fourier_motzkin` の `Ok(None)`）、分枝の節が一つで、切断点が 0、分枝する鍵が小数の鍵（x か y）であること、左右の枝の `Derive` が証明書にあることを確かめた（この実装は最初の小数の鍵 x を選ぶ）。証明書は `check_certificate`（Lean の `Certificate.check`、規則は `CertificateKernel.split`）が受理する。片方の枝を調べない実装は、`Split` の子が欠けて検査器に断られる。

### 2. `proof::arith::tests::integer_model_is_returned`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::integer_model_is_returned

test proof::arith::tests::integer_model_is_returned ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1704 filtered out; finished in 0.00s
```

`x + y ≤ 2 ∧ 1 ≤ x ∧ 1 ≤ y` の有理数の解から x = y = 1 を選び、重複した鍵の位置（`x`・`y`・`x`・`y`）にも同じ値を写した割当 `[(0, 1), (1, 1), (2, 1), (3, 1)]` を返すことを確かめた。返す前に、全ての事実を一つずつ確かめている（`assert_model_satisfies`）。証明書の節は一つも足さない。小数を丸めて候補にする実装や、事実を確かめずに候補を返す実装は落ちる。

### 3. `proof::arith::tests::each_split_branch_is_counted`（O024）

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::each_split_branch_is_counted

test proof::arith::tests::each_split_branch_is_counted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1704 filtered out; finished in 0.00s
```

整数の隙間の系を上限を外して解いた使用数が、左右の枝をそれぞれ単独で解いた使用数の和以上であることを確かめた。片方の枝の消去をやり直さずに親の結果を使い回す実装は和より小さくなる。左右の枝を単独で解いた実行もどちらも閉じる。左右の枝の証明書は、その枝の事実だけを持つ検査器の枝で受理されるので、左の枝の事実が右の枝に残っていれば、右の枝の `CloseLinear` は矛盾でなくなり `check_certificate` が断る（分枝の取り消しの確認を兼ねる）。照合表の「整数の分枝の各枝の再消去」の行の証拠になる。

### 4. `proof::arith::tests::unbounded_branching_stops_by_steps_only`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::unbounded_branching_stops_by_steps_only

test proof::arith::tests::unbounded_branching_stops_by_steps_only ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1704 filtered out; finished in 0.00s
```

`x + y + z = 1 ∧ x − y + z = 0` は y = 1/2 を強制し、x と z は 1/2 の和を保ちながら自由に動ける。上限を外した実行は、三つの `Split`（切断点はどれも 0、分枝する鍵は小数の鍵 x・y・z のどれか）を持つ証明書を作って閉じる（深さは 2 以上。この実装は根で x、左右の枝で y を選ぶ。深さの定数 1 を置く実装は、この入力で根の枝より先へ進まない）。同じ入力を上限 `境界 / 2` で切ると `Stopped(StepsExhausted)` になり、記録は上限を外した実行の成功した接頭辞と、停止した時点の未消費の予約の取り消し（`Destroy`）に一致した。使用数と上限の単純な等号ではなく、記録の接頭辞と、予約の数（`Create` は残り 2 を要する）で確かめている。止まった実行は証明書の節を一つも足さない。

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::arith

test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 1686 filtered out; finished in 0.00s
```

参考として次も実行した（取り込みの前の確認用）。

```text
$ cargo test -p benitoite --lib proof::

test result: ok. 130 passed; 0 failed; 7 ignored; 0 measured; 1568 filtered out; finished in 0.21s
```

```text
$ cargo test -p benitoite --lib

test result: ok. 1674 passed; 0 failed; 31 ignored; 0 measured; 0 filtered out; finished in 86.33s
```

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `branch_and_bound_closes_integer_gap` は、消去も丸めも閉じない整数の隙間を、x の切り下げ 0 の分枝で閉じ、両方の枝の `Derive` を持つ `Split` の証明書を `Certificate.check` が受理することを守る。
   - `integer_model_is_returned` は、整数の解がある枝が、全ての事実を満たす候補の割当を返し、同じ項の重複した鍵に同じ値を割り当てることを守る。
   - `each_split_branch_is_counted` は、O024 の「分枝で導出済みの制約を再び消去する仕事も数える」を守る。全体の使用数が左右の枝の単独の使用数の和以上であり、片方の枝の事実が他の枝へ漏れない。
   - `unbounded_branching_stops_by_steps_only` は、分枝の深さの定数が無く、入れ子の分枝が証明書になり、停止が steps の上限だけで起きることを守る。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - 分枝を作らない、片方の枝だけを調べる、切断点を切り下げでなく零方向の切捨てにする、又は左右の枝の事実の向きを入れ替えると、`branch_and_bound_closes_integer_gap` は閉じないか、検査器が `NotContradiction`・`KeyOutOfRange`・`ForwardChild` などで断る。
   - 有理数の解を丸めて候補にする、返す前の確認を省く、重複した鍵に違う値を割り当てると、`integer_model_is_returned` の割当の比較か `assert_model_satisfies` が落ちる。
   - 片方の枝の消去を親の結果で代用すると、`each_split_branch_is_counted` の使用数の不等式が落ちる。左の枝の事実を取り消さずに右の枝へ進むと、右の枝の `CloseLinear` が検査器で矛盾にならず落ちる。
   - 分枝の深さに定数の上限を置くと、`unbounded_branching_stops_by_steps_only` の三つの `Split` の行が落ちる。取り消しを数えない、又は停止の理由を表現外に写すと、接頭辞と予約の検査が落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   - 既存の算術のテストは、丸め・区間・差分・消去で閉じる枝だけを確かめ、整数の分枝が作る `Split` の証明書を確かめない。
   - 既存の `proof::kernel::tests::rejects_malformed_certificates` は検査器が与えられた `Split` を拒否する条件（鍵の範囲外、右の枝の矛盾でない `CloseLinear`、`cut+1` の表現外）を確かめるが、算術が正しい `Split` を作ることは確かめない。`search_key_order_differs_from_tree_order` は組み立ての段の `Split` の写しを確かめるが、算術が作る `Split` は通らない。
   - 旧 `fourier_motzkin_reports_rational_feasibility` は `close_branch` が空の `Model` を返すことを確かめていた。整数の分枝が入ると同じ系は分枝で閉じるので、この行は FM の `close_fourier_motzkin` を直接呼ぶ形へ移し、「消去と丸めだけが閉じない」契約を保った。分枝で閉じる側は `branch_and_bound_closes_integer_gap` が主となるテストである。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   要さない。`attempt_branch`・`integer::analyse`・`integer::branch_and_bound` は `pub(super)` の非公開の補助で、本番の `close_branch` がそのまま使う。公開の署名（`close_branch`・`ArithOutcome`）は変えていない。テストは既存の `close_branch`・`check_closed`・`derive_nodes`・`keys_for` と、テストの中の補助（`split_nodes`・`assert_model_satisfies`・`assert_stopped_prefix`）を使う。

## 群 F の完了条件の確かめ

detail.md 第4.2節の群 F の行「`2*x = 1`・負の床・分枝・表現外のテストが通り、群 E の `Open` の行が期待のコメントのとおり `Proved` に移る。work に release_stack を足す」について、次を確かめた。各行は `cargo test -p benitoite --lib -- --exact <完全名>` で実行した。

- `2*x = 1`: `proof::arith::tests::odd_equation_is_closed_by_rounding`。`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1704 filtered out; finished in 0.00s`。
- 負の床: `proof::arith::tests::negative_bound_rounds_down`。`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1704 filtered out; finished in 0.00s`。
- 分枝: 完了条件の 1〜4。全て `test result: ok. 1 passed`。
- 表現外: `proof::arith::tests::large_coefficients_stop_as_representation` と `proof::arith::tests::same_query_with_small_limit_stops_as_steps`。どちらも `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1704 filtered out; finished in 0.00s`。
- 群 E の `Open` の行: .25 の `proof::search::tests::arithmetic_contradiction_is_open_before_group_f` は .28 で `proof::search::tests::arithmetic_contradiction_is_closed` へ移り、この行は `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1704 filtered out; finished in 0.00s`。`grep -rn "arithmetic_contradiction_is_open_before_group_f" crates/benitoite/src` は一致 0 行（終了状態 1）であり、旧名の `Open` の行は残っていない。
- 「work に release_stack を足す」は、共通の指示の 10 の作業末の work と同じく取りまとめが行う。この単位では実行していない（局所の三検査だけを行った）。

## 共通の指示の 9 の grep

```text
$ git diff c0ec46b57132b72a7df05586da5c9ebb5e2eb3d1 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+            let position = usize::try_from(*index).expect("鍵の番号が usize に収まらない");
+            match tree.refutation(index).expect("反証の節") {
+        let recorded = u64::try_from(stopped.len()).expect("操作の数が u64 に収まらない");
+        let total = u64::try_from(unlimited.len()).expect("操作の数が u64 に収まらない");
+        let pending = u64::try_from(pending).expect("予約の数が u64 に収まらない");
+        let rollback = u64::try_from(stopped.len() - common).expect("破棄の数が u64 に収まらない");
+        let successful = u64::try_from(common).expect("操作の数が u64 に収まらない");
+                le(sum.clone(), int(1)),
+                le(difference.clone(), int(0)),
+        let (key, cut) = splits.first().expect("分枝の節がある");
+            u64::try_from(log.actions.len()).expect("操作の数が u64 に収まらない"),
+        let mut left_facts = facts.clone();
+        let mut right_facts = facts.clone();
+        let boundary = u64::try_from(log.actions.len()).expect("操作の数が u64 に収まらない");
```

- 上の行は全て `crates/benitoite/src/proof/arith/mod.rs` の `#[cfg(test)] mod tests`（148 行目から）の中である。テストのモジュールの外の行は無い。
- 変更した `integer.rs` と新 `rational.rs` には一致が無い（同じ正規表現で `grep` の終了状態 1）。`as` の数値の変換もテストのモジュールを含めて出力に無い。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.61s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.71s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

`cargo fmt --all -- --check` の初回に `integer.rs`・`mod.rs`・`rational.rs` で差が出たので、`cargo fmt --all` で直してから確かめ直した。clippy の初回は引数の数（8/7）・`match` を `?` にできる形・`while let`・`map_err` の同一関数で失敗したので、`BranchPoint` を足して引数を七つにし、`?` と `while let` へ直してから確かめ直した。

## 計画からのずれと申し送り

- **ずれ 1（整数の判断が消去をやり直す）**: 署名（`close_branch` と `ArithOutcome`）と触るファイルの制約により、`fm.rs` の消去の段の記録を整数の判断へ渡せない。`rational.rs` は有理数の解を選ぶために、同じ消去を事実からもう一度行う。その仕事は枝ごとに数え、O024 の「各枝の再消去」の証拠にした。消去を一度にしたいなら、`fm.rs` に段の記録を返す形を足す変更が別に要る（この単位の触るファイルの外）。
- **ずれ 2（零の割当の近道）**: 全ての上端が非負のときは、後ろ向きの代入を走らせずに零の割当を返す。`equality_does_not_expand_open_branches` の Character の行が、この近道を入れる前は使用数 15,695 で上限 10,000 を超えたためである。上端を一つずつ確かめることが割当の確認であり、確認を省く近道ではない。
- **ずれ 3（重複した鍵の値の統一）**: 有理数の解は鍵の位置ごとに作るので、同じ項の重複した位置（線形化では列が零）の値を最初の位置へ写す。これをしないと、同じ項に違う値を割り当てる割当を R20.34 の反例の実現へ渡す。
- **ずれ 4（R20.32 のテストの期待の移動）**: `proof::arith::tests::fourier_motzkin_reports_rational_feasibility` は `close_branch` が空の `Model` を返すことを確かめていた。この単位の分枝は同じ系を閉じるので、テストを `fm::close_fourier_motzkin` の `Ok(None)` を確かめる形へ移した。テストは消しておらず、「消去と丸めだけが有理数の解のある系を閉じない」契約を保っている。分枝で閉じる側は `branch_and_bound_closes_integer_gap` が確かめる。
- **ずれ 5（`Model` の期待の移動）**: `interval_without_conflict_is_not_closed` と `non_negative_cycle_is_not_closed` は空の割当を期待していた。整数の解がある系に候補の割当を返すのがこの単位の目的なので、空でない割当と全ての事実を満たすことを確かめる形へ移した。閉じないことと証明書の節を足さないことは変えていない。
- **申し送り 1（`fm.rs` のコメント）**: `proof/arith/fm.rs` の冒頭の「整数の分枝は後続の段の仕事である。」は、この単位で分枝を実装したので古くなった。`fm.rs` はこの単位の触るファイルの外なので直していない。取りまとめで「整数の分枝は `integer` が行う」に直す必要がある。
- **申し送り 2（検査器の変異の行）**: 検査器の受理の条件は変えていないので、新しい変異の行は足していない。分枝の受理の条件は既存の `kernel_split_key_out_of_range`・`kernel_split_right_branch`・`cut+1` の表現外の行が、丸めの条件は既存の行 30〜34 が持つ。算術が作った証明書は既存の `check_certificate` だけを入口にする。
- **申し送り 3（深さとスタック）**: 分枝の深さの定数は無いが、`integer::branch_and_bound` は分枝の段数だけ Rust の関数を再帰する。意味の上の深さは steps の上限だけで決まる。深い分枝を長いテストにするときは、Rust のスタックの深さも見る必要がある。
- **申し送り 4（長いテスト）**: この単位が指定する長いテストは無い。既存の長いテストは実行していない（`cargo test -p benitoite --lib proof::` の 7 ignored は既存のもの）。
- **申し送り 5（分枝の数え方）**: 閉じた枝の節を一時の木に積んでから現れる木へ写すので、節の生成と写しの両方を数える。証明書の節の数（`measures.certificate_nodes`）は写した後の木の数で上書きする。届かない節を残さないための実装上の選択であり、受理には関わらない。
- **食い違いの報告**: 依頼文の写しと `units.md`・`detail.md`・`signatures.md` の間に、この単位の完了条件を妨げる食い違いは見つからなかった。`fm.rs` のコメントの古さは文書どうしの食い違いではなく、触るファイルの制約による申し送りである。

## 処置（2026-11-14）

依頼で申し送り 5・4 と呼ばれた二点（この results.md の申し送り 3・1）への処置である。前者は `branch_and_bound` を明示の積み重ね（`Vec`）へ書き換え、後者は `proof/arith/fm.rs` の古いコメントを今の実装に合わせた。深い分枝の長いテストを一つ足した。

### 書き換えの要点

- `proof/arith/integer.rs` の `solve_branch`（分枝の段数だけ再帰する関数）を削除し、`branch_and_bound` の中で `BranchTask` の `Vec` を明示の積み重ねとして回す形にした。要素は三つである。
  - `Solve { next_fact, split }`: 一つの枝を解く。`split` があれば左右の枝を解いて `Split` の節を作る。
  - `AfterLeft { key, cut, next_fact }`: 左の枝を解き終えた後、左の事実を取り消して右の枝を用意する。
  - `AfterRight { key, cut, left }`: 右の枝を解き終えた後、右の事実を取り消して `Split` の節を作る。
- 継続（`AfterLeft`・`AfterRight`）を子の `Solve` より先に積む。子の結果は `completed` に置き、継続の要素が取られたときに読む。葉の `Attempt::Split` は、その場で `Solve { split: Some(..) }` を積む（再帰の末尾呼び出しに当たる部分）。
- 計上: 積み重ねへ要素を積むたびに `Operation::Element` を一回、積む直前に数える。要素は個別の予約を持たない（signatures.md 第1.3節の第4項。探索の積み重ねと同じ扱い）。枝の事実の複製・取り消し、区間・差分・消去・整数の判断の順と回数、`measures` の増分は変えていない。
- 停止の扱い: 子の枝が止まったときは、元の再帰と同じく祖先の枝の事実を取り消す仕事を試してから子の停止を返す。継続の要素を積めなかったときは、その場で枝の事実を取り消してから停止を返す（取り消しも止まったときはその停止を返す）。
- `proof/arith/fm.rs` の冒頭の「整数の分枝は後続の段の仕事である」を「整数の分枝は `integer` が行う」に直した。同じ段落の「閉じないときは呼ぶ側が `Model` として扱う」も、今の呼び先（整数の判断）に合わせた。
- O024 の計上（`each_split_branch_is_counted`）の契約は変えていない。全体の使用数が左右の枝の単独の使用数の和以上であり、片方の枝の事実が他の枝へ漏れないことを、同じテストで確かめている。

変えたファイル（この処置の後）:

- `crates/benitoite/src/proof/arith/integer.rs`（901 行、SHA-256 `f6fb7a0762e5151a1b7d50641408a5e450b40ccef5d5d54561c8d1210c2e7667`）
- `crates/benitoite/src/proof/arith/mod.rs`（1457 行、SHA-256 `d9979b8ab1f2258b85584bdc4a2ebff54070652f5cd3dac63d4e36d7ede9113e`）
- `crates/benitoite/src/proof/arith/fm.rs`（649 行、SHA-256 `6c219551fbdc21ac95e8226ff1000533eb2130b61c9959751913326682ba2acb`）

### 足したテスト

`proof::arith::tests::deep_branching_stops_by_steps_without_recursion`（`#[ignore = "long: 2,000 段以上の分枝の停止"]`）。

- 入力: 三つの鍵 `x`・`y`・`w` と、四つの事実 `2x + w ≤ 1`・`−2x − w ≤ −1`・`2y + w ≤ 0`・`−2y − w ≤ 0`。有理数の解は `x = 1/2`・`y = 0`・`w = 0` だけで、整数の解は無い（二つの等式から `x − y = 1/2` が出る）。四つの行の係数の最大公約数はどれも 1 なので丸めは働かず、消去も矛盾を見つけない。
- 分枝は `x` の切り下げで左へ進み、左の枝で `x` を 0.5 ずつ下げる。整数の点が無いので、この降下は steps の上限まで続く。深さの定数を置く実装は根の枝より先へ進まない。再帰で書いた実装は段数に比例して Rust のスタックを積むので、steps の上限を大きくするとスタックをあふれさせる（依頼の前提）。
- 大きさ: 既定では上限 `500,000,000`、`measures.appended_facts` が 2,000 以上であることを要求する。gc-stress では上限 `60,000,000`、700 以上に下げる（07-03「長い対象と方針の自己検査」と AGENTS.md「テストの運用」）。予備実行で観測した段数は、既定の上限で 2,309、gc-stress の上限で 798 である（どちらも上限まで進んで `Stopped(StepsExhausted)`）。
- 確かめること: `ArithOutcome::Stopped(ProofStop::StepsExhausted)` であること、`usage.used == limit`（steps の上限だけで止まる）、`usage.reserved == 0`、止まった枝に証明書の節を足さない（`tree.node_count() == 0`）、`measures.appended_facts == measures.generated_constraints`（分枝ごとに事実と制約を一つずつ足す）。
- 上限を `u64::MAX` にしない。この入力は整数の点を持たないので、上限を外すと止まらない。停止が steps の上限だけで起きることは、上限を置いた実行で確かめる。

test-audit の作成時の関門:

1. **どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 分枝が数千段に及ぶ問い合わせを、Rust の関数の再帰を積まずに進め、steps の上限だけで `Stopped(StepsExhausted)` になることを守る。深さの定数を置かないこと、止まった枝に証明書の節を足さないことも同じ実行で見る。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。** `solve_branch` の再帰を戻すと、深さに比例して Rust のスタックを積み、この段数では既定のテストのスタックを超えて落ちる。このことは、再帰の実装を一時的に戻して同じテストを走らせ、`thread '...' has overflowed its stack` と `SIGABRT`（終了状態 101）になることで確かめた。深さ・枝の数・入力の長さの独立の上限を足すと、`measures.appended_facts` が要求の段数に届かない。止まり方を `CoefficientRepresentation` に変える、閉じたことにする、止まった枝に `Split` を足すと、結果・使用数・節の数の比較が落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか。** `unbounded_branching_stops_by_steps_only` は二段の分枝だけで、再帰の深さも独立の上限も見分けない。`each_split_branch_is_counted` は枝ごとの仕事の和を見るが、段数は二段である。ほかに千段を超える分枝を走らせるテストは無い。
4. **本番のコードが必要としない差し込み口を要するか。** 要さない。既存の `close_branch` と `KeyTable::from_keys`（公開）、テストの中の `linear`・`with_meter` だけを使う。フラグ・ラッパー・注入の引数は足していない。

### 各コマンドと出力

完了条件の 4 件（各 `cargo test -p benitoite --lib -- --exact <完全名>`）:

```text
test proof::arith::tests::branch_and_bound_closes_integer_gap ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1705 filtered out; finished in 0.01s

test proof::arith::tests::integer_model_is_returned ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1705 filtered out; finished in 0.00s

test proof::arith::tests::each_split_branch_is_counted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1705 filtered out; finished in 0.00s

test proof::arith::tests::unbounded_branching_stops_by_steps_only ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1705 filtered out; finished in 0.00s
```

`cargo test -p benitoite --lib proof::`:

```text
test result: ok. 130 passed; 0 failed; 8 ignored; 0 measured; 1568 filtered out; finished in 0.22s
```

8 ignored のうち一つがこの処置で足した長いテストである（残りは既存の 7 件）。

深い分枝のテスト（既定の構成、`--ignored`。cargo の外側の時間は 15.00s）:

```text
test proof::arith::tests::deep_branching_stops_by_steps_without_recursion ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1705 filtered out; finished in 14.91s
```

同テスト（`--features gc-stress`、`--ignored`。ビルド 15.21s を含む外側の時間は 18.39s）:

```text
test proof::arith::tests::deep_branching_stops_by_steps_without_recursion ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1705 filtered out; finished in 1.85s
```

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.19s
（終了状態 0。外側の時間 19.25s）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 10.83s
（終了状態 0。外側の時間 10.92s）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

`cargo fmt --all -- --check` の初回は、足したテストの前後の空行で差が出た。`cargo fmt --all` で直してから、上の check を通した。

再帰の実装で同じテストを走らせた予備実行（一時的に `solve_branch` を戻した状態。この実行の後に明示の積み重ねの実装へ戻し、`integer.rs` の SHA-256 が上の値と一致することを確かめた）:

```text
running 1 test

thread 'proof::arith::tests::deep_branching_stops_by_steps_without_recursion' (5023420) has overflowed its stack
fatal runtime error: stack overflow, aborting
error: test failed, to rerun pass `-p benitoite --lib`
（終了状態 101。外側の時間 17.82s。うちビルド 16.21s）
```

### 所要

- `cargo build -p benitoite --all-targets`: 19.19s（外側 19.25s）
- `cargo clippy -p benitoite --all-targets -- -D warnings`: 10.83s（外側 10.92s）
- `cargo test -p benitoite --lib proof::`: 0.22s
- 完了条件の 4 件: 4 件で 0.01s 程度
- 深い分枝のテスト（既定）: 14.91s（外側 15.00s）
- 深い分枝のテスト（gc-stress）: 1.85s（外側 18.39s。うちビルド 15.21s）

### 計画からのずれと申し送り

- 積み重ねの要素の計上は、signatures.md 第1.3節の第4項に従い `Operation::Element` の仕事とし、個別の予約を持たない。この追加の仕事は分枝を走らせる全ての実行の使用数を増やすが、O024 の比較（全体が左右の単独の和以上）は変わらない。`unbounded_branching_stops_by_steps_only` の停止の接頭辞の比較も通る。
- 継続の要素を積めなかったときの取り消しは、この処置で決めた扱いである（その場で枝の事実を取り消してから停止を返す）。子の枝が止まったときの祖先の取り消しは、元の再帰の順を保っている。
- 深い分枝のテストは既定で 10 秒を超える（14.91s）ので `#[ignore = "long: ..."]` を付けた。gc-stress では上限と要求の段数を下げ、1.85s で終わる。steps の上限と要求の段数の間には、既定で約 15%、gc-stress で約 14% の余裕がある（予備実行の観測値 2,309 と 798 に対して）。計上の変更で一段当たりの仕事が増えると、同じ上限では要求の段数に届かなくなるので、そのときは上限を見直す。
- 触るファイルは `integer.rs`・`mod.rs`・`fm.rs` の三つである。`rational.rs` は変えていない。`fm.rs` は単位 .33 の元の「触るファイル」の外だが、依頼の申し送り 4 に従ってコメントだけを直した。

## 取りまとめの確かめと判断

- 申し送り 5（分枝の Rust の再帰）は、共通の指示と `AGENTS.md`「再帰の深さ」に反するので、取り込む前に同じ枝で処置させた（上の「処置」の節）。再帰に戻すとスタックがあふれることを担当が確かめた。
- 申し送り 1（`rational.rs` が FM の消去を解の選択のためにもう一度行う）は、仕事を数えているので受け入れ、群 F のレビューで重複の費用を見る。

## 作業末の検査（取りまとめ、群 F の最後の単位）

- work: `scripts/check.sh --level work --base c0ec46b57132b72a7df05586da5c9ebb5e2eb3d1 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally,release_stack`。`selected checks passed`、外側の時間 306 秒。lib は `1674 passed; 0 failed; 32 ignored`、release_stack は 10 件成功。
- DeepSeek の所要: 本体 2,011 秒（出力 199,411）、処置 747 秒（出力 74,682）。
