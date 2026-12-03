# K10.08 の部分の出力の集計（合成なし）

2026-11-29。失敗した部分があり、`merge` は採用する全ての部分の終了 0 を要求するので、合成は作れない。[aggregate.py](../aggregate.py) は、成功した部分の出力の置き場を名指しで読み、台帳の件数を数える。区間の 7 部分は区間の走り直し（`800d3fc98`）の出力、`batch-profile-b3-0000` と `named-final-0000` は別の確認で埋め、ほかの部分は実行 HEAD `c6697c78c` の出力を読む。判定は `formal_plan.py`・`readback.py`・`formal_proof_compare.py` の関数をそのまま使う。前後比較は、右側の部分の一覧だけを集計が与えた。**`merge --final`・`verify --final`・`compare-results`・三区画の manifest の代わりではない。**

集計は実行 HEAD の清浄な作業木から mpgz690edgew で走らせた（外側 676 秒、終了 0）。ビルドの部分は各機の `machines/` の下にあり、この集計は読まないので、`summary.json` の `parts.builds` の 0 はビルドが無いことを意味しない。

| 資料 | 内容 |
|---|---|
| [summary.json](summary.json) | 行の判定、P1、交換の終端、上限超え、旧の合成との差 |
| [row-differences.json](row-differences.json) | 旧の合成（四組目一回目）との行ごとの差。判定の変化 0、旧だけの行 0、新しい行 177 |
| [proof-compare.json](proof-compare.json) | 表層の証明の前後差。合格。左右の欄の値は、手元の置き場の代わりに説明の語にした |
| [stages.json](stages.json) | 部分ごとの機械・時間・最大常駐量・指紋 |
| [above-production.json](above-production.json) | 製品の上限を超えた照会（4 入力） |
| [c16.log](c16.log) | C16（拒否 500 行、未結合 0） |
| [originals.sha256](originals.sha256) | mpgz690edgew の `k10.08-agg-out/summary/` の原本の SHA-256 と大きさ。大きい `production.json` と `c16-rows.json` は写さない |

旧の合成の指紋の照合（`readback.py old`、155 部分）は終了 0 だった。
