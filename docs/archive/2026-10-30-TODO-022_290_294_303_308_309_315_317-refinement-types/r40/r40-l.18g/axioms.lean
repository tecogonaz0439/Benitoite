import Benitoite

/-! R40-L.18g は新しい公開の定義・補題を加えず、例のモジュール `Surface/PredicateBranchEntryExamples.lean` と
`Surface/DependentValueMergeEntryExamples.lean` に非公開の入力・証明書の探索・#guard だけを加えた。例が使う実入口・
準備の段・判定の内部行・証明書の検査器と、その健全性の定理の公理依存を確認する。 -/

#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound
#print axioms Benitoite.Release.Refinement.Surface.CheckTables.checkProgram
#print axioms Benitoite.Release.Refinement.Surface.CheckPreparation.prepare
#print axioms Benitoite.Release.Refinement.Surface.PredicateRowCollection.collectAvoid
#print axioms Benitoite.Release.Refinement.Surface.PredicateCalls.identify
#print axioms Benitoite.Release.Refinement.Surface.PredicateCalls.apiOfName
#print axioms Benitoite.Release.Refinement.Surface.PredicateRows.Entry.result
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.inferBlockExpected
#print axioms Benitoite.Release.Refinement.Certificate.check
#print axioms Benitoite.Release.Refinement.Certificate.sound_at
#print axioms Benitoite.Release.Refinement.PreparedLeaf.raw_sound_at
#print axioms Benitoite.Release.Refinement.parseAtPattern
#print axioms Benitoite.Release.Refinement.StandardModel.length_signature
#print axioms Benitoite.Release.Refinement.StandardStringOrdinaryResponse.FromCharacters.signature
