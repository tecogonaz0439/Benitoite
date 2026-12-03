# R20.29 差分の速い経路の結果

## 基準

- 基準のコミット（B_WORK）: `b8eb74a6c52fe3a14cdab0910f6e3693535858b9`
- 作業ブランチ: `m014/r20.29`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。
- 変えたファイル:
  - 新 `crates/benitoite/src/proof/arith/difference.rs`
  - `crates/benitoite/src/proof/arith/mod.rs`
  - `crates/benitoite/src/proof/search/mod.rs`
- 変えたファイルの SHA-256:
  - `proof/arith/difference.rs`: `6fdc0e1077fe4b5ba2673aa89d9601a605f21c9ce164fddde47dc171a2c5edd3`
  - `proof/arith/mod.rs`: `7c4b324c8180f0b1076d62874a6c292341908e689533e7307fad79a4ea455a44`
  - `proof/search/mod.rs`: `9e3bfb54e2642709fb13e9c7f936b1f07e56c8cd8db2c8e33ea6fc330a5ec410`

## 実装の概要

- 新 `proof/arith/difference.rs` に差分の速い経路を置いた。
  - 事実を先頭から一つずつ読み、非零の係数を一つずつ数える。係数 `+1` を一つ持つ事実を「定数 → 鍵」、`−1` を一つ持つ事実を「鍵 → 定数」、`+1` と `−1` を一つずつ持つ事実を「鍵 → 鍵」の辺にする。節点は鍵の表の位置と、定数を表す最後の節点（位置は `keys.len()`）である。
  - 全ての節点の距離を 0 から始める Bellman–Ford の緩和を、節点の数だけ繰り返す。最後の回でも距離が下がる辺があれば負の閉路がある。閉路は直前の緩和の辺を節点の数だけ辿って取り出し、閉路の上端の和が負であることを確かめる。
  - 閉路の辺の事実を乗数 1 で結合した `Derive` を `next_fact` の位置へ足し、`CloseLinear(next_fact)` で閉じる。期待する式は幅 `keys.len()` の全て零の係数を持つ。
  - 事実を一つ読むごとに `Operation::Node`、係数を一つ読むごとと比較するごとに `Operation::CompareWord`、辺の生成に `Operation::Element`、緩和の辺の読み出しに `Operation::Edge` を、その仕事の直前に数える。距離と直前の辺の配列の要素、結合の項、期待する式の係数も一要素ずつ `Operation::Element` で数える。
  - 上端の和が `i128` の外に出るなら、飽和させず `ProofStop::CoefficientRepresentation` で止める。緩和の回数に独自の上限は置かない（上限は計上器の steps だけが決める）。
- `proof/arith/mod.rs` の `close_branch` は、区間の経路が閉じないときに差分の経路を試す。閉じれば `Closed`、閉じなければ空の `Model`、計上の停止は `Stopped` を返す。`ArithOutcome` と `close_branch` の署名は変えていない。
- `proof/search/mod.rs` の葉で、算術の閉鎖を許す条件を「後に調べる枝が無い」に直した。
  - R20.28 は `frames.is_empty()` で「後に調べる枝が無い」を表していたが、これは右の枝を調べている最中（`cases` の `CasesRight`）も閉鎖を止める。`CasesRight` は左の枝を調べ終えており、その `cases` に後に調べる枝は無い。
  - 右の枝をまだ調べていない `cases` の数を `later` で持ち、`later == 0` のときだけ導出の節を書く。`CasesLeft` を積むときに増やし、左の枝が閉じて `CasesRight` に替わるときに減らす。`later == 0` なら、これから葉の鍵を足す枝は無いので、証明書全体の鍵の幅は今の `keys.len()` で確定する。
  - この条件の下で、Character の順序の行は実際に差分の経路で閉じる。探索が作った証明書を `check_certificate` が受理することをテストで確かめた。
- `proof/search/mod.rs` の `mod tests` では、R20.29 の Character の行を足し、R20.27 の行の期待のコメントを `character_order_contradiction_is_closed` へ書き換えた。`derive_steps` はテストのモジュールの中だけの補助で、本番の公開の範囲を広げていない。
- 検査器（`proof/kernel/`）と Lean の `Certificate.check`・`CertificateKernel.check` の受理の条件は変えていない。差分の経路は `Derive`（`Combine`）と `CloseLinear` の節を足すだけで、受理は既存の検査器に任せる。したがって、受理の条件を外す変異の行はこの単位では足していない。差分の経路が作る証明書は、既存の条件（`Combine` の事実の参照と乗数の非負性・係数の幅、`CloseLinear` の全て零の係数と負の上端）で検査される。

