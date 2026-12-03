# 段00開始時の読者と下流の目録

基準: `939fd998937265b74cea642c6fbf3f26c1e91462`。2026-11-13。既定 build の19失敗モジュールを根とし、全 `.lean` の import の逆向きの推移的閉包を数えた。モジュール数は誤りの件数ではない。

- 既知の失敗: 19モジュール、38診断。
- その下流（失敗モジュール自身を除く）: 132モジュール。
- 既定 import の外の `ExternalRangeModelWitness` の失敗1件は別扱いである。

| 名前 | 参照行 | ファイル |
|---|---:|---:|
| `SignatureInstance` | 172 | 67 |
| `TypeSubstInput` | 149 | 13 |
| `NormalRangeAssumptions` | 19 | 10 |
| `StateTyE` | 1062 | 69 |
| `InitialPrepared.source_state` | 2 | 2 |
| `ModelScopeConditions.core` | 1 | 1 |

## 対象 build の順序

1. 空の型・行列など具体的な署名の構築例。
2. 具体の模型の正常応答の証明、開始と状態の具体例、主定理の初期化。
3. 旧の入力の閉性から旧状態の埋め込みを構築。
4. 未検査だった下流を、依存が揃った順に検査。
5. 全既定ターゲットと既定 import 外の反例用モジュール、共通公理監査。

各対象 build の終了0の直後に差分を控える。段00で `StateTyE`・`SignatureInstance` 等の定義や相互再帰子の形は変えず、構築点へ既存の新欄を供給する。

## 失敗モジュール

```text
Benitoite.Release.Refinement.CaptureReadBoundary
Benitoite.Release.Refinement.HiddenCaptureBoundary
Benitoite.Release.Refinement.IntervalConnectionExamples
Benitoite.Release.Refinement.IntervalControlLeaves
Benitoite.Release.Refinement.IntervalRelationBoundary
Benitoite.Release.Refinement.LambdaApplicationExamples
Benitoite.Release.Refinement.LegacyStateTyping
Benitoite.Release.Refinement.MainTheorems
Benitoite.Release.Refinement.ModelTargetsExamples
Benitoite.Release.Refinement.RangeFunctionExamples
Benitoite.Release.Refinement.ScopeModels
Benitoite.Release.Refinement.ScopedIOExamples
Benitoite.Release.Refinement.StandardDecodeComparison
Benitoite.Release.Refinement.StandardListGetPrecisionGap
Benitoite.Release.Refinement.StandardModelCollectionInputs
Benitoite.Release.Refinement.StandardSafeSlice
Benitoite.Release.Refinement.Surface.RangeFunctionExamples
Benitoite.Release.Refinement.Surface.RangeSignatureExample
Benitoite.Release.Refinement.TypeSubstGateExamples
```

## 下流モジュール

