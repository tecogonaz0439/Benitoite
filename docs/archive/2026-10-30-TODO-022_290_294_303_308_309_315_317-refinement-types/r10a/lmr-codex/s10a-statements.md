# 段10aの定義・言明の旧と新

基準: `6ffb5751d`。七判断の適用の順と98構成子の前提・結論は保つ。完全な本体の差は [差分](s10a-definitions.patch) にある。

## HasTypeQ

旧:

```lean
inductive HasTypeQ (D : Declarations) (B : Builtins) (ks : List Scope.Domain.Kind) (opPrim : OpPrim) (Q : NoFailCtx) :
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → Position → Expr → Ty → Eff → Prop
```

新:

```lean
inductive HasTypeQ (D : Declarations) (B : Builtins) :
      (ks : List Scope.Domain.Kind) → (opPrim : OpPrim) → (Q : NoFailCtx) →
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → Position → Expr → Ty → Eff → Prop
```

再構成の系の旧: 同名の宣言なし。新（暗黙の引数はLeanが推論する型を使う）:

```lean
theorem HasTypeQ.rebuild {D B ks opPrim Q Δ C Γ Φ R p e a ε}
    (h : HasTypeQ D B ks opPrim Q Δ C Γ Φ R p e a ε) : HasTypeQ D B ks opPrim Q Δ C Γ Φ R p e a ε
```

## HasTypesQ

旧:

```lean
inductive HasTypesQ (D : Declarations) (B : Builtins) (ks : List Scope.Domain.Kind) (opPrim : OpPrim) (Q : NoFailCtx) :
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → Exprs → List Ty → Eff → Prop
```

新:

```lean
inductive HasTypesQ (D : Declarations) (B : Builtins) :
      (ks : List Scope.Domain.Kind) → (opPrim : OpPrim) → (Q : NoFailCtx) →
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → Exprs → List Ty → Eff → Prop
```

再構成の系の旧: 同名の宣言なし。新（暗黙の引数はLeanが推論する型を使う）:

```lean
theorem HasTypesQ.rebuild {D B ks opPrim Q Δ C Γ Φ R es as ε}
    (h : HasTypesQ D B ks opPrim Q Δ C Γ Φ R es as ε) : HasTypesQ D B ks opPrim Q Δ C Γ Φ R es as ε
```

## HasEachQ

旧:

```lean
inductive HasEachQ (D : Declarations) (B : Builtins) (ks : List Scope.Domain.Kind) (opPrim : OpPrim) (Q : NoFailCtx) :
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → Exprs → Ty → Eff → Prop
```

新:

```lean
inductive HasEachQ (D : Declarations) (B : Builtins) :
      (ks : List Scope.Domain.Kind) → (opPrim : OpPrim) → (Q : NoFailCtx) →
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → Exprs → Ty → Eff → Prop
```

再構成の系の旧: 同名の宣言なし。新（暗黙の引数はLeanが推論する型を使う）:

```lean
theorem HasEachQ.rebuild {D B ks opPrim Q Δ C Γ Φ R es a ε}
    (h : HasEachQ D B ks opPrim Q Δ C Γ Φ R es a ε) : HasEachQ D B ks opPrim Q Δ C Γ Φ R es a ε
```

## HasFixedQ

旧:

```lean
inductive HasFixedQ (D : Declarations) (B : Builtins) (ks : List Scope.Domain.Kind) (opPrim : OpPrim) (Q : NoFailCtx) :
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → HoleArgs → List Ty → Eff → Prop
```

新:

```lean
inductive HasFixedQ (D : Declarations) (B : Builtins) :
      (ks : List Scope.Domain.Kind) → (opPrim : OpPrim) → (Q : NoFailCtx) →
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → HoleArgs → List Ty → Eff → Prop
```

再構成の系の旧: 同名の宣言なし。新（暗黙の引数はLeanが推論する型を使う）:

