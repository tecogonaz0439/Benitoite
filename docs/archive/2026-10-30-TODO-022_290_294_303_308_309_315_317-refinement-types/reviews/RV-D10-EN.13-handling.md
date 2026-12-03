# RV-D10-EN.13 の処置記録

本記録は、`RV-D10-EN.13.md`（B13 および `RV-D10-EN.12` 処置のレビュー、重 0・中 2・軽 6・情報 5）の判定 1〜6 と全所見に対する処置をまとめたものである。すべての処置と改訂版 `check_terms.py` の自己検査（20/20）、既訳全 27 章への Check 3・Check 6 の実行を終えたうえで B14（`03-01`・`03-06`）へ進んだ。

## 1. 所見ごとの処置一覧

| 番号 | 重要度 | 対象 | 処置 |
|---|---|---|---|
| 中 1 | 中 | `docs/design/02-impl/02-09-runtime.md` L80、`docs/ja/design/02-impl/02-09-runtime.md` L3・L82、`B13.md` 2・3.2・5 | 英語版 L80 の `path base` を一般語の `starting point`（`The base directory is the starting point for resolving relative paths.`）へ直し、日本語版 L82 の `（path base）` を外した。`B13.md` 第 3.2 節・第 5 節へ一般語の「起点」として追記した |
| 中 2 | 中 | `docs/design/02-impl/02-09-runtime.md` L23・L94・L395・L423、`docs/ja/design/02-impl/02-09-runtime.md` L3・L397・L425、`B13.md` 2・3.5・4 | (a) L23 を `so as not to exhaust the language implementation's stack.`、L94 を `so value depth does not correspond to the language implementation's stack.` に直し、`02-01`・`02-08` に揃えた。(b) L395 を `returns a dedicated Rust error type for each.`、L423 を `also lack a public Rust error type,` に直し、日本語版 L397・L425 の `（error type）` を外した。原文が「誤りの型」を Rust のエラー型の意味で使っている点と、`02-09` L23・L94 のスタック表記の揺れを `B13.md` 第 4 節へ記録した（原文は直さない） |
| 軽 1 | 軽 | `docs/design/02-impl/02-09-runtime.md` L291・L354・L393・L429、`docs/design/02-impl/02-10-diagnostics.md` L55・L61・L99・L151・L201、`docs/ja/design/02-impl/02-10-diagnostics.md` L3・L101 | 英語版 9 箇所をすべてレビューの修正案どおり元の意味と文の形へ戻した（`02-09` L291 ``checks whether `n` exceeds the limit divided by the byte length of `s` ``、L354 `write failures are limited to cases such as a pipe whose reader has already closed.`、L393 `therefore` 削除、L429 `The VM and reference interpreter do not nest Rust calls for language calls, leaving the host stack this call needs.`、`02-10` L55 `guiding to the entry point corresponding to each effect.`、L61 `preserving the resolved number in JSON.`、L99 `each requested by a specification chapter or an implementation design chapter.`、L151 `one uppercase letter`、L201 `Premises derived from a type's value domain`）。あわせて `02-10` L99 の直し（`implementation design chapter`）に合わせて日本語版 L101 の `処理系（language implementation）の各章` から `（language implementation）` を外し、Check 2a = 0 を保った |
| 軽 2 | 軽 | `docs/design/02-impl/02-09-runtime.md` L164・L316、`docs/design/02-impl/02-10-diagnostics.md` L157 | 英語版 3 箇所をすべて修正案どおりに直した（`02-09` L164 `the processing invoked by the outer executor`、L316 `nor is resilience against OS forced termination, or OOM tolerance of stop reporting or unwinding itself, guaranteed.`、`02-10` L157 `Loading and lexing`） |
| 軽 3 | 軽 | `docs/design/02-impl/02-09-runtime.md` L302・L387、`docs/design/02-impl/02-10-diagnostics.md` L349・L497、`docs/design/02-impl/02-11-embedding.md` L7・L23 | 元にない `standalone` の 6 箇所を修正案どおりに直した（`02-09` L302 `the interpreter's own store`、L387 `while a lone \`run\` invocation has its own owner.`、`02-10` L349 `existing diagnostic JSON Lines`、L497 `Existing diagnostic JSON Lines format is unchanged.`、`02-11` L7 `executables with embedded scripts`、L23 `a lone \`run\` invocation has a dedicated owner`） |
| 軽 4 | 軽 | `docs/design/02-impl/02-09-runtime.md` L5・L7、`docs/design/02-impl/02-11-embedding.md` L86・L90 | B13 内の 4 語の揺れを修正案どおりに統一した（`02-09` L5・L7 `(runtime, limits, and interruption)`、`02-11` L86 `go through writer-thread flushing and completion waiting like other destinations, waiting for the final flush to complete`、L90 `deferred destruction queue` と `watchdog`） |
| 軽 5 | 軽 | `d10/en/tools/check_terms.py` | (1) CommonMark 6.1 規則（同じ個数のバッククォート列で閉じる）に従う `_iter_code_spans`・`_mask_code_spans` を導入し、Check 3 および全チェックのコード要素抽出・伏せ字をこれへ置き換えた。自己検査 Case 19 に `02-10` L85 の形と同一行の真の差分を追加した。(2) 原文の ASCII コード要素が英語版の新しい大きなコード要素に吸収された場合を `IdentifierDiff.merged` として報告するようにし、Case 19 に `02-09` L291 の形を追加した。(3) Check 6（`--check-reverse-terms` / `check_en_vs_orig_reverse`）を新設し、用語集の多語英語（特に `†` 語と `path base`・`call stack`・`error type`）および `standalone` が英語版にあって原文の同じ行に対応する日本語術語がない出現を最長一致で一覧化（`watch`／`glossary` 区分）した。Check 6 は中 2(a)・軽 3 の形（原文に対応する用語集の日本語がない）を拾い、中 1・中 2(b) の形（原文に用語集の日本語が一般の意味である）は拾えない（同音の術語の一覧の照合は `RV-D10-EN.14` 中 1(b) で Check 7 として追加）。自己検査は **20/20 合格**（Check 7 追加後に 21/21）。直した台本を既訳全 27 章に当て、結果を下記第 2 節と第 3 節に記録した |
| 軽 6 | 軽 | `d10/en/batches/B13.md` 1・2・3.1・3.2・3.5・4・5・6 | 処置後の事実（サイズ・blob SHA-1・注記数 1,404 件・Check 1〜6 の件数・「書き足した・書き換えた文: 0 件」・中 1 と中 2 の記録）へ書き直した。取りまとめの記録に従い、`D10-EN.13`（2026-11-28 20:36:13〜20:57:43、21 分 30 秒、利用枠の上限で途中停止）と `D10-EN.13b`（21:01:53〜21:15:53、14 分）の両起動の時刻と所要を第 1 節・第 6 節へ明記した |
| 情報 1 | 情報 | 記録確認 | 確認済み。逆の向き（一般語への機械的適用）に注意する条件を B14 以降に適用する |
| 情報 2 | 情報 | `reviews/RV-D10-EN.12-handling.md` 第 2 節の 4 | `RV-D10-EN.12-handling.md` の申し送り 4 に、`B13.md` 第 3.6 節（全 27 章・計 69 件）が最新の起点として上書きする旨の一行を追記した |
| 情報 3 | 情報 | `B13.md` 4、下記第 3 節 B23 申し送り 6 | `02-09` L395・L423 の「誤りの型」と `02-09` L23・L94 のスタック表記の揺れを `B13.md` 第 4 節へ追記し、`02-10` L40（JA L42）の `正規形（normal form）` を下記 B23 申し送り 6 へ加えた |
| 情報 4 | 情報 | 下記第 3 節 B23 申し送り一覧 | 既訳章（B01〜B12）への Check 5 精査、改訂 Check 3 の `missing`・`merged`、および新設 Check 6（逆の向きの照合）の結果を B23 申し送り一覧へ加えた |
| 情報 5 | 情報 | 作業手順 | 軽 5 (1) の台本改修と自己検査合格を済ませてから B14（`03-01`・`03-06`）へ進んだ |

