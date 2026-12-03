# R20 段末の処置の結果

## 基準

- 基準のコミット: `13b9abefc`（ブランチ `m014/r20-stage-fix`）。
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git log`・`git show`・`git diff`・`git grep` を使った。
- 読んだもの: `r20/detail.md` 第4.0節、`r20/signatures.md` 第1.3節、`AGENTS.md` の「実装の規約」「テストの運用」、`reviews/RV-R20.G.md` の「処置の確認」、`r20/r20.43/accounting.md` の付表 C。
- 変えたファイル（`git diff --stat`。この results.md を足す前の値）:

```text
 crates/benitoite/src/proof/decide.rs                              | 78 +++++++++++++++++++++++---
 crates/benitoite/src/proof/kernel/mod.rs                          |  2 +-
 crates/benitoite/src/proof/realize.rs                             | 57 +++++++++++++++-----
 .../r20/r20.43/accounting.md                                      |  2 +-
 4 files changed, 119 insertions(+), 20 deletions(-)
```

- 公開の型・関数の引数と戻り値は変えていない。足したのは非公開の `exhaust_budget` と、テストの補助 `stopped_at_limit` と二つの問い合わせだけである。

## 処置

### 1. 長さの変換の失敗で計上器を尽くしてから止まる

- `proof/realize.rs` に非公開の `exhaust_budget` を足した。`meter.work_many(REALIZE_PHASE, Operation::Element, u64::MAX)` で残りの予算を数え切ってから `ProofStop::StepsExhausted` を返す。
- `build_string` の四つの変換（`characters`・`bytes` の `u64` への変換と `usize` への変換）と、`build_value` の `Bytes` の `u64`・`usize` への変換、`StringLengths` の写しの `u64` への変換を、直接 `StepsExhausted` を返す形から `exhaust_budget` を通す形に変えた。`build_string` の確保の前と数え直しの前の `usize` から `u64` への変換も同じ形にした。
- 足した行は `proof/decide.rs` の `outcome_table` の二行である。
  - `unrepresentable_string_query()`: `2^63 ≤ chars(x) ∧ bytes(x) == 4 * chars(x)`、結論 `False`、上限 100,000。文字数は `u64` に収まるが byte 数 2^65 は収まらない。
  - `unrepresentable_bytes_query()`: `2^64 ≤ len(x)`、結論 `False`、上限 100,000。bytes の長さが `u64` に収まらない。
  - どちらの行にも `stopped_at_limit` を添え、`outcome.usage.used == outcome.usage.limit` と `reserved == 0` を確かめる。
- 直した後は、両方の行が `Unknown(StepsExhausted)` で使用数 100,000（上限）になる。

### 2. レビューの所見の番号を引くコメントを直す

- `proof/decide.rs` の `huge_string_query` の文書コメントから `RV-R20.G の所見1` を消し、確保の前に仕事を数えていなければ 2^50 byte の確保で落ちるという振る舞いと、設計書 01-12「篩の係数と基本操作の計上」だけを書くようにした。
- `git grep -n -E 'RV-R20|R20\.[0-9]+|所見' -- crates/benitoite/src/proof crates/benitoite/src/typeck/refine_query.rs` で他を探し、次の二つを同じように直した。
  - `proof/realize.rs` の `model_overflow_is_a_representation_stop` の文書コメントから `群 F の所見 7` を消した。
  - `proof/kernel/mod.rs` の表の行 12 のコメントから `（所見1・2）` を消し、葉がその位置の現在の前提を読むという振る舞いに直した。
- 直した後の同じ `git grep` は 0 行である。

### 3. 付表 C の 14 行目

- 基準のコミットの時点で、`proof/realize.rs` 7 行目と `typeck/refine_query.rs` 114〜115 行目のコメントは既に設計書 01-12「篩の係数と基本操作の計上」を引いていた（群 G の処置で直っていた）。付表 C の 14 行目だけが「signatures.md を引く」という古い状態を残していた。
- 14 行目を「本番のコメントの根拠を計画の文書から設計書へ直す」に変え、設計書 01-12 を引く形に直したことと、両ファイルの本番のコメントに `signatures.md` が残っていないことを書いた。
- `git grep -n 'signatures\.md' -- crates/benitoite/src/proof/realize.rs crates/benitoite/src/typeck/refine_query.rs` は 0 行である。

## 直す前の確かめ

### 文字列の経路

直す前の `realize.rs` のまま、`decide.rs` に二つの行を足した状態で、`outcome_table` を走らせた。文字列の行が、使用数 6,486 のまま `StepsExhausted` になって落ちた。

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::outcome_table
...
assertion `left == right` failed: 使用数が上限に達していない
  left: 6486
 right: 100000
...
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1739 filtered out; finished in 0.01s
```