```text
Benitoite
Benitoite.Exchange.BuiltinAgreement
Benitoite.Exchange.CheckInput
Benitoite.Interval.Exchange
Benitoite.Interval.ExchangeExamples
Benitoite.Release.Refinement.CheckErasureExamples
Benitoite.Release.Refinement.EffectSoundnessExamples
Benitoite.Release.Refinement.EmbeddedLocalRefs
Benitoite.Release.Refinement.FailureTypingExamples
Benitoite.Release.Refinement.HandlerStoreExamples
Benitoite.Release.Refinement.IntervalReport
Benitoite.Release.Refinement.LegacyImplementationEmbeddingExamples
Benitoite.Release.Refinement.LegacyProgramEmbeddingExamples
Benitoite.Release.Refinement.LegacyProgramTyping
Benitoite.Release.Refinement.LegacyStateEmbeddingExamples
Benitoite.Release.Refinement.MainEffects
Benitoite.Release.Refinement.SafeCheckErasure
Benitoite.Release.Refinement.SafeCheckErasureExamples
Benitoite.Release.Refinement.SafeCheckObservations
Benitoite.Release.Refinement.SafeCheckPreservation
Benitoite.Release.Refinement.SafeCheckPreservationExamples
Benitoite.Release.Refinement.SafeCheckReflection
Benitoite.Release.Refinement.SafeCheckSimulation
Benitoite.Release.Refinement.SafeCheckTyping
Benitoite.Release.Refinement.ScopedTargetExamples
Benitoite.Release.Refinement.ScopedTargetInputs
Benitoite.Release.Refinement.StandardDecodeBodies
Benitoite.Release.Refinement.StandardDecodeConnection
Benitoite.Release.Refinement.StandardModelApplication
Benitoite.Release.Refinement.StandardModelApplicationExamples
Benitoite.Release.Refinement.StandardModelCheckInputs
Benitoite.Release.Refinement.StandardModelConditionInputs
Benitoite.Release.Refinement.StandardModelIOInputs
Benitoite.Release.Refinement.StandardModelPredicateInputs
Benitoite.Release.Refinement.Surface.CheckInferExamples
Benitoite.Release.Refinement.Surface.CheckOpenAcceptanceExamples
Benitoite.Release.Refinement.Surface.CheckOpenExamples
Benitoite.Release.Refinement.Surface.CheckOpenStandardExamples
Benitoite.Release.Refinement.Surface.CheckPredicateProgramExamples
Benitoite.Release.Refinement.Surface.Examples
Benitoite.Release.Refinement.Surface.Monad2Examples
Benitoite.Release.Refinement.Surface.OpenScopeExamples
Benitoite.Release.Refinement.Surface.OpenScopeForwardExamples
Benitoite.Release.Refinement.Surface.PredicateMainExamples
Benitoite.Release.Refinement.Surface.PredicateProgramObservations
Benitoite.Release.Refinement.Surface.PredicateSimulationABI
Benitoite.Release.Refinement.Surface.PredicateSimulationActiveProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationAdministrativePath
Benitoite.Release.Refinement.Surface.PredicateSimulationAdministrativeRank
Benitoite.Release.Refinement.Surface.PredicateSimulationAlgebra
Benitoite.Release.Refinement.Surface.PredicateSimulationAt
Benitoite.Release.Refinement.Surface.PredicateSimulationBackward
Benitoite.Release.Refinement.Surface.PredicateSimulationBuilders
Benitoite.Release.Refinement.Surface.PredicateSimulationBytesProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationCongruence
Benitoite.Release.Refinement.Surface.PredicateSimulationConstantInputs
Benitoite.Release.Refinement.Surface.PredicateSimulationConstantResults
Benitoite.Release.Refinement.Surface.PredicateSimulationDecimalProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationEffects
Benitoite.Release.Refinement.Surface.PredicateSimulationFixedEffects
Benitoite.Release.Refinement.Surface.PredicateSimulationFixedProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationFixedResponses
Benitoite.Release.Refinement.Surface.PredicateSimulationForward
Benitoite.Release.Refinement.Surface.PredicateSimulationHttpProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationHttpShape
Benitoite.Release.Refinement.Surface.PredicateSimulationIOProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationIdentification
Benitoite.Release.Refinement.Surface.PredicateSimulationInvariant
Benitoite.Release.Refinement.Surface.PredicateSimulationInvariants
Benitoite.Release.Refinement.Surface.PredicateSimulationListArguments
Benitoite.Release.Refinement.Surface.PredicateSimulationListOrder
Benitoite.Release.Refinement.Surface.PredicateSimulationListProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationMapProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationMapReplace
Benitoite.Release.Refinement.Surface.PredicateSimulationNameAlgebra
Benitoite.Release.Refinement.Surface.PredicateSimulationNumericProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationObservationBridge
Benitoite.Release.Refinement.Surface.PredicateSimulationObservations
Benitoite.Release.Refinement.Surface.PredicateSimulationOperatorProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationPatternAvoid
Benitoite.Release.Refinement.Surface.PredicateSimulationProgram
Benitoite.Release.Refinement.Surface.PredicateSimulationProgramAvoid
Benitoite.Release.Refinement.Surface.PredicateSimulationProjectedSteps
Benitoite.Release.Refinement.Surface.PredicateSimulationProjectionAlgebra
Benitoite.Release.Refinement.Surface.PredicateSimulationProjectionArgumentsControl
Benitoite.Release.Refinement.Surface.PredicateSimulationProjectionControl
Benitoite.Release.Refinement.Surface.PredicateSimulationProjectionInputs
Benitoite.Release.Refinement.Surface.PredicateSimulationProjectionValidity
Benitoite.Release.Refinement.Surface.PredicateSimulationProjectionValues
Benitoite.Release.Refinement.Surface.PredicateSimulationPublicProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationPureProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationReplyAvoid
Benitoite.Release.Refinement.Surface.PredicateSimulationResponseInputs
Benitoite.Release.Refinement.Surface.PredicateSimulationResponseSteps
Benitoite.Release.Refinement.Surface.PredicateSimulationResponses
Benitoite.Release.Refinement.Surface.PredicateSimulationRowProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationRuntime
Benitoite.Release.Refinement.Surface.PredicateSimulationScalarProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationScalarSource
Benitoite.Release.Refinement.Surface.PredicateSimulationScalarSteps
Benitoite.Release.Refinement.Surface.PredicateSimulationScopeProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationSetProviders
Benitoite.Release.Refinement.Surface.PredicateSimulationSourceCode
Benitoite.Release.Refinement.Surface.PredicateSimulationSourceRoots
Benitoite.Release.Refinement.Surface.PredicateSimulationSourceShape
Benitoite.Release.Refinement.Surface.PredicateSimulationStateAvoid
Benitoite.Release.Refinement.Surface.PredicateSimulationStateOperations
Benitoite.Release.Refinement.Surface.PredicateSimulationSteps
Benitoite.Release.Refinement.Surface.PredicateSimulationStructure
Benitoite.Release.Refinement.Surface.PredicateSimulationTerminal
Benitoite.Release.Refinement.Surface.PredicateSimulationTraces
Benitoite.Release.Refinement.Surface.PredicateSimulationValues
Benitoite.Release.Refinement.Surface.ScopeConnectionExamples
Benitoite.Release.Refinement.Surface.ScopeRequestExamples
Benitoite.Release.Refinement.SurfaceCheckedMainExamples
Benitoite.Release.Refinement.SurfaceDeclarationAgreement
Benitoite.Release.Refinement.SurfaceLibrary
Benitoite.Release.Refinement.SurfaceMain
Benitoite.Release.Refinement.SurfaceMainExamples
Benitoite.Release.Refinement.SurfaceStandardSupport
Benitoite.Release.Refinement.SurfaceTargetClauseExamples
Benitoite.Release.Refinement.SurfaceTargetCoverExamples
Benitoite.Release.Refinement.SurfaceTargetObservedExamples
Benitoite.Release.Refinement.SurfaceTargetReachExamples
Benitoite.Release.Refinement.SurfaceTargetStepExamples
Benitoite.Release.Refinement.SurfaceTargetWriteExamples
IntervalDiff.Main
SurfaceCheck.All
SurfaceCheck.Batch
SurfaceCheck.Main
SurfaceCheck.Validation
SurfaceCheck.Walk
```

