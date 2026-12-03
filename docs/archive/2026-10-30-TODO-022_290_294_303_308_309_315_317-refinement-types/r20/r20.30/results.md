# R20.30 Fourier–Motzkin の結果

## 基準

- 基準のコミット（B_WORK）: `51b589e76699dc2b9fb66c9d2f7e88be1bd624ef`
- 作業ブランチ: `m014/r20.30`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。
- 変えたファイル:
  - 新 `crates/benitoite/src/proof/arith/fm.rs`（521 行）
  - `crates/benitoite/src/proof/arith/mod.rs`（`mod fm;` と消去の呼び出し、`mod tests` のテスト追加）
- 変えたファイルの SHA-256:
  - `proof/arith/fm.rs`: `2ab730af1c466cc45a1695f39b7762930fd6b4cacd4b9e83adeb45c51ba6a92d`
  - `proof/arith/mod.rs`: `04ce33f1ef039e25b1a588c4d642a97174973727298367350baae40205319b8d`

## 実装の概要

- 枝の事実を鍵の位置の係数と上端の式に写し、鍵を先頭から一つずつ消す。消す鍵の
  係数の符号で式を正・負・零に分け、正と負の組ごとに、相手の係数の絶対値を乗数に
  して `combine` の式を作る。`a·x + p ≤ b`（`a > 0`）と `c·x + q ≤ d`（`c < 0`）から
  `(−c)·前 + a·後` を作るので、乗数 `−c` と `a` はどちらも正の整数であり、x の係数は
  0 になる。係数の積と和は保存幅 `i128` で求め、収まらなければ飽和させずに
  `ProofStop::CoefficientRepresentation` で止める。
- 正と負のどちらか一方しか無い鍵は、値をその側へ十分に取れば残りの式を満たすので、
  その鍵を持つ式を落として先へ進む。零係数の式はそのまま次の段へ運ぶ。
- 全ての係数が 0 で上端が負の式が得られたら、その式から親を辿り、閉じる根拠に使った
  組の連鎖だけを `Derive` の節に書く。使わなかった組は証明書に書かない。導出した式の
  位置は `next_fact` から作った順に一つずつ進め、最後の式の位置を `CloseLinear` が読む。
- 導出の期待する式は、区間・差分の経路と同じくこの枝の鍵の位置を持つ中間の形で
  記録する。探索の組み立ての段が最終の鍵の表へ写すので、FM のための別の書き出しの
  経路は作っていない。
- 矛盾が無ければ有理数の解があるので `Ok(None)` を返し、`close_branch` が
  `ArithOutcome::Model(Vec::new())` にする。`2·x ≤ 1 ∧ 1 ≤ 2·x` のように有理数の解
  だけを持つ系もここでは閉じない（整数の丸め・分枝は R20.32・.33 の範囲）。
- 全ての事実の上端が非負なら、全ての鍵を 0 にした割当が全ての事実を満たす
  （`0 ≤ 上端`）。これは有理数（と整数）の解なので、消去をせずに閉じないと返す。
  解を一つ見つけただけで、閉じたとは言わない。この近道は省略ではなく、全事実の
  上端を一つずつ読んで数える。
- 計上: 事実を一つ読むごとに `Operation::Node`、係数を一つ作るごとに
  `Operation::Element`、係数と上端の比較ごとに `Operation::CompareWord` を、その
  仕事の直前に数える。組を一つ作るごとに `Node` を二回（二つの式）と `Element` を
  一回（新しい式の枠）、結合の係数ごとに積・和の固定幅演算と `Element` を数える。
  捨てた組も作った数の分だけ数える。組の数が上限に届けば計上器が
  `StepsExhausted` を返し、`ArithOutcome::Stopped` として止まる。
- 検査器（`proof/kernel/`）と Lean の `CertificateKernel.check`・`Certificate.check` の
  受理の条件は変えていない。FM が作った証明書は既存の `check_certificate` だけを
  入口にする。受理の条件を外す変異の行は、この単位が検査器を変えないので足していない
  （既存の `proof::kernel::tests::rejects_malformed_certificates` の表がそのまま効く）。

## 完了条件

各完全名を `cargo test -p benitoite --lib -- --exact <名前>` で実行した。出力の
`test result: ok. 1 passed` を写す。

### 1. `proof::arith::tests::fourier_motzkin_closes_linear_contradiction`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::fourier_motzkin_closes_linear_contradiction

