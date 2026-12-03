import Benitoite.Release.Refinement.AtDeltaCore

/- 同じ動的な文字列を R=A/B で閉じ、δ の保持対象と StaticIndex を観測する。
   専用核の結果との対応は AtDelta.core_agrees が同じ payload を与える。 -/
open Benitoite.Release.Refinement
open Benitoite.Scope.Domain
private def token : PathEnv := ⟨["scripts"],["work"],["home"],none,none,none⟩
private def a : RangeExpr := .absolute (.path (.tree ["a"]))
private def b : RangeExpr := .absolute (.path (.tree ["b"]))
#guard match AtDelta.delta "Scope.checkPathInAt" [] [] [a]
    [.pathBases token,.const (.string "/**"),.const (.string "/a/x")] with
  | some (.val (.con "Result.Ok" _ [.checkedAt r (some s) (.path ["a","x"]) none])) => r == a && s == token
  | _ => false
#guard match AtDelta.delta "Scope.checkPathInAt" [] [] [b]
    [.pathBases token,.const (.string "/**"),.const (.string "/a/x")] with
  | some (.val (.con "Result.Error" _ [.atError d])) => d.failure == .staticIndex
  | _ => false
