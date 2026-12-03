# F-CONN の 6 回目（段末の前の全比較）の結果

- 計画の HEAD: `31ba23f48727796a4e7458f8c3fa07544b4a534a`（R50.20r・R50.20s・R50.20t・R50.20v と `random_differential` の予算の変更を含む統合の版。レビュー用の枝 `review/r50-close` の `528b76932` に、依頼文の先頭のコミットの記入だけを足した版）
- 道具: 今の道具（担当 `local` は Darwin・arm64 に固定。R50.20q・R50.20u は並行の側で、この回には入っていない）
- 日付: 2026-11-26。担当: Claude（取りまとめ）

## 計画と再利用

計画は 167 部分（5 回目より 1 部分多い。R50.20v の名前付きの段 `named-input-checked-index-replay`）、表層の 53,694 行、準備（`prepare`）は m4macmini で 963 秒（2,682 資料）だった。再利用の計画（`reuse-plan`、前回は 5 回目の再利用なしの回）は mpgz690edgew で 543 秒、写せたものは 0 件だった。表層の入力 1,390 件は比較の起動の SHA-256（`key differs: driver`）、段 38 部分は追跡ファイルの指紋（`key differs: repository`）が違った。R50.20t・R50.20v で `scripts/check/formal_plan.py` が変わったためで、07-03 の決まりどおりである。そのため、この回は再利用なしで全部を走らせた（設計者は「再利用ありの回だけ」と決めていたが、写せるものが無いので結果は同じである）。

## 実行

| 担当 | 機械 | 部分 | 終了 | 外側の時間 |
|---|---|---|---|---|
| a | m1macmini | 43 | 0 | 4,563 秒 |
| b | intelmacmini | 16 | 0 | 1,198 秒 |
| c | mpgz690edgew | 45 | 0 | 3,492 秒 |
| local | m4macmini | 62（named-final を除く） | 1 → 走らせ直して 0 | 2,102 秒 ＋ 1,368 秒 |
| local の named-final | m4macmini | 1 | 0 | 890 秒（最大常駐 14.2 GB） |

手元の一回目は、取りまとめが実行の途中で同じ作業木（統合の枝）に記録を 1 件コミットした（`3b62ac7e6`）ため、その後に始まる 39 部分が「worktree HEAD differs from plan」で断られた。断られた部分は起動の前の照合で止まり、置き場を作っていない（判定は一つも出ていない）。作業木を計画の HEAD に detached で戻し、同じ置き場へ 39 部分を走らせ直した（終了 0）。一回目の終了の一覧とログは控えてある。以後、F-CONN の実行中は担当の作業木にコミットしない。

集約・合成・再読は mpgz690edgew で行った（5 回目と同じく、合成は相対パス、再読は絶対パス）。

| 手順 | 終了 | 外側の時間 |
|---|---|---|
| `merge`（再利用なし） | 0 | 1,640 秒 |
| `verify` | 0 | 858 秒 |

## 結果

167 部分を合成した。件数は 5 回目と同じである。

| 欄 | 値 |
|---|---|
| accepted | 53,252 |
| rejected | 1 |
| matched | 53,252 |
| mismatched | 0 |
| knownNarrower | 0 |
| expectedRejection | 1（`budget-whole-inner`、承認済みの期待） |
| notComparable | 24 |
| excluded | 418 |
| notReached・preparationFailed | 0・0 |

本番の上限（倍率 1）と比較用の上限（倍率 10）の受理は、初回が acceptedAtBoth 1,389・comparisonOnly 0・productionOnly 0・acceptedAtNeither 1、再検査の後が acceptedAtBoth 1,389・comparisonOnly 1・productionOnly 0・acceptedAtNeither 0 で、5 回目と同じだった。`failed`・`notReached` は空、`judgment.reused` は空である。

## 段末のレビューの条件 3 の確認

ChatGPT Pro の段末のレビュー（`reviews/RV-R50-close-chatgpt.md`）の条件 3 で挙がった項目を、この回の合成と束で確かめた。

| 項目 | 確かめたこと |
|---|---|
| 再利用なしの最終の実行 | `judgment.reused` が空（上の再利用の計画の結果） |
| R50.20r（E0475 の修正） | 全入力の件数が 5 回目と同じで不一致 0。関係する固定入力は R50.20r の試験と formal-check で確かめ済み |
| R50.20v のラムダの番号 | `result-annotations-0000` 終了 0 |
| 名前付きの CheckedIndex の再生 | `named-input-checked-index-replay-0000` 終了 0。記録の行「6 Benitoite.Range.CheckedIndex queries (candidates of one obligation) proved by Rust, 1 certificate used at both entries (priority [0]); shifted premises rejected at both entries; rotated premises within range rejected at both entries」 |
| 固定の件数 | `named-final-0000` の記録に「program surface counts: golden 1084 matched, random 50778 matched agree with the fixed counts」 |
| 承認済みの対象外の集合 | 準備（`prepare`）と再読（`verify`）が、R50.20v で更新した承認済みの期待の台帳で通った |
| O118 の残りの三種 | 束（`prep/bundle`）の中で `K10.2b担当`・`pending-X02b`・`r50-dependent` の一致が 0 件 |
| NoMainFile の書き出し | 除外の文字列がリポジトリの根からの相対パス（例 `crates/benitoite/testdata/modules/c11-no-main`） |
| 範囲・区間の段 | `range-sources`・`range-budget`・`interval-manifest`・`p1-scope` が終了 0 |

## 置き場

結果は mpgz690edgew の作業木の `target/fconn6/`（`prep`・`attempts`・`merged`）にある。手元には手元の担当の結果（`target/fconn6/results`）と named-final の `part.json` の控えを残した。
