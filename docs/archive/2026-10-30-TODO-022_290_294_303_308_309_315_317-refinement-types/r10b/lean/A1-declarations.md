# 段A1の追加定義・補題の言明

開始版 `7917665f8dfb15ecde8c17570a1058f1636bacdb` には以下の名前は存在しない。旧から新への差は全て新規追加である。privateの補助はその公開の読者の依存公理として監査する。例の匿名言明はValueBindingExamples.leanを既定buildで検査する。

## ValueBindingRelation.lean

```lean
def bindingRelationEnabled (s : «Sort») (cs : List ConName) : Bool
```

```lean
def valueBindingRelation? (a : Ty) (cs : List ConName) (x y : Term) : Option Pred
```

```lean
def valueBindingType (a : Ty) (cs : List ConName) (u : Term) : Ty
```

```lean
theorem observeAs_hasSort (η : ObservationEnvModel) (s : «Sort») (t : Term) :
    (observeAs η s t).sort = s
```

```lean
theorem predicateIff_self_interpret (p : Pred) (η : ObservationEnvModel) :
    (predicateIff p p).interpret η = true
```

```lean
private theorem ieee_binding_refl (f e bits : Nat) :
    ieeeCompare f e bits bits .eq || ieeeNaN f e bits = true
```

```lean
theorem floatFieldRelation_refl_interpret (w : FloatWidth) (u : Term)
    (η : ObservationEnvModel) : (floatFieldRelation w u u).interpret η = true
```

```lean
theorem constructorFieldRelation_refl_interpret (cs : List ConName) (u : Term)
    (η : ObservationEnvModel) : (constructorFieldRelation cs u u).interpret η = true
```

```lean
theorem fieldRelation_refl_interpret (s : «Sort») (cs : List ConName) (u : Term)
    (η : ObservationEnvModel) : (fieldRelation s cs none u u).interpret η = true
```

```lean
theorem valueBindingRelation_refl_sound_at (s : «Sort») (cs : List ConName)
    (u : Term) (ν : ObservationEnv) (η : ObservationEnvModel) :
    (predBind ν (fieldRelation s cs none u u)).interpret η = true
```

```lean
theorem valueBindingType_core (a : Ty) (cs : List ConName) (u : Term) :
    (valueBindingType a cs u).core = a.core
```

```lean
theorem fieldRelation_open_binding (s : «Sort») (cs : List ConName) (u : Term) :
    (fieldRelation s cs none (.var 0) (termBind (fun i => some (.var (i+1))) u)).open u =
      fieldRelation s cs none u u
```

```lean
theorem valueBindingType_sort (a : Ty) (cs : List ConName) (u : Term) :
    (valueBindingType a cs u).sort? = a.sort?
```

## ValueTermSubstitution.lean

```lean
def valueTermsEnv (σ : Nat → Term) : ObservationEnv
```

```lean
def upValueTerms (σ : Nat → Term) : Nat → Term
  | 0 => .var 0
  | i+1 => termBind (fun j => some (.var (j+1))) (σ i)

@[simp] theorem upValueTerms_env (σ : Nat → Term) :
    valueTermsEnv (upValueTerms σ) = upValues (valueTermsEnv σ)
```

```lean
@[simp] theorem upValueTerms_env (σ : Nat → Term) :
    valueTermsEnv (upValueTerms σ) = upValues (valueTermsEnv σ)
```

```lean
theorem termBind?_valueTerms (σ : Nat → Term) (t : Term) :
    termBind? (valueTermsEnv σ) t = some (termBind (valueTermsEnv σ) t)
```

```lean
def Ty.substValueTerms (a : Ty) (σ : Nat → Term) : Ty
```

```lean
def Tel.substValueTerms (t : Tel) (σ : Nat → Term) : Tel
```

```lean
def Eff.substValueTerms (e : Eff) (σ : Nat → Term) : Eff
```

