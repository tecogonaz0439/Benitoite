# R20.31 係数の表現外の結果

## 基準

- 基準のコミット（B_WORK）: `df397968e653ce5de3d1b35fcf49b4e3753a5678`
- 作業ブランチ: `m014/r20.31`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。
- 変えたファイル:
  - `crates/benitoite/src/proof/arith/mod.rs`（`mod tests` の中だけ）
- 変えていないファイル:
  - `crates/benitoite/src/proof/arith/fm.rs`（B_WORK のまま。SHA-256 は `2ab730af1c466cc45a1695f39b7762930fd6b4cacd4b9e83adeb45c51ba6a92d`）
- 変えたファイルの SHA-256:
  - `proof/arith/mod.rs`: `c6adf6c589667f80ca47f2bc6770e8fe763768b338ff474423fb2f6573216da1`

## 実装の概要

- FM の結合（`combine`）は、係数の積と和、上端の積と和、負号をすべて `proof::coefficient` の固定幅の一演算として行い、結果が保存幅 `i128` の外なら `ProofStop::CoefficientRepresentation` を返す。この停止は `close_fourier_motzkin` から `close_branch` へ伝わり、`ArithOutcome::Stopped(CoefficientRepresentation)` になる。steps の超過（`ProofStop::StepsExhausted`）とは別の値であり、まとめていない。
- この停止の経路は R20.30 の実装で既に存在していたため、`fm.rs` は変えていない。R20.31 では、その振る舞いを `proof::arith` の境界で固定する二つの試験を `proof::arith::tests` に足した。
- 試験の問いは二つとも同じで、`2^70·x + 2^70·y ≤ 0` と `−2^70·x − 2^70·y ≤ −1` の `x` を消す。`y` の係数は `2^70·2^70` と `−2^70·2^70` の和になり、二つの積はどちらも `i128` の上端（`2^127 − 1`）を超える。区間と差分の速い経路は、係数が ±1 でないのでこの問いを閉じない。
- 一つ目の試験は、十分な上限（`u64::MAX`）で `CoefficientRepresentation` に止まること、証明書の節を一つも足さないこと、止まる操作が結合の `Mul` であることを確かめる。
- 二つ目の試験は、同じ問いを、その `Mul` の直前で切る上限で走らせ、`StepsExhausted` に止まること、使用数が上限に一致すること、予約が 0 であること、記録した操作が上限を外した実行の成功した操作の接頭辞と一致することを確かめる。上限は、上限を外した実行の操作の数から一つ引いて作る（数を直に書かない）。
- 検査器（`proof/kernel/`）と Lean の `CertificateKernel.check`・`Certificate.check` の受理の条件は変えていない。受理の条件を外す変異の行は、この単位が検査器を変えないので足していない（既存の `proof::kernel::tests::rejects_malformed_certificates` の表がそのまま効く）。

## 完了条件

各完全名を `cargo test -p benitoite --lib -- --exact <名前>` で実行した。出力の
`test result: ok. 1 passed` を写す。

### 1. `proof::arith::tests::large_coefficients_stop_as_representation`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::large_coefficients_stop_as_representation

running 1 test
test proof::arith::tests::large_coefficients_stop_as_representation ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1698 filtered out; finished in 0.00s
```

同じ問いを `u64::MAX` で `close_branch` に通し、`ArithOutcome::Stopped(CoefficientRepresentation)`
を返すこと、`CertificateTree::node_count()` が 0 であること、`StepUsage::reserved` が 0 で
あること、最後に記録した操作が `Action::Work { phase: Search, op: Mul }` であることを
確かめた。区間と差分の速い経路が閉じないことも同じ試験で確かめた。比べる入口は
`ArithOutcome`（`close_branch`）と `ActionLog` である。

### 2. `proof::arith::tests::same_query_with_small_limit_stops_as_steps`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::same_query_with_small_limit_stops_as_steps

running 1 test
test proof::arith::tests::same_query_with_small_limit_stops_as_steps ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1698 filtered out; finished in 0.00s
```

上限を `u64::MAX` にした実行が `Stopped(CoefficientRepresentation)` で止まり、最後の操作が
`Work { phase: Search, op: Mul }` であることを確かめた。その操作の数を `L` とし、上限を
`L − 1` にした実行では `Stopped(StepsExhausted)` になり、`usage.used` が `L − 1`、
`usage.reserved` が 0、`ActionLog` の操作の並びが上限を外した実行の先頭 `L − 1` 個と
一致することを確かめた。使用数と上限の等号だけではなく、成功した操作の接頭辞で
止まることを見ている。比べる入口は `ArithOutcome`（`close_branch`）、`StepUsage`、
`ActionLog` である。

### 変異による確認

二つの試験が表現外と steps の超過の取り違えを捕まえることを、`fm.rs` の
`represented` の `NotRepresented` の腕を一時的に `ProofStop::StepsExhausted` に
変えて確かめた。次の二件が失敗し、意図した理由（`Stopped(StepsExhausted)` を
受けた）で落ちた。確認の後、`fm.rs` は B_WORK の内容へ戻した（最終の差分は
`mod.rs` だけである）。