### bytes の経路

`Bytes` の変換だけを直す前の `map_err(|_| ProofStop::StepsExhausted)` に戻して走らせた。文字列の行は通り、bytes の行が使用数 828 のまま落ちた。戻した後に直した形へ戻した。

```text
$ cargo test -p benitoite --lib -- --exact proof::decide::tests::outcome_table
...
assertion `left == right` failed: 使用数が上限に達していない
  left: 828
 right: 100000
...
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1739 filtered out; finished in 0.01s
```

## テストの作成時の関門

1. 守る振る舞い: 長さの変換に失敗した候補の `StepsExhausted` は、計上器が上限まで数えた停止である（使用数 = 上限、予約 0）。上限を上げても結果が変わらない `Unknown(StepsExhausted)` を作らない。
2. 失敗する退行: `exhaust_budget` を通さずに変換の失敗を `StepsExhausted` として返す実装に戻すと、文字列の行と bytes の行がどちらも使用数 < 上限で落ちる。
3. 既存のテストが捕まえない理由: `huge_string_query` は 2^50 文字の候補で、長さが `u64` に収まる。既存の実現のテストは上限 `u64::MAX` で、長さも `u64` に収まる。変換の失敗で使用数が上限に達するかを確かめる行は無かった。
4. 差し込み口: 本番の公開の範囲・フラグ・注入の引数は足していない。既存の `outcome_table` の行と `Row::with_check`、`ProofOutcome.usage` だけを使った。

## 検査

- `cargo test -p benitoite --lib proof::`

```text
test result: ok. 155 passed; 0 failed; 8 ignored; 0 measured; 1577 filtered out; finished in 0.21s
```

- `cargo test -p benitoite --lib typeck::tests::refine_query`

```text
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1731 filtered out; finished in 0.07s
```

- `cargo test -p benitoite --lib -- --exact proof::decide::tests::outcome_table`

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1739 filtered out; finished in 0.01s
```

- `cargo build -p benitoite --all-targets`

```text
    Compiling benitoite v0.0.13
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.78s
```

- `cargo clippy -p benitoite --all-targets -- -D warnings`

```text
    Checking benitoite v0.0.13
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.61s
```

- `cargo fmt --all -- --check`

```text
fmt ok
```

## 申し送り

- `crates/benitoite/src/types/refine.rs` のテストの補助のコメント（`example_function` の直前）に `signatures.md 第2.1節` を引く行が残っている。今回の対象の `src/proof/` と `src/typeck/refine_query.rs` の外なので変えていない。
- `crates/benitoite/src/typeck/scope/local_tests.rs` 3 行目に `R20.1` を引くコメントが残っている。今回の対象の外なので変えていない。
- `exhaust_budget` は上限が `u64::MAX` のとき、残りの予算を数えるために `work_many` が最大 `u64::MAX` 回の記録を行う。既定の上限 100,000 では起きない。変換の失敗は `u64` を超える長さの候補でだけ起きる。

## 作業末の検査（取りまとめ）

- work: `scripts/check.sh --level work --base 13b9abefc7194bf11470df4926f83566403cf9de --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`。
- DeepSeek の所要: 448 秒、出力 47,044 トークン（キャッシュの読み 8,214,016）。
