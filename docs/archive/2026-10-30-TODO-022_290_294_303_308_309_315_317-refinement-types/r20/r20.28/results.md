# R20.28 区間の速い経路の結果

## 基準

- 基準のコミット（B_WORK）: `82f56509c1751e896fcb46f9df3fa257f7e4203f`
- 作業ブランチ: `m014/r20.28`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。
- 変えたファイル:
  - 新 `crates/benitoite/src/proof/arith/mod.rs`
  - 新 `crates/benitoite/src/proof/arith/interval.rs`
  - `crates/benitoite/src/proof/search/mod.rs`
  - `crates/benitoite/src/proof/mod.rs`
- 変えたファイルの SHA-256:
  - `proof/arith/mod.rs`: `00dd2fb86a1f4bd18c8685b1f17fdbedcd1eb4be350a3aaa0eb7df879724cf43`
  - `proof/arith/interval.rs`: `89e771c39c9064b07a94fdc86090756b5c80186b27040d4b93d10884bc53e17a`
  - `proof/search/mod.rs`: `c98ae4d543fae3fcc7757d729085a02a174186a1300903cc6a7ee3cdd85ae10c`
  - `proof/mod.rs`: `216c1cf13fb6f3ccb10c18aed2f04268db1c16e39fb2e06bbdc70fa11d73fc50`

## 実装の概要

- 新 `proof/arith/mod.rs` に `ArithOutcome` と `close_branch` を、signatures.md 第16節の署名のまま置いた。区間の速い経路を試し、閉じれば `Closed`、閉じなければ空の `Model`、計上の停止は `Stopped` を返す。`Derive` の根は `CertificateTree::push_refutation` が作る。
- 新 `proof/arith/interval.rs` に区間の経路を置いた。
  - 事実を先頭から一つずつ読み、係数の非零を一つずつ数える。非零の係数がちょうど一つで ±1 の事実だけを、その鍵の上端（+1、最小）又は下端（−1、最大）に使う。位置は一つずつ数えて進める。
  - 下端が上端を越える鍵を鍵の順に探す。衝突したら、その上端の事実と下端の事実だけを乗数 1 で結合した `Combine` を作る。上端 `u` と下端 `l` の差 `u − l` は `Binary::Sub` で求め、負であることを確かめる。導出した式は `next_fact` の位置へ足し、`CloseLinear(next_fact)` で読む。
  - `i128` の外に出る負号・減算は飽和させず `ProofStop::CoefficientRepresentation` で止める。
- `proof/search/mod.rs` の葉で、定数の矛盾、原子の矛盾の後に区間の経路を呼ぶ。`close_branch` は `&[(u32, Linear)]` を受けるので、`linear_facts` が枝の線形式の事実を位置と係数の列へ写す。係数の写しは一要素ずつ `Operation::Element` で数える。
- 検査器は証明書全体の葉の鍵で線形式の幅を決める。後に調べる枝が葉を足すと幅が増えるため、区間の閉鎖は後に調べる枝が無い（`frames` が空の）葉に限った。幅の合わない節を作らないための条件であり、探索の完全性を狭める側にだけ働く。
- 事実を一つ読むごとに `Operation::Node`、係数の読取り・比較ごとに `Operation::CompareWord`、係数の列の要素を作るごとに `Operation::Element` を、その仕事の直前に数える。結合の節と閉鎖の節の生成は `CertificateTree` が数える。

## 完了条件

各完全名を `cargo test -p benitoite --lib -- --exact <名前>` で実行した。出力の `test result: ok. 1 passed` を写す。

### 1. `proof::arith::tests::interval_conflict_is_closed`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::interval_conflict_is_closed

test proof::arith::tests::interval_conflict_is_closed ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1670 filtered out; finished in 0.04s
```

`x ≤ 0 ∧ 1 ≤ x` の上端 0 と下端 1 の衝突を、二つの事実の `Combine`（乗数 1）と `CloseLinear` で閉じる。導出した式は全ての係数 0・上端 −1 で、`check_certificate` が受理する。

### 2. `proof::arith::tests::interval_path_writes_only_used_facts`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::interval_path_writes_only_used_facts

test proof::arith::tests::interval_path_writes_only_used_facts ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1670 filtered out; finished in 0.00s
```