```lean
theorem HasFixedQ.rebuild {D B ks opPrim Q Δ C Γ Φ R args as ε}
    (h : HasFixedQ D B ks opPrim Q Δ C Γ Φ R args as ε) : HasFixedQ D B ks opPrim Q Δ C Γ Φ R args as ε
```

## HasArmsQ

旧:

```lean
inductive HasArmsQ (D : Declarations) (B : Builtins) (ks : List Scope.Domain.Kind) (opPrim : OpPrim) (Q : NoFailCtx) :
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → Position → Arms → Ty → Ty → Eff → Prop
```

新:

```lean
inductive HasArmsQ (D : Declarations) (B : Builtins) :
      (ks : List Scope.Domain.Kind) → (opPrim : OpPrim) → (Q : NoFailCtx) →
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → Position → Arms → Ty → Ty → Eff → Prop
```

再構成の系の旧: 同名の宣言なし。新（暗黙の引数はLeanが推論する型を使う）:

```lean
theorem HasArmsQ.rebuild {D B ks opPrim Q Δ C Γ Φ R p arms a b ε}
    (h : HasArmsQ D B ks opPrim Q Δ C Γ Φ R p arms a b ε) : HasArmsQ D B ks opPrim Q Δ C Γ Φ R p arms a b ε
```

## HasClausesQ

旧:

```lean
inductive HasClausesQ (D : Declarations) (B : Builtins) (ks : List Scope.Domain.Kind) (opPrim : OpPrim) (Q : NoFailCtx) :
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → Eff → Clauses → Ty → Eff → Prop
```

新:

```lean
inductive HasClausesQ (D : Declarations) (B : Builtins) :
      (ks : List Scope.Domain.Kind) → (opPrim : OpPrim) → (Q : NoFailCtx) →
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → Eff → Clauses → Ty → Eff → Prop
```

再構成の系の旧: 同名の宣言なし。新（暗黙の引数はLeanが推論する型を使う）:

```lean
theorem HasClausesQ.rebuild {D B ks opPrim Q Δ C Γ Φ R εb cs t ε}
    (h : HasClausesQ D B ks opPrim Q Δ C Γ Φ R εb cs t ε) : HasClausesQ D B ks opPrim Q Δ C Γ Φ R εb cs t ε
```

## HasBlockQ

旧:

```lean
inductive HasBlockQ (D : Declarations) (B : Builtins) (ks : List Scope.Domain.Kind) (opPrim : OpPrim) (Q : NoFailCtx) :
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → Position → Block → Ty → Eff → Prop
```

新:

```lean
inductive HasBlockQ (D : Declarations) (B : Builtins) :
      (ks : List Scope.Domain.Kind) → (opPrim : OpPrim) → (Q : NoFailCtx) →
      BuilderCtx → TypeCtx → Ctx → List Pred → Option Ty → Position → Block → Ty → Eff → Prop
```

再構成の系の旧: 同名の宣言なし。新（暗黙の引数はLeanが推論する型を使う）:

```lean
theorem HasBlockQ.rebuild {D B ks opPrim Q Δ C Γ Φ R p body a ε}
    (h : HasBlockQ D B ks opPrim Q Δ C Γ Φ R p body a ε) : HasBlockQ D B ks opPrim Q Δ C Γ Φ R p body a ε
```

## OpenSurfaceScopedの既存の全言明

旧と新は同一である。本文だけを相互帰納子への直接の適用へ変更した。

```lean
theorem CallHeadTy.direct {D Q C Γ f t ds} (h : CallHeadTy D B ks Q C Γ f t ds) : ∃ hd, directCallee f = some hd
```

```lean
theorem HasTypesQ.length {D op Q Δ C Γ Φ R} : ∀ {es as ε}, HasTypesQ D B ks op Q Δ C Γ Φ R es as ε → es.length = as.length
```