```lean
@[simp] theorem Ty.substValueTerms_id (a : Ty) : a.substValueTerms Term.var = a
```

```lean
@[simp] theorem Tel.substValueTerms_id (t : Tel) : t.substValueTerms Term.var = t
```

```lean
@[simp] theorem Eff.substValueTerms_id (e : Eff) : e.substValueTerms Term.var = e
```

```lean
private theorem valueTermsEnv_comp (σ τ : Nat → Term) :
    (fun i => (valueTermsEnv σ i).bind (termBind? (valueTermsEnv τ))) =
      valueTermsEnv (fun i => termBind (valueTermsEnv τ) (σ i))
```

```lean
theorem Ty.substValueTerms_comp (a : Ty) (σ τ : Nat → Term) :
    (a.substValueTerms σ).substValueTerms τ =
      a.substValueTerms (fun i => termBind (valueTermsEnv τ) (σ i))
```

```lean
theorem Tel.substValueTerms_comp (t : Tel) (σ τ : Nat → Term) :
    (t.substValueTerms σ).substValueTerms τ =
      t.substValueTerms (fun i => termBind (valueTermsEnv τ) (σ i))
```

```lean
theorem Eff.substValueTerms_comp (e : Eff) (σ τ : Nat → Term) :
    (e.substValueTerms σ).substValueTerms τ =
      e.substValueTerms (fun i => termBind (valueTermsEnv τ) (σ i))
```

```lean
theorem Ty.substValueTerms_refined (a : Ty) (p : Pred) (σ : Nat → Term) :
    (Ty.refined a p).substValueTerms σ =
      .refined (a.substValueTerms σ) (predBind (valueTermsEnv (upValueTerms σ)) p)
```

```lean
theorem Tel.substValueTerms_param (n : String) (a : Ty) (t : Tel) (σ : Nat → Term) :
    (Tel.param n a t).substValueTerms σ =
      .param n (a.substValueTerms σ) (t.substValueTerms (upValueTerms σ))
```

```lean
theorem Ty.substValueTerms_shift (a : Ty) (k c : Nat) :
    a.substValueTerms (fun i => .var (shiftIndex k c i)) = a.shiftV k c
```

```lean
theorem Eff.substValueTerms_shift (e : Eff) (k c : Nat) :
    e.substValueTerms (fun i => .var (shiftIndex k c i)) = Eff.shiftV k c e
```

```lean
theorem Tel.substValueTerms_shift (t : Tel) (k c : Nat) :
    t.substValueTerms (fun i => .var (shiftIndex k c i)) = Tel.shiftV k c t
```

```lean
theorem Ty.substValueTerms_up_shift (a : Ty) (σ : Nat → Term) :
    (a.shiftV 1 0).substValueTerms (upValueTerms σ) = (a.substValueTerms σ).shiftV 1 0
```

```lean
theorem Eff.substValueTerms_up_shift (e : Eff) (σ : Nat → Term) :
    (Eff.shiftV 1 0 e).substValueTerms (upValueTerms σ) = Eff.shiftV 1 0 (e.substValueTerms σ)
```

## Surface/CheckValueBinding.lean

```lean
def bindingReflLeaf (s : «Sort») (cs : List ConName) (u : Term) : PreparedLeaf
```

```lean
def bindingReflCertificate (s : «Sort») (cs : List ConName) (u : Term) : Certificate
```

```lean
theorem bindingReflCertificate_check (s : «Sort») (cs : List ConName) (u : Term)
    (Φ : List Pred) :
    (bindingReflCertificate s cs u).check Φ (fieldRelation s cs none u u) = true
```

```lean
theorem bindingReflCertificate_open_check (s : «Sort») (cs : List ConName) (u : Term)
    (Φ : List Pred) :
    (bindingReflCertificate s cs u).check Φ
      ((fieldRelation s cs none (.var 0)
        (termBind (fun i => some (.var (i+1))) u)).open u) = true
```