## 2. 処置後の検証結果

- `python3 -I d10/en/tools/check_terms.py --self-test`: **合格（`SELF_TEST: OK (20/20 cases passed)`）**（既存 18 件＋Case 19 CommonMark 二重バッククォート・`merged`＋Case 20 Check 6 逆の向きの照合）。
- 英語版を直した 3 章の blob SHA-1 とサイズ（日本語版 L3 の「訳の元」を直後の値で埋め直し、`git hash-object` と一致することを確認済み）:
  - `02-09-runtime.md`: EN `721fec9d63e193b624766f2538667591209d9d5f`（94,889 B） / JA `8f7574f3c82d4a119c5a88fd1955748def068d0f`（118,354 B、注記 676 件）
  - `02-10-diagnostics.md`: EN `49d947aacb97e3e7db3dc1fe788f12acb17f9e9b`（90,595 B） / JA `85c966779713428ec06f9b1a7f8220e5c1744650`（106,445 B、注記 554 件）
  - `02-11-embedding.md`: EN `3b3a0a130a4f8e5bb1d0bdfaa8f90ff6889f0872`（22,701 B） / JA `c3d684a564c84863a1305daa63051f672c7873a0`（28,741 B、注記 174 件）
- 処置後の B13 3 章の `check_terms.py` 全照合結果:
  - `02-09`: Check 1 `term=18, conflict=3, ordinary=79`、Check 2a **0**、Check 2b `standalone=10, paren=0, compound=5, ordinary=341`、Check 2c **0**、Check 3 `missing=0, merged=0, added=9（6 行）`、Check 4 **0**、Check 5 **43**（L395・L421・L423 はいずれも明示の `Rust error type(s)`）、Check 6 **14**（`watch=4, glossary=10`。全件精査し誤用 0 件）
  - `02-10`: Check 1 `term=30, conflict=7, ordinary=70`、Check 2a **0**、Check 2b `standalone=2, paren=0, compound=36, ordinary=330`、Check 2c **0**、Check 3 `missing=0, merged=0, added=9（6 行）`（二重バッククォート 4 行の誤検出が解消）、Check 4 **0**、Check 5 **47**、Check 6 **21**（`watch=3, glossary=18`。全件精査し誤用 0 件）
  - `02-11`: Check 1 `term=3, conflict=3, ordinary=40`、Check 2a **0**、Check 2b `standalone=2, paren=0, compound=1, ordinary=157`、Check 2c **0**、Check 3 `missing=0, merged=0, added=1（1 行）`、Check 4 **0**、Check 5 **9**、Check 6 **5**（`watch=0, glossary=5`。全件精査し誤用 0 件）

