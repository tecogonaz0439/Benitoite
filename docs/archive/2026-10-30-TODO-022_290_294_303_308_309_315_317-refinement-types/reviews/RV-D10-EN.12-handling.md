# RV-D10-EN.12 の処置記録

本記録は、`RV-D10-EN.12.md`（B12 および `RV-D10-EN.11` 処置のレビュー、重 0・中 2・軽 5・情報 4）の全指摘と次回の条件に対する処置をまとめたものである。すべての処置と改訂版 `check_terms.py` の自己検査（18/18）を終えたうえで B13（`02-09`〜`02-11`）へ進んだ。

## 1. 所見ごとの処置一覧

| 番号 | 重要度 | 対象 | 処置 |
|---|---|---|---|
| 中 1 | 中 | `docs/design/02-impl/02-08-vm.md` L102・L247・L321・L337・L411、`docs/ja/design/02-impl/02-08-vm.md` L3・L249・L323・L339、`B12.md` 2・3・5 | 英語版 5 行の `interrupt flag(s)` を、用語集と既訳 `02-01` L135 に揃えて `interrupt request flag`（L102 は `reads the interrupt request flag`）へ統一した。日本語版 JA L249・L323・L339 の「中断の印」に `（interrupt request）` を補い（注記数 830 → 833）、`B12.md` 第 2・3・5 節を処置後の事実へ書き直した |
| 中 2 | 中 | `docs/design/02-impl/02-07-bytecode.md` L340・L342・L351・L353、`docs/ja/design/02-impl/02-07-bytecode.md` L3、`headings.tsv` L534、`B12.md` 2・5 | 用語集の `implementation limit` に揃え、L340 を `### Implementation limits`、L342 を `an implementation limit diagnostic`、L351 を `the implementation limit category`、L353 を `implementation limit \`L0112\`` へ改め、`headings.tsv` の対応行も `Implementation limits` へ更新した。英語版全章を走査し、旧アンカー `#language-implementation-limits` を引くリンクがないことを確認した。あわせて次回の条件 2（用語集の英語の直前に別の語が付いた出現の機械一覧）を `check_terms.py` の Check 5（`--check-prefixed-terms`、自己検査 Case 18）として組み込んだ |
| 軽 1 | 軽 | `docs/design/02-impl/02-06-ir-and-lowering.md` L90・L131・L275、`docs/design/02-impl/02-08-vm.md` L229・L280・L418・L426 | 7 箇所すべてをレビューの修正案どおり元の意味と文の形へ戻した（`02-06` L90 `head names used directly without binding`、L131 `Lowering into closed expression tables and hidden range values`、L275 二文分離 `The counts also include ...`、`02-08` L229 `Because even a pair of the same object has its components inspected on the first visit`、L280 `matches the case where no other task operated on the cell between the read and the write`、L418 `do not await child tasks; child tasks also stop by the same procedure.`、L426 `received during the interrupt shutdown procedure`） |
| 軽 2 | 軽 | `docs/design/02-impl/02-06-ir-and-lowering.md` L117・L289、`docs/design/02-impl/02-08-vm.md` L421 | 3 箇所すべてをレビューの修正案どおり直した（`02-06` L117 `` `with` and `lazy` blocks and `handle` bodies and clauses ``、L289 `` the bodies of `use` and `lazy` and the bodies and clauses of `handle` ``、`02-08` L421 `make that task wait and advance other tasks`） |
| 軽 3 | 軽 | `B12.md` 2・3・5 | 第 2 節の `02-08` 見出し数を `29（H1 1・H2 3・H3 18・H4 7）` に、ファイルサイズ・blob SHA-1・注記数（833、計 1,746）を処置後の値に、「書き足した・書き換えた文」の記述を軽 1 処置後の事実（0 件）に、第 3 節の Check 1・2b・3 件数と第 5 節の「中断の印」の項目を中 1・中 2 の処置に合わせて書き直した |
| 軽 4 | 軽 | `d10/en/tools/check_terms.py` | Check 3（`check_backtick_identifiers`）から `if orig_has_ja_bt: continue` を除き、日本語を含むバッククォート要素だけを除外して ASCII 要素の `added` は出す形に改め、自己検査 Case 16 に `` `名前#関数` と `finalize` を使う。 `` と `` `name#function` and `finish` are used. `` の組を足した。Case 13 に `範囲の検査は一つの範囲で行う。` と `The check uses one scope.` が `conflict` になる assert を足した。`_has_non_scoped_han_i` の docstring を実装（`範囲付き`/`有効範囲`/`範囲引数` の除外）に合わせた |
| 軽 5 | 軽 | `docs/design/02-impl/02-05-typechecker.md` L720・L777・L880・L1059・L1090、`d10/en/parts/02-05.part2.md`、`docs/ja/design/02-impl/02-05-typechecker.md` L3、`B10.md` 2・3.1・4 | `02-05` の 5 行（および `parts/02-05.part2.md`）のリンク文字列を確定章題（`Core calculus and desugaring`・`Diagnostics engine`・`Formal semantics and verification`）へ揃え、`B10.md` 第 4 節 #4 に原文の短いリンク文字列として記録した。既訳 24 章すべてに Check 4 を当てた件数を下記第 2 節に載せ、`02-05` 以外の残りを B23 へ申し送った |
| 情報 1 | 情報 | `B12.md` 4 #5 | 原文 `02-07` L140（命令の番号は本章では定めない）と L57（`BuilderNew=91`〜`BuilderLength=95`）・L105（`EXT` 番号 15）の食い違いを、原文を直さずに `B12.md` 第 4 節 #5 へ記録した |
| 情報 2 | 情報 | 下記第 2 節 B23 申し送り一覧 | 既訳の 00 部と `01-01`〜`01-11` の Check 2a 残存 135 件、既訳 24 章の Check 4 検出 73 件（`01-03` へのリンク `Names, scopes, and modules` と `Names, scope, and modules` の揺れ等を含む）、および未訳章から B12 へ入る日本語アンカー 3 件（`02-09` L302・`03-06` L419・`07-04` L843。うち `02-09` L302 は B13 で更新）を B23 申し送り一覧へ加えた |
| 情報 3 | 情報 | 記録確認 | 確認済み。処置不要 |
| 情報 4 | 情報 | 記録確認 | 確認済み。処置不要 |

