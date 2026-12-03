# 公開述語の混在引数への証明の追随

2026-11-19。R40-L.13d のうち、公開述語の名前解決と実行の対応を担当する。実 resolver と実行の対応の接続検査を終え、Lean のソースを固定した。主な言明の比較・既定 build・A-L は取りまとめの results.md を正とする。

## 変更の理由

通常の直接呼び出しで値を保持すると、公開述語の入力にも三つの形が現れる。全件を再束縛する旧 `Code.scalar`・`Code.projected` と、全件が値の `Code.scalarValues` だけでは、定数を直接保持し、括弧付き値や getter だけを評価する形を覆えない。この不足を、同じ公開表・同じ標準の応答・同じ核の実行規則で補う。

`plannedCall` は `argEvals plans` だけを `letChain` に置き、全ての評価が終わってから `argValues (argEvals plans).length plans` を `recordFields` で並べる。`ScalarPlans` は直接値と `return` 計算の対応を示す。`ProjectionPlans` は直接の固定定数、評価する定数、同じ source の宣言に照合した getter の三つを区別する。

`PlanValues` は全値列と評価する位置の値列の対応であり、計算の返値を仮定しない。実際の返値との一致は、`ScalarPlans.evaluations` から作る let/return の経路と、`ProjectionArguments.return_path` から作る getter の経路で示す。

## 接続する定義と証明

- `plannedCall_rename`・`plannedCall_substTy`・`plannedCall_mapRanges`・`plannedCall_shiftE`・`plannedCall_subst` は、計画のタグと束縛数を保ち、直接値と評価する計算へ同じ操作を作用させる。
- `Code.scalarPlanned`・`Code.projectedPlanned` は混在する公開呼び出しを表す。既存の `Code` の構成子と、その結論は保つ。
- `Code.desugarCall` は元の結論を保ち、直接値の位置と値を表す `planShape` の一致を追加で受ける。実 resolver の `resolveExpr_valueOf` から `resolveExprs_planShape` を証明し、その前提を供給する。全値の抽出結果の一致だけでは、混在時のタグの一致を導けないためである。
- `source_call_planned_desugar` は実際の脱糖を `plannedCall` へ結ぶ。`source_call_desugar` は同じ `sourceCall` の結論を残し、全件を evaluate にする計画と位置数の一致を前提に明示した系として保つ。これらは脱糖の正確な形の補助であり、主な言明や実行の信頼条件ではない。
- `PlanValues.close` は評価の列だけを捕捉した後の参照列が元の全値列と一致することを示す。`ScalarPlans.plannedCall_path` と `ProjectionPlans.plannedCall_path` は、同じソース順に実行し、公開 app へ到達する具体的な `AdministrativePath` を作る。
- 束縛後の scalar の公開 app は `StateRel.scalarApplication`、投影の公開 app は既存の `StateRel.projectedApplication` へ接続する。前者も実際の閉包の `view`・実引数・既存の標準の δ の応答から、一段の実行を同期させる。管理用の経路は既存の `StateRel.administrative` を使う。
- `Setting.forward`・`Setting.backward` の言明を変えず、新しい `Code` の場合と終端の観測の証明を追加する。`source_expr` は、実際の resolver が出す計画の一致と、各引数のコードの対応を使う。

公理・外部の信頼条件、主な定理の前提と結論、核の実行規則を追加・変更していない。固定した欄の等号を追加の仮定として補わず、義務の失敗を成功へ置換しない。

## 局所検査

コマンド中の `<lake-locked>` と `<locks>` は、依頼に指定された包みと共通のロックを表す。作業場所は `<repo>/formal` であり、単一ファイルには `-M 12288` を指定する。

| 対象 | コマンド | 結果 |
|---|---|---|
| 計画の五つの操作との可換性 | `LAKE_LOCK_DIR=<locks> <lake-locked> codex env lean -M 12288 Benitoite/Release/Refinement/Surface/PredicateSimulationScalarInputs.lean` | 終了0。`[lake-locked] wait=0s run=2s rc=0` |
| `Code` の五つの操作との可換性 | 同じ包みの `env lean -M 12288 Benitoite/Release/Refinement/Surface/PredicateSimulationAlgebra.lean` | 終了0。`[lake-locked] wait=924s run=34s rc=0` |
| 評価列の捕捉と実管理経路 | 同じ包みの `env lean -M 12288 Benitoite/Release/Refinement/Surface/PredicateSimulationPlannedControl.lean` | 終了0。`[lake-locked] wait=837s run=1s rc=0` |
| 最終の接続検査 | 同じ包みの `build Benitoite.Release.Refinement.Surface.PredicateSimulationSourceCode Benitoite.Release.Refinement.Surface.PredicateSimulationBackward` | 終了0。`Build completed successfully (1112 jobs).`、`[lake-locked] wait=1304s run=9s rc=0` |
| 初回の接続検査 | 同じ包みの `build Benitoite.Release.Refinement.Surface.PredicateSimulationSourceCode Benitoite.Release.Refinement.Surface.PredicateSimulationBackward` | 終了1。`[lake-locked] wait=602s run=71s rc=1`。`PipeSafety` と `PlannedControl` の未完の補助が残る。ほかの成功は下記 |