### 改訂 `check_terms.py` の既訳全 27 章（B01〜B13）への Check 3・Check 6 実行結果（軽 5）

基準原文（`892867ded`）と行数が一致する 26 章に改訂 Check 3（`missing`・`merged`）および Check 6（逆の向きの照合: `watch`・`glossary`）を実行した結果は次のとおりである（`00-01-goals.md` は原文 104 行・英語版 103 行のため行対照の対象外とし、B23 で個別確認する）。B13 の 3 章は全件（Check 6 計 40 件）を読み誤用 0 件を確認した。B01〜B12 の残余（Check 3 `missing=63, merged=30`、Check 6 計 660 件〔`watch=214, glossary=446`〕）は B23 へ申し送る。

| 章 | 行数 | Check 3 `missing` | Check 3 `merged` | Check 3 `added` | Check 6 合計 | Check 6 `watch` | Check 6 `glossary` | 精査状況 |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `00-01-goals.md` | 104≠103 | — | — | — | — | — | — | B23 個別確認 |
| `00-02-architecture.md` | 124 | 0 | 0 | 0 | 2 | 2 | 0 | B23 申し送り |
| `00-03-roadmap.md` | 129 | 1 | 0 | 2 | 6 | 3 | 3 | B23 申し送り |
| `00-04-glossary.md` | 387 | 3 | 5 | 17 | 28 | 11 | 17 | B23 申し送り |
| `01-01-lexical.md` | 344 | 8 | 0 | 11 | 5 | 2 | 3 | B23 申し送り |
| `01-02-syntax.md` | 1,144 | 22 | 1 | 68 | 26 | 7 | 19 | B23 申し送り |
| `01-03-names-modules.md` | 315 | 1 | 0 | 7 | 11 | 5 | 6 | B23 申し送り |
| `01-04-types-basic.md` | 462 | 4 | 5 | 7 | 4 | 0 | 4 | B23 申し送り |
| `01-05-data-types.md` | 297 | 2 | 2 | 13 | 6 | 0 | 6 | B23 申し送り |
| `01-06-type-system.md` | 685 | 9 | 0 | 10 | 19 | 4 | 15 | B23 申し送り |
| `01-07-effects.md` | 428 | 0 | 0 | 14 | 13 | 7 | 6 | B23 申し送り |
| `01-08-evaluation.md` | 212 | 7 | 0 | 8 | 3 | 1 | 2 | B23 申し送り |
| `01-09-errors.md` | 166 | 2 | 0 | 2 | 5 | 4 | 1 | B23 申し送り |
| `01-10-resources.md` | 92 | 0 | 0 | 0 | 0 | 0 | 0 | B23 申し送り（0 件） |
| `01-11-concurrency.md` | 169 | 1 | 0 | 2 | 2 | 1 | 1 | B23 申し送り |
| `01-12-core-calculus.md` | 5,335 | 2 | 5 | 211 | 352 | 111 | 241 | B23 申し送り |
| `02-01-pipeline.md` | 160 | 0 | 0 | 0 | 7 | 2 | 5 | B23 申し送り |
| `02-02-source-and-spans.md` | 154 | 0 | 0 | 4 | 5 | 0 | 5 | B23 申し送り |
| `02-03-frontend.md` | 378 | 1 | 1 | 19 | 10 | 4 | 6 | B23 申し送り |
| `02-04-resolver.md` | 310 | 0 | 0 | 3 | 21 | 12 | 9 | B23 申し送り |
| `02-05-typechecker.md` | 1,184 | 0 | 11 | 154 | 89 | 23 | 66 | B23 申し送り |
| `02-06-ir-and-lowering.md` | 301 | 0 | 0 | 22 | 25 | 10 | 15 | B23 申し送り |
| `02-07-bytecode.md` | 358 | 0 | 0 | 5 | 4 | 2 | 2 | B23 申し送り |
| `02-08-vm.md` | 475 | 0 | 0 | 9 | 17 | 3 | 14 | B23 申し送り |
| `02-09-runtime.md` | 489 | 0 | 0 | 9 | 14 | 4 | 10 | **全件精査済み（誤用 0 件）** |
| `02-10-diagnostics.md` | 540 | 0 | 0 | 9 | 21 | 3 | 18 | **全件精査済み（誤用 0 件）** |
| `02-11-embedding.md` | 130 | 0 | 0 | 1 | 5 | 0 | 5 | **全件精査済み（誤用 0 件）** |
| **合計（行一致 26 章）** | — | **63** | **30** | **607** | **700** | **221** | **479** | B01〜B12 分を B23 申し送り |

