import Benitoite.Release.Refinement.RangeCommute
open Benitoite.Release.Refinement
/-- 依存しない依存関数型は正規化で `.fn` に畳まれる（正規形でない注釈の例）。 -/
example : Ty.norm (.dependentFn (.done (.base .unit) Eff.empty)) ≠ .dependentFn (.done (.base .unit) Eff.empty) := by
  intro h
  have hf : (FnView.mk [] [] (.base .unit) Eff.empty.norm (by simp [NamesWF])).toTel =
      Tel.done (.base .unit) Eff.empty.norm := by simp [FnView.toTel, Ty.toTel]
  simp only [Ty.norm, Tel.norm] at h
  rw [← hf, Ty.foldFn_toTel] at h
  cases h