四つの事実（`x` の上下端と `y` の二つの上端）のうち、衝突する `x` の二つだけが `Derive` の結合の項に現れる。`y` の事実は証明書に書かない。証明書は `Derive` 一つと `closeLinear` 一つで、検査器が受理する。

### 3. `proof::search::tests::arithmetic_contradiction_is_closed`

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::arithmetic_contradiction_is_closed

test proof::search::tests::arithmetic_contradiction_is_closed ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1670 filtered out; finished in 0.00s
```

.25 で `Open` を期待していた行を、区間の経路が閉じる行へ移した。探索の葉で区間の経路が呼ばれ、`Cases` 0・`CloseLinear` 1・`DiscardTodo` 0 の証明書を検査器が受理する。

### 4. `proof::search::tests::length_contradiction_is_closed`

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::length_contradiction_is_closed

test proof::search::tests::length_contradiction_is_closed ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1670 filtered out; finished in 0.00s
```

`len(s) ≤ −1` の葉では区間の経路が閉じない。B03 の葉が `0 ≤ len(s)` を足した後の葉で、上端 −1 と下端 0 の衝突を二つの事実の `Combine` と `CloseLinear` で閉じる。B03 の葉を含む証明書を検査器が受理する。

## 完了条件の外に足したテスト

### `proof::arith::tests::interval_without_conflict_is_not_closed`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::interval_without_conflict_is_not_closed

test proof::arith::tests::interval_without_conflict_is_not_closed ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1670 filtered out; finished in 0.00s
```

`x ≤ 5` と `0 ≤ x` は衝突しない。区間の経路は空の `Model` を返し、証明書の節を一つも足さない。閉じる根拠が無い枝を閉じたとしない契約の主となるテストである。

### `proof::search::tests::interval_close_does_not_ignore_later_leaf_keys`

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::interval_close_does_not_ignore_later_leaf_keys

test proof::search::tests::interval_close_does_not_ignore_later_leaf_keys ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1670 filtered out; finished in 0.00s
```

前提 `(x ≤ 0 ∧ 1 ≤ x) ∨ len(s) ≤ −1` は、左の枝だけを見れば区間の経路で閉じられるが、右の枝は B03 の葉で鍵を増やす。探索は左の枝を閉じたことにせず、開いた枝として止める（閉じた証明書を返す場合は検査器が受理するものに限る）。この条件を外した実装では、このテストは `検査器が受理しなかった: Err(Malformed(LengthMismatch))` で失敗することを確かめた（条件を一時的に外して実行し、直後に戻した）。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `interval_conflict_is_closed` は、一つの鍵の ±1 の事実の上下端が衝突したときに、ちょうど二つの事実の `Combine` と `CloseLinear` で閉じ、検査器が受理することを守る。
   - `interval_path_writes_only_used_facts` は、閉じる根拠に使わなかった事実を証明書に書かないことと、使う二つの事実の選び方を守る。
   - `interval_without_conflict_is_not_closed` は、衝突しない枝を閉じたとしないこと（`Closed` を返さず、証明書の節を足さないこと）を守る。
   - `arithmetic_contradiction_is_closed` は、探索の葉が区間の経路を呼び、閉じた証明書を検査器が受理することを守る（.25 の期待の移し替え）。
   - `length_contradiction_is_closed` は、B03 の葉で鍵が増えた後の幅でも、区間の経路の `Derive` が検査器の `linearCombination` の幅の条件を満たすことを守る。
   - `interval_close_does_not_ignore_later_leaf_keys` は、後に調べる枝が葉の鍵を増やすときに、探索が検査器に拒否される証明書を `Closed` として返さないことを守る。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - 上下端の向きを取り違える、上端の最小・下端の最大を選ばない、係数 ±1 の判定を飛ばす、`Combine` の乗数を 1 以外にする、係数の列を `keys.len()` で作らない、`CloseLinear` の位置を `next_fact` にしない、のいずれかで `interval_conflict_is_closed` が失敗する（閉じない、又は検査器が拒否する）。
   - 全ての事実を結合の項に入れる、衝突しない事実も証明書に書く、`Derive` を余分に足すと `interval_path_writes_only_used_facts` が失敗する。
   - 衝突が無いのに `Closed` を返す、又は証明書の節を足すと `interval_without_conflict_is_not_closed` が失敗する。
   - 探索の葉から区間の経路の呼び出しを外すと `arithmetic_contradiction_is_closed` が `Open` になって失敗する。`next_fact` や事実の位置を取り違えると検査器が拒否する。
   - B03 の葉を足す前又は鍵を足す前に閉じる、`Derive` の幅を現在の鍵の幅にしないと `length_contradiction_is_closed` が失敗する（閉じない、又は `LengthMismatch`）。
   - 後に調べる枝の有無を見ずに区間の閉鎖を許すと `interval_close_does_not_ignore_later_leaf_keys` が失敗する（上で実際に `LengthMismatch` を確かめた）。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   - 既存の探索のテストは、定数の矛盾（全ての係数 0）と無関係な `≠` の選言だけで閉じる。一つの鍵の ±1 の事実の上下端の衝突を作らず、`Derive` の節も現れない。したがって、区間の経路の正しさも、使わない事実を書かないことも、既存のテストは通らない。
   - `length_fact_is_added` は B03 の葉が `0 ≤ len(s)` を枝へ入れるところまでで止まり、閉鎖を確かめない。`disjunction_right_branch_does_not_see_the_left_facts` は閉じない枝（全ての係数 0・上端 0）を `Open` とするが、±1 の上下端が衝突しない枝を閉じないことは確かめない。
   - 後に調べる枝が葉の鍵を増やす場面は、既存のテストに無い。`length_fact_is_added` は枝が一つだけで、ほかの枝の葉の鍵を見ない。
   - 一つの契約につき主となるテストを一つ置き、`interval_without_conflict_is_not_closed` と `interval_close_does_not_ignore_later_leaf_keys` はそれぞれ別の契約（偽の閉鎖をしないこと、検査器に拒否される証明書を返さないこと）の主となるテストである。同じ契約を同じ呼び出しで繰り返す行は置いていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   要さない。`close_branch`・`linear_facts` は探索の本番の経路がそのまま使う。テストは本番の `close_branch` と `search` を呼び、テストの補助（`keys_for`・`check_closed`・`derive_nodes`）は `#[cfg(test)] mod tests` の中だけにある。`interval` は `arith` の非公開の子モジュールであり、公開の範囲を広げていない。