## 2. 処置後の検証結果と B23 への申し送り一覧

- `python3 -I d10/en/tools/check_terms.py --self-test`: **合格（`SELF_TEST: OK (18/18 cases passed)`）**（既存 17 件＋Check 5 Case 18）。
- 英語版を直した 4 章の blob SHA-1（日本語版 L3 の「訳の元」を直後の値で埋め直し、一致を確認済み。`02-05` は `part1` と `part2` の単純連結が本体とバイト一致することを確認済み）:
  - `02-05-typechecker.md`: EN `58217b84d6dafbd4ecbd61ebdc448b90ddf9d314`（`part2`: `473c3294ac689f931faa73e27668524c055f4054`） / JA `0d8887123e808861f54082e64ad145f8861ef7cd`
  - `02-06-ir-and-lowering.md`: EN `c78bd7d8e9153844d1cb2859144d2f59ab864604` / JA `f3f909ca1f81d24b13d227a867c83a1c56663c76`
  - `02-07-bytecode.md`: EN `afe26336f52e631c9b948dfcea0eb32b4ed0539c` / JA `fa9284b1c43a3cfef5c28258f4d0d3dca169fa8c`
  - `02-08-vm.md`: EN `3a13caaaa8b881a7022fbce1e570e98bab58440c` / JA `4053e2c9d4302c6eec2d41432c4e8b1aa4dafaab`
- 処置後の `02-05`〜`02-08` の `check_terms.py` 結果:
  - `02-05`: Check 1 `term=69, conflict=6, ordinary=203`、Check 2a **0**、Check 2b `standalone=14, paren=1, compound=177`、Check 2c `1`（既知例外 JA L759）、Check 3 `missing=0, added=154（99 行）`、Check 4 **3**（SELF 2 件 L46/L474＋`02-06` 節リンク書式 1 件 L799）
  - `02-06`: Check 1 `term=16, conflict=4, ordinary=66`、Check 2a **0**、Check 2b `standalone=3, paren=0, compound=34`、Check 2c **0**、Check 3 `missing=0, added=23（12 行）`、Check 4 **0**
  - `02-07`: Check 1 `term=16, conflict=2, ordinary=27`、Check 2a **0**、Check 2b `standalone=4, paren=1, compound=25`、Check 2c **0**、Check 3 `missing=0, added=5（4 行）`、Check 4 **0**
  - `02-08`: Check 1 `term=46, conflict=2, ordinary=81`、Check 2a **0**、Check 2b `standalone=7, paren=0, compound=13`、Check 2c **0**、Check 3 `missing=0, added=9（8 行）`、Check 4 **1**（既知 SELF L146）

### 既訳 24 章（`00-01`〜`00-04`・`01-01`〜`01-12`・`02-01`〜`02-08`）への Check 4 実行結果（軽 5）

`02-05` 軽 5 の処置後に既訳 24 章すべてへ Check 4（`--check-links`）を実行した結果は **計 73 件**である（0 件の章: `00-01`・`01-01`・`01-04`・`01-05`・`01-08`・`01-10`・`01-11`・`02-06`・`02-07` の 9 章）。

