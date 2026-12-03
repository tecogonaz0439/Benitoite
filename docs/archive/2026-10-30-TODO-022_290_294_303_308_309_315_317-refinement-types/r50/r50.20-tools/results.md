# 比較の道具の見直しを合わせた枝の結果

2026-11-27。ブランチ `m014/r50.20-tools`。基準は `san_benito` の `3c0d927c651fc4a6e2bd5dffdaab73eeed68234c`（R50 の段の取り込み `b7943367c` の上に R60 の詳細の了承の取り込みを足した版）。四つの枝を順に取り込んだ。どれも衝突は無かった。

| 枝 | 取り込んだ先頭 | 記録 |
|---|---|---|
| `m014/r50.20q`（担当の機械を実行のときに選ぶ案 A2） | `eddf714b1` | [r50.20q](../r50.20q/results.md) |
| `m014/r50.20u`（応答器の常駐メモリの削減、方式 3、操作の上限 400 万） | `147ac2fa7` | [r50.20u](../r50.20u/results.md) |
| `m014/r50.20x`（Lean の再検査の高速化。案 A・D1・最初の受理で止める） | `d9b96f7a4` | [r50.20x](../r50.20x/results.md) |
| `m014/r50.20m`（実行器のメモリの上限） | `020228d3e` | [r50.20m](../r50.20m/results.md) |

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 合わせた版（`c9fb093a6`）の作業末の検査（intelmacmini、`CARGO_TARGET_DIR` なし、`~/.elan/bin` を道に足した） | `bash scripts/check.sh --level work --base b7943367c783b56e2657837e0bc4cebff36355de` | 0 | 1,867 秒 |

選ばれた単位は fmt・lint_default・lib_default・tests_related（全ての統合試験）・source_rules・skill_generated・spec_tally・policy_selftest・formal_build（`lake build`）である。

合わせた版のレビューは [RV-R50.20-tools](../../reviews/RV-R50.20-tools.md)、処置は [RV-R50.20-tools-handling](../../reviews/RV-R50.20-tools-handling.md) にある。処置の単位 R50.20tf を取り込んだ後に、受け入れの全比較を二通りの割り当てで走らせる。
