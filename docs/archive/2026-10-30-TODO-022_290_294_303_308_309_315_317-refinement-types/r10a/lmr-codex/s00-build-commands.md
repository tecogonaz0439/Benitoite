# 段00の検査コマンド

全て `<repo>/formal` で実行した。外側の監視は単一コマンド40分を上限とし、終了後のログの手元のパスだけを `<repo>` と `<elan>` に置き換えた。

## s00-target-01.log

```sh
lake build Benitoite.Release.Refinement.Surface.RangeSignatureExample Benitoite.Release.Refinement.ModelTargetsExamples Benitoite.Release.Refinement.ScopedIOExamples Benitoite.Release.Refinement.RangeFunctionExamples Benitoite.Release.Refinement.StandardDecodeComparison Benitoite.Release.Refinement.StandardListGetPrecisionGap Benitoite.Release.Refinement.StandardSafeSlice Benitoite.Release.Refinement.Surface.RangeFunctionExamples
```

終了1、外側時間14.11秒。

## s00-target-02.log

```sh
lake build Benitoite.Release.Refinement.Surface.RangeSignatureExample Benitoite.Release.Refinement.ModelTargetsExamples Benitoite.Release.Refinement.ScopedIOExamples Benitoite.Release.Refinement.RangeFunctionExamples Benitoite.Release.Refinement.StandardDecodeComparison Benitoite.Release.Refinement.StandardListGetPrecisionGap Benitoite.Release.Refinement.StandardSafeSlice Benitoite.Release.Refinement.Surface.RangeFunctionExamples Benitoite.Release.Refinement.StandardModelCollectionInputs
```

終了0、外側時間320.23秒。

## s00-target-03.log

```sh
lake build Benitoite.Release.Refinement.LegacyRangeClosure Benitoite.Release.Refinement.ModelTargets Benitoite.Release.Refinement.ModelHttpConditions Benitoite.Release.Refinement.TypeSubstGateExamples Benitoite.Release.Refinement.HiddenCaptureBoundary Benitoite.Release.Refinement.LambdaApplicationExamples Benitoite.Release.Refinement.CaptureReadBoundary Benitoite.Release.Refinement.MainTheorems Benitoite.Release.Refinement.IntervalRelationBoundary Benitoite.Release.Refinement.IntervalControlLeaves Benitoite.Release.Refinement.IntervalConnectionExamples
```

終了1、外側時間341.48秒。

## s00-target-04.log

```sh
lake build Benitoite.Release.Refinement.LegacyRangeClosure Benitoite.Release.Refinement.HiddenCaptureBoundary Benitoite.Release.Refinement.LambdaApplicationExamples Benitoite.Release.Refinement.CaptureReadBoundary Benitoite.Release.Refinement.TypeSubstGateExamples Benitoite.Release.Refinement.ModelTargets Benitoite.Release.Refinement.ModelHttpConditions Benitoite.Release.Refinement.MainTheorems Benitoite.Release.Refinement.IntervalRelationBoundary Benitoite.Release.Refinement.IntervalControlLeaves Benitoite.Release.Refinement.IntervalConnectionExamples
```

終了0、外側時間1.36秒。

## s00-target-05.log

```sh
lake build Benitoite.Release.Refinement.LegacyStateTyping Benitoite.Release.Refinement.ScopeModels Benitoite.Release.Refinement.ExternalRangeModelWitness Benitoite.Release.Refinement.StandardModelPredicateInputs Benitoite.Release.Refinement.StandardModelCheckInputs Benitoite.Release.Refinement.StandardModelIOInputs Benitoite.Release.Refinement.SafeCheckPreservationExamples
```

終了1、外側時間114.14秒。

## s00-target-06.log

```sh
lake build Benitoite.Release.Refinement.LegacyStateTyping Benitoite.Release.Refinement.ScopeModels Benitoite.Release.Refinement.ExternalRangeModelWitness Benitoite.Release.Refinement.StandardModelPredicateInputs Benitoite.Release.Refinement.StandardModelCheckInputs Benitoite.Release.Refinement.StandardModelIOInputs Benitoite.Release.Refinement.StandardModelConditionInputs Benitoite.Release.Refinement.SafeCheckPreservationExamples
```

終了1、外側時間7.9秒。

## s00-target-07.log

```sh
lake build Benitoite.Release.Refinement.LegacyStateTyping Benitoite.Release.Refinement.ScopeModels Benitoite.Release.Refinement.ExternalRangeModelWitness Benitoite.Release.Refinement.StandardModelPredicateInputs Benitoite.Release.Refinement.StandardModelCheckInputs Benitoite.Release.Refinement.StandardModelIOInputs Benitoite.Release.Refinement.StandardModelConditionInputs Benitoite.Release.Refinement.SafeCheckPreservationExamples
```

終了0、外側時間5.62秒。

## s00-default-build.log

```sh
/usr/bin/time -l lake build
```

終了1、外側時間225.34秒。

## s00-target-08.log

```sh
lake build Benitoite.Release.Refinement.HandlerStoreExamples Benitoite.Release.Refinement.EffectSoundnessExamples Benitoite.Release.Refinement.Surface.Monad2Examples Benitoite.Release.Refinement.SurfaceTargetReachExamples
```

終了1、外側時間3.2秒。

## s00-target-09.log

```sh
lake build Benitoite.Release.Refinement.HandlerStoreExamples Benitoite.Release.Refinement.EffectSoundnessExamples Benitoite.Release.Refinement.Surface.Monad2Examples Benitoite.Release.Refinement.SurfaceTargetReachExamples
```

終了0、外側時間1.1秒。

## s00-default-build-02.log

```sh
/usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py
```

終了1、外側時間27.28秒。

## s00-target-10.log

```sh
lake build Benitoite.Release.Refinement.SurfaceTargetObservedExamples Benitoite.Release.Refinement.SurfaceTargetCoverExamples Benitoite.Release.Refinement.SurfaceTargetWriteExamples
```

終了1、外側時間4.81秒。

## s00-target-11.log

```sh
lake build Benitoite.Release.Refinement.SurfaceTargetObservedExamples Benitoite.Release.Refinement.SurfaceTargetCoverExamples Benitoite.Release.Refinement.SurfaceTargetWriteExamples
```

終了0、外側時間8.67秒。

## s00-default-build-03.log

```sh
/usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py
```

終了1、外側時間3.12秒。

## s00-target-12.log

```sh
lake build Benitoite.Release.Refinement.SurfaceTargetClauseExamples
```

終了0、外側時間2.7秒。

## s00-default-build-final.log

```sh
/usr/bin/time -l python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/time-build.py
```

終了1、外側時間2.26秒。

この終了1はtime側のsysctl拒否であり、同じログに記録したlake自体の終了は0である。

## s00-work.log

```sh
../scripts/check.sh --level work --base 939fd9989 --only formal_build
```

終了0、外側時間0.67秒。

## axioms.log

```sh
lake env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/lmr-codex/axioms.lean
```

終了0、外側時間0.88秒。

