# R20.32 整数の丸めの結果

## 基準

- 基準のコミット（B_WORK）: `7316b88a94838c2f8e227ca5074119d40d77fa1d`
- 作業ブランチ: `m014/r20.32`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。
- 変えたファイル:
  - 新 `crates/benitoite/src/proof/arith/integer.rs`（102 行）
  - `crates/benitoite/src/proof/arith/fm.rs`（649 行）
  - `crates/benitoite/src/proof/arith/mod.rs`（949 行）
- 変えたファイルの SHA-256:
  - `proof/arith/integer.rs`: `d00b16253b770be8de8212890e472e384ef04754a9750c2b45e5b42a6f8694ca`
  - `proof/arith/fm.rs`: `adba5afef5cc84bf18116580a10eaac6da6356f27f8b2d588815d540e90b1da7`
  - `proof/arith/mod.rs`: `d86a65db51104fe4ca9eec13491029e98e3ad042cbe5b37fcd53ca75ea1bad67`

## 実装の概要

- 新 `proof/arith/integer.rs` に `round_linear` を置いた。線形式の係数の絶対値の最大公約数 `g` を求め、`g > 1` なら各係数を `g` で割り、上端を `⌊b / g⌋` に丸めた式を作る。上端は `i128::checked_div_euclid` で負の無限大の向きへ丸める（`−3/2` は `−2`）。零方向の切捨ては使わない。除数が `i128` に収まらないときは丸めを諦めて `None` を返し、元の式をそのまま使う（受理の側の値で埋めない）。
- FM はまず丸めずに消去する。これは R20.31 の係数の表現外の停止（結合の乗算の保存幅）を丸めが先に消さないためである。消去が矛盾を見つけなかったときだけ、事実のうち最大公約数が 1 より大きいものを `Round` の導出として `rows` に足し、丸めた式だけでもう一度消去する。丸めた式は必ず `Round` の節として証明書に書いてから使い、節を書かずに使わない。
- 証明書の親子の記録を `Origin` の二つの場合（`Combine`・`Round`）にした。使った式の印は親を一つずつ数えて辿る。`Round` の元の事実も印し、番号の小さい順に `Round`・`Combine` の節を書く。引けない親の位置は 0 番などで埋めず、`ProofStop::Malformed` で止める。
- 導出の期待する式は、区間・差分・FM と同じくこの枝の鍵の位置を持つ中間の形で記録する。R20.29a の二段の組み立ての段（`dense_linear`）が、`Round` の期待する式も最終の鍵の表の幅に写す。組み立ての段は変えていない。
- 計上: 最大公約数の剰余と各係数の割り算は `Operation::Divide`、零との比較は `Operation::CompareWord`、新しい係数と式の枠は `Operation::Element`、事実を読む仕事は `Operation::Node` を、その仕事の直前に数える。係数の数に比例する仕事を一回として数えない。
- 検査器（`proof/kernel/`・`proof/linear_step.rs`）の受理の条件は変えていない。FM が作った `Round`・`Combine` の証明書は既存の `check_certificate` だけを入口にする。

## 完了条件

各完全名を `cargo test -p benitoite --lib -- --exact <名前>` で実行した。出力の `test result: ok. 1 passed` を写す。

### 1. `proof::arith::tests::odd_equation_is_closed_by_rounding`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::odd_equation_is_closed_by_rounding

test proof::arith::tests::odd_equation_is_closed_by_rounding ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1700 filtered out; finished in 0.00s
```

`2·x = 1`（`2·x ≤ 1 ∧ 1 ≤ 2·x`）は整数の解を持たない。FM はまず丸めずに消去し、`0 ≤ 0` の恒真の式だけを作って閉じない。次に `2·x ≤ 1` を `x ≤ ⌊1/2⌋ = 0` に、`−2·x ≤ −1` を `−x ≤ ⌊−1/2⌋ = −1` に丸め、二つの丸めた事実を乗数 1 で結合して `0 ≤ −1` を導く。テストは証明書の `Derive` が `Round` 二つと `Combine` 一つであり、`Round` の元の事実が 0・1、除数がどちらも 2、期待する式が `[1, 0] ≤ 0` と `[−1, 0] ≤ −1`、結合の項が `[(2, 1), (3, 1)]`、期待する式が `[0, 0] ≤ −1` であることを確かめた。`check_closed` が `check_certificate` に通し、検査器が受理する。比べる入口は Lean の `LinearStep.check`（`R/LinearCombination.lean`）と `Certificate.check`（`R/CertificateKernel.lean`）である。

### 2. `proof::arith::tests::negative_bound_rounds_down`

```text
$ cargo test -p benitoite --lib -- --exact proof::arith::tests::negative_bound_rounds_down