## 共通の指示の 9 の grep

```text
$ git diff 82f56509c1751e896fcb46f9df3fa257f7e4203f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（出力なし。終了状態 1）
```

新ファイルは未追跡なので、上の差分に含まれない。同じパターンを新ファイルへ直接当てた結果は次の 10 行で、すべて `proof/arith/mod.rs` の `#[cfg(test)] mod tests`（58 行目から）の中である。テストのモジュールの外の行は無い。

```text
$ grep -nE '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))' crates/benitoite/src/proof/arith/mod.rs crates/benitoite/src/proof/arith/interval.rs
crates/benitoite/src/proof/arith/mod.rs:110:            pred_linear_keys(premise, &mut terms, Phase::Normalize, meter).expect("前提の鍵");
crates/benitoite/src/proof/arith/mod.rs:111:            pred_linear_keys(goal, &mut terms, Phase::Normalize, meter).expect("結論の鍵");
crates/benitoite/src/proof/arith/mod.rs:112:            KeyTable::from_keys(terms, Phase::Normalize, meter).expect("鍵の表")
crates/benitoite/src/proof/arith/mod.rs:141:                    .expect("反証の節の計上")
crates/benitoite/src/proof/arith/mod.rs:149:                .expect("証明書の節の計上")
crates/benitoite/src/proof/arith/mod.rs:154:            match tree.set_root(certificate, meter).expect("根の計上") {
crates/benitoite/src/proof/arith/mod.rs:179:            match tree.refutation(index).expect("反証の節") {
crates/benitoite/src/proof/arith/mod.rs:182:                        found.push((terms.clone(), expected.clone()));
crates/benitoite/src/proof/arith/mod.rs:215:        let (terms, expected) = derives.first().expect("Derive がある");
crates/benitoite/src/proof/arith/mod.rs:243:        let (terms, expected) = derives.first().expect("Derive がある");
```

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::arith

