# RV-D10-EN.16 の処置記録

本記録は、`RV-D10-EN.16.md`（B16 および `RV-D10-EN.15` 処置のレビュー、重 0・中 1・軽 6・情報 5）の判定 1〜6、全所見、および設計者の決定（`02-09` の `OS resource shortage` への適用拡大）に対する処置をまとめたものである。すべての処置と改訂版 `check_terms.py` の自己検査（23/23）および処置対象 8 章への Check 1〜7 の再確認を終えたうえで B17（`07-01`・`07-02`・`07-03`）へ進んだ。

## 1. 所見ごとの処置一覧

| 番号 | 重要度 | 対象 | 処置 |
|---|---|---|---|
| 判定 1（中 1・設計者の決定） | 中 | `docs/design/02-impl/02-09-runtime.md` L133・L174、`docs/ja/design/02-impl/02-09-runtime.md` L135・L176、`B13.md` 2、`B17.md` 5 | 設計者の決定に従い、`OS resource shortage` の決定を `02-09` へ広げた。英語版 L133 の 3 箇所（`Http.accept` の三分類と対応 OS エラー・待機）の `resource exhaustion` を `OS resource shortage` へ、L174 の `temporary resource exhaustion` を `temporary OS resource shortage` へ直した。日本語版 L135 の 3 件と L176 の 1 件の `（resource exhaustion）` を外し、注記なしに揃えた。既訳全章への `git grep "resource exhaustion" docs/design/` でも、他の出現はすべて処理系上限（`R090x`）の意味であり変更不要であることを確認した。語・行・理由を下記第 2 節と `B17.md` 第 5 節に記録した |
| 判定 2（軽 1〜軽 4） | 軽 | `06-01` L288・L420・L502、`06-03` L282、`06-04` L255、`06-06` L131・L135、`06-09` L61・L139、`d10/en/tools/check_terms.py` | 英語版の全 9 箇所を修正案どおりに直した（`06-01` L502 `Only when ... does the rendering entry point emit ...`、L288 ``passing the report's `expanded` as the allowed set``、L420 `or output disconnection`、`06-04` L255 ``the ordinary "called `Process.exit` with status 1" line is omitted``、`06-06` L135 ``Pre-execution name checking does not use `bounds` ranges to restrict operations; it compares using all targets of each allowed name as the upper bound.``、L131 `When signatures are read by hand, declarations changed after checking or editing can differ from the bound shown to the user.`、`06-09` L61 ``declarations in both the entry point and the settings file, `import`s and declarations in settings files, and missing package versions and dependencies``、L139 `a root lacking an entry point is shown an empty virtual entry point under an unused name`、`06-03` L282 `verify that the result is identical to the original`）。`check_terms.py` の Check 3 に崩れたコード書体（`malformed`: 原文にない前後空白付きコード書体、またはバッククォート数の奇偶の不一致）の判定を追加し、自己検査に `06-04` L255 の形を検証する Case 23 を加えて **23/23 合格**を確認した |
| 判定 3（軽 5） | 軽 | `docs/ja/design/06-tooling/06-03-formatter.md` L32、`B16.md` 2・3.1・3.2 | 太字の中の重複した `（canonical form）` を外し、原文の `**正規形**（canonical form）` へ戻した。注記数を 220 → 219 に直し、`B16.md` 2 の表と blob を更新した |
| 判定 4（軽 6） | 軽 | `reviews/RV-D10-EN.15-handling.md` 第 2 節、`B16.md` 3.1 | `RV-D10-EN.15-handling.md` 第 2 節の Check 2b 本文を「14 章・計 88 件」から「15 章・計 89 件（全 89 件）」へ訂正した。`B16.md` 3.1 に規範の語「できる」の系（全 46 行: `06-01` 19・`06-03` 3・`06-04` 8・`06-06` 8・`06-09` 8）の章ごとの件数と行番号を追記し、Check 3 の記述を `RV-D10-EN.16` 軽 2 処置後の内容へ改めた |
| 判定 5（情報 2） | 情報 | `docs/ja/design/03-interop/03-06-stdlib.md` L148・L268・L375・L417、`docs/ja/design/03-interop/03-08-text-and-data.md` L170、`B14.md` 2、`B15.md` 2 | 構文の `パイプ`（`|>`）5 箇所に `（pipe）` の注記を補った（B23 へ申し送る構文の `パイプ` 注記漏れを 74 件 → **69 件**へ削減）。`03-06` の注記数を 440 → 444、`03-08` を 104 → 105 とし、`B14.md` 2・`B15.md` 2 の表を更新した |
| 判定 6 | blob 更新 | `02-09`・`03-06`・`03-08`・`06-01`・`06-03`・`06-04`・`06-06`・`06-09` の日本語版 L3、`B13.md`・`B14.md`・`B15.md`・`B16.md` 2 | 英語版を直した 6 章（`02-09`・`06-01`・`06-03`・`06-04`・`06-06`・`06-09`）の日本語版 L3 の「訳の元」blob SHA-1 を新しい値へ埋め直し、注記のみを直した 2 章（`03-06`・`03-08`）の L3 blob SHA-1 が現行の英語版と一致することを確認した。各回の表を更新した |
| 情報 1・3・4・5 | 情報 | 確認済み | 情報 3 の B17 向けアンカー・`headings.tsv` 暫定行（`07-01`: 2 行、`07-03`: 3 行、新規 `07-04` 暫定行）・設計書外の日本語アンカー（B23 申し送り）および情報 4・5 を確認したうえで B17 へ進んだ |

## 2. 設計者決定の詳細と処置後の検証結果

