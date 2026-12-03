# RV-D10-EN.11 の処置記録

本記録は、`RV-D10-EN.11.md`（B10・B11 および `RV-D10-EN.10` 処置のレビュー、重 0・中 3・軽 6・情報 5）の全指摘と設計者・取りまとめの決定に対する処置をまとめたものである。全処置と改訂版 `check_terms.py` の自己検査（17/17）を終えた後に B12（`02-06`〜`02-08`）へ進んだ。

## 1. 所見ごとの処置一覧

| 番号 | 重要度 | 対象 | 処置 |
|---|---|---|---|
| 中 1 | 中 | `docs/design/02-impl/02-05-typechecker.md` L523・L150、`parts/02-05.part1.md`、`check_terms.py`、`B10.md` 3.1 | L523 を上からの見積もりの意味（`estimated so as never to fall below the memory of the created values, without subtracting values dropped mid-evaluation`）へ直し、L150 を `` `finalize`-equivalent finalization `` へ直した。`check_terms.py` に Check 3（`check_backtick_identifiers`、`--check-identifiers`）を追加して欠落だけでなく置き換え・新規出現も検出する形とし（自己検査 Case 16）、`B10.md` 3.1 の件数を処置後の実測（欠落 0 件・新規/コード化 137 件/89 行、識別子書き換え 0 件）へ書き直した |
| 中 2 | 中 | `02-05-typechecker.md` L557・L585・L899、`parts/02-05.part1.md`・`part2.md`、`check_terms.py`、`B08.md` 1.5、`B10.md` 5 | L557 を `scoped atom kinds`、L585 を `same-named scoped atoms`、L899 を `Scoped opaque value types` へ戻し、`range-indexed` を除去した。`check_terms.py` の Check 1 `conflict` 判定で、原文の「範囲」がすべて「範囲付き」の一部である場合と、英語が `scoped`・`scoping` である場合を除外し（語境界の `scope`／`scopes` のみに一致）、自己検査 Case 13 を追加した。改訂版で既訳章の `conflict` を再計測し、残り 67 件（行一致 20 章。`00-01` は B23 確認）を下記第 2 節の B23 申し送りへ記録した |
| 中 3 | 中 | `check_terms.py`、B09 日本語版（`02-01`〜`02-04`）、`01-12`・`02-05` 日本語版、`B09.md` 2・3.1・3.2、`B10.md` 2・3.1・3.2、`RV-D10-EN.10-handling.md` | `_mask_ja_excluded_regions` を、中身に日本語を含まない括弧（注記括弧）だけを伏せ、日本語を含む原文括弧の内部は検査して単独出現に `paren` の印を付ける形へ改めた（あわせて入れ子注記の Check 2a・2c 検査も対応、自己検査 Case 6 更新＋Case 14 追加）。改訂版で B09 の 4 章の括弧内漏れ **+105 件**（`02-01`: +22、`02-02`: +10、`02-03`: +32、`02-04`: +41）、`02-05` の **+4 件**（JA L545・L736）、`01-12` の前回挙げた 5 行（JA L23・L106・L440・L588・L1132）の **+10 件**（計 **+119 件**）を補完した。`B09.md`・`B10.md`・`RV-D10-EN.10-handling.md` の件数と説明を事実に合わせ、`00` 部・`01-01`〜`01-11`・`01-12` 残余を B23 へ申し送った |
| 軽 1 | 軽 | `02-05-typechecker.md` 規範の語 12 行（L547・L583・L634・L684・L685・L831・L844・L918・L1022・L1084・L1176） | 必須要件の 3 行（L634・L685・L844）の `needs to`/`need to` を `must` に、能力・可能性の 9 行（L547・L583・L684・L831・L844・L918・L1022・L1084・L1176）の `may`/`may … neither` を `can`/`cannot` に直した。L1150 の推量 `may have intended` はそのまま残した |
| 軽 2 | 軽 | `02-05-typechecker.md` L104・L289・L495・L753、`B10.md` 2・4 | L104 を `Each record shares the nodes of slots it does not modify`、L495 を `treating only \`Float\` as the unconditional type`、L753 を `reduce finalization cost that grows with type depth` へ直した。L289 の `(first release)` 付き引用は取りまとめ決定どおり英語版に残し、原文側の引用名欠けとして `B10.md` 第 4 節 #2 へ記録した |
| 軽 3 | 軽 | `02-05-typechecker.md` L428・L504・L678・L977・L1120・L1123・L1146・L1147・L1154、`check_terms.py` | L428・L504 の引用名を `"Resolving type class constraints"` へ、01-04 へのリンク 4 箇所（L678・L1123・L1146・L1147）を `Basic types semantics` へ、02-10 へのリンク 3 箇所（L977・L1120・L1154）を `Diagnostics engine` へ揃えた。あわせて B12 条件 1 の Check 4（`check_links_and_quoted_headings`、`--check-links`、自己検査 Case 17）を `check_terms.py` へ追加した |
| 軽 4 | 軽 | `docs/ja/design/02-impl/02-05-typechecker.md` JA L759、`B10.md` 3.1・3.2・4 | JA L759 を原文どおり `単一化（unification）する。` へ戻し、Check 2c の既知の例外 1 件として `B10.md` 3.1・3.2・4 #1 へ記録した |
| 軽 5 | 軽 | 日本語版 `01-06`（2）・`01-07`（10）・`01-12`（22）・`02-03`（1）・`02-04`（1）、`proposal.md` 5.1、`B08.md` 1.5、`check_terms.py` | 2026-11-28 設計者決定に従い、日本語版の `起点（base）` 全 36 箇所を `起点（path base）` へ統一した（英語版の `base` は書き換えない）。`check_terms.py` に `ALLOWED_JA_ANNOTATION_ABBREVS = {"path base": ("base",)}` を追加し（自己検査 Case 15）、`proposal.md` 5.1 と `B08.md` 1.5 の記述を決定どおり改めた |
| 軽 6 | 軽 | `B10.md` 2・3.1・4 | 事実誤認であった旧 4 #1（`#json-形式` のずれ）を削除し（`headings.tsv` の `02-10	3	JSON の形式	JSON format` は維持）、第 2 節・第 3.1 節の件数と blob を処置後の事実へ書き直した |
| 情報 1 | 情報 | `02-05-typechecker.md` L609・L647・L653・L654、`B08.md` 1.5、`B10.md` 3.3 | 取りまとめ決定に従い、`base_eq` 全 4 箇所を Rust `Constraint::Base` と揃う `base` へ改め、全 10 種の原文記法・英語コード書体・Rust 変種の対応表を `B08.md` 第 1.5 節と `B10.md` 第 3.3 節へ記録した |
| 情報 2 | 情報 | `B10.md` 4 #3 | 原文 `02-05` L495（`Float` のみ）と `01-06` L474（`Float`・`Float32`）の食い違いを、原文を直さずに `B10.md` 第 4 節 #3 へ記録した |
| 情報 3 | 情報 | B23 申し送り一覧 | 既訳章の `証明書（certificate）`（`01-12`: 58、`01-09`: 1）と `正規形（normal form）`（`01-12`: 46）は今回変更せず、下記第 2 節の B23 申し送り一覧へ加えた |
| 情報 4 | 情報 | `check_terms.py` L272、`RV-D10-EN.10-handling.md` | `ALLOWED_INDEP_NEXT` の重複した `"全体"` を削除し、`RV-D10-EN.10-handling.md` 軽 1 の件数を純増（`00-03`: +5、`01-03`: +11、全体 +356）へ訂正した |
| 情報 5 | 情報 | 記録確認 | 確認済み。処置不要 |

