# 混在引数の評価列と具体化の証明

`<repo>` は作業木の根を表す。追加する補題は [MixedCallPlanProperties.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/MixedCallPlanProperties.lean) に置く。追加した全ての定義・補題を、指定の共有ロックとメモリ上限を使う単一ファイルの検査で確認した。以下の「検査の記録」はこのモジュールの検査結果であり、他のモジュールや既定 build の成功を代用しない。

## ソース中の出現位置と評価列

`indexedEvaluations first plans` は、`evaluate` の式とソース中の位置の対を並べる。`direct` では位置だけを進め、`evaluate` ではその位置の対を一つ追加する。

- `indexedEvaluations_values` は、位置を除いた列が脱糖の `argEvals plans` と等しいことを示す。
- `indexedEvaluations_ordered` は、対の位置が厳密に増えることを示す。
- `indexedEvaluations_occurs` は、位置 `first + offset` に式 `m` が現れることと、元の計画の `offset` 番目が `evaluate m` であることが同値であると示す。範囲外の位置や `direct` の位置は評価列へ入らない。

この三つから、評価列は元の非値の引数の各出現を一つずつ保ち、その順序も保つ。同じ式を異なる二つの位置に書いた場合は、二つの出現をそれぞれ評価する。実行が例外や非停止により後続へ到達しない場合に、後続の引数まで必ず実行すると主張するものではない。

## 最後に渡す値と束縛位置

`argValues_length` は、値を保持する計画も評価する計画も、最後の値列で一位置ずつを持つことを示す。`argValues_direct_at` は、`direct v` の位置に `v.rename (· + shift)` を置くことを示す。`argValues_evaluate_at` は、`evaluate m` の位置に、その右の評価数を番号とする変数を置くことを示す。

閉じた側の `Property1.lean` の `HasTypeQ.desugar` は、`HasTypesQ args.evaluated as ε` を既存の `HasTypesQ.desugar` で核の計算列へ写す。`args.evaluated.length = as.length` をその列の長さから得て、`MixedCallPlan.desugar` の `k` と一致させる。最後の値列は、規則が要求する同じ `ValsTel` を `CallHeadTy.glue` へ渡す。開いた側の `callDirect_core` も、同じ評価列・型列・`ValsTel` を `glue_core` と `sequence_instR` へ渡す。元の値を別の変数へ結ぶ等号や、欄どうしの関係を追加で仮定していない。

## 計算列との対応と切詰めの不在

`compilePlan` はソースの計画と全式の脱糖列を `zipWith` で対応させる。任意の長さの列に対する `zipWith` 自体は短い側へ切り詰めるが、通常の脱糖で渡す列は `desugarExprs op args` である。既存の `argPlan_length` と `MixedCallPlan.compiled_length` により、両方の長さが `args.length` に等しい。

追加の `compiledPlan_length` は、この実際の組合せで `compilePlan` の全長が `args.length` に等しいと明示する。`MixedCallPlan.evaluations` は、そこから取り出す評価列が `desugarExprs op args.evaluated` の全列と等しいと示す。したがって、切詰めを根拠に非値の評価や型付けの義務を落とす経路にはならない。値として保持する引数の義務は、最終の `ValsTel` が検査する。`valueOf?` の成功だけで受理する規則はない。局所変数は `ArgVal.var` の lookup と `Ordinary`、定数は `ArgVal.const` の `ConstOK`、引数なし構成子は `ArgVal.con` の宣言・空の欄・型引数の kind・注釈を要し、各値から宣言の引数型への部分型も `ValsTel.param` が要求する。

`MixedCallPlan.desugar` の右辺では、`recordFields positions.length positions ...` は全ての `letChain` の本体にある。位置表による宣言順への並べ替えは評価列に作用しない。`letChain_append` は、前半の評価列に続いて後半を束縛し、後半の自由変数だけを前半の束縛数で移すことを示す。コアの `Step.E_Let` は先頭の計算を実行し、`Step.E_Return` はその結果を受けて残りの本体へ進む。この二規則は変更していない。追加した言明は評価列・束縛・参照位置の構文上の対応を示し、実際の有限な実行が後続へ進む条件を新たな仮定で補っていない。

