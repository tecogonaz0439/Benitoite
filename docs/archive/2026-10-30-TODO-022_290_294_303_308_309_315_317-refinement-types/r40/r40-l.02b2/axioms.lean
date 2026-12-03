import Benitoite

/-! NonEmptyList の実入口の局所確認（R40-L.02b2）が読む公開の定義と、実入口・主な言明の公理依存を確認する。
例のモジュール `Surface/NonEmptyListEntryExamples.lean` の補助は非公開なので、その公理依存はモジュールの中の
`#print axioms` で出す。 -/
namespace NonEmptyEntryAudit
open Benitoite.Release.Refinement
open StandardModel

-- 例が呼ぶ公開名は、公開名の表の鍵で精密な本体（b029〜b032、map は b105）へ写る。
example :
    PublicNames.publicKey "NonEmptyList.fromList" = some "NonEmptyList.fromList" ∧
    PublicNames.publicKey "NonEmptyList.head" = some "NonEmptyList.head" ∧
    PublicNames.publicKey "NonEmptyList.tail" = some "NonEmptyList.tail" ∧
    PublicNames.publicKey "NonEmptyList.map" = some "%NonEmptyList.map.refined" := by decide

-- 例の (b) が読む List.append の行（p255）は精密な署名 appendSignature である。
example : Primitive.p255.name = "List.append" := rfl

end NonEmptyEntryAudit

#print axioms Benitoite.Release.Refinement.PublicNames.publicKey
#print axioms Benitoite.Release.Refinement.PublicNames.nonempty_public_keys
#print axioms Benitoite.Release.Refinement.PublicNames.nonempty_lookup
#print axioms Benitoite.Release.Refinement.PublicNames.nonempty_public_tels
#print axioms Benitoite.Release.Refinement.PublicNames.tail_lookup
#print axioms Benitoite.Release.Refinement.StandardSafe.publicFromListTel
#print axioms Benitoite.Release.Refinement.StandardSafe.publicHeadTel
#print axioms Benitoite.Release.Refinement.StandardSafe.publicTailTel
#print axioms Benitoite.Release.Refinement.StandardHeadTail.appendSignature
#print axioms Benitoite.Release.Refinement.StandardHeadTail.nonemptyPublicTel
#print axioms Benitoite.Release.Refinement.StandardModel.program
#print axioms Benitoite.Release.Refinement.StandardModel.builtins
#print axioms Benitoite.Release.Refinement.StandardModel.program_typed
#print axioms Benitoite.Release.Refinement.StandardModel.program_wellFormed
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_ok
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound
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