test proof::arith::tests::fourier_motzkin_closes_linear_contradiction ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1696 filtered out; finished in 0.00s
```

`2·x + 2·y ≤ 0 ∧ −x − y ≤ −1` を FM が一つの `Combine` で閉じる。消す鍵の係数が
2 と −1 で大きさが違うので、正の式の乗数は 1（相手の負の係数の絶対値）、負の式の
乗数は 2（相手の正の係数）になる。乗数を入れ替える実装では係数が 0 にならず、
このテストは `ArithOutcome::Model` を受けて落ちる（作業中に一時的に入れ替えて
確かめた）。区間と差分の経路が閉じないことも同じテストで確かめた。証明書の
`Derive` は事実 `0` と `1` を乗数 1 と 2 で結合し、全ての係数 0・上端 −2 の式を
作る。`check_certificate` が受理する。比べる入口は Lean の `LinearStep.check`
（`linearCombination`）と `Certificate.check` である。

### 2. `proof::arith::tests::fourier_motzkin_reports_rational_feasibility`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::fourier_motzkin_reports_rational_feasibility

test proof::arith::tests::fourier_motzkin_reports_rational_feasibility ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1696 filtered out; finished in 0.00s
```

`2·x ≤ 1 ∧ 1 ≤ 2·x`（x = 1/2）は有理数の解だけを持つ。FM は x を消して恒真の式
`0 ≤ 0` を作り、これを捨てて `ArithOutcome::Model`（空の割当）を返す。証明書の節は
一つも足さない。区間と差分の経路が閉じないことも同じテストで確かめた。比べる入口は
`ArithOutcome`（`close_branch`）である。

### 3. `proof::arith::tests::value_dependent_bounds_are_closed`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::value_dependent_bounds_are_closed

test proof::arith::tests::value_dependent_bounds_are_closed ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1696 filtered out; finished in 0.00s
```

`local + arg ≤ 1 ∧ 1 ≤ local ∧ 1 ≤ arg`（`Local`・`ArgSlot` の鍵。O136）を FM が
二つの `Combine` で閉じる。鍵の表の先頭二つが `Local(BindingId(9))` と
`ArgSlot { call: NodeId(3), index: 0 }` であることも確かめた。`check_certificate` が
受理する。比べる入口は Lean の `LinearStep.check` と `Certificate.check` である。

### 4. `proof::arith::tests::three_variable_sum_needs_elimination`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::three_variable_sum_needs_elimination

test proof::arith::tests::three_variable_sum_needs_elimination ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1696 filtered out; finished in 0.00s
```

`x + y ≤ 1 ∧ 1 ≤ x ∧ 1 ≤ y` は区間と差分の経路では閉じず、FM の二回の消去で閉じる。
証明書には二つの `Combine`（`x` を消して `y ≤ 0`、次に `y` を消して全ての係数 0・
上端 −1）があり、`check_certificate` が受理する。比べる入口は Lean の
`LinearStep.check` と `Certificate.check` である。

### 5. `proof::arith::tests::fourier_motzkin_writes_only_used_pairs`（追加）

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::fourier_motzkin_writes_only_used_pairs

test proof::arith::tests::fourier_motzkin_writes_only_used_pairs ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1696 filtered out; finished in 0.00s
```

`x + y ≤ 1 ∧ −x − y ≤ −1 ∧ 3·y ≤ 0 ∧ 2 ≤ 2·y` で、最初の二つの式の組は消去の段で
作られるが恒真の式になるので捨てる。矛盾は `3·y ≤ 0` と `2 ≤ 2·y` の組から導かれ、
乗数は 2 と 3（係数の大きさが違う）になり、証明書の `Derive` はその一組
（項 `(2, 2)` と `(3, 3)`）だけを持つ。使わなかった組を書き足す退行と、乗数を
入れ替える退行の両方を捕まえる（作業中に一時的に入れ替えて、このテストが
`ArithOutcome::Model` で落ちることを確かめた）。`check_certificate` が受理する。
比べる入口は Lean の `LinearStep.check` と `Certificate.check` である。

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::arith

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1686 filtered out; finished in 0.00s
```

```text
$ cargo test -p benitoite --lib proof::search

test result: ok. 34 passed; 0 failed; 1 ignored; 0 measured; 1662 filtered out; finished in 0.04s
```

