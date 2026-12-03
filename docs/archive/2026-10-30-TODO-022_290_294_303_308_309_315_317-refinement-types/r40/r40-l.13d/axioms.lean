import Benitoite
import Lean

/-! R40-L.13d の A-L。主な定理・新規則・健全性の接続を表示し、
変更したモジュールの全宣言（非公開の補助を含む）も同じ許容集合で監査する。 -/

#print axioms Benitoite.Release.Refinement.preservation
#print axioms Benitoite.Release.Refinement.steps_preservation
#print axioms Benitoite.Release.Refinement.progress
#print axioms Benitoite.Release.Refinement.step_sound
#print axioms Benitoite.Release.Refinement.initial_typing
#print axioms Benitoite.Release.Refinement.step_target_sound
#print axioms Benitoite.Release.Refinement.reachable_target_sound
#print axioms Benitoite.Release.Refinement.reachable_target_sound_event
#print axioms Benitoite.Release.Refinement.effect_soundness
#print axioms Benitoite.Release.Refinement.effect_soundness_noLamNames
#print axioms Benitoite.Release.Refinement.Surface.HasTypeQ.E_CallDirectValues
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.E_CallDirectValues
#print axioms Benitoite.Release.Refinement.Surface.ArgVal.con
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.ArgVal.con
#print axioms Benitoite.Release.Refinement.Surface.ArgVal.core
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.ArgVal.core
#print axioms Benitoite.Release.Refinement.Surface.desugarCall_values
#print axioms Benitoite.Release.Refinement.Surface.Exprs.values_desugar
#print axioms Benitoite.Release.Refinement.Surface.HasTypeQ.desugar
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.desugar
#print axioms Benitoite.Release.Refinement.Surface.HasTypeQ.scoped_ranges
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.scoped
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.callDirectValues_core
#print axioms Benitoite.Release.Refinement.Surface.Check.callDirectValues_step
#print axioms Benitoite.Release.Refinement.Surface.CheckOpen.callDirectValues_step
#print axioms Benitoite.Release.Refinement.Surface.CheckArguments.arg_sound
#print axioms Benitoite.Release.Refinement.Surface.CheckOpenArguments.arg_sound
#print axioms Benitoite.Release.Refinement.Surface.Check.checkExprAt_sound
#print axioms Benitoite.Release.Refinement.Surface.CheckOpen.guideSound
#print axioms Benitoite.Release.Refinement.Surface.desugar_typed
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.forward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.backward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.GetterCode.return_path
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.scalarValues_forward_invariant
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.scalarValues_backward_invariant

#print axioms Benitoite.Release.Refinement.Surface.HasTypeQ.E_CallExternalValues
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.E_CallExternalValues
#print axioms Benitoite.Release.Refinement.Surface.desugarCall_head_values
#print axioms Benitoite.Release.Refinement.Surface.CallHeadTy.glue
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.CallHeadTy.glue_core
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.callExternalValues_core
#print axioms Benitoite.Release.Refinement.Surface.Check.callExternalValues_step
#print axioms Benitoite.Release.Refinement.Surface.CheckOpen.callExternalValues_step

#print axioms Benitoite.Release.Refinement.Surface.HasTypeQ.E_CallDirect
#print axioms Benitoite.Release.Refinement.Surface.HasTypeQ.E_CallExternal
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.E_CallDirect
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.E_CallExternal
#print axioms Benitoite.Release.Refinement.Surface.Exprs.compilePlan_values
#print axioms Benitoite.Release.Refinement.Surface.MixedCallPlan.evaluations
#print axioms Benitoite.Release.Refinement.Surface.MixedCallPlan.desugar
#print axioms Benitoite.Release.Refinement.Surface.MixedCallPlan.indexedEvaluations_ordered
#print axioms Benitoite.Release.Refinement.Surface.MixedCallPlan.indexedEvaluations_occurs
#print axioms Benitoite.Release.Refinement.Surface.Check.callDirect_step
#print axioms Benitoite.Release.Refinement.Surface.CheckOpen.callDirect_step
#print axioms Benitoite.Release.Refinement.Surface.MixedCallPlan.argValues_instR
#print axioms Benitoite.Release.Refinement.Surface.MixedCallPlan.letChain_plan_instR
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.PlanValues.close
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ScalarPlans.plannedCall_path
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ProjectionPlans.plannedCall_path
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.scalarPlanned_root_forward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.scalarPlanned_root_backward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.projectedPlanned_root_forward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.projectedPlanned_root_backward

