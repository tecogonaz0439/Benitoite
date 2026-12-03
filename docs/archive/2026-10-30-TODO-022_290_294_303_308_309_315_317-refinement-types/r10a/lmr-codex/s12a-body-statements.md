# 段12a: 空の範囲文脈における本体の導出の旧・新

基準 `1c3bb83a0`。主な言明の前提・結論は変えず、有限な表層の導出を追加する。旧の閉じた導出は `BodyTy.toBodyTyR` で左側へ注入する。

## bodyTyR_nil

旧:

```lean
@[simp] theorem bodyTyR_nil {D B op Q C Γ Φ t body} :
    BodyTyR D B op Q [] C Γ Φ t body ↔ BodyTy D B op Q C Γ Φ t body
```

新:

```lean
@[simp] theorem bodyTyR_nil {D B op Q C Γ Φ t body} :
    BodyTyR D B op Q [] C Γ Φ t body ↔
      BodyTy D B op Q C Γ Φ t body ∨ OpenSurface.BodyTy D B [] op Q C Γ Φ t body
```

## ImplDecl.wellTyped_no_ranges

旧:

```lean
theorem ImplDecl.wellTyped_no_ranges {D B op id views}
    (hkr : ∀ cd, D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = []) :
    ImplDecl.WellTyped D B op id views ↔
  ∃ cd, D.classes id.cls = some cd ∧
    (∀ m, (id.methods m).isSome = (cd.methods m).isSome) ∧
    (∀ s, (id.supers s).isSome = decide (s ∈ cd.supers)) ∧
    Ty.HasKind D.core (TypeCtx.kinds (TypeCtx.values id.tparams)) id.target cd.argumentKind ∧
    TypeAnnotations D.core (TypeCtx.values id.tparams) [] id.dictTys ∧
    (∀ m ms, cd.methods m = some ms → ∃ body, id.methods m = some body ∧
      NamesWF ms.names ms.params ∧
      BodyTy (D.withView (views m)) B op (QTel ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body) ∧
    (∀ s ∈ cd.supers, ∃ u, id.supers s = some u ∧
      DictEv.HasType D B (TypeCtx.values id.tparams) (bindParams [] id.dictTys) u (.dict s id.target))
```

新:

```lean
theorem ImplDecl.wellTyped_no_ranges {D B op id views}
    (hkr : ∀ cd, D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = []) :
    ImplDecl.WellTyped D B op id views ↔
  ∃ cd, D.classes id.cls = some cd ∧
    (∀ m, (id.methods m).isSome = (cd.methods m).isSome) ∧
    (∀ s, (id.supers s).isSome = decide (s ∈ cd.supers)) ∧
    Ty.HasKind D.core (TypeCtx.kinds (TypeCtx.values id.tparams)) id.target cd.argumentKind ∧
    TypeAnnotations D.core (TypeCtx.values id.tparams) [] id.dictTys ∧
    (∀ m ms, cd.methods m = some ms → ∃ body, id.methods m = some body ∧
      NamesWF ms.names ms.params ∧
      (BodyTy (D.withView (views m)) B op (QTel ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body ∨
      OpenSurface.BodyTy (D.withView (views m)) B [] op (QTel ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body)) ∧
    (∀ s ∈ cd.supers, ∃ u, id.supers s = some u ∧
      DictEv.HasType D B (TypeCtx.values id.tparams) (bindParams [] id.dictTys) u (.dict s id.target))
```

## Def.wellTyped_no_ranges

旧:

```lean
theorem Def.wellTyped_no_ranges {D op d} (hr : d.rangeParams = []) :
    Def.WellTyped D B op d ↔ NamesWF d.coreNames d.coreParams ∧
      Ty.HasKind D.core (TypeCtx.kinds d.tparams) (.dependentFn d.toFunDecl.tel) .value ∧
      Ty.Annotation D.core d.tparams [] (.dependentFn d.toFunDecl.tel) ∧
      BodyTy D B op (QTel d.toFunDecl.tel) d.tparams [] [] d.toFunDecl.tel d.body
```

新:

```lean
theorem Def.wellTyped_no_ranges {D op d} (hr : d.rangeParams = []) :
    Def.WellTyped D B op d ↔ NamesWF d.coreNames d.coreParams ∧
      Ty.HasKind D.core (TypeCtx.kinds d.tparams) (.dependentFn d.toFunDecl.tel) .value ∧
      Ty.Annotation D.core d.tparams [] (.dependentFn d.toFunDecl.tel) ∧
      (BodyTy D B op (QTel d.toFunDecl.tel) d.tparams [] [] d.toFunDecl.tel d.body ∨
        OpenSurface.BodyTy D B [] op (QTel d.toFunDecl.tel) d.tparams [] [] d.toFunDecl.tel d.body)
```

## BodyTy.toBodyTyR

旧: 同名の言明なし。

新:

```lean
theorem BodyTy.toBodyTyR {D B op Q C Γ Φ t body}
    (h : BodyTy D B op Q C Γ Φ t body) : BodyTyR D B op Q [] C Γ Φ t body
```

## BodyTyR.of_open

旧: 同名の言明なし。

新:

```lean
theorem BodyTyR.of_open {D B op Q ks C Γ Φ t body}
    (h : OpenSurface.BodyTy D B ks op Q C Γ Φ t body) : BodyTyR D B op Q ks C Γ Φ t body
```

## 本体の判断の定義

旧:

```lean
def BodyTyR (D : Declarations) (B : Builtins) (op : OpPrim) (Q : NoFailCtx)
    (ks : List Scope.Domain.Kind) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (t : Tel) (body : Block) : Prop :=
  if ks = [] then BodyTy D B op Q C Γ Φ t body else OpenSurface.BodyTy D B ks op Q C Γ Φ t body
```

新:

```lean
def BodyTyR (D : Declarations) (B : Builtins) (op : OpPrim) (Q : NoFailCtx)
    (ks : List Scope.Domain.Kind) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (t : Tel) (body : Block) : Prop :=
  if ks = [] then
    BodyTy D B op Q C Γ Φ t body ∨ OpenSurface.BodyTy D B [] op Q C Γ Φ t body
  else OpenSurface.BodyTy D B ks op Q C Γ Φ t body
```

