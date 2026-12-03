import Benitoite
import Lean

/-! R40-L.07c の A-L。主な定理と実入口の健全性、脱糖の型の保存、値の取り出しを変えた補題を表示し、変更した
モジュールの全宣言（非公開の補助を含む）を同じ許容集合で監査する。 -/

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
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound
#print axioms Benitoite.Release.Refinement.Surface.desugar_typed
#print axioms Benitoite.Release.Refinement.Surface.desugar_valueOf
#print axioms Benitoite.Release.Refinement.Surface.desugar_argValueOf
#print axioms Benitoite.Release.Refinement.Surface.Exprs.elementValues_desugar
#print axioms Benitoite.Release.Refinement.Surface.Exprs.values_desugar
#print axioms Benitoite.Release.Refinement.Surface.Expr.argValueOf_of_valueOf
#print axioms Benitoite.Release.Refinement.Surface.Expr.argValueOf_scoped
#print axioms Benitoite.Release.Refinement.Surface.Check.source_argValue_support

set_option maxHeartbeats 8000000 in
run_cmd do
  let env ← Lean.getEnv
  let modules : List Lean.Name := [
    `Benitoite,
    `Benitoite.Release.Refinement.Surface.Desugar,
    `Benitoite.Release.Refinement.Surface.Property1Base,
    `Benitoite.Release.Refinement.Surface.ScopedProof,
    `Benitoite.Release.Refinement.Surface.CheckValueSupport,
    `Benitoite.Release.Refinement.Surface.LetBindingCompletion,
    `Benitoite.Release.Refinement.Surface.LetBindingSourceSound,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationCongruence,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationIdentification,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationPipeSafety,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationProjectionInputs,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationScalarSource,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationSimpleValues,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationSourceRoots,
    `Benitoite.Release.Refinement.Surface.PredicateSimulationSourceShape,
    `Benitoite.Release.Refinement.Surface.ListLiteralEntryExamples,
    `Benitoite.Release.Refinement.Surface.ParenValueEntryExamples]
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
