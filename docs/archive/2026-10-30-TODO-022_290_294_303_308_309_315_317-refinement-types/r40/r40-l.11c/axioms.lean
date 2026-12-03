import Benitoite

/-! 交換の復号・準備・実入口の定義と、既存の主な定理の公理依存を確認する。
新しい例の補助は非公開であり、型付けや応答の信頼条件を追加しない。 -/

#print axioms Benitoite.Exchange.decodeTy
#print axioms Benitoite.Exchange.encodeTy
#print axioms Benitoite.Exchange.Ty.toRelease
#print axioms Benitoite.Exchange.fromTy
#print axioms Benitoite.Release.Refinement.termEq
#print axioms Benitoite.Release.Refinement.predEq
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

#print axioms Benitoite.Exchange.CheckInput.FunEntry.convert
#print axioms Benitoite.Exchange.CheckInput.prepare
#print axioms Benitoite.Exchange.CheckInput.prepare_sound
#print axioms Benitoite.Exchange.CheckInput.prepare_entry
#print axioms Benitoite.Exchange.CheckInput.prepare_agrees
#print axioms Benitoite.Exchange.BuiltinAgreement.standardCheck
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted


-- 元の値の抽出・層の移送・候補の選択の定義。
#print axioms Benitoite.Release.Refinement.Surface.Expr.valueOf?
#print axioms Benitoite.Release.Refinement.Surface.callValues?
#print axioms Benitoite.Release.Refinement.bindingRelationEnabled
#print axioms Benitoite.Release.Refinement.ValueSlot.predFree
#print axioms Benitoite.Release.Refinement.ValueSlot.retainableAt
#print axioms Benitoite.Release.Refinement.Surface.CheckValueBinding.bindingAt?
#print axioms Benitoite.Release.Refinement.Surface.CheckOuterValues.Slot.retainable
#print axioms Benitoite.Release.Refinement.Surface.CheckOuterValues.retainableLayer
#print axioms Benitoite.Release.Refinement.Surface.CheckOuterValues.slots
#print axioms Benitoite.Release.Refinement.Surface.CheckOuterValues.valueSlotsFree
#print axioms Benitoite.Release.Refinement.Surface.CheckOuterValues.closeLayers
#print axioms Benitoite.Release.Refinement.Surface.CheckOuterValues.eligible
#print axioms Benitoite.Release.Refinement.Surface.CheckOuterValues.outerValues?
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.bindValue
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.coerceExpr
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.inferExpr
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.inferBlockExpected
#print axioms Benitoite.Release.Refinement.Surface.desugar_typed

#print axioms Benitoite.Exchange.makeOpPrim
#print axioms Benitoite.Exchange.CanonicalNames.primitiveName