```text
$ cargo test -p benitoite --lib proof::

test result: ok. 122 passed; 0 failed; 7 ignored; 0 measured; 1568 filtered out; finished in 0.28s
```

```text
$ cargo test -p benitoite --lib

test result: ok. 1666 passed; 0 failed; 31 ignored; 0 measured; 0 filtered out; finished in 91.86s
```

`proof::search` の `equality_does_not_expand_open_branches` は、FM を足した直後は
`Character の x == y` の使用数が 13,705 になり、行の上限 10,000 を超えた。FM の
近道（全事実の上端が非負なら 0 の割当を返す）を入れた後は 9,191 になり、上限の
内で `Open` になる。上限は下げていない。近道は「0 が全ての事実を満たす」ことを
一つずつ確かめたうえでの復帰であり、閉じたとは言わない。近道を外すと 13,705 に
戻ることは、作業中に一時的に外して確かめた（一時の計測であり、最終の木には残して
いない）。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.58s
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.67s
```

```text
$ cargo fmt --all -- --check

FMT_OK
```

`cargo fmt --all -- --check` は最初に fm.rs と arith/mod.rs の整形の差を出したので、
`cargo fmt --all` で直してから確かめ直した。20 分を超えたコマンドは無い（最も長い
`cargo test -p benitoite --lib` が 91.86 秒）。

## test-audit の作成時の関門

問いは SKILL.md の文のまま写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを
   一つ置き、似たテストは表の形のテストの行にする）。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、
   注入のための引数）を要するか。

- `fourier_motzkin_closes_linear_contradiction`
  1. 二変数の線形の矛盾を FM が閉じ、証明書の `Combine` が使った二つの事実と正の
     乗数だけを持ち、検査器が受理するという契約。
  2. FM を `close_branch` から呼ばない、二つの式の乗数を入れ替える、`Derive` を
     書かずに `CloseLinear` だけにする、期待する式の係数や上端を誤る、のいずれかで
     落ちる。
  3. 区間と差分のテストはそれぞれの経路だけを確かめ、二変数の和を FM で閉じる
     証明書を作らない。探索のテストは別の補題の葉で閉じることがある。
  4. 要さない。`close_branch` の公開の入口と、既に `pub(super)` の速い経路だけを使う。
- `fourier_motzkin_reports_rational_feasibility`
  1. 有理数の解だけを持つ系を閉じず、証明書の節を足さずに `Model` を返すという契約。
  2. 零係数の式を上端の符号によらず矛盾とする、`2·x` の係数を ±1 と取り違える、
     丸めを無断で行う、のいずれかで落ちる。
  3. 区間と差分の「閉じない」テストはそれらの経路だけを見て、FM が有理数の解を
     見落とさないことを確かめない。
  4. 要さない。`close_branch` の戻り値だけを見る。
- `value_dependent_bounds_are_closed`
  1. `Local`・`ArgSlot` の値依存の鍵でも FM の消去と証明書の組み立てが働き、検査器が
     受理するという契約（O136）。
  2. 値依存の鍵を欠落や 0 として扱う、鍵の位置を取り違える、`Bound` だけを消去する、
     のいずれかで落ちる。
  3. 鍵の抽出のテストは `Local`・`ArgSlot` の鍵の並びを確かめるが、その鍵で FM が
     閉じることは確かめない。
  4. 要さない。項の構成子をそのまま使う。
- `three_variable_sum_needs_elimination`
  1. 区間と差分では閉じない三変数の和の矛盾を、FM が二回以上の消去で閉じ、検査器が
     受理するという契約。
  2. 一つの鍵だけ消して止まる、組の乗数を誤る、連鎖の途中の式を書かない、速い経路の
     結果をそのまま返す、のいずれかで落ちる。
  3. 区間と差分のテストは多鍵の和を扱わず、探索のテストは他の補題の葉で閉じうる。
  4. 要さない。
- `fourier_motzkin_writes_only_used_pairs`（追加）
  1. 証明書が、矛盾を導いた組の連鎖だけを持ち、作ったが使わなかった組を書かないと
     いう契約。
  2. 作った全ての行を `Derive` にする、恒真の組を捨てずに書く、`appended_facts` を
     実際より多く数える、のいずれかで落ちる。
  3. 区間の「使った事実だけを書く」テストは区間の経路だけを見て、FM の組の取捨を
     確かめない。他の FM のテストは使う組だけが現れる形で、捨てた組を持たない。
  4. 要さない。

## 共通の指示の 9 の grep

```text
$ git diff 51b589e76699dc2b9fb66c9d2f7e88be1bd624ef -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'