test proof::arith::tests::negative_bound_rounds_down ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1700 filtered out; finished in 0.00s
```

`2·x = −3`（`2·x ≤ −3 ∧ −3 ≤ 2·x`）は x = −3/2 という有理数の解だけを持ち、整数の解を持たない。丸めは `−3/2` を `−2`、`3/2` を `1` にし、二つの事実を `x ≤ −2` と `−x ≤ 1` にする。二つを結合すると `0 ≤ −2 + 1 = −1` で閉じる。テストは `Round` の上端が `−2` と `1`、結合の上端が `−1` であることを確かめた。零方向に丸める実装は `−1` と `1` を作り、`0 ≤ 0` になって閉じない。テストの実行前に、実装を一時的に `checked_div`（零方向）に変えると、このテストと `odd_equation_is_closed_by_rounding` がどちらも `算術の経路が閉じなかった: Model([])` で落ちることを確かめ、`checked_div_euclid` に戻した。比べる入口は Lean の `LinearStep.check`（`Linear.round_sound` の `−3/2 = −2`）と `Certificate.check` である。

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::arith

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 1686 filtered out; finished in 0.00s
```

参考として `cargo test -p benitoite --lib proof::` も実行した。`test result: ok. 126 passed; 0 failed; 7 ignored; 0 measured; 1568 filtered out; finished in 0.54s`。丸めの段を足しても既存の探索・検査器・計上のテストは落ちない。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `odd_equation_is_closed_by_rounding` は、有理数の解だけを持つ `2·x = 1` を FM が丸めで閉じ、その丸めを証明書の `Round` の節として書いてから使うことを守る。証明書は既存の `Certificate.check` が受理しなければならない。
   - `negative_bound_rounds_down` は、上端の丸めが Lean の `LinearStep.check` と同じく負の無限大の向き（`−3/2 = −2`）であり、零方向の切捨て（`−1`）でないことを守る。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - 丸めの段を呼ばない、又は最大公約数が 1 より大きい事実を丸めないと、`2·x = 1` は `Model` のままで `odd_equation_is_closed_by_rounding` が落ちる。
   - `Round` の節を書かずに丸めた式を結合すると、証明書の `Combine` が指す事実の位置が存在せず、`check_certificate` が `FactOutOfRange` などで拒否する。
   - 上端を `checked_div` で零方向に丸めると、`negative_bound_rounds_down` が `Model` で落ちる（実行して確かめた）。`odd_equation_is_closed_by_rounding` も `−1/2` を `0` にするため落ちる。
   - 最大公約数が 1 の式を 1 より大きい除数で丸めると、係数が整除せず検査器が `BadRounding` で拒否する。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   - 既存の `proof::linear_step` と `proof::kernel::tests::rejects_malformed_certificates` は検査器が与えられた `Round` を受理するかだけを確かめ、FM が丸めの節を作るかを見ない。
   - R20.30 の `fourier_motzkin_reports_rational_feasibility` は、当時 `2·x = 1` を閉じないこと（`Model`）を確かめていた。この単位で丸めが入るため、この行は公約数 1 の有理数だけの系に移し、「有理数の解がある系を閉じない」契約を保った。`2·x = 1` を閉じる側は `odd_equation_is_closed_by_rounding` が主となるテストである。
   - 負の上端の丸めの向きは、既存の検査器の行（`kernel_round_toward_zero`）が拒否する側だけを確かめ、FM が正しい向きで作ることを確かめない。`negative_bound_rounds_down` がその主となるテストである。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   要さない。`integer::round_linear` と `gcd_with` は `proof::arith` の非公開の関数で、FM の本番の経路がそのまま使う。公開の署名（`close_branch`・`ArithOutcome`）は変えていない。テストは既存の `check_closed`・`derive_steps`（テストのモジュールの中の補助）を使う。