## 再帰子の読者の初期件数

次は失敗したモジュール内の字句件数である。構成子の腕の意味上の件数ではない。構成子の追加は段00の対象ではなく、供給箇所を追跡する入口として残す。

| モジュール | `cases` | `induction` | `.rec` |
|---|---:|---:|---:|
| `Benitoite/Release/Refinement/CaptureReadBoundary.lean` | 48 | 1 | 0 |
| `Benitoite/Release/Refinement/HiddenCaptureBoundary.lean` | 7 | 0 | 0 |
| `Benitoite/Release/Refinement/IntervalConnectionExamples.lean` | 33 | 0 | 0 |
| `Benitoite/Release/Refinement/IntervalControlLeaves.lean` | 4 | 0 | 0 |
| `Benitoite/Release/Refinement/IntervalRelationBoundary.lean` | 9 | 0 | 0 |
| `Benitoite/Release/Refinement/LambdaApplicationExamples.lean` | 8 | 0 | 0 |
| `Benitoite/Release/Refinement/LegacyStateTyping.lean` | 32 | 7 | 0 |
| `Benitoite/Release/Refinement/MainTheorems.lean` | 31 | 1 | 0 |
| `Benitoite/Release/Refinement/ModelTargetsExamples.lean` | 17 | 0 | 0 |
| `Benitoite/Release/Refinement/RangeFunctionExamples.lean` | 23 | 0 | 0 |
| `Benitoite/Release/Refinement/ScopeModels.lean` | 0 | 0 | 0 |
| `Benitoite/Release/Refinement/ScopedIOExamples.lean` | 19 | 0 | 0 |
| `Benitoite/Release/Refinement/StandardDecodeComparison.lean` | 15 | 0 | 0 |
| `Benitoite/Release/Refinement/StandardListGetPrecisionGap.lean` | 9 | 2 | 0 |
| `Benitoite/Release/Refinement/StandardModelCollectionInputs.lean` | 94 | 0 | 0 |
| `Benitoite/Release/Refinement/StandardSafeSlice.lean` | 20 | 5 | 0 |
| `Benitoite/Release/Refinement/Surface/RangeFunctionExamples.lean` | 19 | 0 | 0 |
| `Benitoite/Release/Refinement/Surface/RangeSignatureExample.lean` | 7 | 0 | 0 |
| `Benitoite/Release/Refinement/TypeSubstGateExamples.lean` | 42 | 0 | 0 |