## 範囲の具体化

`instantiatePlan` は `direct` の値と `evaluate` の計算の範囲をそれぞれ具体化する。分類は変えない。`argEvals_instR` と `argValues_instR` は、その具体化と評価列・最終の値列の抽出が可換であることを示す。`argValues_instR` の直接値の場合には、既存の `val_instR_shift` を使い、元の値を `k` 個の束縛の下へ移す操作との可換性も確認する。

文脈の対応には、既存の `OpenSurface.rangeCtx_bindParams` を使う。同じ評価済み型の列を同じ順に文脈へ加えるという言明を保ち、同じ内容の補題は追加しない。`letChain_plan_instR` は、既存の `letChain_instR` と評価列の可換性から、具体化しても束縛数と評価順が変わらないことを示す。

## 規則・推論・独立検査の読解レビュー

基準 `66181d52bf40aa34512b46d15e51ecead8dc492c` との差分を読み、`Rules.lean`・`OpenSurface.lean` の `E_CallDirect` と `E_CallExternal`、`CheckInfer.lean`・`CheckOpenInfer.lean`、`CheckNoRangeClauses.lean`・`CheckOpen.lean`、両側の `CheckExprCallSound.lean`、`CheckInferRequests.lean` を突き合わせた。

読んだ範囲では、分岐の不一致や検査義務の欠落は見つからなかった。全値の直接呼び出しは従来の `Values` の規則、非値を含む直接呼び出しは共通の `args.evaluated` と `argValues k args.argPlan` を使う。間接・パイプ・部分適用は従来の分岐に残る。

元の引数数と位置表の長さの一致、`CallOk` の置換の条件、評価列の型数の一致、全値列に対する `ValsTel` は、それぞれ別の義務として保持される。外部の許容条件と範囲の条件、辞書が空であること、最後の部分型・効果の被覆・注釈の条件も残っている。両側の健全性の定理の結論と外側の条件は変更されていない。この読解を、未完の build や実入口の成功の証拠には数えない。

`CheckInferRequests` は継続を再開する要求を集計する。`valueOf?` が成功する構文は再開の式を含まないので、集計する式列を `evaluated` に合わせる変更によって再開の要求は落ちない。逆に、保持する値を子の案内の列と突き合わせてしまう位置ずれを防ぐ。子のパスは評価する式の列の中で数えるため、古い固定の証明書や例が持つパスは追随を要する。

## 公開述語の実行対応の追加定義の読解レビュー

追加された `Code.scalarPlanned`・`Code.projectedPlanned`（`PredicateSimulationValues.lean`）、`StateRel.scalarApplication`（`PredicateSimulationRuntime.lean`）、`PlanValues`・`ScalarPlans`・`ProjectionPlans`（`PredicateSimulationProjectionAlgebra.lean`）と、`PredicateSimulationPlannedControl.lean`・`PredicateSimulationPlannedRuntime.lean` への接続も読んだ。現時点では、欄の関係を未証明の仮定として補う変更は見つからなかった。以下は定義と証明の使い方の読解であり、これらのモジュールのコンパイルの成功は別に確認する。

`ScalarPlans.evaluate` は、計算の構文を `ret v` に限定する。任意の計算の返値を仮定する規則ではない。`ProjectionPlans.target` は既存の `GetterCode` を要求する。その getter の関係は、同じ source の定義・アクセサ・構成子・欄の位置・sort・型引数の個数を照合している。新しい関係が、任意の関数を getter とみなすことはない。

`PlanValues.evaluate` は任意の計算 `m` と値 `v` を列の会計として対応させるが、`m` が `v` を返すと述べるものではない。この関係は、捕捉へ追加する値と最後の `argValues` の代数的な対応に使われる。実行の主張は、scalar では `ScalarPlans.evaluations` が与える `ret` の構文から、projection では `ProjectionPlans.answers` が与える既存の `ProjectionArguments` の実 getter の経路から、それぞれ別に構成される。`PlanValues` を評価の意味の信頼条件にしていない。