## 共通の指示の 9 の grep

```text
$ git diff 7316b88a94838c2f8e227ca5074119d40d77fa1d -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+            match tree.refutation(index).expect("反証の節") {
+                    found.push(step.clone());
```

- どちらも `proof/arith/mod.rs` の `#[cfg(test)] mod tests` の中である。`derive_steps` が既存の `derive_nodes` と同じく反証の木を辿り、`Derive` の段を写す。テストのモジュールの外の行は無い。
- 新 `integer.rs` は未追跡なので上の `git diff` に現れない。同じ正規表現を `integer.rs` に当てて一致が無いことを確かめた（`grep` の終了状態 1）。
- `as` の数値の変換は、テストのモジュールを含めて出力に無い。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 26.68s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.27s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

`cargo fmt --all -- --check` の初回に `proof/arith/mod.rs` の二箇所で差が出たので、`cargo fmt --all` で直してから確かめ直した。

## 計画からのずれと申し送り

- **ずれ 1（丸めを試す順）**: 単位は丸めの位置を指定していない。FM はまず丸めずに消去し、矛盾を見つけなかったときだけ丸めの段を試す。R20.31 の `large_coefficients_stop_as_representation` と `same_query_with_small_limit_stops_as_steps` は、結合の乗算の保存幅の外で `CoefficientRepresentation` に止まることを確かめる。丸めを先に試すと、`2^70·x + 2^70·y ≤ 0` が `x + y ≤ 0` に丸まって表現外を通らず、これらの行が閉じてしまう。順序をこのように決めた理由を `fm.rs` のコメントに書いた。
- **ずれ 2（R20.30 のテストの書き換え）**: `proof::arith::tests::fourier_motzkin_reports_rational_feasibility` は、当時 `2·x = 1`（x = 1/2）を `Model` として閉じないことを確かめていた。R20.32 はこの系を丸めで閉じるので、同じ名前のテストを、公約数がすべて 1 で有理数の解だけを持つ `x + y ≤ 1 ∧ 1 ≤ x + y ∧ x ≤ y ∧ y ≤ x` に移した。テストを消さず、「有理数の解がある系を丸めの段が閉じない」契約を保っている。`2·x = 1` を閉じる側は完了条件 1 が確かめる。前の単位の期待が変わることは、この節と `mod.rs` のテストのコメントに書いた。
- **申し送り 1（検査器の変異の行）**: `proof/kernel/`・`proof/linear_step.rs` の受理の条件は変えていないので、この単位で新しい変異の行は足していない。丸めの受理の条件ごとの行は既存の `rejects_malformed_certificates` の行 30〜34（零除数・負の除数・係数の非整除・零方向の丸めの拒否・正しい丸めと結合の受理）が持つ。丸めを含む証明書は既存の `check_certificate` だけを入口にする。
- **申し送り 2（R20.33 への渡し）**: 丸めた式の `Round` の節と、有理数の解だけの系を閉じる経路をここで作った。整数の分枝（`Refutation.split`）と有理数の割当は `integer.rs` と新 `rational.rs` の後続の仕事である。丸めの段の後も閉じない系は、いままでどおり `ArithOutcome::Model(Vec::new())` を返す。
- **申し送り 3（長いテスト）**: この単位が指定する長いテストは無い。既存の長いテストは実行していない。
- **食い違いの報告**: 写しと文書の間に、この単位の完了条件を妨げる食い違いは見つからなかった。丸めの向きは `l30/detail.md` 第3節の「負のboundも下方丸め」「−3/2→−2」と Lean の `LinearStep.check` に合わせた。

## 作業末の検査（取りまとめ）

- work: `scripts/check.sh --level work --base 7316b88a94838c2f8e227ca5074119d40d77fa1d --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`。
- DeepSeek の所要: 615 秒、出力 70,529 トークン（キャッシュの読み 13,687,424）。