```lean
theorem bindingReflCertificate_entails (s : «Sort») (cs : List ConName) (u : Term)
    (Φ : List Pred) : Entails Φ (fieldRelation s cs none u u)
```

```lean
def bindingReflLogicCertificate (s : «Sort») (cs : List ConName) (u : Term)
    (actions : List StepAccounting.Action) : LogicCertificate
```

```lean
def bindingNormCertificate (a : Ty) (p : Pred) : LeCertificate
```

```lean
theorem bindingNormCertificate_check (atoms : List Atom) (P : Refinement.Program)
    (Γ : Ctx) (Φ : List Pred) (limit : Nat) (a : Ty) (p : Pred)
    (ha : a.Support (· ∈ atoms)) :
    (bindingNormCertificate a p).check atoms P Γ Φ limit = true
```

```lean
def bindingValueGuide? (a : Ty) (cs : List ConName) (u : Term) (effect : Eff)
    (child : Check.Guide) (actions : List StepAccounting.Action) : Option Check.Guide
```

```lean
theorem bindingRelation_sorted {Γ : Ctx} {s : «Sort»} {cs : List ConName} {x y : Term}
    (hx : x.HasSort Γ s) (hy : y.HasSort Γ s) :
    (fieldRelation s cs none x y).Sorted Γ none
```

```lean
theorem bindingRelation_wf {Γ : Ctx} {s : «Sort»} {cs : List ConName} {x y : Term}
    (hx : x.HasSort Γ s) (hy : y.HasSort Γ s) :
    (fieldRelation s cs none x y).WF Γ.length
```

```lean
theorem bindingRelation_declared {P : Refinement.Program} {C : TypeCtx} {Γ : Ctx}
    (s : «Sort») (cs : List ConName) (x y : Term)
    (hx : x.Declared P C Γ) (hy : y.Declared P C Γ)
    (constructors : ∀ c ∈ cs, (Pred.constructorIs x c).Declared P C Γ none ∧
      (Pred.constructorIs y c).Declared P C Γ none) :
    (fieldRelation s cs none x y).Declared P C Γ none
```

## Surface/ValueBindingExamples.lean

```lean
private def sorts : List «Sort»
```

```lean
private def positive : Pred
```

```lean
private def intTy : Ty
```

```lean
private def intRel : Pred
```

```lean
private def builtins : Builtins
```

```lean
private def input : Check.Input
```

```lean
private def checkedLocal (a : Ty) (claimed : Term
```

```lean
theorem checked_integer : checkedLocal intTy = true
```

```lean
theorem checked_float64 : checkedLocal (.base .float) = true
```

```lean
theorem checked_float32 : checkedLocal (.base .float32) = true
```

```lean
theorem checked_data : checkedLocal (.data "Choice" []) (.var 0) ["Left", "Right"] = true
```

```lean
theorem reject_claimed_integer : checkedLocal intTy (.integer 5) = false
```

```lean
theorem reject_claimed_float64 : checkedLocal (.base .float) (.float64 0) = false
```

## 既存の登録と証明

| 定義・証明 | 旧 | 新 |
|---|---|---|
| BuiltinLemma | 14構成子 | 旧構成子を保ちvalueBindingRefl sort constructorsを一つ追加 |
| BuiltinSchema.candidates | 旧14種類の有限節 | 一項uからfieldRelation s cs none u uの一候補を追加 |
| BuiltinSchema.candidates_sound_at | pが候補なら全ν・ηでpredBind ν pの解釈が真 | 言明は同一。新節の反射性を証明する枝を追加 |
| CheckPropositional.candidate | 既存の命題論理の探索と独立再検査 | 変更なし。Rの変換は既存のLeCertificate.convertを使う |
| 主な十言明・宣言的判断・信頼条件 | 開始版の定義・言明 | ファイル全体を同一に保つ。audit-signatures.pyで変更範囲も検査する |
