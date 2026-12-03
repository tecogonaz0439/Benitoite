# 段10aの定義の差と供給源

基準は `6ffb5751d`。形式化の変更は `Surface/OpenSurface.lean` と `Surface/OpenSurfaceScoped.lean` である。[完全な差分](s10a-definitions.patch) と [旧・新の署名](s10a-statements.md) を参照する。新しい七つの系の暗黙の型まで展開した署名は [入力](s10a-statements.lean) をLeanで検査し、[出力](s10a-elaborated-statements2.log) に保存した。

| 対象 | 旧 → 新 | 根拠・供給源 |
|---|---|---|
| 七判断 | `D/B/ks/opPrim/Q` が固定パラメータ → `D/B` だけを固定し、`ks/opPrim/Q` は先頭の三つの添字 | 全98規則で、各構成子が同じ三つの変数を暗黙に束縛する。適用の順は維持 |
| 自動昇格 | Leanの既定で固定した添字をパラメータへ昇格 → 七判断の相互定義だけで `inductive.autoPromoteIndices false` | 言語の規則や前提は変えない。実際の判断と再帰子のメタデータを [監査入力](s10a-index-audit.lean) で検査する |
| `HasTypeQ/HasTypesQ/HasEachQ/HasFixedQ/HasArmsQ/HasClausesQ/HasBlockQ.rebuild` | 同名の系なし → 同じ文脈の導出から、同じ文脈の導出を各構成子で再構成する | 元の全98規則の前提をそのまま渡す。恒等関数だけの証明にせず、全ての腕を列挙 |
| scope・性質1・開いたcheckerの健全性 | 旧再帰子で検査 → 三つの添字を量化する再帰子で再検査 | 既存の公開の言明は全て維持する。scopeの大きい相互再帰は `HasTypeQ.rec` の直接の適用へ変え、七つのmotiveと全98規則を明示する。各腕は元の再帰呼出しの代わりに、その子の帰納仮定を使う。ブロックは `E_Block` を通じて式のscopeから得る。列・腕・節は同じ公開言明の小さい帰納で得る。性質1・checker等の本文は同一であり、全読者を対象buildと全既定buildで確認 |
| 辞書の判断・`CallHeadTy`・外側の `BodyTy` | 旧定義 → 同一 | これらは添字化の対象外。表層のメソッド・操作の非空範囲列、節の異なる範囲文脈の規則は本段では追加しない |
| 開始・状態・信頼条件・正常応答 | 旧定義 → 同一 | `StartCondition/StateTyE/CoreAssumptions/NormalRangeAssumptions` と実StandardModelの証明は開始版から変更しない |

ソースを添字の形に書くだけでは、Leanが `ks/opPrim/Q` を固定パラメータに戻した。最初の環境の監査では `HasTypeQ` の `params=5, indices=9` を検出した。現在のツールチェーンの `Lean/Elab/MutualInductive.lean` の `inductive.autoPromoteIndices` と `IndexPromotion` の実装を読み、相互定義に局所の設定を指定する。パラメータを減らしたことは構文の差だけで判定せず、生成された七判断の `numParams/numIndices` と再帰子の `numParams/numMotives` を検査する。合成した `innerKs ++ ks` を持つ実際の式と節の判断の `cases` も同じ入力で検査する。

Rustのソース・交換形式・VMは本段では変更しない。R10a-Gの5単位、R30、R50/F-CONN・F-REGへの接続とLMR全体のレビュー・受け入れは計画の後段に残る。性質1や全既定buildの成功をRustとの全比較の成功とは扱わない。

添字化後のscopeの旧相互再帰は、`Meta.IndPredBelow.match` による `brecOn` の処理でハートビート上限に達した。直接の `rec` に置き換え、上限400000を保ったまま対象buildを通した。全98規則を残し、公開の全言明の同一性を構造監査で照合する。
