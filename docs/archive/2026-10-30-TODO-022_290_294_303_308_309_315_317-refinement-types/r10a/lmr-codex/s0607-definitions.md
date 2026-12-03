# 段06/07の定義の差

基準: `7bd98ef9c`。変更した定義は次の2件である。

## `MethSig.Scoped`

旧:

```lean
def MethSig.Scoped (P : Program) (argumentKind : TyKind) (ms : MethSig) : Prop :=
  NamesWF ms.names ms.params ∧
    SignatureScoped P (ms.tparams ++ [⟨{}, argumentKind⟩]) ms.neffs ms.tel
```

新:

```lean
def MethSig.Scoped (P : Program) (argumentKind : TyKind) (ms : MethSig) : Prop :=
  NamesWF ms.names ms.params ∧
    SignatureScopedR P ms.rkinds (ms.tparams ++ [⟨{}, argumentKind⟩]) ms.neffs ms.tel
```

## `ImplDecl.Scoped`

旧:

```lean
def ImplDecl.Scoped (P : Program) (id : ImplDecl) : Prop :=
  (∀ p ∈ id.dictParams, p.2 < id.tparams.length) ∧
    id.target.SourceScoped 0 id.tparams.length 0 0 ∧
    Ty.Annotation P (TypeCtx.values id.tparams) [] id.target ∧
    TypeAnnotations P (TypeCtx.values id.tparams) [] id.dictTys ∧
    (∀ a ∈ id.dictTys, a.HasKind P (List.replicate id.tparams.length .value) .value) ∧
    (∀ s u, id.supers s = some u → u.SourceScoped 0 id.tparams.length 0 id.dictTys.length) ∧
    (∀ cd m ms body, P.classes id.cls = some cd → cd.methods m = some ms → id.methods m = some body →
      body.SourceScoped 0 (ms.tparams.length + id.tparams.length) ms.neffs (id.dictTys.length + ms.params.length))
```

新:

```lean
def ImplDecl.Scoped (P : Program) (id : ImplDecl) : Prop :=
  (∀ p ∈ id.dictParams, p.2 < id.tparams.length) ∧
    id.target.SourceScoped 0 id.tparams.length 0 0 ∧
    Ty.Annotation P (TypeCtx.values id.tparams) [] id.target ∧
    TypeAnnotations P (TypeCtx.values id.tparams) [] id.dictTys ∧
    (∀ a ∈ id.dictTys, a.HasKind P (List.replicate id.tparams.length .value) .value) ∧
    (∀ s u, id.supers s = some u → u.SourceScoped 0 id.tparams.length 0 id.dictTys.length) ∧
    (∀ cd m ms body, P.classes id.cls = some cd → cd.methods m = some ms → id.methods m = some body →
      body.SourceScoped ms.rkinds.length (ms.tparams.length + id.tparams.length) ms.neffs (id.dictTys.length + ms.params.length))
```

