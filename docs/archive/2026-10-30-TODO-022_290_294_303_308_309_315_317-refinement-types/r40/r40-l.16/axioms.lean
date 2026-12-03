import Benitoite
import Lean

/-! R40-L.16 の A-L。主な定理と実入口の健全性、変えた表層の規則に関わる定理（脱糖の型の保存・範囲・検査器の健全性）を
表示し、変更したモジュール（集約の `Benitoite`、表層の規則・脱糖の証明・検査器・推論器と新しい例のモジュール）の
全宣言（非公開の補助を含む）を同じ許容集合で監査する。 -/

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
#print axioms Benitoite.Release.Refinement.Surface.HasTypeQ.desugar
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.desugar
#print axioms Benitoite.Release.Refinement.Surface.OpenSurface.and_core
#print axioms Benitoite.Release.Refinement.Surface.facts_lift_cond
#print axioms Benitoite.Release.Refinement.Surface.Check.and_step
#print axioms Benitoite.Release.Refinement.Surface.CheckOpen.and_step

set_option maxHeartbeats 8000000 in
run_cmd do
  let env ← Lean.getEnv
  let modules : List Lean.Name := [
    `Benitoite,
    `Benitoite.Release.Refinement.Surface.Rules,
    `Benitoite.Release.Refinement.Surface.OpenSurface,
    `Benitoite.Release.Refinement.Surface.Property1,
    `Benitoite.Release.Refinement.Surface.Property1Control,
    `Benitoite.Release.Refinement.Surface.OpenSurfaceBasicExpr,
    `Benitoite.Release.Refinement.Surface.OpenSurfaceProperty1,
    `Benitoite.Release.Refinement.Surface.ScopedProof,
    `Benitoite.Release.Refinement.Surface.OpenSurfaceScoped,
    `Benitoite.Release.Refinement.Surface.CheckNoRangeClauses,
    `Benitoite.Release.Refinement.Surface.CheckOpen,
    `Benitoite.Release.Refinement.Surface.CheckExprControlSound,
    `Benitoite.Release.Refinement.Surface.CheckOpenExprControlSound,
    `Benitoite.Release.Refinement.Surface.CheckInferRequests,
    `Benitoite.Release.Refinement.Surface.CheckInfer,
    `Benitoite.Release.Refinement.Surface.CheckOpenInfer,
    `Benitoite.Release.Refinement.Surface.AndConditionEntryExamples,
    `Benitoite.Release.Refinement.SurfaceCheckedMainExamples]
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
