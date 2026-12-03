# 段08/09の定義の差

基準: `349a13fc4`。変更した形成の定義は次の1件である。

## `OpDecl.Scoped`

旧:

```lean
def OpDecl.Scoped (P : Program) (od : OpDecl) : Prop :=
  NamesWF od.names od.params ∧
    (∀ p ∈ od.dictParams, p.2 < od.tparams.length) ∧
    od.params.take od.dictParams.length = od.dictParams.map (fun p => .dict p.1 (.tvar p.2)) ∧
    SignatureScoped P (TypeCtx.values od.tparams) 0 od.tel
```

新:

```lean
def OpDecl.Scoped (P : Program) (od : OpDecl) : Prop :=
  NamesWF od.names od.params ∧
    (∀ p ∈ od.dictParams, p.2 < od.tparams.length) ∧
    od.params.take od.dictParams.length = od.dictParams.map (fun p => .dict p.1 (.tvar p.2)) ∧
    SignatureScopedR P od.rkinds (TypeCtx.values od.tparams) 0 od.tel
```