## 2. 処置後の検証結果と B23 への申し送り一覧

- `python3 -I d10/en/tools/check_terms.py --self-test`: **合格（`SELF_TEST: OK (17/17 cases passed)`）**。
- 更新した `02-05` の blob SHA-1（英語版と日本語版 L3 の「訳の元」の一致を確認済み）:
  - `docs/design/02-impl/02-05-typechecker.md`: `cc8410de820cb5a81172ac6b48e37357897ed04f`（`part1`: `a5e93b7889f780835569da4bfa12195e857e0ac3`、`part2`: `41b2a65f2fa31b5bfa155f75653bca473fe7d3d0`、単純連結でバイト一致）
  - `docs/ja/design/02-impl/02-05-typechecker.md`: `904f918a0ea571c3cf854d65673bacb7784aa4a4`
- 今回の注記補完・`起点（path base）` 統一後の全 21 章（`00-01`〜`00-04`・`01-01`〜`01-12`・`02-01`〜`02-05`）の検証:
  - Check 2a: `02-05` **0 件**、`02-01`〜`02-04` **1 件**（`02-01` JA L29 原文既存の `抽象構文木（abstract syntax tree、AST）` のみ）、`01-12` **2 件**（原文既存の規則名列挙 2 行のみ）。`起点（path base）` 全 36 箇所の統一による Check 2a 違反は **0 件**。
  - Check 2c: `02-05` JA L759（原文既存の `単一化（unification）する`、既知例外 1 件）を除き、残り 20 章すべて **0 件**。

