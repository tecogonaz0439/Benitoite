import Benitoite
import Lean

/-! R40-L.16b の A-L。主な定理と実入口の健全性、足した番号の補題を表示し、変更したモジュール（集約の `Benitoite`、
証明書の候補・推論器と直した例のモジュール）の全宣言（非公開の補助を含む）を同じ許容集合で監査する。 -/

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
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.factIndex
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.factIndex_ne_zero
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.factIndex_injective
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.factIndex_true_ne_false
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.foldl_length_le_succ

set_option maxHeartbeats 8000000 in
run_cmd do
  let env ← Lean.getEnv
  let modules : List Lean.Name := [
    `Benitoite,
    `Benitoite.Release.Refinement.Surface.CheckInferCertificates,
    `Benitoite.Release.Refinement.Surface.CheckInfer,
    `Benitoite.Release.Refinement.Surface.CheckOpenInfer,
    `Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples]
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