running 3 tests
test proof::arith::tests::interval_without_conflict_is_not_closed ... ok
test proof::arith::tests::interval_conflict_is_closed ... ok
test proof::arith::tests::interval_path_writes_only_used_facts ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1668 filtered out; finished in 0.01s
```

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.21s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.29s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

参考として `cargo test -p benitoite --lib proof::` を実行し、`96 passed; 0 failed; 7 ignored` だった。完了条件のテストはすべて `test result: ok. 1 passed` である。

## 計画からのずれと申し送り

- **ずれ 1（葉で呼ぶ一行）**: `close_branch` の署名が `facts: &[(u32, Linear)]` を受けるので、探索は枝の事実から線形式を写す `linear_facts` を必要とした。また、検査器が証明書全体の葉の鍵で幅を決めるため、区間の閉鎖を「後に調べる枝が無い（`frames` が空の）葉」に限った。したがって、葉の呼び出しは一行ではなく、補助と条件を含む。理由は、後に調べる枝が葉を足すと幅が変わり、検査器が `LengthMismatch` で拒否する証明書を探索が `Closed` として返してしまうからである。`interval_close_does_not_ignore_later_leaf_keys` がこの条件を守る。
- **ずれ 2（完了条件の外のテスト）**: `interval_without_conflict_is_not_closed`（偽の閉鎖をしない）と `interval_close_does_not_ignore_later_leaf_keys`（検査器に拒否される証明書を返さない）を足した。前者は「閉じなかった枝を閉じたとする」弱め方の主となる退行テストであり、後者は上の幅の条件の退行テストである。
- **ずれ 3（`Model` の内容）**: 区間の速い経路だけでは整数の割当を作らないので、閉じないときは空の `Model` を返す。探索は空の `Model` を「閉じなかった」として扱う。割当を作るのは .30 以降である。
- **ずれ 4（幅の埋め方）**: 探索の側の事実の係数の並びは、初期の式から作った `Linear` が葉の鍵を足した後の幅より短いことがある。区間の経路は、短い並びの末尾を 0 として読み、`Derive` の期待する式は現在の `keys.len()` の幅で 0 を一つずつ作る。証明書に書くのは期待する式だけで、検査器の側の事実は検査器が最終の幅で正規化したものである。この単位の閉鎖は後に調べる枝が無い葉に限るので、現在の幅は検査器の最終の幅と一致する。
- **申し送り 1（分枝の中の算術）**: 区間の閉鎖を `frames` が空の葉に限ったので、分枝の途中で区間の経路だけでは閉じられる枝は、いまは `Open` として止まる。.29 の Character の順序の行は分枝を含まないので影響しない。.30 の Fourier–Motzkin を分枝の中で使うときは、葉の鍵を先に固定して正規化し直すか、探索の全体の後に証明書の導出の幅を作り直す必要がある。
- **申し送り 2（`interval_close_does_not_ignore_later_leaf_keys` の期待）**: このテストは、将来、幅の食い違いを別の方法（葉の鍵を先に固定する、証明書を組み直す）で直したときに、`Closed` を返す側へ期待を移してよい。いまは「`Closed` を返すなら検査器が受理する」という不変条件だけを確かめ、`Open` も成功としている。
- **食い違いの報告**: 写しと文書の間に、この単位の実装を妨げる食い違いは見つからなかった。units.md の「葉で呼ぶ一行」は、上の理由で補助と条件を含む形になった（計画からのずれ 1）。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 902 秒。
- 点検: 一つの鍵だけを持つ係数 ±1 の事実の上下端の衝突から、使った二つの事実の `Combine` と `CloseLinear` で閉じる。衝突が無ければ閉じたとしない。飽和で求めない。
- 取りまとめの記録（ずれ 1・申し送り 1）: 証明書の鍵の表は Lean の `Certificate.keys`（前提・結論・証明書の木の順の追加の鍵）で決まるので、探索の途中で導出の式の幅を決めると、後の枝が葉の鍵を足したときに幅が合わない。この単位は区間の閉鎖を後に調べる枝の無い葉に限って避けた（完全性を狭める側。検査器に拒否される証明書は返さない）。分枝の中の算術（.30 の Fourier–Motzkin）の前に、幅の決め方（探索の後に導出の式を最終の鍵の表で作り直す、又は葉の鍵を先に固定する）を取りまとめが処理系の設計として決める。
- 完了条件の 4 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base 82f56509c1751e896fcb46f9df3fa257f7e4203f --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 142.38 秒。lib は `1640 passed; 0 failed; 31 ignored`。
