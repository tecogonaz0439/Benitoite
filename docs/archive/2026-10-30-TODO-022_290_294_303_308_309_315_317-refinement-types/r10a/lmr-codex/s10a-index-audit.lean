import Lean
import Benitoite.Release.Refinement.Surface.OpenSurface

open Lean Elab Command

-- 実際に生成された判断と再帰子を環境から調べる。
run_cmd do
  let ns := [``Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ,
    ``Benitoite.Release.Refinement.Surface.OpenSurface.HasTypesQ,
    ``Benitoite.Release.Refinement.Surface.OpenSurface.HasEachQ,
    ``Benitoite.Release.Refinement.Surface.OpenSurface.HasFixedQ,
    ``Benitoite.Release.Refinement.Surface.OpenSurface.HasArmsQ,
    ``Benitoite.Release.Refinement.Surface.OpenSurface.HasClausesQ,
    ``Benitoite.Release.Refinement.Surface.OpenSurface.HasBlockQ]
  for ((n, count), indices) in (ns.zip [74, 2, 2, 3, 3, 3, 11]).zip [12, 11, 11, 11, 13, 12, 12] do
    let info ← getConstInfoInduct n
    unless info.numParams == 2 && info.ctors.length == count && info.numIndices == indices do
      throwError "unexpected parameters or constructors: {n}, params={info.numParams}, indices={info.numIndices}, constructors={info.ctors.length}"
    let recInfo ← getConstInfoRec (Name.str n "rec")
    unless recInfo.numParams == 2 && recInfo.numMotives == 7 do
      throwError "unexpected recursor: {n}"
    logInfo m!"{n}: params={info.numParams}, indices={info.numIndices}, constructors={info.ctors.length}, motives={recInfo.numMotives}"

namespace Benitoite.Release.Refinement.Surface.OpenSurface
-- 合成した範囲文脈のまま、実際の式と節の導出を分解できる。
example {D B innerKs ks op Q Δ C Γ Φ R p e a ε}
    (h : HasTypeQ D B (innerKs ++ ks) op Q Δ C Γ Φ R p e a ε) : True := by
  cases h <;> trivial

example {D B innerKs ks op Q Δ C Γ Φ R εb cs t ε}
    (h : HasClausesQ D B (innerKs ++ ks) op Q Δ C Γ Φ R εb cs t ε) : True := by
  cases h <;> trivial
end Benitoite.Release.Refinement.Surface.OpenSurface