+        let (terms, expected) = derives.first().expect("Derive がある");
+                le(add(local_term.clone(), slot_term.clone()), int(1)),
+                le(int(1), local_term.clone()),
+            le(int(1), slot_term.clone()),
+        let (first_terms, first_expected) = derives.first().expect("一つ目の Derive");
+        let (second_terms, second_expected) = derives.get(1).expect("二つ目の Derive");
+        let (first_terms, first_expected) = derives.first().expect("一つ目の Derive");
+        let (second_terms, second_expected) = derives.get(1).expect("二つ目の Derive");
+        let (terms, expected) = derives.first().expect("Derive がある");
```

すべて `#[cfg(test)] mod tests` の中の行である。テストの失敗は panic で表す規約に
従う。本番のコード（テストのモジュールの外）には、この grep に掛かる行は無い。

## 計画からのずれと申し送り

- **ずれ 1（追加の近道）**: 全事実の上端が非負なら 0 の割当を返す近道を fm.rs に
  足した。計画には無いが、FM を足すと `proof::search` の
  `equality_does_not_expand_open_branches` の `Character の x == y` の使用数が
  13,705 になり、行の上限 10,000 を超えるためである。近道は「0 が全ての事実を満たす」
  ことを一つずつ確かめる復帰であり、閉じたとは言わず、有理数の解の存在を偽らない。
  触るファイルは `fm.rs` と `arith/mod.rs` に限り、`proof/search/mod.rs` は変えて
  いない。上限を上げる形のテストの書き換えもしていない。
- **ずれ 2（テストの追加）**: 完了条件の四つに加えて
  `fourier_motzkin_writes_only_used_pairs` を足した。取りまとめの補足の「閉じたときに
  使った組の連鎖だけを書く。使わなかった組を証明書に入れない」を確かめるためである。
- **申し送り 1（R20.31 への）**: 係数の表現外は、結合の積と和で
  `CoefficientRepresentation` として止めるところまで実装した。専用のテスト（表現外と
  steps の超過の区別）は R20.31 の完了条件に従う。FM の組の数の上限は計上器の steps
  だけが決め、別の定数は置いていない。
- **申し送り 2（R20.32・.33 への）**: `2·x ≤ 1 ∧ 1 ≤ 2·x` のような有理数の解だけを
  持つ系は FM では閉じない（`Model` を返す）。丸め（R20.32）と整数の分枝・モデルの
  構成（R20.33）が引き継ぐ。`ArithOutcome::Model` はこの単位では空の割当のままである。
- **申し送り 3（検査器の変異の行）**: 検査器の受理の条件は変えていないので、新しい
  変異の行は足していない。既存の `proof::kernel::tests::rejects_malformed_certificates`
  が受理の条件ごとの拒否を並べている。R20.30 の証明書は全て `check_certificate` を
  通した。
- **触るファイルの食い違い**: units.md の「触るファイル」は `proof/arith/fm.rs` と
  `proof/arith/mod.rs` に限られ、`proof/search/mod.rs` を含まない。FM を足すと探索の
  使用数が変わるため、search のテストの予算を見直す必要が生じるかを計画の段階では
  判断できなかった。全事実の上端が非負なら 0 の割当を返す近道を入れて既存の上限の
  内に収めたので、触るファイルの範囲を出ずに完了した。探索の葉から FM の呼び出しを
  外す変更や、search のテストの期待の書き換えはしていない。

## 取りまとめの確かめと判断

- 計上: 組を作るごとに `Operation::Node` 二回と `Operation::Element`、係数ごとに `Element` を数えている（`fm.rs` の先頭の `//!` と本体）。
- 近道（全ての事実の上端が非負なら 0 の割当を返す）は、0 が全ての事実を満たすことを一つずつ確かめてから「閉じない」を返すので、受理を広げない。

## 作業末の検査（取りまとめ）

- work: `scripts/check.sh --level work --base 51b589e76699dc2b9fb66c9d2f7e88be1bd624ef --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 124 秒。lib は `1666 passed; 0 failed; 31 ignored`。
- DeepSeek の所要: 1,487 秒、出力 131,040 トークン（キャッシュの読み 17,938,304）。