### B23 への申し送り一覧（既訳 21 章＋`README.md`）

1. **Check 1 残存 `conflict`（中 2 改訂後・行一致 20 章で計 67 件）**:
   - 内訳: `00-02`: 2、`00-03`: 10、`00-04`: 6、`01-01`: 1、`01-02`: 2、`01-03`: 4、`01-04`: 1、`01-05`: 1、`01-06`: 1、`01-07`: 5、`01-08`: 1、`01-09`: 1、`01-10`: 1、`01-11`: 1、`01-12`: 17（旧 40 件から減少）、`02-01`: 1、`02-02`: 1、`02-03`: 3、`02-04`: 2、`02-05`: 6（`00-01` は行数差 104 vs 103 のため B23 で個別確認）。一般用法（`Purpose and scope` 等）以外がないことを B23 で全件確認する。
2. **Check 2b 残存 `term:paren`（中 3 改訂・B09/`02-05`/`01-12` 5 行補完後）**:
   - `00` 部（`00-01`〜`00-03`）: **37 件**（`00-01`: 13、`00-02`: 8、`00-03`: 16）。
   - `01-01`〜`01-11`: **162 件**（`01-01`: 5、`01-02`: 43、`01-03`: 27、`01-04`: 6、`01-05`: 23、`01-06`: 20、`01-07`: 13、`01-08`: 9、`01-09`: 1、`01-10`: 2、`01-11`: 13）。
   - `01-12`: **128 件**（旧 138 件から前回挙げた 5 行の 10 件を補完済み）。
   - B09（`02-01`〜`02-04`）: **1 件**（`02-03` JA L357 `構文解析` → `syntax errors`）。
   - `02-05`: **1 件**（JA L759 原文既存の `（出現検査、occurs check）`）。
3. **Check 2b 残存 `term:standalone`（変更なし）**:
   - `00-01`〜`00-03`: 0 件、`01-01`〜`01-11`: 8 件、`01-12`: 34 件、B09: 28 件、`02-05`: 14 件。
4. **既訳章の注記英語の統一確認（情報 3）**:
   - `証明書（certificate）`（`01-12`: 58 件、`01-09`: 1 件）と `02-05` の `証明書（proof certificate）` の揃え方、および `正規形（normal form）`（`01-12`: 46 件）と用語集の `正規形`（`canonical form`）の扱いを B23 の全章照合で確定する。
5. **Check 2c 既知の残り**:
   - `README.md` の 5 件（`RV-D10-EN.10` から継続）および `02-05` JA L759 の 1 件（原文既存 `単一化（unification）する`、設計者判断待ち）。