set_option maxHeartbeats 8000000 in
run_cmd do
  let env ← Lean.getEnv
  let modules : List Lean.Name := [
    `Benitoite,
    `Benitoite.Release.Refinement.Surface.CheckExprCallSound,
    `Benitoite.Release.Refinement.Surface.CheckInfer,
    `Benitoite.Release.Refinement.Surface.CheckInferRequests,
    `Benitoite.Release.Refinement.Surface.CheckNoRangeClauses,
    `Benitoite.Release.Refinement.Surface.CheckOpen,
    `Benitoite.Release.Refinement.Surface.CheckOpenExprCallSound,
    `Benitoite.Release.Refinement.Surface.CheckOpenInfer,
    `Benitoite.Release.Refinement.Surface.CheckValueSupport,
    `Benitoite.Release.Refinement.Surface.CheckedRangeEntryExamples,
    `Benitoite.Release.Refinement.Surface.Desugar,
    `Benitoite.Release.Refinement.Surface.LetBindingSourceSound,
    `Benitoite.Release.Refinement.Surface.MixedCallPlanProperties,
    `Benitoite.Release.Refinement.Surface.OpenSurface,
    `Benitoite.Release.Refinement.Surface.OpenSurfaceCallExpr,
    `Benitoite.Release.Refinement.Surface.OpenSurfaceExternal,
    `Benitoite.Release.Refinement.Surface.OpenSurfaceProperty1,
    `Benitoite.Release.Refinement.Surface.OpenSurfaceScoped,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationAlgebra,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationBackward,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationCongruence,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationForward,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationIdentification,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationInvariant,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationOpenPipeSafety,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationPipeSafety,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationPlannedControl,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationPlannedRuntime,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationProjectedSteps,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationProjectionAlgebra,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationProjectionInputs,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationRuntime,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationScalarInputs,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationScalarSource,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationSourceCode,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationSourceRoots,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationTerminal,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationValues,
    `Benitoite.Release.Refinement.Surface.Property1,
    `Benitoite.Release.Refinement.Surface.Property1Base,
    `Benitoite.Release.Refinement.Surface.RangeFunctionExamples,
    `Benitoite.Release.Refinement.Surface.Rules,
    `Benitoite.Release.Refinement.Surface.ScopedProof,
    `Benitoite.Release.Refinement.Surface.ValueCallEntryExamples,
    `Benitoite.Release.Refinement.SurfaceCheckedMainExamples,
    `Benitoite.Release.Refinement.SurfaceTargetObservedExamples,
    `Benitoite.Release.Refinement.SurfaceTargetReachExamples]
  let indices := modules.filterMap env.getModuleIdx?
  unless indices.length = modules.length do
    throwError "監査する変更モジュールが import されていない"
  let allowed : List Lean.Name := [``propext, ``Classical.choice, ``Quot.sound]
  let mut checked : Nat := 0
  for (name, _) in env.constants.toList do
    if (env.getModuleIdxFor? name).any (fun index => indices.contains index) then
      let axioms ← Lean.collectAxioms name
      for ax in axioms do
        unless allowed.contains ax do
          throwError "許容外の公理: {name}: {ax}"
      checked := checked + 1
  Lean.logInfo m!"A-L PASS: {modules.length} modules, {checked} declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]"