| 章 | 件数 | 内訳と主な内容 |
|---|---:|---|
| `00-02` | 1 | `quoted_heading_missing` 1（`02-01` `"Check and run paths"`） |
| `00-03` | 3 | `quoted_heading_missing` 3（未訳章 `02-10`・`03-01`・`05-01`） |
| `00-04` | 23 | `link_label_title_mismatch` 20（`01-03` `Names, scopes, and modules` 18 件、`README` 1 件、`benitoite.md` 1 件）、`link_label_inconsistent` 1（`01-12`）、`quoted_heading_missing` 2（未訳章 `06-04`・`03-06`） |
| `01-02` | 2 | `link_label_title_mismatch` 1（`README`）、`link_label_inconsistent` 1（`01-06` `Type system, "Type aliases (first release)"`） |
| `01-03` | 1 | `quoted_heading_missing` 1（未訳章 `06-09`） |
| `01-06` | 7 | `link_label_inconsistent` 7（未訳章 `03-06` に対する `Standard library` vs `Range`） |
| `01-07` | 3 | `link_label_inconsistent` 2（`01-06` `Type system, "Type aliases (first release)"`、`01-02` `file header`）、`quoted_heading_missing` 1（未訳章 `07-01`） |
| `01-09` | 1 | `quoted_heading_missing` 1（未訳章 `03-07`） |
| `01-12` | 20 | `link_label_inconsistent` 18（`07-04` 節リンク書式 12 件、`01-03` `Names, scopes, and modules` / `Names and modules` 4 件、`01-02`・`01-04` 章番号リンク 2 件）、`quoted_heading_missing` 2（`03-06` `"built-in"`・`"source"` の語句引用） |
| `02-01` | 1 | `quoted_heading_missing` 1（未訳章 `07-03`） |
| `02-02` | 2 | `quoted_heading_missing` 2（未訳章 `02-10`、`01-08` 説明句の引用） |
| `02-03` | 1 | `quoted_heading_missing` 1（未訳章 `06-03`） |
| `02-04` | 4 | `quoted_heading_missing` 4（未訳章 `03-01`・`02-09`・`03-10`、`01-12` `"Modules, imports, and visibility"`） |
| `02-05` | 3 | `quoted_heading_missing` 2（既知 SELF L46・L474）、`link_label_inconsistent` 1（L799 `02-06 "Internal exit reporting"`） |
| `02-08` | 1 | `quoted_heading_missing` 1（既知 SELF L146） |

### B23 への申し送り一覧（`RV-D10-EN.11` 申し送り＋`RV-D10-EN.12` 情報 2 追加分）

1. **Check 1 残存 `conflict`（行一致 23 章で計 75 件）**:
   - 既訳 20 章 67 件（`RV-D10-EN.11-handling.md` 記載のとおり、`00-01` は行数差のため個別確認）＋B12 3 章 8 件（`02-06`: 4、`02-07`: 2、`02-08`: 2、いずれも一般の `scope` 用法）。
2. **Check 2a の残り（既訳 00 部・`01-01`〜`01-12`・`02-01`、計 138 件。情報 2 追加）**:
   - 00 部・`01-01`〜`01-11` の計 **135 件**（`00-02`: 1、`00-03`: 4、`00-04`: 14、`01-01`: 14、`01-02`: 7、`01-03`: 11、`01-04`: 9、`01-05`: 11、`01-06`: 38、`01-07`: 12、`01-08`: 5、`01-09`: 2、`01-11`: 7）＋`01-12` 2 件＋`02-01` 1 件（いずれも原文既存括弧等）。B23 で一括点検する。
3. **Check 2b 残存 `term:paren`・`term:standalone`**:
   - `term:paren`: 00 部 37 件・`01-01`〜`01-11` 162 件・`01-12` 128 件・B09 1 件・`02-05` 1 件・B12 1 件（`02-07` JA L39）。
   - `term:standalone`: 00 部 0 件・`01-01`〜`01-11` 8 件・`01-12` 34 件・B09 28 件・`02-05` 14 件・B12 14 件（`02-06`: 3、`02-07`: 4、`02-08`: 7）。
4. **既訳章の Check 4（リンク文字列の揺れ・引用見出し名）残り（計 73 件。情報 2 追加）**:
   - 上表の 73 件。特に `01-03` へのリンクの `Names, scopes, and modules`（22 件）と章題 `Names, scope, and modules`（51 件）の揺れ、`01-06` への `Type system, "Type aliases (first release)"`（`01-02` L1089・`01-07` L27）、既訳章間の引用見出し不一致（`00-02` L62・`02-04` L151 等）を B23 で一括統一する。
   - なお、この 73 件は B13 完了後の `d10/en/batches/B13.md` 第 3.6 節の表（全 27 章・計 69 件）が最新の起点として上書きする（`RV-D10-EN.13` 情報 2）。
5. **未訳章から B12 へ入る日本語アンカー 3 件（情報 2 追加）**:
   - `02-09` L302（`02-08-vm.md#参照インタプリタ` → `#reference-interpreter`。B13 で更新）・`03-06` L419（`02-06-ir-and-lowering.md#書式化の内部頭` → `#internal-formatting-heads`）・`07-04` L843（`02-08-vm.md#値の表現` → `#value-representation`）。
6. **既訳章の注記英語統一・Check 2c 既知の残り（継続）**:
   - `証明書（certificate）`（`01-12`: 58、`01-09`: 1）と `正規形（normal form）`（`01-12`: 46）の統一確認、および Check 2c の `README.md` 5 件・`02-05` JA L759 1 件。
