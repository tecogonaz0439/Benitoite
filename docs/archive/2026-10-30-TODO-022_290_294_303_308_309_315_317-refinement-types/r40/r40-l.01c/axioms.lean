import Benitoite

/-! 実際の三つの検査関数の依存列と、既存の主な定理の公理依存を監査する。
CheckedRangeEntryExamples は、現在の拒否と判断経路の確認も含めて既定の import へ登録した。
(b)・(c) の本来の受理は未完である。
例の新しい定義の #print axioms は、そのソースの末尾で個別検査と一緒に実行する。 -/
namespace CheckedEntryAudit
open Benitoite.Release.Refinement
open StandardModel InternalContracts

-- InternalContracts.checkInteger と合成表の公開行の対応。
example (externals : List (ExternalKey × ExternalDecl)) :
    ((program externals).defs "Range.checkInteger").map Def.tel =
      some (checkInteger StandardSafe.names) := rfl

-- InternalContracts.checkLength と合成表の公開行の対応。
example (externals : List (ExternalKey × ExternalDecl)) :
    ((program externals).defs "Range.checkLength").map Def.tel =
      some (checkLength StandardSafe.names (.tvar 0)) := rfl

-- InternalContracts.checkIndex と合成表の公開行の対応。
example (externals : List (ExternalKey × ExternalDecl)) :
    ((program externals).defs "Range.checkIndex").map Def.tel =
      some (checkIndex StandardSafe.names (.tvar 0)) := rfl

end CheckedEntryAudit

#print axioms Benitoite.Release.Refinement.InternalContracts.checkInteger
#print axioms Benitoite.Release.Refinement.InternalContracts.checkInteger_wf
#print axioms Benitoite.Release.Refinement.InternalContracts.checkInteger_annotation
#print axioms Benitoite.Release.Refinement.InternalContracts.checkLength
#print axioms Benitoite.Release.Refinement.InternalContracts.checkLength_wf
#print axioms Benitoite.Release.Refinement.InternalContracts.checkLength_annotation
#print axioms Benitoite.Release.Refinement.InternalContracts.checkIndex
#print axioms Benitoite.Release.Refinement.InternalContracts.checkIndex_wf
#print axioms Benitoite.Release.Refinement.InternalContracts.checkIndex_annotation
#print axioms Benitoite.Release.Refinement.StandardModel.response_assumptions
#print axioms Benitoite.Release.Refinement.StandardModel.program_typed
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
#print axioms Benitoite.Release.Refinement.StandardSafe.Composed.checks_environment
#print axioms Benitoite.Release.Refinement.StandardSafe.Composed.checks_row_typed
#print axioms Benitoite.Release.Refinement.StandardModel.body_typed_of
#print axioms Benitoite.Release.Refinement.StandardModel.body_scoped
#print axioms Benitoite.Release.Refinement.PublicNames.check_lookup
#print axioms Benitoite.Release.Refinement.PublicNames.checkEntries_lookup
#print axioms Benitoite.Release.Refinement.PublicNames.safeEntries_rows
#print axioms Benitoite.Release.Refinement.PublicNames.collision_refined
#print axioms Benitoite.Release.Refinement.PublicNames.composed_lookup
#print axioms Benitoite.Release.Refinement.PublicNames.checkEntries
#print axioms Benitoite.Release.Refinement.StandardModel.Body.original
#print axioms Benitoite.Release.Refinement.StandardModel.Body.definition
#print axioms Benitoite.Release.Refinement.StandardModel.body_lookup
#print axioms Benitoite.Release.Refinement.StandardModel.checks_scoped
