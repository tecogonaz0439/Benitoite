import Benitoite

/-! R40-L.11e は新しい公開の定義・補題を加えず、例のモジュールに非公開の入力の字面と #guard だけを加えた。
例が使う実入口・準備・証明書の検査器と、その健全性の定理の公理依存を確認する。 -/

#print axioms Benitoite.Exchange.CheckInput.prepare
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound
#print axioms Benitoite.Release.Refinement.Surface.CheckTables.checkProgram
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.logicProof
#print axioms Benitoite.Release.Refinement.Surface.CheckPropositional.candidate
#print axioms Benitoite.Release.Refinement.Surface.CheckSubtyping.LogicCertificate.result
#print axioms Benitoite.Release.Refinement.Certificate.check
#print axioms Benitoite.Release.Refinement.Certificate.sound_at
#print axioms Benitoite.Release.Refinement.CertificateKernel.refute
#print axioms Benitoite.Release.Refinement.LinearStep.sound