```text
test proof::arith::tests::large_coefficients_stop_as_representation ... FAILED
test proof::arith::tests::same_query_with_small_limit_stops_as_steps ... FAILED

assertion `left == right` failed: 保存幅の外の係数は表現外で止まる
  left: Stopped(StepsExhausted)
 right: Stopped(CoefficientRepresentation)

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 1697 filtered out; finished in 0.00s
```

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::arith

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 1686 filtered out; finished in 0.00s
```

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.56s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.01s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `large_coefficients_stop_as_representation` は、FM の結合の積が保存幅を超えたとき、算術の入口（`close_branch`）が `CoefficientRepresentation` を返し、証明書の節を足さず、予約を残さないことを守る。表現外の組を捨てて消去を続ける実装と、表現外を steps の超過や `Malformed` へ写す実装を許さない。
   - `same_query_with_small_limit_stops_as_steps` は、同じ問いを結合の乗算の直前で切ると `StepsExhausted` になり、成功した操作の接頭辞で止まり、予約が残らないことを守る。表現外と steps の超過の区別と、上限を演算の前に見る計上の順を守る。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - `represented` が `NotRepresented` を `StepsExhausted`・`Malformed`・`Ok` のどれかに写すと、`large_coefficients_stop_as_representation` が落ちる（`StepsExhausted` への写しは作業中に実際に確かめた）。
   - `combine` が保存幅の外の組を捨てて次の組へ進む、又は飽和した積で続けると、同じ試験が `Stopped(CoefficientRepresentation)` を受けられずに落ちる（最後の操作も `Mul` でなくなる）。
   - 積の計上を演算の後へ移す、上限を見ずに積をしてから止める、又は表現外を steps の超過として返すと、`same_query_with_small_limit_stops_as_steps` の使用数・接頭辞・結果のどれかが食い違って落ちる。
   - 表現外の停止で証明書の節を足したり予約を残したりすると、両方の試験の `node_count` と `reserved` の確認が落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   - 既存の `proof::arith` の FM の試験は、閉じる線形の矛盾・有理数の解だけを持つ系・使わない組の除外を確かめる。保存幅を超える係数を作らないので、表現外の停止を通らない。
   - `proof::coefficient` の試験は `binary`・`neg` の境界と `store` の表現外を確かめるが、FM の結合から `close_branch` までの伝播と、steps の超過との区別を見ない。`proof::nnf` の `linearize_reports_representation` は線形化の段だけを見る。
   - したがって、表現外の停止と steps の超過の区別は、算術の入口を境界とする主の試験をここに一つずつ置いた。二つは同じ問いを使い、上限だけを変えるので、似た準備を増やさない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   要さない。試験は既存の公開の `close_branch`・`CertificateTree`・`StepMeter`・`ActionLog` だけを使い、補助の `huge_coefficient_query` は `#[cfg(test)] mod tests` の中だけにある。本番の型・署名・公開の範囲は変えていない。

## 共通の指示の 9 の grep

```text
$ git diff df397968e653ce5de3d1b35fcf49b4e3753a5678 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+            le(scale(HUGE, sum.clone()), int(0)),
```

- 出力は 1 行である。`#[cfg(test)] mod tests` の中の行であり、テストのモジュールの外の行は無い。`as` の数値の変換は、テストのモジュールを含めて出力に無い。

## 計画からのずれと申し送り

- **ずれ 1（`fm.rs` を変えていない）**: 単位は `fm.rs` を触るファイルに挙げるが、R20.30 の実装が既に結合の積・和・負号の表現外を `CoefficientRepresentation` で止め、steps の超過と分けていた。この単位の目的は、その振る舞いを算術の境界で固定する試験を置くことだったので、本番のコードは変えず、`mod tests` だけを変えた。変異で試験が落ちることは確かめた。
- **ずれ 2（事実を準備データとして書く）**: 二つの試験は、線形化が前提から作る事実（`Linear`）を試験の側で書く。既存の `proof::arith` の試験と同じく、`close_branch` の入力の契約を直接確かめる形にした。線形化そのものは `proof::nnf` の試験が持ち主である。
- **ずれ 3（小さい上限の作り方）**: `same_query_with_small_limit_stops_as_steps` は、結合の乗算の直前の上限を実装の操作の数から作る。数を直に書くと計上の変更のたびに壊れるためである。代わりに、止まる操作が `Mul` であることと、記録した操作が上限を外した実行の接頭辞であることを確かめる。
- **申し送り 1（判定の入口の試験）**: O161 の完了条件には `proof::decide::tests::representation_and_steps_are_distinct` も含まれる。この単位は算術の入口までの区別を固定した。探索と判定の入口（.36・.37）で、`ArithOutcome::Stopped(CoefficientRepresentation)` を `ProofOutcome` の表現外の理由へ写し、steps の超過と混ぜないことを同じ問いで確かめる必要がある。
- **申し送り 2（検査器の変異の行）**: 検査器（`proof/kernel/`）の受理の条件は変えていないので、変異で落ちる新しい行は足していない。検査器の条件を変える作業では、条件ごとの行を `checker-cases.md` の形で足す必要がある。
- **申し送り 3（長いテスト）**: この単位が指定する長いテストは無い。加えた二つの試験は既定の構成で 1 秒未満に終わる。

## 食い違いの報告

写しと文書の間に、この単位の完了条件を妨げる食い違いは見つからなかった。単位の「触るファイル」は `fm.rs` と `mod.rs` を挙げ、`mod.rs` は `mod tests` の中だけと指定する。実装はその範囲に収まっている。

## 作業末の検査（取りまとめ）

- work: `scripts/check.sh --level work --base df397968e653ce5de3d1b35fcf49b4e3753a5678 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`。
- DeepSeek の所要: 254 秒、出力 31,862 トークン（キャッシュの読み 3,097,088）。
