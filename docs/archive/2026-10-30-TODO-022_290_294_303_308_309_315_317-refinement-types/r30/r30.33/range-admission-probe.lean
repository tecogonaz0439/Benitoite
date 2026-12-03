import Benitoite.Release.Refinement.Surface.CheckOpenArgumentLeaves

/- 交換入口の custom と、標準表の許容の差を局所的に確かめる。
   受理規則を差し替えず、既存の定義をそのまま簡約する。 -/
open Benitoite.Release.Refinement
open Benitoite.Release.Refinement.Surface

example (B : Builtins) (admits : CheckArguments.RangeAdmitsDec)
    (b : Benitoite.Release.PrimName) (s : PrimSig) :
    CheckOpenArguments.ranges (.custom B) admits b s [.rvar 0] = false := rfl

example : CheckOpenArguments.standardRanges "Scope.checkPathInAt" [.rvar 0] = true := by
  decide

#eval closedRanges [.rvar 0]
