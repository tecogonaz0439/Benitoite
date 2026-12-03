# K10.08 の別の確認の記録

合成に結べない二つの部分を、直した後のコミットで別に確かめた台本と小さいログを、mpgz690edgew から写した（2026-11-29）。ログの手元の絶対パスは `~` に置き換えた。

| 対象 | コミット | 実行の形 | 結果と大きな出力の指紋 |
|---|---|---|---|
| `batch-profile-b3` | `6120841f4` | [run.sh](b3/run.sh)。別の作業木で `formal/.lake` を写し、失敗した部分の Rust の書き出し（`results-mpgz690edgew/batch-profile-b3-0000/data/desugar/batch3/b3`）を入力に、`check_batch3.py` の自己検査と照合（六入口） | [status](b3/status)・[check.log](b3/check.log)・[self.log](b3/self.log)。9 入力・52 定義。`b3-exchange-results.json`（117,827 B、SHA-256 `d7f4f6f2b96a79a4544244287543897e61cc76a0c1d1d72a04ccb14661402eed`）は別機に保持。写す前の `check.log` の SHA-256 は `59bed1d6aa37216e04a5af8d083504b044f9857a51ce9965214fafca722a7a62` |
| `named-final` | `62f80a8e3` | [run.sh](named-final/run.sh)。成功した部分を集めた置き場の失敗した試行の `named-final-0000/data` の写しに、`formal_plan.py _named` と `--self-test` を直接実行（`part.json`、道具の指紋、段の上限はない） | [status](named-final/status)・[named.log](named-final/named.log)・[selftest.log](named-final/selftest.log)。一回目の起動の失敗は[台帳](../results.md#全比較の実行の結果取りまとめ2026-11-29)に記す |
