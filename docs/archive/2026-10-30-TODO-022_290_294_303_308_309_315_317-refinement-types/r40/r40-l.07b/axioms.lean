import Benitoite
import Lean

/-! R40-L.07b の A-L。主な定理と実入口の健全性、足した補題の健全性を表示し、変更したモジュール（集約の
`Benitoite`、補題の表の `PreparedLeafSyntax`・`BuiltinSchema`・`BuiltinLogic`・`BuiltinLogicExamples`、例の
`ListLiteralEntryExamples`）の全宣言（非公開の補助を含む）を同じ許容集合で監査する。 -/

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
#print axioms Benitoite.Release.Refinement.Surface.HasTypeQ.E_ListRefined
#print axioms Benitoite.Release.Refinement.BuiltinSchema.listValueLength_sound_at
#print axioms Benitoite.Release.Refinement.BuiltinSchema.candidates_sound_at
#print axioms Benitoite.Release.Refinement.PreparedLeaf.raw_sound_at
#print axioms Benitoite.Release.Refinement.PreparedLeaf.raw_entails
#print axioms Benitoite.Release.Refinement.Certificate.sound_at
#print axioms Benitoite.Release.Refinement.Certificate.sound

set_option maxHeartbeats 8000000 in
run_cmd do
  let env ← Lean.getEnv
  let modules : List Lean.Name := [
    `Benitoite,
    `Benitoite.Release.Refinement.PreparedLeafSyntax,
    `Benitoite.Release.Refinement.BuiltinSchema,
    `Benitoite.Release.Refinement.BuiltinLogic,
    `Benitoite.Release.Refinement.BuiltinLogicExamples,
    `Benitoite.Release.Refinement.Surface.ListLiteralEntryExamples]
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

-- 交換の JSON での新しい構成子の形（処理系への申し送りのため表示する）。
open Benitoite.Release.Refinement in
#eval Lean.toJson (BuiltinLemma.listValueLength)
open Benitoite.Release.Refinement in
#eval Lean.toJson (⟨.eq (.measure .listLength (.listValue [some (.var 1), some (.var 0)])) (.integer 2),
  .listValueLength, [.listValue [some (.var 1), some (.var 0)]], []⟩ : PreparedLeaf)
