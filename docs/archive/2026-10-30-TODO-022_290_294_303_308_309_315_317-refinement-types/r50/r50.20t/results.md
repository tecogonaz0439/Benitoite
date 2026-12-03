# R50.20t 全比較の結果の比較で、時刻・置き場のパス・最大常駐量を比べない

- 基準: `51d57833c94b569f881bcf1bc38f9716534a0970`（F-CONN の 5 回目の計画の HEAD）
- 担当: Claude（取りまとめ）。2026-11-26
- 設計者の決定（2026-11-26）: 正規化を直して比べ直す。

## 発端

F-CONN の 5 回目で、再利用ありの回（`merged-reuse`）と再利用なしの回（`merged-full`）は、合成と再読がどちらも終了 0 で、件数が同じだった（166 部分、一致 53,252、不一致 0、想定どおりの拒否 1、比較不能 24、対象外 418）。`compare-results --strict-raw` は終了 1 だった。行と件数の差は 0 件、時間だけの差のファイルは 14,810 件で、生の資料の差が 54 件残った（[compare-before.json](compare-before.json)）。

54 件を [raw_classify.py](raw_classify.py) と [raw_manifest.py](raw_manifest.py) で一件ずつ調べた。どれも判定に関わらない次の欄だけの違いだった。

1. 子の起動の標準出力（`process.json` の `stdout`）と JSON 行のログに、文字列のまま埋まった経過時間（`checkNanos`・`preparationNanos`）。
2. 経過時間の欄 `seconds`・`outerSeconds`・`elapsed_seconds`。
3. 補助の最大常駐量 `maxRssBytesAuxiliary`。
4. 引数と記録の中の、部分の結果の置き場のパス（例: `…/fconn5r/results/<部分>/…` と `…/fconn5f/results/<部分>/…`。絶対と相対の両方）。
5. 1〜4 を含む資料の参照の SHA-256 と大きさ（区間の `manifest.json` の資料の一覧の 112 件。うち 35 件は JSON 行のログ）。

比較の正規化（`_without_timing`）は、名前が `Nanos` で終わる欄と、ちょうど `path`・`bytes`・`sha256` の三つを持つ参照しか除いていなかった。

## 直したこと

`scripts/check/formal_plan.py` の比較の正規化を、次のように広げた。

| 対象 | 扱い |
|---|---|
| 経過時間・最大常駐量 | 名前が `Nanos` で終わる欄に加え、`seconds`・`outerSeconds`・`elapsed_seconds`・`maxRssBytesAuxiliary` を除く。名前を列挙するのは、設定の `timeoutSeconds` のような判定の条件を除かないためである |
| 資料の参照 | `path`・`bytes`・`sha256` を含む行（`root` などの欄が足された行も）は、`bytes`・`sha256` だけを除く。参照先の資料は別に比べる |
| 部分の結果の置き場のパス | 空白を含まず `/` を含む文字列で、部分の ID（段の名前と 4 桁の番号）の前の部分を `<results>/` に替える。部分の ID から後ろは残すので、別の部分の資料を読んだ違いは見落とさない |
| 標準出力の欄（`stdout`） | 文字列を JSON として（一つか、一行ずつ）読み、同じ規則で比べる |

新しい定数と補助の関数は比較の側だけで使うので、`_REUSE_DRIVER_EXCLUDED` に加えた（比較の起動の SHA-256 は変わらない）。

自己検査（`_test_reuse` の比較の場面）に、上の欄が違っても時間だけの差として数えることと、次の違いは生の資料の差として報告することを足した: 設定の `timeoutSeconds` の違い、引数が別の部分（`q-0000`）の資料を指す違い、標準出力の中の判定の違い、JSON 行の中の判定の違い。足した試験は、直す前の正規化では「equal results differ」で失敗することを確かめた。

## 走らせたコマンド

| コマンド | 機械 | 終了 | 外側の時間 |
|---|---|---|---|
| `python3 -B scripts/check/formal_plan.py --self-test` | m4macmini | 0 | 6 秒 |
| 直す前の正規化に差し替えた `_test_reuse` | m4macmini | 失敗（想定どおり、equal results differ） | — |
| `python3 -B scripts/check/test_policy.py` | m4macmini | 0 | 43 秒 |
| `bash scripts/check.sh --level work --base 51d57833c94b569f881bcf1bc38f9716534a0970`（選ばれたのは policy_selftest だけ） | m4macmini | 0 | 43 秒 |
| `compare-results --left merged-reuse --right merged-full --strict-raw`（直した `formal_plan.py`、SHA-256 `613cc3d9…`） | mpgz690edgew | 0 | 192 秒 |

比べ直しの結果（[compare-r50t.json](compare-r50t.json)、[compare-r50t.log](compare-r50t.log)）: 166 部分、53,695 行、171,204 ファイル、差 0 件、生の資料の差 0 件、時間・参照だけの差 14,864 件。比べ直しは、mpgz690edgew に基準の版の作業木を別に作り、直した `formal_plan.py` だけを写して走らせた。合成の出力は作り直していない。

## 申し送り

- 比べ直しの途中で、`seconds` と相対のパスの漏れを順に見つけて足した（一回目の比べ直しで 8 件、二回目で 1 件が残った）。最後の版で 0 件になった。
- 再読（`verify`）に相対の `--output` を渡すと、区間の資料の照合（`formal_interval.py` の `inventory`）が必ず断る不具合は、R50.20q の側で直した。F-CONN の 5 回目は絶対パスで再読した。