初回の失敗の後、`PlannedControl` の捕捉の式の簡約、空の捕捉列、公開 API と位置列の明示、投影結果の閉じた値の補題の独立化を直した。上表の単一ファイル検査で成功した。閉じた側・開いた側の `PipeSafety` も取りまとめが修正・検査した。

初回の接続検査で、`ScalarInputs`・`ProjectionInputs`・`ProjectionAlgebra`・`Values`・`Algebra`・`Congruence`・`Runtime`・`SourceRoots`・`ScalarSource`・`Terminal`・`Invariant` が成功した。最終の接続検査で `Identification`・`PlannedRuntime`・`Forward`・`SourceCode`・`Backward` が全て成功した。実 resolver から同じコードの対応へ渡す証明と、元の実行と準備後の実行の両方向の模倣が、実際の import へ接続された。

成功の根拠は [ScalarInputs の記録](predicate-scalar-inputs.log)・[Algebra の記録](predicate-algebra.log)・[PlannedControl の記録](predicate-control.log)・[接続 build の成功行の抜粋](predicate-connection.log)に置く。接続の記録は、同じ build 出力から当該モジュールの成功行・全体の終了行・包みの終了行を抜き出したものである。

型置換の相互証明群は、新しい構成子を加えた後に既定の 200,000 heartbeats に達した。個別の補助へ組み立てを分けても、群の終盤へ到達する位置が移った。取りまとめが群全体の資源量として扱うと判断し、この群だけを 400,000 にした。検査は上表のとおり34秒で成功した。言語・検査器・証明書の予算は変えておらず、大きな具体値の `decide` による評価も追加していない。

## 変更したファイル

以下はこの担当の変更であり、主な言明の比較と最終のファイル一覧は取りまとめの results.md を正とする。表の Lean のファイルは全て `formal/Benitoite/Release/Refinement/Surface/` の下を指す。

| ファイル | 変更 |
|---|---|
| `PredicateSimulationScalarInputs.lean` | 混在する公開呼び出しの定義と五つの操作の可換性 |
| `PredicateSimulationProjectionInputs.lean` | 非値を一つ渡す getter の同じ脱糖の結論を、新しい分岐から証明 |
| `PredicateSimulationProjectionAlgebra.lean` | `ScalarPlans`・`ProjectionPlans`・値列の対応と各操作への追随 |
| `PredicateSimulationValues.lean` | 混在する scalar・投影のコードの対応の構成子 |
| `PredicateSimulationAlgebra.lean` | 新しい構成子の五つの操作の対応、型置換の群の資源量 |
| `PredicateSimulationCongruence.lean` | 計画のタグの一致と、通常の直接呼び出しの合同性 |
| `PredicateSimulationSourceRoots.lean` | 実際の元の引数列から投影の計画を構成 |
| `PredicateSimulationScalarSource.lean` | resolver の計画の保存と公開呼び出しの実際の脱糖 |
| `PredicateSimulationIdentification.lean` | 実 identify・getter の解析・公開表から新しいコードの対応を作る |
| `PredicateSimulationSourceCode.lean` | 実 resolver の全ソースの証明へ計画の一致を供給 |
| `PredicateSimulationRuntime.lean` | 束縛後の scalar の公開 app と生成行の実状態の対応 |
| `PredicateSimulationInvariant.lean` | 実際の標準の δ を使う scalar の一段の同期 |
| `PredicateSimulationProjectedSteps.lean` | 同じ型置換の結論を持つ `scalar_subst` を共有し、新しい投影の実経路でも再利用 |
| `PredicateSimulationPlannedControl.lean`（新規） | 元の値列との捕捉の一致と具体的な管理用経路 |
| `PredicateSimulationPlannedRuntime.lean`（新規） | 管理用経路から scalar・投影の実行の同期へ接続 |
| `PredicateSimulationForward.lean`・`PredicateSimulationBackward.lean` | 主な模倣の証明の新しい場合 |
| `PredicateSimulationTerminal.lean` | 同じ終端の観測の結論を新しい場合にも保つ |

`LetBindingSourceSound.lean` の補完との可換性と、`PredicateSimulationPipeSafety.lean`・`PredicateSimulationOpenPipeSafety.lean` の安全性の追随は、途中で取りまとめへ移管した。

## 途中の失敗と処置

- `ScalarInputs` の最初の検査は、写像した計画の長さ・0個の移動・移動する関数の等号の簡約が不足した。五つの操作との可換性は修正後の単一ファイルで終了0を確認した。
- `Algebra` は、型置換の相互証明群が既定の資源量に達した。新しい場合の組み立てを補助へ分けた上で、この群の資源量だけを増やした。試行中の doc comment と `set_option` の配置の構文の誤りも直した。無効な途中の宣言を成功として数えていない。
- `PlannedControl` は、同じ捕捉を表す式の構文、空列の捕捉、API と位置列の暗黙引数、自然数の0の簡約を明示した。投影の閉じた値を示す帰納法は、実行経路の局所変数が帰納法の仮定に入らない独立の補助へ分けた。
- 接続02では、既存の helper の `parsed.steps` を置換してしまった箇所を復元した。投影の型置換の補題 `scalar_subst` の前提・結論を保って共有し、scalar の経路の `source` を明示した。接続03は終了0である。

拒否の行・既存の試験・既存の正しさの結論を削除・弱化していない。大きな具体値の評価、言語・検査器・証明書の予算の増加は行っていない。
