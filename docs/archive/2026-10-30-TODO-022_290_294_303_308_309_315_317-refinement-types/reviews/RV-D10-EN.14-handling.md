# RV-D10-EN.14 の処置記録

本記録は、`RV-D10-EN.14.md`（B14 および `RV-D10-EN.13` 処置のレビュー、重 0・中 1・軽 3・情報 6）の判定 1〜6、全所見、および取りまとめの指示（`03-01` L88 の設計書内容の直し）に対する処置をまとめたものである。すべての処置と改訂版 `check_terms.py` の自己検査（21/21）、既訳全 29 章への Check 7（同音の術語の一覧）の実行を終えたうえで B15（`03-07`〜`03-10`・`05-01`）へ進んだ。

## 1. 所見ごとの処置一覧

| 番号 | 重要度 | 対象 | 処置 |
|---|---|---|---|
| 中 1(a) | 中 | `docs/ja/design/03-interop/03-06-stdlib.md` L297・L319・L526・L881、`B14.md` 2・3.1・3.2・5 | 日本語版の L526（計算量の定数倍）・L881（宣言情報 JSON の述語の木の中の定数項）の `（constant）` を外し、L297・L319 も L276 の「定数引数」に揃えて外した（4 箇所とも `const` 宣言ではないため）。英語版は一般英語の `constant` を維持した。語・行・理由を `B14.md` 第 5 節へ、外した後の Check 2b 件数（`standalone=11, paren=2, compound=42, ordinary=322`）と注記数（440 件）を `B14.md` 第 2 節・第 3.1 節・第 3.2 節へ記録した |
| 中 1(b) | 中 | `d10/en/tools/check_terms.py`、`reviews/RV-D10-EN.13-handling.md` 第 1 節 軽 5 | Check 6 の範囲の記述（ファイル先頭 docstring、`check_en_vs_orig_reverse` の docstring、自己検査 Case 20 の注、および `RV-D10-EN.13-handling.md` 第 1 節の軽 5 の行）を、「Check 6 は中 2(a)・軽 3 の形を拾い、中 1・中 2(b) の形（原文に用語集の日本語が一般の意味である）は拾えない」と事実に合わせて書き直した。そのうえで、同音の術語の一覧の照合 **Check 7**（`--check-homonyms` / `check_homonymous_terms`、`HOMONYMOUS_JA_TERMS` は D10-EN.15 時点で 26 語を列挙〔うち `パイプ` は `load_glossary` の `\|` 分割の不具合で未読込だったため実働 25 語。D10-EN.16 の `RV-D10-EN.15` 処置で修正し 29 語実働へ拡張〕）を新設した。原文の行と語の組ごとに一件、英語版の行の一致語と日本語版の注記を並べて出力し、合否には含めない。自己検査 Case 21 に実際の `02-09` L80（原文「相対パスを解決する起点」、処置前の英語版 `path base`、日本語版 `起点（path base）`）・L395・`03-06` L524 の形と Check 6 が拾えない前提の検証を加え、**21/21 合格**を確認した。既訳全章への実行結果を下記第 2 節に記録し、B15 以外の残りの章を B23 へ申し送った |
| 軽 1 | 軽 | `docs/design/03-interop/03-01-library-structure.md` L86、`docs/design/03-interop/03-06-stdlib.md` L207・L270・L276・L297・L589 | 6 箇所を修正案どおりに直した（`03-01` L86 `This is treated as the only exception: the only dependency that requires a C compiler.`、`03-06` L207 `Notational differences such as uppercase letters, omission of zeros, or a hexadecimal trailing part are also rejected by the direct-input canonical-form rule.`、L270 ``When the same success value is passed directly to standard `value`, the stored closed interval is propagated to subsequent arithmetic.``、L276・L297 `the element obtained on success`〔なおレビュー本文は 2 箇所目を L293 と記したが、実在位置は L297 だったため L297 を修正〕、L589 `` `Decimal` is the basic type for decimal numbers. ``） |
| 軽 2 | 軽 | `docs/design/03-interop/03-06-stdlib.md` L342・L345・L354・L399・L402、`B14.md` 3.1・4 | 表の 5 行で原文にないリンクを足していた箇所を、既訳章と同じ文字だけの参照（`01-04 "Type conversions"`、`01-04 "Bitwise operations (first release)"`）へ戻し、`B14.md` 第 3.1 節・第 4 節へ記録した |
| 軽 3 | 軽 | `d10/en/batches/B14.md` 1・2・3.1・3.2・4・5 | 第 1 節に D10-EN.14 の開始〜終了時刻（取りまとめ記録の `2026-11-28 21:34:20`〜`22:02:50`）を追記し、第 3.1・3.2 節の Check 3 記載を「Check 3 が報告したのは 4 箇所。素の語のコード書体化は全章と同じ慣行で、総数は数えていない」へ改め、第 4 節・第 5 節に軽 2・中 1(a)・情報 3・設計書内容の直しを反映した |
| 情報 2（取りまとめ指示） | 設計書の内容の直し（訳ではない） | `docs/design/03-interop/03-01-library-structure.md` L88、`docs/ja/design/03-interop/03-01-library-structure.md` L90、`B14.md` 2・3.1・3.2・4 | 取りまとめの指示に基づき、`03-01` 英語版 L88・日本語版 L90 の `benitoite test` に関する一文だけを、実装および `02-11` L90 に合わせて改訂した（**設計書の内容の直しであり、英訳の範囲の変更ではない**）。段落のほかの文は変えていない。前後の文は下記第 2 節のとおり |
| 情報 3 | 情報 | `B14.md` 4 #7 | `03-06` L64（「上の表の「モジュール」の欄」と表見出し「モジュール・型・エフェクト」の差）を `B14.md` 第 4 節 #7 に追記した |
| 情報 1・4・5・6 | 情報 | 確認済み | 情報 4（Check 2a の英字リンク括弧・コード外の `\``）は B15 に影響しないことを確認済み。情報 5 の日本語アンカー（`03-07` L294・`03-09` L15・`03-10` L17）および `headings.tsv` 暫定行との一致は B15 で適用する |
| 判定 6 | blob 更新 | `docs/ja/design/03-interop/03-01-library-structure.md` L3、`docs/ja/design/03-interop/03-06-stdlib.md` L3 | 英語版を直した 2 章の日本語版の「訳の元」blob SHA-1 を `git hash-object` の新しい値へ埋め直した |

