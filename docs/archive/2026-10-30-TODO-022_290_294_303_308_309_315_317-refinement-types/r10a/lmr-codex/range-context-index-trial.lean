import Benitoite.Release.Refinement.Surface.OpenSurfaceValues

namespace LMRPlanTrial

-- 本番の規則ではなく、相互判断の先頭の引数を保ったまま、
-- 範囲文脈に当たる引数を再帰の途中で変える型板の試行である。
mutual
  inductive ExprTy (D B : Type) : List Nat → Nat → Nat → Nat → Prop where
    | leaf {ks op q x} : ExprTy D B ks op q x
    | block {ks op q x} : BlockTy D B ks op q x → ExprTy D B ks op q x

  inductive BlockTy (D B : Type) : List Nat → Nat → Nat → Nat → Prop where
    | expr {ks op q x} : ExprTy D B ks op q x → BlockTy D B ks op q x
    | binder {ks op q x} : BlockTy D B (0 :: ks) op q x → BlockTy D B ks op q x
end

example (D B : Type) (ks : List Nat) (op q x : Nat) : ExprTy D B ks op q x :=
  .block (.binder (.expr .leaf))

-- 実際に添字を変えた子の帰納仮定が生成されることも検査する。
theorem expr_index_induction {D B ks op q x} (h : ExprTy D B ks op q x) : True := by
  induction h using ExprTy.rec (motive_2 := fun _ _ _ _ _ => True) with
  | leaf => trivial
  | block _ ih => exact ih
  | expr _ ih => exact ih
  | binder _ ih => exact ih

-- 合成された添字のまま cases で分解できることを確認する。
theorem block_composite_cases {D B binderKs ks op q x}
    (h : BlockTy D B (binderKs ++ ks) op q x) : True := by
  cases h with
  | expr _ => trivial
  | binder _ => trivial

end LMRPlanTrial


-- OpenSurface.ValsTys.each の反転を含む証明を、ks を添字へ移した
-- 同形の判断へ移す。本番の判断と定理は変更しない。
namespace Benitoite.Release.Refinement.Surface.OpenSurface.LMRPlanTrial
noncomputable section

inductive IndexedValsTys (D : Declarations) (B : Builtins) :
    (ks : List Scope.Domain.Kind) → TypeCtx → Ctx → Nat → Ctx → List Pred →
      List Val → List Ty → Prop where
  | nil {ks C Γ0 k Γ Φ} : IndexedValsTys D B ks C Γ0 k Γ Φ [] []
  | cons {ks C Γ0 k Γ Φ v av a vs as} :
      Ty.AnnotationR D.core ks C Γ a → ArgVal D B ks C Γ0 k Γ Φ v av →
      Ty.LeQ D.core Γ Φ av a → IndexedValsTys D B ks C Γ0 k Γ Φ vs as →
      IndexedValsTys D B ks C Γ0 k Γ Φ (v :: vs) (a :: as)

-- binderKs ++ ks を分解せず、その式を判断の添字に残す。
theorem IndexedValsTys.each_composite
    {D : Declarations} {P : Refinement.Program} {B : Builtins}
    {binderKs ks : List Scope.Domain.Kind} {C Γ0 k Γ Φ vs a n Q}
    (h : IndexedValsTys D B (binderKs ++ ks) C Γ0 k Γ Φ vs (List.replicate n a))
    (hR : D.Realizes P) (hA : Builtins.ValueAssumptions P B)
    (hm : ShiftMap k 0 Γ0 Γ) (σ : Instance (binderKs ++ ks)) :
    HasTypeEachQ P B StoreTy.empty Q C (rangeCtx σ.val Γ) Φ
      (vs.map (Val.instR σ.val)) (rangeTy σ.val a) := by
  induction vs generalizing n with
  | nil => exact .nil
  | cons v vs ih =>
    cases n with
    | zero => cases h
    | succ n =>
      cases h with
      | cons ha hv hle hvs =>
        have hann := annotation (B := B) (annotation_sameTypes ha hR.types) σ
        have htype := OpenBody.Le.source (ks := binderKs ++ ks) (hle.sameTypes hR.types)
        exact .cons (.V_Sub (hv.core hR hA hm σ) (htype.at σ)
          hann.wf hann.sorted hann.declared) (ih hvs)

end
end Benitoite.Release.Refinement.Surface.OpenSurface.LMRPlanTrial
