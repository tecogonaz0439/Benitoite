import Benitoite

/-! 非空の篩と mapError・穴・パイプの実入口の局所確認（R40-L.14p）が読む公開の定義と、実入口・主な言明の公理依存を
確認する。例のモジュール `Surface/NonEmptyPipeEntryExamples.lean` の補助は非公開なので、その公理依存はモジュールの中の
`#print axioms` で出す。本単位は新しい公開の定義を足さない。 -/

#print axioms Benitoite.Release.Refinement.nonemptyType
#print axioms Benitoite.Release.Refinement.StandardModel.program
#print axioms Benitoite.Release.Refinement.StandardModel.builtins
#print axioms Benitoite.Release.Refinement.StandardModel.constructors
#print axioms Benitoite.Release.Refinement.Surface.CheckInfer.inferBlockExpected
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_ok
#print axioms Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound
#print axioms Benitoite.Release.Refinement.preservation
#print axioms Benitoite.Release.Refinement.steps_preservation
#print axioms Benitoite.Release.Refinement.progress
#print axioms Benitoite.Release.Refinement.effect_soundness