## 完了条件

各完全名を `cargo test -p benitoite --lib -- --exact <名前>` で実行した。出力の `test result: ok. 1 passed` を写す。

### 1. `proof::arith::tests::negative_cycle_is_closed`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::negative_cycle_is_closed

running 1 test
test proof::arith::tests::negative_cycle_is_closed ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1674 filtered out; finished in 0.00s
```

前提 `x − y ≤ 0 ∧ y − z ≤ 0 ∧ z − x ≤ −1` の三つの事実を辺とするグラフの負の閉路を、三つの事実の乗数 1 の `Combine` と `CloseLinear` で閉じる。導出した式は全ての係数 0・上端 −1 で、`check_certificate` が受理する。区間の経路は二つの非零の係数を持つ事実を辺にしないので、この行は差分の経路だけが閉じる。

### 2. `proof::arith::tests::non_negative_cycle_is_not_closed`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::non_negative_cycle_is_not_closed

running 1 test
test proof::arith::tests::non_negative_cycle_is_not_closed ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1674 filtered out; finished in 0.00s
```

前提 `x − y ≤ 0 ∧ y − z ≤ 0 ∧ z − x ≤ 0` は閉路の上端の和が 0 であり、矛盾ではない。差分の経路は空の `Model` を返し、証明書の節を一つも足さない。0 の閉路を負の閉路として閉じる実装は、この行で落ちる。

### 3. `proof::search::tests::character_order_contradiction_is_closed`

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::character_order_contradiction_is_closed

running 1 test
test proof::search::tests::character_order_contradiction_is_closed ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1674 filtered out; finished in 0.02s
```

前提 `a < b ∧ b < a` を探索する。B11 の葉が `a < b → code(a) < code(b)` と `b < a → code(b) < code(a)` を足し、最後に調べる枝で `code(a) − code(b) ≤ −1` と `code(b) − code(a) ≤ −1` の二つの事実が揃う。差分の経路が二つの事実を乗数 1 で結合し、全ての係数 0・上端 −2 の式を `Derive` で足して `CloseLinear` で閉じる。探索が作った証明書を `check_certificate` が受理する。この行は `derive_steps` で「二つの事実を乗数 1 で結合した、全ての係数 0・上端が負の節」があることをも確かめる。差分の経路を呼ばない実装（及び `frames.is_empty()` のままの実装）では、この節が無いので落ちる。

## 完了条件の外に足したテスト

### `proof::arith::tests::negative_cycle_with_single_variable_edges_is_closed`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::negative_cycle_with_single_variable_edges_is_closed

running 1 test
test proof::arith::tests::negative_cycle_with_single_variable_edges_is_closed ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1674 filtered out; finished in 0.00s
```

