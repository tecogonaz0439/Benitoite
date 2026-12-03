import Benitoite
import Lean

/-! R40-L.13f の A-L。主な定理と実入口の健全性、実引数の義務の位置の補題を表示し、変更したモジュール（集約の
`Benitoite`、実引数の義務の位置を移した `CheckInferCertificates`、証明書付きの受理を確かめた
`RangeProjectionEntryExamples` と `CheckedRangeEntryExamples`）の全宣言（非公開の補助を含む）を同じ許容集合で監査する。 -/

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
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.argumentObligation
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.inferValsTys
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.inferValsTel
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.argumentObligation_ne_value
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.argumentObligation_injective
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.argumentObligation_ne_child
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.argumentObligation_ne_binary

set_option maxHeartbeats 8000000 in
run_cmd do
  let env ← Lean.getEnv
  let modules : List Lean.Name := [
    `Benitoite,
    `Benitoite.Release.Refinement.Surface.CheckInferCertificates,
    `Benitoite.Release.Refinement.Surface.RangeProjectionEntryExamples,
    `Benitoite.Release.Refinement.Surface.CheckedRangeEntryExamples]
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
