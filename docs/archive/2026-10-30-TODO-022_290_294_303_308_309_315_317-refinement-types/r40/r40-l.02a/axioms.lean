import Benitoite

/-! 公開の NonEmptyList.tail について、実際の宣言表の依存列と公理依存を確認する。 -/
namespace NonEmptyTailAudit
open Benitoite.Release.Refinement
open StandardModel InternalContracts

-- 合成表の公開名 NonEmptyList.tail（b032）の依存列は、公開の引数名 value の精密な依存列である。
example (externals : List (ExternalKey × ExternalDecl)) :
    ((program externals).defs "NonEmptyList.tail").map Def.tel =
      some StandardSafe.publicTailTel := rfl

-- その依存列は、名前の欄を除き InternalContracts.safeTail と同じ入力・結果・効果を持つ。
example :
    StandardSafe.publicTailTel.inputs = (safeTail (.tvar 0)).inputs ∧
    StandardSafe.publicTailTel.result = (safeTail (.tvar 0)).result ∧
    StandardSafe.publicTailTel.effect = (safeTail (.tvar 0)).effect := ⟨rfl, rfl, rfl⟩

-- 公開名の表の tail の二行は、b032 の鍵へ写る。
example : (PublicNames.safeEntries.filter (·.composed = some "NonEmptyList.tail")).map
    PublicNames.SafeEntry.row = ["safeTail","NonEmptyList.tail"] := by decide

end NonEmptyTailAudit

#print axioms Benitoite.Release.Refinement.StandardSafe.publicTailTel
#print axioms Benitoite.Release.Refinement.StandardSafe.publicTailTel_contract
#print axioms Benitoite.Release.Refinement.StandardSafe.publicTailBody
#print axioms Benitoite.Release.Refinement.StandardSafe.publicTailRow
#print axioms Benitoite.Release.Refinement.StandardModelPreciseList.public_tail_typed
#print axioms Benitoite.Release.Refinement.StandardModel.nonempty_tail_typed_of
#print axioms Benitoite.Release.Refinement.StandardModel.publicTail_scoped
#print axioms Benitoite.Release.Refinement.StandardModel.Body.original
#print axioms Benitoite.Release.Refinement.StandardModel.Body.definition
#print axioms Benitoite.Release.Refinement.StandardModel.body_lookup
#print axioms Benitoite.Release.Refinement.StandardModel.body_typed_of
#print axioms Benitoite.Release.Refinement.StandardModel.body_scoped
#print axioms Benitoite.Release.Refinement.PublicNames.safeEntries_rows
#print axioms Benitoite.Release.Refinement.PublicNames.safeEntries_origins
#print axioms Benitoite.Release.Refinement.PublicNames.safeEntries_public_names
#print axioms Benitoite.Release.Refinement.PublicNames.unified_same_tel
#print axioms Benitoite.Release.Refinement.PublicNames.collision_refined
#print axioms Benitoite.Release.Refinement.PublicNames.composed_lookup
#print axioms Benitoite.Release.Refinement.PublicNames.composed_all
#print axioms Benitoite.Release.Refinement.PublicNames.tail_lookup
#print axioms Benitoite.Release.Refinement.PublicNames.tailEntries_lookup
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