```lean
theorem JoinTy.scoped {nr : Nat} {D Γ0 tadd k Γ' Φ' depth left rest e b} {op : OpPrim} {nt ne : Nat} (h : JoinTy D B ks C Γ0 tadd k Γ' Φ' depth left rest e) (hop : op (.binary .add) (.base .string) = some (b, [])) : ∀ {n m : Nat}, left.SourceScoped nr nt ne m → scopedValues nr nt ne n rest → n + depth = m → (joinStringFrom op depth left rest).SourceScoped nr nt ne m
```

```lean
theorem JoinPartsTy.scoped {nr : Nat} {D Γ0 op k Γ' Φ' acc e} {nt ne m : Nat} (h : JoinPartsTy D B ks Q C Γ0 op k Γ' Φ' acc e) (hacc : scopedValues nr nt ne m acc) : (joinStringParts op acc).SourceScoped nr nt ne m
```

```lean
theorem InterpTy.scoped {nr : Nat} {D Γ0 op k Γ' Φ' ps vs fs acc e} {nt ne nv : Nat} (h : InterpTy D B ks Q C Γ0 op k Γ' Φ' ps vs fs acc e) : fs.Scoped nt ne nv (nr := nr) → scopedValues nr nt ne (nv + k) vs → scopedValues nr nt ne (nv + k) acc → (interpolate op ps vs ((directHeads fs).map (CallHead.rename (· + k))) acc).SourceScoped nr nt ne (nv + k)
```

```lean
theorem HasTypeQ.scoped {nr : Nat} {D op Q Δ C Γ Φ R p e a ε ne} (h : HasTypeQ D B ks op Q Δ C Γ Φ R p e a ε) (hs : e.Scoped C.length ne Γ.length (nr := nr)) : (desugarExpr op p e).SourceScoped nr C.length ne Γ.length
```

```lean
theorem HasBlockQ.scoped {nr : Nat} {D op Q Δ C Γ Φ R p body a ε ne} (h : HasBlockQ D B ks op Q Δ C Γ Φ R p body a ε) (hs : body.Scoped C.length ne Γ.length (nr := nr)) : (desugarBlock op p body).SourceScoped nr C.length ne Γ.length
```

```lean
theorem HasTypesQ.scoped {nr : Nat} {D op Q Δ C Γ Φ R es as ε ne} (h : HasTypesQ D B ks op Q Δ C Γ Φ R es as ε) (hs : es.Scoped C.length ne Γ.length (nr := nr)) : ∀ m ∈ desugarExprs op es, m.SourceScoped nr C.length ne Γ.length
```

```lean
theorem HasFixedQ.scoped {nr : Nat} {D op Q Δ C Γ Φ R args as ε ne} (h : HasFixedQ D B ks op Q Δ C Γ Φ R args as ε) (hs : args.Scoped C.length ne Γ.length (nr := nr)) : ∀ m ∈ fixedComps op args, m.SourceScoped nr C.length ne Γ.length
```

```lean
theorem HasArmsQ.scoped {nr : Nat} {D op Q Δ C Γ Φ R p arms a b ε ne} (h : HasArmsQ D B ks op Q Δ C Γ Φ R p arms a b ε) (hs : arms.Scoped C.length ne Γ.length (nr := nr)) : scopedArms nr C.length ne Γ.length (desugarArms op p arms)
```

```lean
theorem HasClausesQ.scoped {nr : Nat} {D op Q Δ C Γ Φ R εb cs t ε ne} (h : HasClausesQ D B ks op Q Δ C Γ Φ R εb cs t ε) (hs : cs.Scoped C.length ne Γ.length (nr := nr)) : scopedClauses nr C.length ne Γ.length (desugarClauses op cs)
```

```lean
theorem BodyTy.scoped {nr : Nat} {D op Q C Γ Φ t body ne} (h : BodyTy D B ks op Q C Γ Φ t body) (hs : body.Scoped C.length ne (Γ.length + telBinders t) (nr := nr)) : (desugarBlock op .tail body).SourceScoped nr C.length ne (Γ.length + telBinders t)
```