## 2. 処置後の検証結果と 03-01 の設計書の直し

### 03-01 の設計書の内容の直し（訳ではない）の前後

- **英語版 `docs/design/03-interop/03-01-library-structure.md` L88**:
  - 修正前: ``Because `benitoite test` creates a run per test function, it creates an engine and compiles components for each test that calls external functions.``
  - 修正後: `` `benitoite test` passes one per-launch `ExternalSession` to each test run, creating the engine and compiling components once on the first run that calls an external function; `Store`, `Instance`, and the like remain separate per run ("Test execution" in [Script execution and embedding](../02-impl/02-11-embedding.md)).``
- **日本語版 `docs/ja/design/03-interop/03-01-library-structure.md` L90**:
  - 修正前: `` `benitoite test` はテストの関数（test function）ごとに実行を作るので、外部の関数（external function）を呼ぶテストごとにエンジンを作り、コンポーネント（component）をコンパイルする。``
  - 修正後: `` `benitoite test` は一回の起動の `ExternalSession` を各テストの実行へ渡し、外部の関数（external function）を呼ぶ最初の実行で一度だけエンジンを作り、コンポーネント（component）をコンパイルする。`Store`・`Instance` などは実行ごとに分ける（[スクリプト実行と埋め込み](../02-impl/02-11-embedding.md)の「テストの実行」）。``

### 処置後の `check_terms.py` と B14 2 章の検査結果

- `python3 -I d10/en/tools/check_terms.py --self-test`: **合格（`SELF_TEST: OK (21/21 cases passed)`）**。
- 処置後の B14 2 章の blob SHA-1・サイズ・注記数:
  - `03-01-library-structure.md`: EN `97586604276a53d0953425a27341a5b7d4ebdea9`（23,091 B） / JA `8291abfb5cde7b1daebfc43435ab3cc76a078a72`（27,490 B、注記 115 件）
  - `03-06-stdlib.md`: EN `541da0a5d96402a436d42ec3a96169913b2032d6`（148,318 B） / JA `9bdc80e2c1402ff815a514808fb21f8a30bd92cf`（161,278 B、注記 440 件）
- 処置後の Check 1〜7:
  - `03-01`: Check 1 `term=5, conflict=2, ordinary=11`、Check 2a **0**、Check 2b `standalone=3, paren=0, compound=12, ordinary=54`、Check 2c **0**、Check 3 `1 行（missing=0, merged=0, added=3）`、Check 4 **0**、Check 5 **9**、Check 6 **4**（`watch=2, glossary=2`）、Check 7 **14**（`en_matched=10, ja_ann=7`）。
  - `03-06`: Check 1 `term=19, conflict=7, ordinary=78`、Check 2a **1**（既知の括弧内リンク）、Check 2b `standalone=11, paren=2, compound=42, ordinary=322`、Check 2c **0**、Check 3 `11 行（missing=0, merged=0, added=12）`、Check 4 **0**、Check 5 **55**、Check 6 **46**（`watch=16, glossary=30`）、Check 7 **57**（`en_matched=41, ja_ann=26`）。