前提 `x − y ≤ −1 ∧ y ≤ 0 ∧ −x ≤ 0` の `y ≤ 0` と `−x ≤ 0` は一変数の ±1 の事実であり、定数との差の辺になる。差分の経路は `定数 → y → x → 定数` の負の閉路を三つの事実の乗数 1 の結合で閉じ、検査器が受理する。区間の経路は `y` の上端と `x` の下端を見るだけで閉じない。単位の目的の「一変数の ±1 の式を辺とする」を確かめる行である。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `negative_cycle_is_closed` は、二つの鍵の差の事実から成る負の閉路を、閉路の辺の事実だけの乗数 1 の `Combine` と `CloseLinear` で閉じ、検査器が受理することを守る。辺の向き（`x − y ≤ c` を `y → x` にする）と上端の符号、期待する式の幅もここで確かめる。
   - `non_negative_cycle_is_not_closed` は、閉路の上端の和が 0 の枝を閉じたとしないこと（`Closed` を返さず、証明書の節を足さないこと）を守る。
   - `negative_cycle_with_single_variable_edges_is_closed` は、一変数の ±1 の事実を「定数との差」の辺にすることと、その辺を含む閉路を閉じることを守る。
   - `character_order_contradiction_is_closed` は、探索の葉で差分の経路が呼ばれ、B11 の符号位置の事実の負の閉路が証明書になり、全体の鍵の幅が確定した葉でだけ閉じることを守る（R20.27 の Character の行の閉鎖）。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - `x − y ≤ c` の辺の向きを取り違える、上端の符号を逆にする、乗数を 1 以外にする、期待する式の係数を `keys.len()` の幅で作らない、`CloseLinear` の位置を `next_fact` にしない、のいずれかで `negative_cycle_is_closed` が落ちる（閉じない、又は検査器が拒否する）。
   - 0 の閉路を `bound < 0` ではなく `bound ≤ 0` で閉じる、飽和した値で閉じる、`Model` の代わりに `Closed` を返すと `non_negative_cycle_is_not_closed` が落ちる。
   - 一変数の `+1` と `−1` の辺の向きを入れ替える、又は一変数の事実を辺にしないと `negative_cycle_with_single_variable_edges_is_closed` が落ちる。
   - 探索の葉から `close_branch` の呼び出しを外す、`close_branch` から差分の経路を外す、又は閉鎖の条件を `frames.is_empty()` に戻すと、`character_order_contradiction_is_closed` は二つの差の事実の結合の節を見つけられずに落ちる。閉鎖の条件を「後に調べる枝がある」ときまで広げると、幅の合わない証明書を作り、`assert_checked` が `LengthMismatch` で落ちる（R20.28 の `interval_close_does_not_ignore_later_leaf_keys` も同じ側を守る）。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   - 区間のテスト（`interval_conflict_is_closed`・`interval_path_writes_only_used_facts`・`interval_without_conflict_is_not_closed`）は一つの鍵の上下端だけを使い、二つの鍵の差の辺も、定数との差の辺を含む閉路も作らない。したがって、差分の辺の向き・一変数の辺・0 の閉路の扱いは区間のテストでは通らない。
   - 探索の既存のテストは、定数の矛盾・原子の矛盾・区間の閉鎖で閉じるか、`Open` を期待する。`interval_close_does_not_ignore_later_leaf_keys` は後に調べる枝がある場合の幅の食い違いを守るが、`CasesRight` だけが残る葉での閉鎖は作らない。Character の既存の行 `character_order_moves_to_codes` は葉の事実が入るところまでで止まり、閉鎖を確かめない。
   - 一つの契約につき主となるテストを一つ置いた。`negative_cycle_is_closed` と `negative_cycle_with_single_variable_edges_is_closed` は同じ「負の閉路で閉じる」契約の別の辺の形（二つの鍵の差と、一変数の差）を守る行であり、`non_negative_cycle_is_not_closed` は「閉じない」側の契約、`character_order_contradiction_is_closed` は探索との接続の契約の主となるテストである。同じ呼び出しを繰り返す行は置いていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   要さない。`close_branch` と `difference` は探索の本番の経路がそのまま使う。`difference` は `arith` の非公開の子モジュールであり、公開の範囲を広げていない。`sub`（arith のテスト）と `derive_steps`（search のテスト）は `#[cfg(test)] mod tests` の中だけにあり、本番のコードからは呼ばれない。テストは本番の `close_branch`・`search`・`check_certificate` を直接呼ぶ。

## 共通の指示の 9 の grep

```text
$ git diff b8eb74a6c52fe3a14cdab0910f6e3693535858b9 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+        let (terms, expected) = derives.first().expect("Derive がある");
+        let (terms, expected) = derives.first().expect("Derive がある");
+        let certificate = tree.certificate(CertIx(0)).expect("証明書の根の節が無い");
+            match tree.refutation(index).expect("反証の節が無い") {
+                        found.push((terms.clone(), expected.clone()));
+            left: a.clone(),
+            right: b.clone(),
```

7 行のすべてが `#[cfg(test)] mod tests` の中である（`proof/arith/mod.rs` の 2 行と `proof/search/mod.rs` の 5 行）。テストのモジュールの外の行は無い。新ファイル `difference.rs` は未追跡なので上の差分に含まれない。同じパターンを新ファイルへ直接当てた結果は次のとおりで、出力は無い（終了状態 1）。

```text
$ grep -nE '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))' crates/benitoite/src/proof/arith/difference.rs
（出力なし。終了状態 1）
```

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::arith