projection の補助に渡す `readPath` と葉の型付けは、`projectedPlanned_root_ready` の中で実際に導かれる。同じ target の組込みの型付けから実引数を取り、既存の `Valid.path` を具体化し、`actualPath.select` と `canonical_scalar` で欄の定数と型付けを得る。その証拠を、既存の `ProjectionArguments.return_path` を用いる `ProjectionPlans.plannedCall_path` へ渡している。これらの欄の事実を `Setting` や `ProgramRel` の新しい欄として要求していない。

`StateRel.scalarApplication` は、実閉包の `q.view`、その実引数に対する `ScalarInputs`、閉じた対象の `Value` の対応を要求する。`scalarApplication_forward_invariant`・`scalarApplication_backward_invariant` は、既存の `scalar_source_delta` と公開の標準署名を使い、実際の標準 δ の応答と `Step.E_Prim` を構成する。混在した計画の束縛は、具体的な `AdministrativePath` でこの公開 app まで進めている。主な `Setting.forward`・`Setting.backward` の言明や外側の条件を変更せず、新しい対応の場合から既存の管理経路と応答の証明へ接続する構成である。

## 検査の記録

作業場所は `<repo>/formal` である。`<locks>` と `<lake-locked>` は依頼で指定された共通のロックのディレクトリと包みを表す。三回とも同じ次のコマンドを実行した。

```text
LAKE_LOCK_DIR=<locks> <lake-locked> codex env lean -M 12288
  Benitoite/Release/Refinement/Surface/MixedCallPlanProperties.lean
```

| 実行 | 終了 | 出力と処置 |
|---|---:|---|
| [01](plan-properties-01.log) | 1 | `[lake-locked] wait=366s run=1s rc=1`。索引の異なる対の不一致を示す tactic と、範囲の補題の名前空間の指定を修正した |
| [02](plan-properties-02.log) | 1 | `[lake-locked] wait=1049s run=1s rc=1`。索引の算術の書換えと否定の簡約の順序だけが残った。対応する位置の言明を変えず、書換えの順序を明示した |
| [03](plan-properties-03.log) | 0 | 警告・エラーなし。`[lake-locked] wait=0s run=1s rc=0`。全ての追加定義・補題を検査した |

この担当は既定 build と A-L を独立に実行していない。新しいモジュールの既定 import と A-L への追加、他のモジュールの build、主な言明の最終照合は取りまとめへ渡す。追加したファイルに公理・`sorry`・`native_decide`・仕事量の予算の引上げはない。新しい言明は全て一般の列・位置・範囲について述べ、巨大な具体値は使っていない。Git の書き込み操作は行っていない。

## 相互の証明の heartbeats の計数範囲

`PredicateSimulationAlgebra.lean` の型置換の相互の証明が、末尾に近い `Arms.guard` の elaboration で既定の `maxHeartbeats = 200000` に達したため、固定版 Lean v4.34.1 に同梱された一次ソースを読んで計数範囲を確認した。追加の Lean の検査はこの調査では実行していない。

出典は `<elan>/toolchains/leanprover--lean4---v4.34.1/src/lean/` の次のファイルである。

- `Lean/Elab/MutualDef.lean:1518` の `Command.elabMutualDef` は、mutual の全宣言を一度の `runTermElabM` へ渡す。`Lean/Elab/MutualDef.lean:515` の `elabFunValues` は、各本体を `headers.mapM` で続けて elaboration する。同ファイルのこの処理には、`withCurrHeartbeats` による計数のリセットはない。
- `Lean/Elab/Command.lean:259` の `runCore` は、Core の文脈を作るときの heartbeats を `initHeartbeats` に設定する。
- `Lean/CoreM.lean:486` の `checkMaxHeartbeatsCore` は、現在の heartbeats と文脈の `initHeartbeats` の差を上限と比較する。`Lean/CoreM.lean:501` の `withCurrHeartbeatsImp` は開始値を現在値へ置き換える処理だが、上記の mutual の本体列の処理では呼ばれていない。

したがって、終盤の枝で timeout が出て、その位置が証明の分割によって移ることは、相互の宣言を elaboration する間の累積した計数が上限へ達することと整合する。エラーが表示された `guard` の枝そのものに、計算の発散や不正な言明があることを、その表示位置だけからは結論しない。この読解は、検査が成功したことの代用ではない。
