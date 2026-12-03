import Benitoite

/-! R40-L.15g は新しい公開の定義・補題を加えず、例のモジュール `Surface/SafeGetEntryExamples.lean` に非公開の
入力・証明書の探索・#guard だけを加えた。例が使う実入口・宣言表・証明書の検査器と、その健全性の定理の公理依存を確認する。 -/

#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound
#print axioms Benitoite.Release.Refinement.Surface.CheckTables.checkProgram
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.inferExpr
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.inferBlockExpected
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.logicProof
#print axioms Benitoite.Release.Refinement.Certificate.check
#print axioms Benitoite.Release.Refinement.Certificate.sound_at
#print axioms Benitoite.Release.Refinement.PreparedLeaf.raw_sound_at
#print axioms Benitoite.Release.Refinement.PublicNames.safeEntries
#print axioms Benitoite.Release.Refinement.FunctionNames.publicTarget
#print axioms Benitoite.Release.Refinement.StandardModel.length_signature
#print axioms Benitoite.Release.Refinement.StandardHeadTail.nonemptyPublicTel
