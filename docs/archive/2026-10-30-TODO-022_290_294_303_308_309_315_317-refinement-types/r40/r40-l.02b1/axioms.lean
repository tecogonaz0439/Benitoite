import Benitoite

/-! NonEmptyList の公開の五つの関数について、実際の宣言表の依存列と公開名の鍵、公理依存を確認する。 -/
namespace NonEmptyAliasAudit
open Benitoite.Release.Refinement
open StandardModel InternalContracts

-- 合成表の公開名 fromList・toList・head（b029〜b031）の依存列は、公開の引数名を保つ精密な依存列である。
example (externals : List (ExternalKey × ExternalDecl)) :
    ((program externals).defs "NonEmptyList.fromList").map Def.tel = some StandardSafe.publicFromListTel ∧
    ((program externals).defs "NonEmptyList.toList").map Def.tel = some StandardSafe.publicToListTel ∧
    ((program externals).defs "NonEmptyList.head").map Def.tel = some StandardSafe.publicHeadTel :=
  ⟨rfl, rfl, rfl⟩

-- 依存列の型は別名の展開 nonemptyType を読み、名前の欄を除き内部の契約と同じ。
example :
    StandardSafe.publicFromListTel =
      .param "values" (.list (.tvar 0)) (.done (.data StandardSafe.names.result
        [nonemptyType (.tvar 0), .data StandardSafe.names.emptyListError []]) Eff.empty) ∧
    StandardSafe.publicToListTel.inputs = (nonemptyToList (.tvar 0)).inputs ∧
    StandardSafe.publicToListTel.result = (nonemptyToList (.tvar 0)).result ∧
    StandardSafe.publicHeadTel = .param "value" (nonemptyType (.tvar 0)) (.done (.tvar 0) Eff.empty) :=
  ⟨rfl, rfl, rfl, rfl⟩

-- 公開名の表の NonEmptyList の行の鍵。tail・head の二行ずつは公開名の鍵、map は精密側の鍵へ写る。
example : (PublicNames.safeEntries.filter (fun e => decide (e.publicName ∈ ["NonEmptyList.fromList",
    "NonEmptyList.toList", "NonEmptyList.head", "NonEmptyList.tail", "NonEmptyList.map"]))).map
    (fun e => (e.row, e.composed)) =
    [("safeHead", some "NonEmptyList.head"), ("safeTail", some "NonEmptyList.tail"),
     ("NonEmptyList.fromList", some "NonEmptyList.fromList"), ("NonEmptyList.toList", some "NonEmptyList.toList"),
     ("NonEmptyList.head", some "NonEmptyList.head"), ("NonEmptyList.tail", some "NonEmptyList.tail"),
     ("NonEmptyList.map", some "%NonEmptyList.map.refined")] := by decide

end NonEmptyAliasAudit

#print axioms Benitoite.Release.Refinement.StandardSafe.publicFromListTel
#print axioms Benitoite.Release.Refinement.StandardSafe.publicToListTel
#print axioms Benitoite.Release.Refinement.StandardSafe.publicHeadTel
#print axioms Benitoite.Release.Refinement.StandardSafe.publicNonempty_contracts
#print axioms Benitoite.Release.Refinement.StandardSafe.publicFromListRow
#print axioms Benitoite.Release.Refinement.StandardSafe.publicToListRow
#print axioms Benitoite.Release.Refinement.StandardSafe.publicHeadRow
#print axioms Benitoite.Release.Refinement.StandardSafe.publicToList_row_typed
#print axioms Benitoite.Release.Refinement.StandardSafe.publicHead_row_typed
#print axioms Benitoite.Release.Refinement.StandardSafe.Composed.publicFromList_row_typed
#print axioms Benitoite.Release.Refinement.StandardModel.publicNonempty_scoped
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
#print axioms Benitoite.Release.Refinement.PublicNames.publicKey
#print axioms Benitoite.Release.Refinement.PublicNames.nonempty_public_keys
#print axioms Benitoite.Release.Refinement.PublicNames.record_rows_not_public
#print axioms Benitoite.Release.Refinement.PublicNames.nonempty_lookup
#print axioms Benitoite.Release.Refinement.PublicNames.nonempty_public_tels
#print axioms Benitoite.Release.Refinement.StandardModel.response_assumptions
#print axioms Benitoite.Release.Refinement.StandardModel.program_typed
#print axioms Benitoite.Release.Refinement.StandardModel.program_wellFormed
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