running 6 tests
test proof::arith::tests::interval_without_conflict_is_not_closed ... ok
test proof::arith::tests::non_negative_cycle_is_not_closed ... ok
test proof::arith::tests::negative_cycle_with_single_variable_edges_is_closed ... ok
test proof::arith::tests::interval_conflict_is_closed ... ok
test proof::arith::tests::negative_cycle_is_closed ... ok
test proof::arith::tests::interval_path_writes_only_used_facts ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1669 filtered out; finished in 0.00s
```

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.59s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.45s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

参考として `cargo test -p benitoite --lib` を実行し、`1644 passed; 0 failed; 31 ignored`（外側の時間 90.55 秒）だった。完了条件のテストはすべて `test result: ok. 1 passed` である。

## 計画からのずれと申し送り

- **ずれ 1（探索の閉鎖の条件）**: units.md の「触るファイル」は `proof/search/mod.rs` を「`mod tests` の .27 の行の期待の書き換えだけ」としているが、完了条件の 3 番目（Character の行の閉鎖）を差分の経路で満たすには、探索の葉で算術を許す条件を直す必要があった。R20.28 の `frames.is_empty()` は「後に調べる枝が無い」より強く、`cases` の右の枝を調べている葉でも閉鎖を止める。そのため、右の枝をまだ調べていない `cases` の数 `later` を持ち、`later == 0` で許す形にした。この条件の下では、これから葉の鍵を足す枝が無いので、証明書全体の鍵の幅は今の `keys.len()` で確定する。R20.28 の `interval_close_does_not_ignore_later_leaf_keys` は `later > 0` の葉で閉じないので、いまも `Open` を返す（実行して確かめた）。差分の経路を呼ぶだけでは Character の行は差分の節を持たない（探索はほかの補題の葉でも閉じる）ため、条件を直さないと「差分の経路を外すと落ちる」テストにならない。この変更は `proof/search/mod.rs` の本番のコードに及ぶので、取りまとめの確認を要する。
- **ずれ 2（完了条件の外のテスト）**: `negative_cycle_with_single_variable_edges_is_closed` を足した。単位の目的の「一変数の ±1 の式を辺とする」を確かめる行であり、完了条件の二つの arith テストは二つの鍵の差の辺だけを使う。テストの数は 1 増えた。
- **ずれ 3（Character の証明書の幅）**: Character の行の証明書は、B11 の葉が同じ鍵（`code(a)`・`code(b)`）を枝ごとに足すため、鍵の表に重複が残り、最終の幅は 127 になった。差分の結合の節はその幅の全て零の係数を持ち、検査器が受理する。幅を探索の途中で決めないことの確認であり、幅の決め方の一般の直し（.30 の前）は取りまとめの判断に残る。
- **ずれ 4（`Model` の内容）**: 差分の経路も整数の割当を作らないので、閉じないときは空の `Model` を返す。探索は空の `Model` を「閉じなかった」として扱う。割当を作るのは .30 以降である。
- **申し送り 1（差分の計算量と完全性）**: Bellman–Ford は節点の数 × 辺の数を緩和する。上限は計上器の steps だけが決め、独自の回数の上限は置いていない。大きな枝では steps の超過で `Stopped` になる。差分の経路が閉じない枝は `Model` を返して次の葉へ進むので、そこで探索は止まらない。ただし、後に調べる枝がある葉では算術を試さない（幅の確定のため）ので、その分だけ閉じられる枝を `Open` として残すことがある（R20.28 と同じ側の制限）。
- **申し送り 2（幅の条件）**: `later == 0` は「後に調べる枝が無い」の十分条件である。将来、`cases` 以外の仕組みで後に葉の鍵を足す枝を作るときは、同じ条件を広げる必要がある。.30 の Fourier–Motzkin を分枝の中で使うときは、葉の鍵を先に固定するか、探索の後に導出の式の幅を作り直すかを取りまとめが決める（R20.28 の申し送りと同じ）。
- **食い違いの報告**: units.md の「触るファイル」の括弧と完了条件 3 番目の間に、上のずれ 1 の食い違いがある。完了条件と R20.28 の申し送り（「後に調べる枝の無い葉」）を正として実装し、ずれとして報告する。写しと文書のその他の食い違いは見つからなかった。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 1,249 秒。
- 点検: `x − y ≤ c` と一変数の ±1 の式を辺とするグラフの負の閉路（`bound < 0`）を、閉路の辺の事実の乗数 1 の `Combine` と `CloseLinear` で閉じる。緩和の回数に独立の上限を置かない。
- ずれ 1 の受け入れ（取りまとめの判断）: 算術を許す条件を、R20.28 の「枝の積み重ねが空」から「右の枝を調べていない `cases` の数が 0」に直した。後に葉の鍵を足す枝が無い場合の十分条件で、検査器が受理しない証明書を返さない（`interval_close_does_not_ignore_later_leaf_keys` は今も `Open`）。幅の決め方の一般の直しは単位 R20.29a（証明書の二段の組み立て）で行う。
- 完了条件の 3 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base b8eb74a6c52fe3a14cdab0910f6e3693535858b9 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 106.74 秒。lib は `1644 passed; 0 failed; 31 ignored`。
