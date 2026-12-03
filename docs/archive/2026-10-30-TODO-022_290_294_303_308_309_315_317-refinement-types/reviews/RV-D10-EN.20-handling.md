# RV-D10-EN.20 の処置記録

本記録は、`RV-D10-EN.20.md`（B20 および `RV-D10-EN.19` 処置のレビュー、重 0・中 1・軽 7・情報 5）の判定 1〜8 および全所見に対する処置をまとめたものである。`d10/en/parts/07-04.part3.md` の 46 行（判定 1〜7 の 40 行および `constructor tester` 統一の 6 行）と、関連する `07-04.part1.md` の 3 行・`07-04.part2.md` の 6 行を修正し、`check_terms.py --self-test`（23/23）と部分 3 への Check 1〜7・大章の追加検査を `--orig-start-line 872 --orig-end-line 1529` で出し直して `B20.md` を更新したうえで、B21（`07-04` L1530–L1877 の英訳、4 パート結合、日本語版作成）へ進んだ。

## 1. 所見ごとの処置一覧

| 番号 | 重要度 | 対象 | 処置 |
|---|---|---|---|
| 判定 1（中 1） | 中 | `d10/en/parts/07-04.part3.md` パート L461（原文 L1332） | Source が許す側に入って読めていた箇所を修正案どおり `rejection of construction via Source, of patterns other than wildcards and variables, and of constructor values, plus distinction from ordinary resources` へ直した |
| 判定 2（軽 1） | 軽 | `d10/en/parts/07-04.part3.md` パート L100・L102・L227・L241（原文 L971・L973・L1098・L1112） | 予算の「超過」8 箇所を算術のあふれ（`overflow`）と区別し、修正案どおり `exceed`・`exceedance` へ直した（L971 の 4 箇所、L973 の 2 箇所、L1098、L1112）。算術の「あふれ」の `overflow` は維持した |
| 判定 3（軽 2） | 軽 | `d10/en/parts/07-04.part3.md` パート L279・L211・L582・L583・L595・L604（原文 L1150・L1082・L1453・L1454・L1466・L1475）、および `part1` 3 行・`part2` 6 行・`part3` 6 行 | L1150 を `out-of-range cases`、L1082 を `responder or execution-environment stops`、L1453・L1454・L1466・L1475 の「判定」を `predicate(s)` へ直した。さらに取りまとめの判断に従い、部分 1〜3 の `constructor tester` 系（計 12 箇所）および同じ段落・行内の短縮形 `tester functions`/`tester equivalence`（計 5 箇所）を `01-12` の `constructor-predicate functions`・`constructor predicates`・`predicate functions`・`predicate equivalence` へ統一した（直した全 15 行の詳細は `B21.md` にも記載した） |
| 判定 4（軽 3） | 軽 | `d10/en/parts/07-04.part3.md` パート L359・L495・L506・L548・L522・L353・L205（原文 L1230・L1366・L1377・L1419・L1393・L1224・L1076） | 別概念の英語を当てていた 7 行を修正案どおりに直した（L1230 `union`、L1366 `mathematical coefficients`、L1377 `coefficient preservation`、L1419 `implementation classes`、L1393 `in-kernel decide checks`、L1224 `Two fixed matching examples`、L1076 `Re-checking with observations for export`） |
| 判定 5（軽 4） | 軽 | `d10/en/parts/07-04.part3.md` パート L259・L263・L265（原文 L1130・L1134・L1136） | Lean の具体値の形 `other` 3 箇所を `01-12` に揃えてコード書体の `` `other` `` へ直した。素の語のコード書体化による出現増（+3 回）を `B20.md` 3.1 の大章の追加検査に記録した |
| 判定 6（軽 5） | 軽 | `d10/en/parts/07-04.part3.md` パート L219・L72・L275・L339・L243・L231・L381・L436・L437・L487・L501・L602（原文 L1090・L943・L1146・L1210・L1114・L1102・L1252・L1307・L1308・L1358・L1372・L1473） | 主体・向き・因果・掛かり先が変わっていた 12 行を、すべてレビューの修正案どおりに直した |
| 判定 7（軽 6） | 軽 | `d10/en/parts/07-04.part3.md` パート L192・L66・L578・L597・L628・L126・L417（原文 L1063・L937・L1449・L1468・L1499・L997・L1288） | L1063 の `must` を除いて要求の文（`Acceptance requires zero depth exclusions ...`）に改め、原文にない語（L937 `per-function`→`individual`、L1449 `elaborated` 除去、L1468 `for executed calls`→`shape conditions of executed internal pipes`、L1499 `inter-function` 除去）を除き、L997 の「認める」（`permit(s)`）と L1288 の「定義」（`reviews of definitions and statements`）を補った |
| 判定 8（軽 7） | 軽・再検査 | `d10/en/parts/07-04.part3.md`、`B20.md` 2.1・3.1・3.4 | 修正後の `07-04.part3.md`（変更 46 行、658 行維持、267,847 B〔261.6 KiB〕、blob `38cc975c14eb00e0311452a9eeb31eb8017e237a`）へ `check_terms.py --self-test`（23/23）と Check 1〜7・大章の追加検査を `--orig-start-line 872 --orig-end-line 1529` で出し直し、`B20.md` 2.1（サイズ・blob・書き足し文 0 件の再確認）・3.1（英語側の規範語全件一覧とバッククォート総出現数 1,154→1,157 の記録）・3.4（Check 5 の 81→80 件）を更新した |
| 情報 1〜5 | 情報 | 確認・B21 への引き継ぎ・B23 申し送り | 情報 1〜2 を確認した。情報 3 の容量合計の食い違いは `B21.md` 第 7 節の見込み表で算出し直して整えた。情報 4 の B23 候補（`全関係定義`→`all relevant definitions` 等）は `B21.md` 第 6 節へ引き継いだ。情報 5 の引き継ぎ（L1294・L1296・L1526–L1528・`Differences in representation`）は B21 の英訳へ適用した |

