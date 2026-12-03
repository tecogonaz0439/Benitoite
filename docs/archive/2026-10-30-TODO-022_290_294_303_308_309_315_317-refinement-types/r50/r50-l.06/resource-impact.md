# 案 A の資源状態の影響候補

基準 `67f9cbfff4e04a2f8aa21bbf4ca1cf8deae7cc5f` の `formal/Benitoite` について、`rg -l -g '*.lean' 'ioResponse|releaseResponse|B\.delta|Step P B|Steps P B|StateTy P B'` で得た169ファイルを、確認を主に担当する単位に割り当てた。時点と式は [再設計](redesign.md#rust-の比較と証明の波及) と同じである。名前を間接に参照するファイルと新設するファイルは [起動枠](redesign.md#案-a-の起動枠) も参照する。

ここで数えるのは確認の対象である。旧 Release・Scope は s で境界の持ち上げを確かめる。具体的な改稿は新しい構成や応答を読む箇所に限り、旧理論の参照しかないものは検査結果を記録する。共用の `Semantics` には p を主担当とし、q・r で IO・解放の規則を順に加える。

| 主担当 | 件数 |
|---|---:|
| R50-L.06o | 3 |
| R50-L.06p | 1 |
| R50-L.06s | 24 |
| R50-L.06t | 25 |
| R50-L.06u | 16 |
| R50-L.06v | 26 |
| R50-L.06w | 4 |
| R50-L.06x | 19 |
| R50-L.06y | 3 |
| R50-L.06z | 2 |
| R50-L.06aa | 7 |
| R50-L.06ab | 5 |
| R50-L.06ac | 4 |
| R50-L.06am | 2 |
| R50-L.06an | 1 |
| R50-L.06ap | 27 |
| 合計 | 169 |

各パスは `formal/Benitoite/` を起点とする。

## R50-L.06o

- `Release/Refinement/BuiltinResponse.lean`
- `Release/Refinement/ConstraintAssumptions.lean`
- `Release/Refinement/Syntax.lean`

## R50-L.06p

- `Release/Refinement/Semantics.lean`

## R50-L.06s

- `Release/Assumptions.lean`
- `Release/Examples.lean`
- `Release/Lemmas/Membership.lean`
- `Release/Lemmas/PresHelpers.lean`
- `Release/Lemmas/TargetSound.lean`
- `Release/Model.lean`
- `Release/ModelHttp.lean`
- `Release/ModelTargets.lean`
- `Release/RangeInst.lean`
- `Release/Refinement/Model.lean`
- `Release/Refinement/NormalReplyExamples.lean`
- `Release/Refinement/StandardCollectionExamples.lean`
- `Release/Refinement/StandardDecodeBodies.lean`
- `Release/Refinement/StandardDecodeComparison.lean`
- `Release/Refinement/StandardDecodeConnection.lean`
- `Release/Refinement/StandardFactExamples.lean`
- `Release/Refinement/StandardListBodies.lean`
- `Release/Refinement/StandardOperatorPrecision.lean`
- `Release/Refinement/StandardSafeAccess.lean`
- `Release/Refinement/StandardSafeSlice.lean`
- `Release/Semantics.lean`
- `Release/TargetTable.lean`
- `Release/Typing.lean`
- `Scope/SignatureExamples.lean`

## R50-L.06t

- `Release/Refinement/AtDeltaCore.lean`
- `Release/Refinement/AtErrorReaders.lean`
- `Release/Refinement/ExternalConnection.lean`
- `Release/Refinement/ExternalModelComposition.lean`
- `Release/Refinement/ExternalModelResponse.lean`
- `Release/Refinement/ExternalModelTransport.lean`
- `Release/Refinement/ExternalRangeModelWitness.lean`
- `Release/Refinement/ModelHttpApplications.lean`
- `Release/Refinement/ModelHttpConditions.lean`
- `Release/Refinement/ModelTargets.lean`
- `Release/Refinement/ModelTargetsApplications.lean`
- `Release/Refinement/PathConditions.lean`
- `Release/Refinement/RangeBuiltinResponses.lean`
- `Release/Refinement/RangeModelIOResponses.lean`
- `Release/Refinement/RangeScopedIOResponses.lean`
- `Release/Refinement/RangeStandardIORows.lean`
- `Release/Refinement/ScopeModels.lean`
- `Release/Refinement/ScopeSignatures.lean`
- `Release/Refinement/ScopedIOExamples.lean`
- `Release/Refinement/ScopedIOResponse.lean`
- `Release/Refinement/ScopedTargetExamples.lean`
- `Release/Refinement/ScopedTargetInputs.lean`
- `Release/Refinement/Surface/RangeAdmissibilityExample.lean`
- `Release/Refinement/Surface/RangeFunctionExamples.lean`
- `Release/Refinement/TargetModelConditions.lean`

## R50-L.06u

- `Release/Refinement/BuiltinResponseTransport.lean`
- `Release/Refinement/StandardContracts.lean`
- `Release/Refinement/StandardKeyTyping.lean`
- `Release/Refinement/StandardModelCompletion.lean`
- `Release/Refinement/StandardModelComposedRows.lean`
- `Release/Refinement/StandardModelConditionInputs.lean`
- `Release/Refinement/StandardModelCore.lean`
- `Release/Refinement/StandardModelCoreRows.lean`
- `Release/Refinement/StandardModelGeneral.lean`
- `Release/Refinement/StandardModelIORows.lean`
- `Release/Refinement/StandardModelPureRows.lean`
- `Release/Refinement/StandardModelResponse.lean`
- `Release/Refinement/StandardModelSignatures.lean`
- `Release/Refinement/Surface/PredicateOverlayTable.lean`
- `Release/Refinement/Surface/PredicateProjectionTable.lean`
- `Release/Refinement/Surface/PredicateRowsTable.lean`

## R50-L.06v

- `Release/Refinement/CaptureReadBoundary.lean`
- `Release/Refinement/CheckErasure.lean`
- `Release/Refinement/IntervalConnection.lean`
- `Release/Refinement/IntervalConnectionExamples.lean`
- `Release/Refinement/IntervalControlLeaves.lean`
- `Release/Refinement/IntervalReport.lean`
- `Release/Refinement/SafeCheckErasureExamples.lean`
- `Release/Refinement/SafeCheckObservations.lean`
- `Release/Refinement/SafeCheckReflection.lean`
- `Release/Refinement/SafeCheckSimulation.lean`
- `Release/Refinement/Surface/PredicateSimulationActiveProviders.lean`
- `Release/Refinement/Surface/PredicateSimulationAdministrativePath.lean`
- `Release/Refinement/Surface/PredicateSimulationFixedEffects.lean`
- `Release/Refinement/Surface/PredicateSimulationIOProviders.lean`
- `Release/Refinement/Surface/PredicateSimulationInvariant.lean`
- `Release/Refinement/Surface/PredicateSimulationLookup.lean`
- `Release/Refinement/Surface/PredicateSimulationObservationBridge.lean`
- `Release/Refinement/Surface/PredicateSimulationPlannedRuntime.lean`
- `Release/Refinement/Surface/PredicateSimulationProjectedSteps.lean`
- `Release/Refinement/Surface/PredicateSimulationResponseSteps.lean`
- `Release/Refinement/Surface/PredicateSimulationScalarSteps.lean`
- `Release/Refinement/Surface/PredicateSimulationSteps.lean`
- `Release/Refinement/Surface/PredicateSimulationStructure.lean`
- `Release/Refinement/Surface/PredicateSimulationTerminal.lean`
- `Release/Refinement/Surface/PredicateSimulationTraces.lean`
- `Release/Refinement/Surface/ScopeConnection.lean`

## R50-L.06w

- `Release/Refinement/LeafInputs.lean`
- `Release/Refinement/MainProgress.lean`
- `Release/Refinement/PreparationTargets.lean`
- `Release/Refinement/SourcePreparation.lean`

## R50-L.06x

- `Release/Refinement/AtStateLeaves.lean`
- `Release/Refinement/BuilderStateLeaves.lean`
- `Release/Refinement/BuilderStore.lean`
- `Release/Refinement/CapturedFacts.lean`
- `Release/Refinement/ClosureStateLeaves.lean`
- `Release/Refinement/DependentBeta.lean`
- `Release/Refinement/ExternalStateLeaves.lean`
- `Release/Refinement/FiniteStepPreservation.lean`
- `Release/Refinement/FirstFailure.lean`
- `Release/Refinement/FirstReturn.lean`
- `Release/Refinement/HandlerGeneral.lean`
- `Release/Refinement/HandlerOperation.lean`
- `Release/Refinement/HandlerPreservation.lean`
- `Release/Refinement/LazyPreservation.lean`
- `Release/Refinement/MatchPaths.lean`
- `Release/Refinement/PathBasesLeaves.lean`
- `Release/Refinement/ReferencePreservation.lean`
- `Release/Refinement/StateLeaves.lean`
- `Release/Refinement/StoreReplyLeaves.lean`

## R50-L.06y

- `Release/Refinement/HandlerStoreExamples.lean`
- `Release/Refinement/ReplyState.lean`
- `Release/Refinement/ResourceReleaseLeaves.lean`

## R50-L.06z

- `Release/Refinement/BuiltinEffects.lean`
- `Release/Refinement/MainEffects.lean`

## R50-L.06aa

- `Release/Refinement/AtTargets.lean`
- `Release/Refinement/EffectTargets.lean`
- `Release/Refinement/MainTargets.lean`
- `Release/Refinement/PathBasesTargets.lean`
- `Release/Refinement/ShapeTargets.lean`
- `Release/Refinement/Surface/AtScopeSound.lean`
- `Release/Refinement/Surface/ScopeSound.lean`

## R50-L.06ab

- `Release/Refinement/ControlLeafSelection.lean`
- `Release/Refinement/ExternalLeafSelection.lean`
- `Release/Refinement/MainStepSound.lean`
- `Release/Refinement/Step.lean`
- `Release/Refinement/StepLeafSelection.lean`

## R50-L.06ac

- `Release/Refinement/MainStatements.lean`
- `Release/Refinement/MainTheorems.lean`
- `Release/Refinement/StandardModelApplication.lean`
- `Release/Refinement/StandardModelApplicationExamples.lean`

## R50-L.06am

- `Exchange/Builtins.lean`
- `Exchange/CallResultClosingExamples.lean`

## R50-L.06an

- `Release/Refinement/SurfaceLibrary.lean`

## R50-L.06ap

- `Release/Refinement/FailureExamples.lean`
- `Release/Refinement/LambdaApplicationExamples.lean`
- `Release/Refinement/LegacyPatternExamples.lean`
- `Release/Refinement/OperationStateExamples.lean`
- `Release/Refinement/Surface/CheckClauseExamples.lean`
- `Release/Refinement/Surface/CheckDeclarationExamples.lean`
- `Release/Refinement/Surface/CheckExamples.lean`
- `Release/Refinement/Surface/CheckInferExamples.lean`
- `Release/Refinement/Surface/CheckMethodRangeExamples.lean`
- `Release/Refinement/Surface/CheckPredicateExamples.lean`
- `Release/Refinement/Surface/CheckPredicateFallbackExamples.lean`
- `Release/Refinement/Surface/FailureExamples.lean`
- `Release/Refinement/Surface/FieldAccessorEntryExamples.lean`
- `Release/Refinement/Surface/FieldCheckerExamples.lean`
- `Release/Refinement/Surface/LetBindingCases.lean`
- `Release/Refinement/Surface/LetBindingExamples.lean`
- `Release/Refinement/Surface/LetBindingProgramExamples.lean`
- `Release/Refinement/Surface/LogExamples.lean`
- `Release/Refinement/Surface/MethodRangeExamples.lean`
- `Release/Refinement/Surface/Monad2Examples.lean`
- `Release/Refinement/Surface/OpenMethodRangeExamples.lean`
- `Release/Refinement/Surface/OperationRangeExamples.lean`
- `Release/Refinement/Surface/OuterValueCases.lean`
- `Release/Refinement/Surface/OuterValueExamples.lean`
- `Release/Refinement/Surface/ValueBindingAcceptanceExamples.lean`
- `Release/Refinement/Surface/ValueBindingExamples.lean`
- `Release/Refinement/Surface/ValueBindingInferExamples.lean`
