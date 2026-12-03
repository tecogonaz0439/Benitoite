import Benitoite.Release.Refinement.ProofContract

/-! R50-L.01 の固定葉と、係数の結果だけを変えた対照。 -/
namespace R50L01
open Benitoite.Release.Refinement

def premises : List Pred :=
  [.le (.integer (-9223372036854775808)) (.var 0),
   .le (.var 0) (.integer 9223372036854775807),
   .lt (.integer 0) (.var 0)]

def goal : Pred := .le (.integer 0) (.var 0)

def certificate (bound : Int) : Certificate :=
  .refute ((Refutation.derive (.combine [(2, 1), (3, 1)] ⟨[0, 0, 0, 0], bound⟩)
    (.closeLinear 4)).consume.consume.consume.consume.consume.consume.consume)

def replay (bound : Int) : Bool :=
  (replayProof (Pred.ofConjuncts premises) goal (certificate bound)).isProved

end R50L01