## 2. 処置後の `07-04.part3.md` の検証結果

- `check_terms.py --self-test`: **`SELF_TEST: OK (23/23 cases passed)`**
- `d10/en/parts/07-04.part3.md`:
  - 変更行数: **46 行**（判定 1〜7 の 40 行: パート L66・L72・L100・L102・L126・L192・L205・L211・L219・L227・L231・L241・L243・L259・L263・L265・L275・L279・L339・L353・L359・L381・L417・L436・L437・L461・L487・L495・L501・L506・L522・L548・L578・L582・L583・L595・L597・L602・L604・L628、および `constructor tester` 統一の 6 行: パート L110・L194・L235・L237・L442・L629）、総行数 658 行（原文 L872–L1529 と一致）
  - サイズ / blob SHA-1: **267,847 B**（261.6 KiB） / `38cc975c14eb00e0311452a9eeb31eb8017e237a`（処置前は 267,585 B / `6004c645abdf12005bd99c70bde3259ed1db122f`）
  - Check 1: `165 hits`（`term=12, conflict=13, ordinary=140`。変化なし）
  - Check 3: `9 lines`（`missing=0, merged=0, malformed=0, added_or_replaced=16`。変化なし）
  - Check 4: `6 hits`（変化なし）
  - Check 5: `80 hits`（軽 6 の L1499 `inter-function` 除去により 81→80 へ −1）
  - Check 6: `69 hits`（`watch=11, glossary=58`。変化なし）
  - Check 7: `200 hits`（`en_matched=194, ja_annotated=0`。変化なし）
  - 英語側の規範語（コード内を除く）: `must` 5 行・9 出現（L1015×5・L1028・L1033・L1049・L1076。原文「なければならない」5 行と一致）、`may` 1 行・1 出現（L963）、`need to` 1 行・1 出現（L1013）、`can` 14 行・15 出現、`cannot` 10 行・11 出現、`should` 0 件、`shall` 0 件。
  - 大章の追加検査: バッククォート内の一意集合は原文 915 個（出現 1,154 回）vs 英語版 915 個（出現 1,157 回）。差は日本語を含むコード書体 15 種（16 出現）の英訳置換と、軽 4 の素の語 `other` のコード書体化 3 出現（L1130・L1134・L1136）のみ。数値の表記差は 23 行（値の変更 0 件）。
- あわせて `constructor tester` 統一で修正した `07-04.part1.md`（3 行: L66・L80・L451）および `07-04.part2.md`（6 行: パート L23・L25・L37・L97・L123・L169＝原文 L477・L479・L491・L551・L577・L623）についても Check 1〜7 を再実行し、件数の悪化が 0 件であることを確認した。
- なお、続く B21 の 4 パート結合前横断照合で、さらに `part1` 4 行（L109・L292・L404・L406）・`part2` 1 行（L767）・`part3` 2 行（L1045・L1154）を統一した。結合時の最終サイズ・blob（`part3` は 267,862 B / `ff1c75e3d8e250f624c13ca53a6552f19be6af11`）は `B21.md` 2.1 に記録している。