## 3. B23 への申し送り一覧（`RV-D10-EN.12` 申し送り＋`RV-D10-EN.13` 追加分）

1. **Check 1 残存 `conflict`**: B01〜B12 の 75 件（`00-01` 個別確認）＋B13 の 13 件（いずれも一般の `scope` 用法）。
2. **Check 2a の残り**: B01〜B09 の計 138 件（B10〜B13 は 0 件）。
3. **Check 2b 残存 `term:paren`・`term:standalone`**: B01〜B12 の一覧＋B13 の `term:standalone` 14 件（`02-09`: 10、`02-10`: 2、`02-11`: 2。いずれも一般用法または章題対応）・`term:paren` 0 件。
4. **既訳章の Check 4 残り**: `B13.md` 第 3.6 節の表を最新の起点とする（全 27 章・計 **69 件**。`02-09`〜`02-11` は 0 件）。
5. **未訳章から既訳章へ入る日本語アンカー**: B12 向け残り 2 件（`03-06` L419、`07-04` L843）＋B13 向け 4 件（`03-06` L243・L373、`06-01` L371、`07-04` L843。うち `03-06` の 3 件は本回 B14 で更新）。
6. **既訳章の注記英語統一・Check 2c 既知の残り（情報 3 追加）**: `証明書（certificate）`（`01-12`: 58、`01-09`: 1）、`正規形（normal form）`（`01-12`: 46、および **`02-10` L40〔JA L42〕** の 1 件を追加）の統一確認、および Check 2c の `README.md` 5 件・`02-05` JA L759 1 件。
7. **B01〜B12 の改訂 Check 3（`missing=63, merged=30`）・Check 5・Check 6（逆の向きの照合: 660 件、`watch=214, glossary=446`）（軽 5・情報 4 追加）**: B13 の 3 章は全件精査済み。B01〜B12 の 24 章（`00-01` の個別確認を含む）を B23 で一括精査する。
