# RV-R10b.41-stack 依頼: 型の構文を辿る再帰の枠の退行の直し

設計者の指示（2026-11-16「性能対策（デグレを防ぐことも含めて）ですので、あなたが対策してCodexにレビューしてもらってください。」）により、取りまとめ（Claude）が直し、Codex にレビューを一回頼む。

## 対象

- 作業ディレクトリ: `<repo>` の worktree（ブランチ `m014/r10b.41`）。
- 差分: `git diff 3d6557f477b9e7f9d37027af9b3e3555bc28d7df HEAD -- crates/benitoite/src/typeck/decls.rs`（一つのコミット）。

## 見つけた退行と原因

R10b.41 の stack_probe の測り直しで、`measure refined-type max all`（`(` と `){x | true}` を 499 段重ねた引数の型）の最小のスタックが R20 の段の終わりの 737,280 バイトから 1,245,184 バイトへ増えていた。release の stack_probe を版ごとに測ると、R10b.26 の取り込み（`ffbb72e98`）までは 737,280 バイト、R10b.27 のコミット `06339d3f3` で 1,458,176 バイトになった（その後の単位で 1,245,184 バイト）。`06339d3f3` は `Decls::ty_inner`（型の入れ子の一段ごとに `ty_with_values` と交互に再帰する）の `TypeExpr::Refined` の腕で `ValueContext::default()`（`Vec` を持ち破棄を伴う）を作るようにした。

## 直し

空の文脈を作る処理を `#[inline(never)]` の `refined_type` の中へ移し、`refined_type` が `Option<&ValueContext>` を受ける形に戻した。直した後の測定（release、`measure <形> max all`）:

| 形 | 最小のスタック |
|---|---:|
| list-type | 1,523,712 |
| function-type | 966,656 |
| refined-type | 737,280（R20 の段の終わりと同じ） |
| refinement-predicate | 81,920 |
| refinement-decomposition | 1,982,464 |
| named-refinement-arguments | 65,536 |
| mutual-data-variance | 262,144 |

`scripts/check.sh --level work --base <HEAD> --only lib_default,tests_related,release_stack --test golden --test declarations --test call_allocations --test refinement_domains` は終了 0（lib 1,941 件・release_stack 10 件）。fmt・clippy も終了 0。

## 観点

1. 振る舞いが変わらないこと（値の文脈が `None` の位置で空の文脈を使う意味が同じであること。`Some` の位置で呼び出し側の文脈を使うこと）。
2. 同じ形の退行（型・パターン・式を辿る再帰の関数の枠に、破棄を伴う局所や大きな局所を置く変更）が R10b の他の変更（`git diff 35f7b097bb75 HEAD -- crates/benitoite/src/typeck crates/benitoite/src/syntax crates/benitoite/src/ir`）に残っていないか。測定の形が覆わない再帰（パターン・式・述語の分解・変性の推論など）の候補を挙げ、可能なら `stack_probe` の既存の形で確かめる。
3. コメントが根拠の節（02-01「関数の呼び出しと処理系のスタック」）を正しく引いているか。

cargo は作業ディレクトリの `target/` を使ってよい（release の stack_probe の再測定を含む）。リポジトリのファイルは書き換えず、報告を `reviews/RV-R10b.41-stack-report.md` に書く。所見ごとに重さ・ファイルと行・根拠・修正の候補を書く。