## 構築・分解の供給の分類

段00は帰納判断の構成子を追加せず、再帰子の型を変更しない。`StateTyE` は `State` の四形へ場合分けする定義であり、各形の末尾の範囲閉性を構築する。`SignatureInstance` と `TypeSubstInput` は構造体である。以下の供給源を初期調査で特定した。

| 読者 | 供給源 |
|---|---|
| 空の型・行引数の署名 | 空列への所属の不存在 |
| `TypeSubstGateExamples` | 型変数・基本型・型構成子・具体の入れ子型の構造。一般の私用helperには像の閉性を明示する |
| `StandardModelCollectionInputs` とその読者 | 空列、Integer基本型、既存の「型引数はInteger」条件、具体の篩付き型の構造 |
| `initial_typing` | 既存 `hstart.rangesClosed`、空継続、空ストア |
| 状態の具体例・境界の反例 | 定義した値・捕捉・コードの構造。観測や専用参照の意味は変更しない |
| 旧状態の埋め込み | 既存の `VarsIn` と `Legacy*Input`、継続・セル・ストアの旧の閉性。保持要求は既存のground判定の証拠 |
| `ModelScopeConditions.core` の三模型の読者 | `Model/ModelTargets/ModelHttp.normalRanges`。実δとIOの証明から構成 |
| 外部witnessのCore | 未定義δと空のIO関係の構造 |

一般の `cases/induction` と個々の構築点の意味上の照合は、対象buildと最後の全既定buildで確認する。参照行の検索だけを全読者の証明済みの根拠にはしない。

## 段末の検査状況

初期の下流132モジュールは、lakefileの既定8入口のimport閉包に全て含まれることを機械的に確認した。最終の既定buildは2420 jobsで成功し、未検査の下流は0となった。既定import外のExternalRangeModelWitnessも対象buildと共通公理監査で確認した。具体の途中経過と追加で見つかった読者はresults.mdに記す。