### 新設 Check 7（同音の術語の一覧）の既訳全 29 章への実行結果

Check 7 の対象は、指摘の 14 語（`起点`・`根`・`定数`・`誤りの型`・`呼び出しの情報`・`中断の印`・`証明書`・`選択肢`・`解放`・`契約`・`字句`・`正規形`・`属性`・`権限`）に、一般の意味や外部領域の意味と重なりやすい用語集の 12 語（`パイプ`・`リンク`・`ストア`・`問い合わせ`・`修正案`・`型の別名`・`区画`・`単位`・`枠`・`バージョン`・`パッケージ`・`リソース`）を加えた **26 語**とした。基準原文（`892867ded`）と行数が一致する既訳 28 章へ実行した結果は次のとおりである（`00-01-goals.md` は 104 行≠103 行のため B23 で個別確認）。B14 の 2 章（計 71 件）は本起動で全件確認し、B01〜B13 の 26 章（計 2,439 件）および `00-01` を B23 へ申し送る。

| 章 | Check 7 件数 | 英語版に用語集の語あり | 日本語版に注記あり | 扱い |
|---|---:|---:|---:|---|
| `00-01-goals.md` | —（104≠103） | — | — | B23 個別確認 |
| `00-02-architecture.md` | 6 | 6 | 2 | B23 申し送り |
| `00-03-roadmap.md` | 22 | 22 | 15 | B23 申し送り |
| `00-04-glossary.md` | 101 | 90 | 39 | B23 申し送り |
| `01-01-lexical.md` | 39 | 34 | 33 | B23 申し送り |
| `01-02-syntax.md` | 133 | 119 | 105 | B23 申し送り |
| `01-03-names-modules.md` | 81 | 77 | 57 | B23 申し送り |
| `01-04-types-basic.md` | 18 | 12 | 11 | B23 申し送り |
| `01-05-data-types.md` | 28 | 27 | 22 | B23 申し送り |
| `01-06-type-system.md` | 46 | 38 | 34 | B23 申し送り |
| `01-07-effects.md` | 47 | 37 | 26 | B23 申し送り |
| `01-08-evaluation.md` | 18 | 18 | 8 | B23 申し送り |
| `01-09-errors.md` | 10 | 8 | 6 | B23 申し送り |
| `01-10-resources.md` | 60 | 60 | 39 | B23 申し送り |
| `01-11-concurrency.md` | 13 | 13 | 6 | B23 申し送り |
| `01-12-core-calculus.md` | 682 | 577 | 422 | B23 申し送り |
| `02-01-pipeline.md` | 41 | 41 | 23 | B23 申し送り |
| `02-02-source-and-spans.md` | 30 | 26 | 14 | B23 申し送り |
| `02-03-frontend.md` | 104 | 87 | 76 | B23 申し送り |
| `02-04-resolver.md` | 95 | 90 | 62 | B23 申し送り |
| `02-05-typechecker.md` | 271 | 246 | 180 | B23 申し送り |
| `02-06-ir-and-lowering.md` | 52 | 51 | 39 | B23 申し送り |
| `02-07-bytecode.md` | 50 | 48 | 30 | B23 申し送り |
| `02-08-vm.md` | 190 | 188 | 89 | B23 申し送り |
| `02-09-runtime.md` | 154 | 142 | 62 | B23 申し送り |
| `02-10-diagnostics.md` | 119 | 111 | 80 | B23 申し送り |
| `02-11-embedding.md` | 29 | 24 | 12 | B23 申し送り |
| `03-01-library-structure.md` | 14 | 10 | 7 | **全件確認済み（誤注記 0 件）** |
| `03-06-stdlib.md` | 57 | 41 | 26 | **全件確認済み（誤注記 0 件）** |
| **合計（行一致 28 章）** | **2,510** | **2,243** | **1,525** | B01〜B13 の 2,439 件＋`00-01` を B23 申し送り |

## 3. B23 への申し送り追加

`RV-D10-EN.13-handling.md` 第 3 節の 1〜7 に加え、次を B23 へ申し送る。

8. **既訳章（B01〜B13）への Check 7（同音の術語の一覧: 26 章・計 2,439 件、および `00-01` 個別確認）**: 一般の意味の語へ用語集の英語や日本語版の注記が紛れていないかを B23 で一括精査する。
