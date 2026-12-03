# RV-D10-EN.06 の処置記録

本記録は、`reviews/RV-D10-EN.06.md`（重 0・中 1・軽 4・情報 3、判定「B07 へ進めてよい」）のすべての所見に対する処置を記録する。

- 処置日: 2026-11-28
- 作業ブランチ: `m014/d10-en`
- 処置開始時の HEAD: `c8283aaace4e25b792e54cc6fc6a8dbcfb1e67d1`

## 1. 所見ごとの処置一覧

| 区分 | 所見の要約 | 処置 | 変更ファイル |
|---|---|---|---|
| 中 1 | `01-12.part2.md` L2600（`incompleteWhole`・`wholeBudgetSkipped`）で、2 項目と 2 条件の対応を `or` で崩した | 元のとおり項目ごとに別の条件を置く 2 節へ分離した（`discovered unanalyzed entries are added only when embedded.stopped is whole-scoped, and remaining original definitions only when Report.stopped is whole-scoped`） | `d10/en/parts/01-12.part2.md` |
| 軽 1 | `01-12.part2.md` の原文に無い語・目的・因果の追加と範囲・主語が変わった結合（6 箇所: L2149・L2193・L2308・L2451・L2465・L2527） | すべて元の日本語に合わせて直した: L2149 を 2 文へ分離し主語を `The entry point` に戻す、L2193 の `Integer facts are not inferred from structural interiors.` を括弧外の独立文へ戻す、L2308 の不要な `temporary` を削除、L2451 の目的 `to` を 2 節（`; they require …`）へ分離、L2465 の不要な `only` を削除、L2527 の因果 `because` を 2 文へ分離 | `d10/en/parts/01-12.part2.md` |
| 軽 2 | `01-12.part2.md` の意味のずれ・条件の強さの変化・語の落ち（13 項目・15 行: L1465・L1522・L1565・L1714・L1838・L2111・L2112・L2220・L2390・L2564・L2621〜2623・L2638・L2677） | 全 13 項目を原文どおりに修正した: L1465 `Because handlers can replace the implementation of operations`、L1522 `so that missing derivations do not make normal-value guarantees vacuous`、L1565 `and can retain only a prefix of slots added thereafter`、L1714 `the value of the addition on the same two arguments`、L1838 `overflow possibility true`、L2111 `for some alternative`（Lean `matchAlternativesEnv_models` の存在量化に一致）、L2112 `plus agreement with the arm's shared binder count`、L2220 `since matching with an evaluation trace cannot be required, they give no unconditional failure guarantee`、L2390 `to the separate saved list`、L2564 `Internal bodyWork_normal uses start-key agreement with bodyRootKey`、L2621〜2623 各末尾に `, each as an independent input` を追加、L2638 `does not call captureIndependent`、L2677 `to acquire a prefix of the original preorder regardless of outcome, and the full list only on completion` | `d10/en/parts/01-12.part2.md` |
| 軽 3 | 用語集に無い語の訳語揺れ（part2 内部および part1 との間） | `01-12.part1.md`（L1328・L1343・L1365）と `01-12.part2.md`（L1717・L1836・L1934・L1943・L2211・L2489・L2495・L2574・L2637・L2696・L2707・L2713）を一貫した訳語へ統一した（`target fragment`・`full domain`・`index`・`saved frame`・`standard binding table`・`dedicated builder slot`・`constant scaling`・`original environment`・`This extends the scope`・L1934 `<param-count>`、`B06.md` 3.3c も更新）。統一した訳語の表は `batches/B07.md` 第 1.5 節（および下記第 2 節）に記し、B07・B08 でも継続使用する | `d10/en/parts/01-12.part1.md`, `d10/en/parts/01-12.part2.md`, `d10/en/batches/B05.md`, `d10/en/batches/B06.md`, `d10/en/batches/B07.md` |
| 軽 4 | `RV-D10-EN.05-handling.md` 3.2 の修正件数の食い違い（66 箇所 vs 68 箇所）と、part2 L2532・L2534・L2566 の日本語語のコード要素置換 | `RV-D10-EN.05-handling.md` 3.2 を語・注記単位の **計 68 箇所**（英語版 29 箇所＋日本語版 39 箇所、01-06 は 11 箇所）に統一した。part2 L2532（`next key`）・L2534（`next-key consumption`）・L2566（`unacquired indices`）は元の日本語どおりの通常英語へ戻した | `reviews/RV-D10-EN.05-handling.md`, `d10/en/parts/01-12.part2.md` |
| 情報 1 | B06 の速度と品質の確認 | 確認済み（変更なし） | — |
| 情報 2 | L2829 の補った語（`effect-name kinds`）と L2402 の中心定理・主定理の区別 | L2829 を `name kinds` に戻し、L2402 を `The central NormalSoundness and WarningSoundness, existing main theorem premises and conclusions, and axioms are unchanged.` に改めて「中心」と「主定理」の区別を復元した | `d10/en/parts/01-12.part2.md` |
| 情報 3 | `check_terms.py` Check 2b が同じ行の二度目以降の裸出現も報告する挙動の扱い | 設計者の決定（点 6 と追加決定）に従い、術語として使う箇所は同じ行・同じ段落の二度目以降の出現も英語注記の対象とする（ふつうの語として使う箇所のみ除外）旨を `proposal.md` 8.4 項目 8 に明記し、B08 以降の日本語版作成へ適用する | `d10/en/proposal.md` |

## 2. 処置後のパート blob SHA-1 と検査結果

| ファイル | 行数 | サイズ | 更新後 blob SHA-1 | `check_terms.py` Check 1 |
|---|---:|---:|---|---|
| `d10/en/parts/01-12.part1.md` | 1,434 | 258,249 B | `5d87378a70a6ab5bda39f01ccce3cc1cef6e6613` | `term` 44 件、`ordinary` 227 件（違反 0） |
| `d10/en/parts/01-12.part2.md` | 1,404 | 274,849 B | `8fce6df6ab8b9ca3a033fba957715c5ff8f3c9da` | `term` 4 件、`ordinary` 163 件（違反 0） |

- 用語集外の統一語（`standard-binding`・`dedicated.*position`・`target syntax`・`full range`・`saved slot`・`key acquisition`）の旧表記残存数: part1・part2 ともに **0 件**。
- `python3 -I d10/en/tools/check_terms.py --self-test`: **`SELF_TEST: OK (7/7 cases passed)`**。
