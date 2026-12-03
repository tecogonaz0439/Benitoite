import Benitoite.Release.Refinement.Surface.CheckInferCertificates
import Benitoite.Release.Refinement.Surface.CheckPropositional

namespace Benitoite.Release.Refinement.Surface.R10b29Probe

open CheckSubtyping

private def int : Ty := .base .integer
private def bool : Ty := .base .boolean
private def correlation : Pred :=
  .or (.and (.compare .boolean .eq (.var 0) (.boolean true)) (.lt (.integer 0) (.var 1)))
    (.and (.compare .boolean .eq (.var 0) (.boolean false)) (.not (.lt (.integer 0) (.var 1))))
private def relation : Pred := .compare .boolean .eq (.var 0) (.var 1)
private def boolCond (t : Term) (b : Bool) : Pred := .compare .boolean .eq t (.boolean b)

private def candidateAt (premise : List Pred) (goal : Pred) : Bool :=
  (CheckPropositional.candidate premise goal).isSome

-- A2L: 条件付き Bool を真で開いた事実。
#eval candidateAt [correlation, boolCond (.var 0) true]
  ((correlation.open (.boolean true)).shiftV 1 0)
-- 篩付き Bool の別名の関係 `v = b` を真で開いた事実（bool_layers の入れ子）。
#eval candidateAt [correlation, relation, boolCond (.var 0) true]
  ((relation.open (.boolean true)).shiftV 1 0)
-- 単純な `0 < x` の層を真で開いた事実。
#eval candidateAt [.lt (.integer 0) (.var 1), boolCond (.var 0) true]
  (((.lt (.integer 0) (.var 1) : Pred).open (.boolean true)).shiftV 1 0)
-- `v = false or 0 < x` を真で開いた事実。
private def orLayer : Pred := .or (.compare .boolean .eq (.var 0) (.boolean false)) (.lt (.integer 0) (.var 1))
#eval candidateAt [orLayer, boolCond (.var 0) true]
  ((orLayer.open (.boolean true)).shiftV 1 0)

end Benitoite.Release.Refinement.Surface.R10b29Probe