### `02-09` の `OS resource shortage` への適用拡大（設計者の決定）

- 理由: `02-09` L133 は `03-09` の「失敗の種類」の表（`"Failure kinds"`）を引いて同じ `Http.accept` の三分類と OS エラー（`EMFILE`・`ENFILE`・`ENOBUFS`・`ENOMEM`）を述べており、L174 もイベントループの待ちの一時的な失敗（OS の資源の不足）を述べる。いずれも処理系が自ら設けた上限で停止する用語集の `resource exhaustion †`（`R090x`）とは別概念である。
- 修正した行:
  - 英語版 `docs/design/02-impl/02-09-runtime.md`: L133（3 箇所 `resource exhaustion` → `OS resource shortage`）、L174（`temporary resource exhaustion` → `temporary OS resource shortage`）。
  - 日本語版 `docs/ja/design/02-impl/02-09-runtime.md`: L135（3 箇所 `資源の不足（resource exhaustion）` → `資源の不足`）、L176（1 箇所 `資源の不足（resource exhaustion）` → `資源の不足`）。
- 他の既訳章の確認: `git grep -n "resource exhaustion" docs/design/` の全 63 行を確認し、`02-09` L133・L174 以外はすべて処理系上限（`R090x`）を指すことを確認した。

### `check_terms.py` の改修と自己検査

- `IdentifierDiff` に `malformed: Tuple[str, ...] = ()` を追加し、`check_backtick_identifiers`（Check 3）で次を `malformed` として検出し終了コードの失敗件数（`total_issues`）へ算入するようにした。
  1. 英語版のインラインコード書体（CommonMark 規則で抽出）が前後いずれかに空白を持ち、かつ原文のコード書体集合に同じ文字列が存在しない場合（`spaced(...)`）。
  2. 行全体のバッククォート文字数の奇偶が原文と英語版で異なる場合（`backtick_parity(orig=...,en=...)`）。
- 自己検査に Case 23（`06-04` L255 の壊れた形・閉じ忘れの形・正しい引用符の形・原文一致の二重バッククォートの形）を追加した。
- 実行結果: `python3 -I d10/en/tools/check_terms.py --self-test` → **`SELF_TEST: OK (23/23 cases passed)`**。

### 処置後の 8 章の blob SHA-1・サイズ・検査結果

| 章 | EN blob SHA-1 / サイズ | JA blob SHA-1 / サイズ / 注記数 | Check 1 (`t/c/o`) | Check 2a / 2b (`ts/tp/tc/o`) / 2c | Check 3 (`lines: m/mg/mf/a`) / 4 / 5 / 6 | Check 7 (29 語: 件数 / `en` / `ja`) |
|---|---|---|---|---|---|---|
| `02-09` | `4afe0389…` / 94,893 B | `889f2ef9…` / 118,254 B / 672 | `20/3/79` | `0` / `16/1/5/341` / `0` | `6(0/0/0/9)` / `0` / `42` / `14(4/10)` | `202` (`183` / `101`) |
| `03-06` | `541da0a5…` / 148,318 B | `1708bbaa…` / 161,318 B / 444 | `19/7/78` | `1` / `11/2/43/322` / `0` | `11(0/0/0/12)` / `0` / `55` / `46(16/30)` | `97` (`78` / `56`) |
| `03-08` | `a610ef0a…` / 43,549 B | `3d65b8ef…` / 49,712 B / 105 | `4/4/19` | `0` / `7/0/14/71` / `0` | `3(0/0/0/3)` / `0` / `9` / `4(3/1)` | `39` (`38` / `23`) |
| `06-01` | `3a0206c7…` / 77,229 B | `55947428…` / 87,755 B / 276 | `10/7/69` | `0` / `10/2/24/211` / `0` | `27(0/0/0/33)` / `0` / `23` / `20(2/18)` | `99` (`81` / `55`) |
| `06-03` | `10ad6a60…` / 32,537 B | `51d2786e…` / 39,028 B / 219 | `23/2/21` | `0` / `5/0/11/50` / `0` | `1(0/0/0/1)` / `0` / `9` / `4(0/4)` | `64` (`59` / `56`) |
| `06-04` | `a46a324a…` / 48,537 B | `65d6eac9…` / 54,152 B / 172 | `8/3/53` | `0` / `2/0/18/160` / `0` | `10(0/0/0/13)` / `0` / `7` / `20(4/16)` | `43` (`38` / `29`) |
| `06-06` | `a9c7490e…` / 35,096 B | `b7993a72…` / 41,637 B / 127 | `5/3/46` | `0` / `6/2/14/125` / `0` | `6(0/0/0/9)` / `0` / `14` / `8(1/7)` | `46` (`39` / `26`) |
| `06-09` | `3095dbe3…` / 24,561 B | `bf484a62…` / 29,829 B / 124 | `6/2/20` | `0` / `6/0/6/131` / `0` | `3(0/0/0/4)` / `0` / `11` / `6(2/4)` | `63` (`57` / `35`) |

※ 全 8 章で Check 3 の `missing=0`・`merged=0`・`malformed=0`、Check 4 = `0`、Check 2c = `0` である。

## 3. B23 への申し送りの更新

- `RV-D10-EN.15-handling.md` 第 3 節の項目 9（既訳章の構文の `パイプ` 注記漏れ）について、`03-06` の 4 件と `03-08` の 1 件を本処置で解消したため、B23 への残件は **8 章・計 69 件**（`01-02`: 3、`01-09`: 1、`01-12`: 29、`02-02`: 3、`02-03`: 5、`02-04`: 3、`02-05`: 19、`02-06`: 6）となる。
