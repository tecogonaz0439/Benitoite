# 段05の完全な言明の差

基準: `6045b73a3`。署名の空白だけを正規化して比較した。

## `formal/Benitoite/Release/Refinement/HandlerGeneral.lean`: `clause_selected`

旧:

```lean
private theorem clause_selected {P B Ψ Q Γ Φ R eb cs t ec o c}
    (hcs : HasTypeClausesQ P B Ψ Q [] Γ Φ R eb cs t ec [])
    (hc : findClause cs o = some c) :
    ∃ (sg : OpSig) (body : Comp), c = .mk o sg.params.length sg.tparams.length body ∧
      ClauseSig P B eb o sg ∧ NamesWF sg.names sg.params ∧ sg.WF ∧
      HasTypeCQ P B (hideBuilders Ψ) Q sg.tparams (sg.context Γ t ec)
        (liftMany (sg.params.length+1) Φ)
        (R.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0)) body
        ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
        ((shiftRowsTypes sg.tparams.length 0 ec).shiftV (sg.params.length+1) 0) []
```

新:

```lean
private theorem clause_selected {P B Ψ Q Γ Φ R eb cs t ec o c}
    (hp : P.WellFormed) (hcs : HasTypeClausesQ P B Ψ Q [] Γ Φ R eb cs t ec [])
    (hc : findClause cs o = some c) :
    ∃ (sg : OpSig) (body : Comp), c = .mk o sg.params.length sg.tparams.length body ∧
      ClauseSig P B eb o sg ∧ NamesWF sg.names sg.params ∧ sg.WF ∧
      HasTypeCQ P B (hideBuilders Ψ) Q sg.tparams (sg.context Γ t ec)
        (liftMany (sg.params.length+1) Φ)
        (R.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0)) body
        ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
        ((shiftRowsTypes sg.tparams.length 0 ec).shiftV (sg.params.length+1) 0) []
```

## `formal/Benitoite/Release/Refinement/TypeSubstCallSites.lean`: `HasTypeClausesQ.findClause_body`

旧:

```lean
theorem HasTypeClausesQ.findClause_body {P B Ψ Q Γ Φ Rs eb cs t ecs o c}
    (hcs : HasTypeClausesQ P B Ψ Q [] Γ Φ Rs eb cs t ecs [])
    (hc : findClause cs o = some c) :
    ∃ (sg : OpSig) (n k : Nat) (body : Comp), c = .mk o n k body ∧ ClauseSig P B eb o sg ∧
      HasTypeCQ P B (hideBuilders Ψ) Q sg.tparams (sg.context Γ t ecs)
        (liftMany (sg.params.length+1) Φ)
        (Rs.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0)) body
        ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
        ((shiftRowsTypes sg.tparams.length 0 ecs).shiftV (sg.params.length+1) 0) []
```

新:

```lean
theorem HasTypeClausesQ.findClause_body {P B Ψ Q Γ Φ Rs eb cs t ecs o c}
    (hcs : HasTypeClausesQ P B Ψ Q [] Γ Φ Rs eb cs t ecs [])
    (hc : findClause cs o = some c)
    (hzero : ∃ op n k body, c = .mk op n k body) :
    ∃ (sg : OpSig) (n k : Nat) (body : Comp), c = .mk o n k body ∧ ClauseSig P B eb o sg ∧
      HasTypeCQ P B (hideBuilders Ψ) Q sg.tparams (sg.context Γ t ecs)
        (liftMany (sg.params.length+1) Φ)
        (Rs.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0)) body
        ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
        ((shiftRowsTypes sg.tparams.length 0 ecs).shiftV (sg.params.length+1) 0) []
```

## 新規の補題（旧には同名の定理なし）

### `formal/Benitoite/Release/Refinement/AnnotationNormalize.lean`: `normalize_types_scope`

```lean
private theorem normalize_types_scope {nr : Nat} (as : List Ty)
    (h : ∀ a ∈ as, a.RangesScoped nr) : ∀ a ∈ as.map Ty.norm, a.RangesScoped nr
```

### `formal/Benitoite/Release/Refinement/AnnotationNormalize.lean`: `normalize_rows_scope`

```lean
private theorem normalize_rows_scope {nr : Nat} (es : List Eff)
    (h : ∀ e ∈ es, e.RangesScoped nr) : ∀ e ∈ es.map Eff.norm, e.RangesScoped nr
```

### `formal/Benitoite/Release/Refinement/AnnotationNormalize.lean`: `normalize_kind_scope`

```lean
private theorem normalize_kind_scope {nr : Nat} (k : BuilderKind) (h : k.RangesScoped nr) :
    k.norm.RangesScoped nr
```

### `formal/Benitoite/Release/Refinement/AnnotationNormalize.lean`: `Val.RangesScoped.normAnnotations`

```lean
theorem Val.RangesScoped.normAnnotations {nr : Nat} (v : Val) (h : v.RangesScoped nr) :
      v.normAnnotations.RangesScoped nr
```

### `formal/Benitoite/Release/Refinement/AnnotationNormalize.lean`: `Val.rangesScopedList_normAnnotations`

```lean
theorem Val.rangesScopedList_normAnnotations {nr : Nat} (vs : List Val) (h : Val.RangesScopedList nr vs) :
      Val.RangesScopedList nr (Val.mapRangesListN RangeIx.rvar vs)
```

### `formal/Benitoite/Release/Refinement/AnnotationNormalize.lean`: `Comp.RangesScoped.normAnnotations`

```lean
theorem Comp.RangesScoped.normAnnotations {nr : Nat} (m : Comp) (h : m.RangesScoped nr) :
      m.normAnnotations.RangesScoped nr
```

### `formal/Benitoite/Release/Refinement/AnnotationNormalize.lean`: `Arm.rangesScopedList_normAnnotations`

```lean
theorem Arm.rangesScopedList_normAnnotations {nr : Nat} (arms : List Arm) (h : Arm.RangesScopedList nr arms) :
      Arm.RangesScopedList nr (Arm.mapRangesListN RangeIx.rvar arms)
```

### `formal/Benitoite/Release/Refinement/AnnotationNormalize.lean`: `Clause.rangesScopedList_normAnnotations`

```lean
theorem Clause.rangesScopedList_normAnnotations {nr : Nat} (cs : List Clause) (h : Clause.RangesScopedList nr cs) :
      Clause.RangesScopedList nr (Clause.mapRangesListN RangeIx.rvar cs)
```

### `formal/Benitoite/Release/Refinement/AnnotationNormalize.lean`: `Val.RangesScoped.instR_closed`

```lean
theorem Val.RangesScoped.instR_closed {v : Val} (h : v.RangesScoped 0) (rs : List RangeExpr) :
    (v.instR rs).RangesScoped 0
```

### `formal/Benitoite/Release/Refinement/AnnotationNormalizeCommute.lean`: `Comp.mapRangesN_rvar_instR`

```lean
theorem Comp.mapRangesN_rvar_instR (m : Comp) (rs : List RangeExpr) :
    (m.mapRangesN RangeIx.rvar).instR rs = (m.instR rs).mapRangesN RangeIx.rvar
```

### `formal/Benitoite/Release/Refinement/HandlerContracts.lean`: `OpDecl.sigR_tparams`

```lean
@[simp] theorem OpDecl.sigR_tparams (od : OpDecl) (us : List RangeExpr) :
    (od.sigR us).tparams = TypeCtx.values od.tparams
```

### `formal/Benitoite/Release/Refinement/HandlerContracts.lean`: `OpDecl.sigR_names`

```lean
@[simp] theorem OpDecl.sigR_names (od : OpDecl) (us : List RangeExpr) :
    (od.sigR us).names = od.names
```

### `formal/Benitoite/Release/Refinement/HandlerContracts.lean`: `OpDecl.sigR_params_length`

```lean
@[simp] theorem OpDecl.sigR_params_length (od : OpDecl) (us : List RangeExpr) :
    (od.sigR us).params.length = od.params.length
```

### `formal/Benitoite/Release/Refinement/HandlerContracts.lean`: `OpDecl.sigR_eff`

```lean
@[simp] theorem OpDecl.sigR_eff (od : OpDecl) (us : List RangeExpr) :
    (od.sigR us).eff = od.eff
```

### `formal/Benitoite/Release/Refinement/HandlerContracts.lean`: `OpDecl.sigR_nil`

```lean
@[simp] theorem OpDecl.sigR_nil (od : OpDecl) :
    od.sigR [] = ⟨TypeCtx.values od.tparams,od.names,od.params,od.ret,od.eff⟩
```

### `formal/Benitoite/Release/Refinement/RangeClauseContracts.lean`: `OpDecl.sigR_namesWF`

```lean
theorem OpDecl.sigR_namesWF (od : OpDecl) (us : List RangeExpr)
    (hn : NamesWF od.names od.params) : NamesWF (od.sigR us).names (od.sigR us).params
```

### `formal/Benitoite/Release/Refinement/RangeClauseContracts.lean`: `signatureTel_mapRanges`

```lean
private theorem signatureTel_mapRanges (ns : List String) (ps : List Ty) (r : Ty) (e : Eff)
    (ρ : Nat → RangeIx) :
    Tel.mapRanges ρ (signatureTel ns ps r e) =
      signatureTel ns (ps.map (Ty.mapRanges ρ)) (r.mapRanges ρ) (Eff.mapRanges ρ e)
```

### `formal/Benitoite/Release/Refinement/RangeClauseContracts.lean`: `OpDecl.sigR_instTel`

```lean
theorem OpDecl.sigR_instTel (od : OpDecl) (us : List RangeExpr) :
    od.instTel us = signatureTel (od.sigR us).names (od.sigR us).params (od.sigR us).ret
      (rangeEff us (.mk (fun a => match a with
        | .name n (.fixed .top) => decide (n = od.eff) | _ => false) []))
```

### `formal/Benitoite/Release/Refinement/RangeClauseContracts.lean`: `signatureTel_wf`

```lean
private theorem signatureTel_wf {ns ps r e nt nv} (hn : NamesWF ns ps)
    (hw : (signatureTel ns ps r e).WF 0 nt nv) :
    BinderTypes.LocalWF nt nv ps ∧ r.WF 0 nt (nv+ps.length)
```

### `formal/Benitoite/Release/Refinement/RangeClauseContracts.lean`: `OpDecl.sigR_wf`

```lean
theorem OpDecl.sigR_wf (od : OpDecl) (us : List RangeExpr)
    (hn : NamesWF od.names od.params) (hw : (od.instTel us).WF 0 od.tparams.length 0) :
    (od.sigR us).WF
```

### `formal/Benitoite/Release/Refinement/RangeClauseContracts.lean`: `HasTypeClausesQ.consRanges_inst`

```lean
theorem HasTypeClausesQ.consRanges_inst {P B Ψ Q C Γ Φ Δ R eb o od nr n k body cs t ε us}
    (h : HasTypeClausesQ P B Ψ Q C Γ Φ R eb (.mk (.user o) n k body (nr+1)::cs) t ε Δ)
    (hd : P.ops o = some od) (hu : RangesFit us od.rkinds) :
    od.rkinds.length = nr+1 ∧ NamesWF od.names od.params ∧
    n = od.params.length ∧ k = od.tparams.length ∧ (od.sigR us).WF ∧
    HasTypeCQ P B (hideBuilders Ψ) Q ((od.sigR us).tparams++C) ((od.sigR us).context Γ t ε)
      (liftMany ((od.sigR us).params.length+1) Φ)
      (R.map (fun r => (shiftTypes (od.sigR us).tparams.length 0 r).shiftV ((od.sigR us).params.length+1) 0))
      (body.instR us) ((shiftTypes (od.sigR us).tparams.length 0 t).shiftV ((od.sigR us).params.length+1) 0)
      ((shiftRowsTypes (od.sigR us).tparams.length 0 ε).shiftV ((od.sigR us).params.length+1) 0) []
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `readable_images`

```lean
private theorem readable_images {Γ Δ : Ctx} (hm : ∀ i, Γ.Readable i → Δ.Readable i) :
    Term.ImageReferences Γ Δ (fun i => some (.var i))
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `Ty.References.readable_mono`

```lean
theorem Ty.References.readable_mono {Γ Δ a} (h : Ty.References Γ a)
    (hm : ∀ i, Γ.Readable i → Δ.Readable i) : Ty.References Δ a
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `Tel.References.readable_mono`

```lean
theorem Tel.References.readable_mono {Γ Δ t} (h : Tel.References Γ t)
    (hm : ∀ i, Γ.Readable i → Δ.Readable i) : Tel.References Δ t
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `readable_extend`

```lean
private theorem readable_extend {Γ : Ctx} {a : Ty} {i : Nat} :
    (Γ.extend a).Readable i ↔ match i with | 0 => a.Ordinary | j+1 => Γ.Readable j
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `readable_extend_change`

```lean
private theorem readable_extend_change (Γ : Ctx) (a b : Ty)
    (ho : a.Ordinary → b.Ordinary) : ∀ i, (Γ.extend a).Readable i → (Γ.extend b).Readable i
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `pred_self_change`

```lean
private theorem pred_self_change {Γ : Ctx} {a b : Ty} {p : Pred}
    (h : p.References Γ (some a)) (ho : a.Ordinary → b.Ordinary) : p.References Γ (some b)
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `pred_of_conjuncts`

```lean
private theorem pred_of_conjuncts {Γ : Ctx} {self : Option Ty} (p : Pred)
    (h : ∀ q ∈ p.conjuncts, q.References Γ self) : p.References Γ self
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `refs_rebuild`

```lean
private theorem refs_rebuild {Γ : Ctx} (a : Ty) (hc : a.core.References Γ)
    (hp : ∀ p ∈ a.refinementPredicates, p.References Γ (some a.core)) : a.References Γ
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `refs_refine_rev`

```lean
private theorem refs_refine_rev {Γ a p} (h : (Ty.refineNorm a p).References Γ) :
    a.References Γ ∧ p.References Γ (some a)
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `refs_shift`

```lean
private theorem refs_shift {Γ : Ctx} {a b : Ty} (h : a.References Γ) : (a.shiftV 1 0).References (Γ.extend b)
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `refs_list_shift`

```lean
private theorem refs_list_shift {Γ : Ctx} {as : List Ty} {b : Ty} (h : referencesTys Γ as) :
    referencesTys (Γ.extend b) (shiftVTys 1 0 as)
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `refs_toTel`

```lean
private theorem refs_toTel {Γ ns ps r e} (h : (Ty.fn ns ps r e).References Γ) :
    (Ty.toTel ns ps r e).References Γ
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `refs_fold_rev`

```lean
private theorem refs_fold_rev {Γ t} (h : (Ty.foldFn t).References Γ) : t.References Γ
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `refs_list_iff`

```lean
private theorem refs_list_iff {Γ as} : referencesTys Γ as ↔ ∀ a ∈ as, a.References Γ
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `Ty.References.of_norm`

```lean
theorem Ty.References.of_norm {Γ : Ctx} {a : Ty} (h : a.norm.References Γ) : a.References Γ
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `Tel.References.of_norm`

```lean
theorem Tel.References.of_norm {Γ : Ctx} {t : Tel} (h : (Tel.norm t).References Γ) : t.References Γ
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `referencesTys_of_norm`

```lean
theorem referencesTys_of_norm {Γ : Ctx} {as : List Ty} (h : referencesTys Γ (Ty.normTys as)) : referencesTys Γ as
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `referencesEff_of_norm`

```lean
theorem referencesEff_of_norm {Γ : Ctx} {e : Eff} (h : (Eff.norm e).References Γ) : e.References Γ
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `Ty.References.of_rawMapRanges`

```lean
theorem Ty.References.of_rawMapRanges {Γ : Ctx} (a : Ty) (ρ : Nat → RangeIx)
      (h : (a.rawMapRanges ρ).References Γ) : a.References Γ
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `Tel.References.of_rawMapRanges`

```lean
theorem Tel.References.of_rawMapRanges {Γ : Ctx} (t : Tel) (ρ : Nat → RangeIx)
      (h : (t.rawMapRanges ρ).References Γ) : t.References Γ
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `referencesTys_of_rawMapRanges`

```lean
theorem referencesTys_of_rawMapRanges {Γ : Ctx} (as : List Ty) (ρ : Nat → RangeIx)
      (h : referencesTys Γ (mapRangesTys ρ as)) : referencesTys Γ as
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `referencesEff_of_rawMapRanges`

```lean
theorem referencesEff_of_rawMapRanges {Γ : Ctx} (e : Eff) (ρ : Nat → RangeIx)
      (h : (Eff.rawMapRanges ρ e).References Γ) : e.References Γ
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `Ty.References.of_mapRanges`

```lean
theorem Ty.References.of_mapRanges {Γ : Ctx} (a : Ty) (ρ : Nat → RangeIx)
    (h : (a.mapRanges ρ).References Γ) : a.References Γ
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `Tel.References.of_mapRanges`

```lean
theorem Tel.References.of_mapRanges {Γ : Ctx} (t : Tel) (ρ : Nat → RangeIx)
    (h : (t.mapRanges ρ).References Γ) : t.References Γ
```

### `formal/Benitoite/Release/Refinement/RangeReferenceReflection.lean`: `Eff.References.of_mapRanges`

```lean
theorem Eff.References.of_mapRanges {Γ : Ctx} (e : Eff) (ρ : Nat → RangeIx)
    (h : (Eff.mapRanges ρ e).References Γ) : e.References Γ
```

### `formal/Benitoite/Release/Refinement/RangeSourceProperties.lean`: `RangeMapOk.rangeAt_preserves`

```lean
theorem RangeMapOk.rangeAt_preserves (n : Nat) {rs : List RangeExpr}
    (hr : ∀ r ∈ rs, r.WF ∧ r.Canonical) : RangeMapOk n n (rangeAt 0 rs)
```

### `formal/Benitoite/Release/Refinement/ReadLocalRefs.lean`: `Val.LocalRefs.of_mapRangesN`

```lean
theorem Val.LocalRefs.of_mapRangesN {P B Ψ depth places} (v : Val) (ρ : Nat → RangeIx)
      (h : Val.LocalRefs P B Ψ depth places (v.mapRangesN ρ)) : Val.LocalRefs P B Ψ depth places v
```

### `formal/Benitoite/Release/Refinement/ReadLocalRefs.lean`: `Val.LocalRefsList.of_mapRangesN`

```lean
theorem Val.LocalRefsList.of_mapRangesN {P B Ψ depth places} (vs : List Val) (ρ : Nat → RangeIx)
      (h : Val.LocalRefsList P B Ψ depth places (Val.mapRangesListN ρ vs)) :
      Val.LocalRefsList P B Ψ depth places vs
```

### `formal/Benitoite/Release/Refinement/ReadLocalRefs.lean`: `Comp.LocalRefs.of_mapRangesN`

```lean
theorem Comp.LocalRefs.of_mapRangesN {P B Ψ depth places} (m : Comp) (ρ : Nat → RangeIx)
      (h : Comp.LocalRefs P B Ψ depth places (m.mapRangesN ρ)) : Comp.LocalRefs P B Ψ depth places m
```

### `formal/Benitoite/Release/Refinement/ReadLocalRefs.lean`: `Arm.LocalRefsList.of_mapRangesN`

```lean
theorem Arm.LocalRefsList.of_mapRangesN {P B Ψ depth places} (arms : List Arm) (ρ : Nat → RangeIx)
      (h : Arm.LocalRefsList P B Ψ depth places (Arm.mapRangesListN ρ arms)) :
      Arm.LocalRefsList P B Ψ depth places arms
```

### `formal/Benitoite/Release/Refinement/ReadLocalRefs.lean`: `Clause.LocalRefsList.of_mapRangesN`

```lean
theorem Clause.LocalRefsList.of_mapRangesN {P B Ψ} (cs : List Clause) (ρ : Nat → RangeIx)
      (h : Clause.LocalRefsList P B Ψ (Clause.mapRangesListN ρ cs)) : Clause.LocalRefsList P B Ψ cs
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `telBinders_ranges`

```lean
private theorem telBinders_ranges (t : Tel) (ξ : Nat → RangeIx) :
    telBinders (Tel.mapRanges ξ t) = telBinders t
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `types_wf_ranges`

```lean
private theorem types_wf_ranges {n m nt nv : Nat} (as : List Ty) (ξ : Nat → RangeIx)
    (h : ∀ a ∈ as, a.WF n nt nv) (hξ : RangeMapOk n m ξ) :
    ∀ a ∈ as.map (Ty.mapRanges ξ), a.WF m nt nv
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `rows_wf_ranges`

```lean
private theorem rows_wf_ranges {n m nt nv : Nat} (es : List Eff) (ξ : Nat → RangeIx)
    (h : ∀ e ∈ es, e.WF n nt nv ∧ e.Canonical) (hξ : RangeMapOk n m ξ) :
    ∀ e ∈ es.map (Eff.mapRanges ξ), e.WF m nt nv ∧ e.Canonical
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `indices_wf_ranges`

```lean
private theorem indices_wf_ranges {n m : Nat} (rs : List RangeIx) (ξ : Nat → RangeIx)
    (h : ∀ ix ∈ rs, ix.WF n ∧ ∀ r, ix = .fixed r → r.WF) (hξ : RangeMapOk n m ξ) :
    ∀ ix ∈ rs.map (mapIx ξ), ix.WF m ∧ ∀ r, ix = .fixed r → r.WF
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `builderNoNames_ranges`

```lean
private theorem builderNoNames_ranges {n m nt nv : Nat} (k : BuilderKind) (ξ : Nat → RangeIx)
    (h : builderBoundNoNames n nt nv k) (hξ : RangeMapOk n m ξ) :
    builderBoundNoNames m nt nv (k.mapRangesN ξ)
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `Val.ClosedNoLamNames.mapRangesN`

```lean
theorem Val.ClosedNoLamNames.mapRangesN {n m nt nv : Nat} (v : Val) (ξ : Nat → RangeIx)
      (h : v.ClosedNoLamNames nt nv n) (hξ : RangeMapOk n m ξ) :
      (v.mapRangesN ξ).ClosedNoLamNames nt nv m
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `Val.closedNoLamNamesList_mapRangesN`

```lean
theorem Val.closedNoLamNamesList_mapRangesN {n m nt nv : Nat} (vs : List Val) (ξ : Nat → RangeIx)
      (h : Val.ClosedNoLamNamesList nt nv vs n) (hξ : RangeMapOk n m ξ) :
      Val.ClosedNoLamNamesList nt nv (Val.mapRangesListN ξ vs) m
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `Comp.ClosedNoLamNames.mapRangesN`

```lean
theorem Comp.ClosedNoLamNames.mapRangesN {n m nt nv : Nat} (c : Comp) (ξ : Nat → RangeIx)
      (h : c.ClosedNoLamNames nt nv n) (hξ : RangeMapOk n m ξ) :
      (c.mapRangesN ξ).ClosedNoLamNames nt nv m
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `Arm.closedNoLamNamesList_mapRangesN`

```lean
theorem Arm.closedNoLamNamesList_mapRangesN {n m nt nv : Nat} (arms : List Arm) (ξ : Nat → RangeIx)
      (h : Arm.ClosedNoLamNamesList nt nv arms n) (hξ : RangeMapOk n m ξ) :
      Arm.ClosedNoLamNamesList nt nv (Arm.mapRangesListN ξ arms) m
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `Clause.closedNoLamNamesList_mapRangesN`

```lean
theorem Clause.closedNoLamNamesList_mapRangesN {n m nt nv : Nat} (cs : List Clause) (ξ : Nat → RangeIx)
      (h : Clause.ClosedNoLamNamesList nt nv cs n) (hξ : RangeMapOk n m ξ) :
      Clause.ClosedNoLamNamesList nt nv (Clause.mapRangesListN ξ cs) m
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `Val.ClosedNoLamNames.upgrade_of_mapRangesN`

```lean
theorem Val.ClosedNoLamNames.upgrade_of_mapRangesN {n m nt nv : Nat} (v : Val) (ξ : Nat → RangeIx)
      (h : v.ClosedNoLamNames nt nv n) (hc : (v.mapRangesN ξ).ClosedAt nt nv m) : v.ClosedAt nt nv n
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `Val.closedNoLamNamesList_upgrade_of_mapRangesN`

```lean
theorem Val.closedNoLamNamesList_upgrade_of_mapRangesN {n m nt nv : Nat} (vs : List Val) (ξ : Nat → RangeIx)
      (h : Val.ClosedNoLamNamesList nt nv vs n) (hc : Val.ClosedList nt nv (Val.mapRangesListN ξ vs) m) :
      Val.ClosedList nt nv vs n
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `Comp.ClosedNoLamNames.upgrade_of_mapRangesN`

```lean
theorem Comp.ClosedNoLamNames.upgrade_of_mapRangesN {n m nt nv : Nat} (c : Comp) (ξ : Nat → RangeIx)
      (h : c.ClosedNoLamNames nt nv n) (hc : (c.mapRangesN ξ).ClosedAt nt nv m) : c.ClosedAt nt nv n
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `Arm.closedNoLamNamesList_upgrade_of_mapRangesN`

```lean
theorem Arm.closedNoLamNamesList_upgrade_of_mapRangesN {n m nt nv : Nat} (arms : List Arm) (ξ : Nat → RangeIx)
      (h : Arm.ClosedNoLamNamesList nt nv arms n) (hc : Arm.ClosedList nt nv (Arm.mapRangesListN ξ arms) m) :
      Arm.ClosedList nt nv arms n
```

### `formal/Benitoite/Release/Refinement/StartLamNames.lean`: `Clause.closedNoLamNamesList_upgrade_of_mapRangesN`

```lean
theorem Clause.closedNoLamNamesList_upgrade_of_mapRangesN {n m nt nv : Nat} (cs : List Clause) (ξ : Nat → RangeIx)
      (h : Clause.ClosedNoLamNamesList nt nv cs n) (hc : Clause.ClosedList nt nv (Clause.mapRangesListN ξ cs) m) :
      Clause.ClosedList nt nv cs n
```

### `formal/Benitoite/Release/Refinement/TypeSubstCallSites.lean`: `HasTypeClausesQ.findClause_body_of_wellFormed`

```lean
theorem HasTypeClausesQ.findClause_body_of_wellFormed {P B Ψ Q Γ Φ Rs eb cs t ecs o c}
    (hp : P.WellFormed) (hcs : HasTypeClausesQ P B Ψ Q [] Γ Φ Rs eb cs t ecs [])
    (hc : findClause cs o = some c) :
    ∃ (sg : OpSig) (n k : Nat) (body : Comp), c = .mk o n k body ∧ ClauseSig P B eb o sg ∧
      HasTypeCQ P B (hideBuilders Ψ) Q sg.tparams (sg.context Γ t ecs)
        (liftMany (sg.params.length+1) Φ)
        (Rs.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0)) body
        ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
        ((shiftRowsTypes sg.tparams.length 0 ecs).shiftV (sg.params.length+1) 0) []
```

### `formal/Benitoite/Release/Refinement/TypeSubstLocalSignature.lean`: `TypeSubstCode.instR`

```lean
theorem TypeSubstCode.instR {es : List Eff} {m : Comp}
    (h : TypeSubstCode es (fun nr nt ne nv => m.SourceScoped nr nt ne nv))
    (rs : List RangeExpr) (hr : ∀ r ∈ rs, r.WF ∧ r.Canonical) :
    TypeSubstCode es (fun nr nt ne nv => (m.instR rs).SourceScoped nr nt ne nv)
```

### `formal/Benitoite/Release/Refinement/TypeSubstLocalSignature.lean`: `OpDecl.sigR_localRows`

```lean
theorem OpDecl.sigR_localRows {P : Program} (hp : P.WellFormed) {o od}
    (hd : P.ops o = some od) (hn : NamesWF od.names od.params) (rs : List RangeExpr) :
    Ty.RowsInList (· < 0) (od.sigR rs).params ∧ (od.sigR rs).ret.RowsIn (· < 0)
```

### `formal/Benitoite/Release/Refinement/TypeSubstTyping.lean`: `case_Clauses_consRanges`

```lean
theorem case_Clauses_consRanges {Ψ Q C Γ Φ Δ R eb o od nr n k body cs t ε}
    (hd : P.ops o = some od) (hl : od.rkinds.length = nr+1)
    (hn : NamesWF od.names od.params) (hN : n = od.params.length) (hK : k = od.tparams.length)
    (hw : ∀ rs, RangesFit rs od.rkinds → (od.sigR rs).WF)
    (_hb : ∀ rs, RangesFit rs od.rkinds → HasTypeCQ P B (hideBuilders Ψ) Q ((od.sigR rs).tparams++C) ((od.sigR rs).context Γ t ε)
      (liftMany ((od.sigR rs).params.length+1) Φ)
      (R.map (fun r => (shiftTypes (od.sigR rs).tparams.length 0 r).shiftV ((od.sigR rs).params.length+1) 0))
      (body.instR rs) ((shiftTypes (od.sigR rs).tparams.length 0 t).shiftV ((od.sigR rs).params.length+1) 0)
      ((shiftRowsTypes (od.sigR rs).tparams.length 0 ε).shiftV ((od.sigR rs).params.length+1) 0) [])
    (_hs : HasTypeClausesQ P B Ψ Q C Γ Φ R eb cs t ε Δ)
    (ib : ∀ rs, RangesFit rs od.rkinds → CGoal P B (hideBuilders Ψ) Q ((od.sigR rs).tparams++C) ((od.sigR rs).context Γ t ε)
      (liftMany ((od.sigR rs).params.length+1) Φ)
      (R.map (fun r => (shiftTypes (od.sigR rs).tparams.length 0 r).shiftV ((od.sigR rs).params.length+1) 0))
      (body.instR rs) ((shiftTypes (od.sigR rs).tparams.length 0 t).shiftV ((od.sigR rs).params.length+1) 0)
      ((shiftRowsTypes (od.sigR rs).tparams.length 0 ε).shiftV ((od.sigR rs).params.length+1) 0) [])
    (ics : ClausesGoal P B Ψ Q C Γ Φ R eb cs t ε Δ) :
    ClausesGoal P B Ψ Q C Γ Φ R eb (.mk (.user o) n k body (nr+1)::cs) t ε Δ
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `upSupport_mono`

```lean
private theorem upSupport_mono {p p' : Nat → Prop} (n : Nat) (h : ∀ i, p i → p' i) :
    ∀ i, upSupport n p i → upSupport n p' i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `upSupport_add`

```lean
private theorem upSupport_add {p : Nat → Prop} (n m : Nat) :
    ∀ i, upSupport n (upSupport m p) i → upSupport (n+m) p i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `defined_map`

```lean
private theorem defined_map {Γ : Ctx} {p : Nat → Prop} (f : Ty → Ty)
    (h : ∀ i, Γ.Defined i → p i) : ∀ i, Ctx.Defined (Γ.map (Option.map f)) i → p i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `defined_hide`

```lean
private theorem defined_hide {Γ : Ctx} {p : Nat → Prop}
    (h : ∀ i, Γ.Defined i → p i) : ∀ i, (hideConts Γ).Defined i → p i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `defined_extend`

```lean
private theorem defined_extend {Γ : Ctx} {p : Nat → Prop} (a : Ty)
    (h : ∀ i, Γ.Defined i → p i) : ∀ i, (Γ.extend a).Defined i → upSupport 1 p i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `defined_none`

```lean
private theorem defined_none {Γ : Ctx} {p : Nat → Prop}
    (h : ∀ i, Γ.Defined i → p i) : ∀ i, Γ.extendNone.Defined i → upSupport 1 p i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `defined_many`

```lean
private theorem defined_many {Γ : Ctx} {p : Nat → Prop} (ps : List Ty)
    (h : ∀ i, Γ.Defined i → p i) : ∀ i, (Γ.extendMany ps).Defined i → upSupport ps.length p i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `defined_params`

```lean
private theorem defined_params {Γ : Ctx} {p : Nat → Prop} (ps : List Ty)
    (h : ∀ i, Γ.Defined i → p i) : ∀ i, (bindParams Γ ps).Defined i → upSupport ps.length p i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `defined_clause`

```lean
private theorem defined_clause {Γ : Ctx} {p : Nat → Prop} (sg : OpSig) (t : Ty) (e : Eff)
    (h : ∀ i, Γ.Defined i → p i) :
    ∀ i, (sg.context Γ t e).Defined i → upSupport (sg.params.length+1) p i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `defined_failure`

```lean
private theorem defined_failure {Γ : Ctx} {p : Nat → Prop} (E : Ty)
    (h : ∀ i, Γ.Defined i → p i) : ∀ i, (failureContext Γ E).Defined i → upSupport 2 p i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `local_defined_extend`

```lean
private theorem local_defined_extend {L : LocalCtx} {q : Nat → Prop} (b : Option BuilderKind)
    (h : ∀ i, L.Defined i → q i) : ∀ i, (LocalCtx.extend b L).Defined i → upSupport 1 q i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `local_defined_many`

```lean
private theorem local_defined_many {L : LocalCtx} {q : Nat → Prop} (n : Nat)
    (h : ∀ i, L.Defined i → q i) : ∀ i, (localExtend n L).Defined i → upSupport n q i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `local_defined_empty`

```lean
private theorem local_defined_empty (q : Nat → Prop) : ∀ i, LocalCtx.Defined [] i → q i
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `local_ref_support`

```lean
private theorem local_ref_support {Ψ L r kind q} (h : LocalRef.HasKind Ψ L r kind)
    (hq : ∀ i, L.Defined i → q i) : localRefValueSupport q r
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `type_support`

```lean
private theorem type_support {Γ : Ctx} {a : Ty} {p : Nat → Prop} (h : a.References Γ)
    (hp : ∀ i, Γ.Defined i → p i) : a.ValueSupport p
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `row_support`

```lean
private theorem row_support {Γ : Ctx} {e : Eff} {p : Nat → Prop} (h : e.References Γ)
    (hp : ∀ i, Γ.Defined i → p i) : e.ValueSupport p
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `tel_support`

```lean
private theorem tel_support {Γ : Ctx} {t : Tel} {p : Nat → Prop} (h : t.References Γ)
    (hp : ∀ i, Γ.Defined i → p i) : t.ValueSupport p
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `kind_support`

```lean
private theorem kind_support {Γ : Ctx} {k : BuilderKind} {p : Nat → Prop} (h : k.contents.References Γ)
    (hp : ∀ i, Γ.Defined i → p i) : k.ValueSupport p
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `types_support`

```lean
private theorem types_support {Γ : Ctx} {as : List Ty} {p : Nat → Prop} (h : referencesTys Γ as)
    (hp : ∀ i, Γ.Defined i → p i) : ∀ a ∈ as, a.ValueSupport p
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `checkAt_support`

```lean
private theorem checkAt_support {p q : Nat → Prop} {kind name shape bases pattern input index}
    (h : shape.errorType.ValueSupport p ∧ (∀ v, bases = some v → v.SubstSupport p q) ∧
      pattern.SubstSupport p q ∧ input.SubstSupport p q) :
    (Comp.checkAt kind name shape bases pattern input index).SubstSupport p q
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `HasTypeVQ.substSupport`

```lean
theorem HasTypeVQ.substSupport {P B Ψ Q C Γ Φ v a}
      (h : HasTypeVQ P B Ψ Q C Γ Φ v a) (p q : Nat → Prop)
      (hp : ∀ i, Γ.Defined i → p i) : v.SubstSupport p q
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `HasTypeVsQ.substSupport`

```lean
theorem HasTypeVsQ.substSupport {P B Ψ Q C Γ Φ vs as}
      (h : HasTypeVsQ P B Ψ Q C Γ Φ vs as) (p q : Nat → Prop)
      (hp : ∀ i, Γ.Defined i → p i) : Val.SubstSupportList p q vs
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `HasTypeEachQ.substSupport`

```lean
theorem HasTypeEachQ.substSupport {P B Ψ Q C Γ Φ vs a}
      (h : HasTypeEachQ P B Ψ Q C Γ Φ vs a) (p q : Nat → Prop)
      (hp : ∀ i, Γ.Defined i → p i) : Val.SubstSupportList p q vs
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `HasTypeCQ.substSupport`

```lean
theorem HasTypeCQ.substSupport {P B Ψ Q C Γ Φ R m a e L}
      (h : HasTypeCQ P B Ψ Q C Γ Φ R m a e L) (p q : Nat → Prop)
      (hp : ∀ i, Γ.Defined i → p i) (hq : ∀ i, L.Defined i → q i) : m.SubstSupport p q
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `HasTypeTelArgsQ.substSupport`

```lean
theorem HasTypeTelArgsQ.substSupport {P B Ψ Q C Γ Φ vs t a e}
      (h : HasTypeTelArgsQ P B Ψ Q C Γ Φ vs t a e) (p q : Nat → Prop)
      (hp : ∀ i, Γ.Defined i → p i) : Val.SubstSupportList p q vs
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `TelBodyTy.substSupport`

```lean
theorem TelBodyTy.substSupport {P B Ψ Q C Γ Φ t body}
      (h : TelBodyTy P B Ψ Q C Γ Φ t body) (p : Nat → Prop)
      (hp : ∀ i, upSupport (telBinders t) Γ.Defined i → p i) : body.SubstSupport p (fun _ => False)
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `AtCallAdmissible.substSupport`

```lean
theorem AtCallAdmissible.substSupport {P B Ψ Q C Γ Φ kind name shape bases pattern input index}
      (h : AtCallAdmissible P B Ψ Q C Γ Φ kind name shape bases pattern input index)
      (p q : Nat → Prop) (hp : ∀ i, Γ.Defined i → p i) :
      shape.errorType.ValueSupport p ∧
      (∀ v, bases = some v → v.SubstSupport p q) ∧
      pattern.SubstSupport p q ∧ input.SubstSupport p q
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `HasTypeArmsQ.substSupport`

```lean
theorem HasTypeArmsQ.substSupport {P B Ψ Q C Γ Φ R obs arms a b e L}
      (h : HasTypeArmsQ P B Ψ Q C Γ Φ R obs arms a b e L) (p q : Nat → Prop)
      (hp : ∀ i, Γ.Defined i → p i) (hq : ∀ i, L.Defined i → q i) : Arm.SubstSupportList p q arms
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `HasTypeClausesQ.substSupport`

```lean
theorem HasTypeClausesQ.substSupport {P B Ψ Q C Γ Φ R eb cs t e L}
      (h : HasTypeClausesQ P B Ψ Q C Γ Φ R eb cs t e L) (p q : Nat → Prop)
      (hp : ∀ i, Γ.Defined i → p i) : Clause.SubstSupportList p q cs
```

### `formal/Benitoite/Release/Refinement/TypedValueReferenceSupport.lean`: `HasFailureClause.substSupport`

```lean
theorem HasFailureClause.substSupport {P B Ψ Q C Γ Φ E R cs t e L}
      (h : HasFailureClause P B Ψ Q C Γ Φ E R cs t e L) (p q : Nat → Prop)
      (hp : ∀ i, Γ.Defined i → p i) : Clause.SubstSupportList p q cs
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `upSupport.mono`

```lean
theorem upSupport.mono {n : Nat} {p p' : Nat → Prop} (hp : ∀ i, p i → p' i) :
    ∀ i, upSupport n p i → upSupport n p' i
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Ty.ValueSupport.mono`

```lean
theorem Ty.ValueSupport.mono {p p' : Nat → Prop} {a : Ty} (h : a.ValueSupport p)
    (hp : ∀ i, p i → p' i) : a.ValueSupport p'
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Eff.ValueSupport.mono`

```lean
theorem Eff.ValueSupport.mono {p p' : Nat → Prop} {e : Eff} (h : e.ValueSupport p)
    (hp : ∀ i, p i → p' i) : e.ValueSupport p'
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Tel.ValueSupport.mono`

```lean
theorem Tel.ValueSupport.mono {p p' : Nat → Prop} {t : Tel} (h : t.ValueSupport p)
    (hp : ∀ i, p i → p' i) : t.ValueSupport p'
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `BuilderKind.ValueSupport.mono`

```lean
theorem BuilderKind.ValueSupport.mono {p p' : Nat → Prop} (k : BuilderKind) (h : k.ValueSupport p)
    (hp : ∀ i, p i → p' i) : k.ValueSupport p'
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `localRef_support_mono`

```lean
private theorem localRef_support_mono {q q' : Nat → Prop} (r : LocalRef)
    (h : localRefValueSupport q r) (hq : ∀ i, q i → q' i) : localRefValueSupport q' r
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Val.SubstSupport.mono`

```lean
theorem Val.SubstSupport.mono {p q p' q' : Nat → Prop} (v : Val) (h : v.SubstSupport p q)
      (hp : ∀ i, p i → p' i) (hq : ∀ i, q i → q' i) : v.SubstSupport p' q'
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Val.substSupportList_mono`

```lean
theorem Val.substSupportList_mono {p q p' q' : Nat → Prop} (vs : List Val) (h : Val.SubstSupportList p q vs)
      (hp : ∀ i, p i → p' i) (hq : ∀ i, q i → q' i) : Val.SubstSupportList p' q' vs
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Comp.SubstSupport.mono`

```lean
theorem Comp.SubstSupport.mono {p q p' q' : Nat → Prop} (c : Comp) (h : c.SubstSupport p q)
      (hp : ∀ i, p i → p' i) (hq : ∀ i, q i → q' i) : c.SubstSupport p' q'
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Arm.substSupportList_mono`

```lean
theorem Arm.substSupportList_mono {p q p' q' : Nat → Prop} (arms : List Arm) (h : Arm.SubstSupportList p q arms)
      (hp : ∀ i, p i → p' i) (hq : ∀ i, q i → q' i) : Arm.SubstSupportList p' q' arms
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Clause.substSupportList_mono`

```lean
theorem Clause.substSupportList_mono {p q p' q' : Nat → Prop} (cs : List Clause) (h : Clause.SubstSupportList p q cs)
      (hp : ∀ i, p i → p' i) (hq : ∀ i, q i → q' i) : Clause.SubstSupportList p' q' cs
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Ty.ValueSupport.of_mapRanges`

```lean
theorem Ty.ValueSupport.of_mapRanges {p : Nat → Prop} (a : Ty) (ξ : Nat → RangeIx)
    (h : (a.mapRanges ξ).ValueSupport p) : a.ValueSupport p
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Eff.ValueSupport.of_mapRanges`

```lean
theorem Eff.ValueSupport.of_mapRanges {p : Nat → Prop} (e : Eff) (ξ : Nat → RangeIx)
    (h : (Eff.mapRanges ξ e).ValueSupport p) : e.ValueSupport p
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Tel.ValueSupport.of_mapRanges`

```lean
theorem Tel.ValueSupport.of_mapRanges {p : Nat → Prop} (t : Tel) (ξ : Nat → RangeIx)
    (h : (t.mapRanges ξ).ValueSupport p) : t.ValueSupport p
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `types_support_of_map`

```lean
private theorem types_support_of_map {p : Nat → Prop} (as : List Ty) (ξ : Nat → RangeIx)
    (h : ∀ a ∈ as.map (Ty.mapRanges ξ), a.ValueSupport p) : ∀ a ∈ as, a.ValueSupport p
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `rows_support_of_map`

```lean
private theorem rows_support_of_map {p : Nat → Prop} (es : List Eff) (ξ : Nat → RangeIx)
    (h : ∀ e ∈ es.map (Eff.mapRanges ξ), e.ValueSupport p) : ∀ e ∈ es, e.ValueSupport p
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `kind_support_of_map`

```lean
private theorem kind_support_of_map {p : Nat → Prop} (k : BuilderKind) (ξ : Nat → RangeIx)
    (h : (k.mapRangesN ξ).ValueSupport p) : k.ValueSupport p
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `support_telBinders_ranges`

```lean
private theorem support_telBinders_ranges (t : Tel) (ξ : Nat → RangeIx) :
    telBinders (t.mapRanges ξ) = telBinders t
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Val.SubstSupport.of_mapRangesN`

```lean
theorem Val.SubstSupport.of_mapRangesN {p q : Nat → Prop} (v : Val) (ξ : Nat → RangeIx)
      (h : (v.mapRangesN ξ).SubstSupport p q) : v.SubstSupport p q
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Val.substSupportList_of_mapRangesN`

```lean
theorem Val.substSupportList_of_mapRangesN {p q : Nat → Prop} (vs : List Val) (ξ : Nat → RangeIx)
      (h : Val.SubstSupportList p q (Val.mapRangesListN ξ vs)) : Val.SubstSupportList p q vs
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Comp.SubstSupport.of_mapRangesN`

```lean
theorem Comp.SubstSupport.of_mapRangesN {p q : Nat → Prop} (c : Comp) (ξ : Nat → RangeIx)
      (h : (c.mapRangesN ξ).SubstSupport p q) : c.SubstSupport p q
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Arm.substSupportList_of_mapRangesN`

```lean
theorem Arm.substSupportList_of_mapRangesN {p q : Nat → Prop} (arms : List Arm) (ξ : Nat → RangeIx)
      (h : Arm.SubstSupportList p q (Arm.mapRangesListN ξ arms)) : Arm.SubstSupportList p q arms
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Clause.substSupportList_of_mapRangesN`

```lean
theorem Clause.substSupportList_of_mapRangesN {p q : Nat → Prop} (cs : List Clause) (ξ : Nat → RangeIx)
      (h : Clause.SubstSupportList p q (Clause.mapRangesListN ξ cs)) : Clause.SubstSupportList p q cs
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Ty.ValueSupport.subst_congr`

```lean
theorem Ty.ValueSupport.subst_congr {p : Nat → Prop} {a : Ty} (h : a.ValueSupport p)
    {σ τ : Nat → Val} (hs : ∀ i, p i → σ i = τ i) : substTyValues σ a = substTyValues τ a
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Eff.ValueSupport.subst_congr`

```lean
theorem Eff.ValueSupport.subst_congr {p : Nat → Prop} {e : Eff} (h : e.ValueSupport p)
    {σ τ : Nat → Val} (hs : ∀ i, p i → σ i = τ i) : substEffValues σ e = substEffValues τ e
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Tel.ValueSupport.subst_congr`

```lean
theorem Tel.ValueSupport.subst_congr {p : Nat → Prop} {t : Tel} (h : t.ValueSupport p)
    {σ τ : Nat → Val} (hs : ∀ i, p i → σ i = τ i) : Tel.bind (valEnv σ) t = Tel.bind (valEnv τ) t
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `types_subst_support_congr`

```lean
private theorem types_subst_support_congr {p : Nat → Prop} (as : List Ty)
    (h : ∀ a ∈ as, a.ValueSupport p) {σ τ : Nat → Val} (hs : ∀ i, p i → σ i = τ i) :
    as.map (substTyValues σ) = as.map (substTyValues τ)
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `rows_subst_support_congr`

```lean
private theorem rows_subst_support_congr {p : Nat → Prop} (es : List Eff)
    (h : ∀ e ∈ es, e.ValueSupport p) {σ τ : Nat → Val} (hs : ∀ i, p i → σ i = τ i) :
    es.map (substEffValues σ) = es.map (substEffValues τ)
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `kind_subst_support_congr`

```lean
private theorem kind_subst_support_congr {p : Nat → Prop} (k : BuilderKind) (h : k.ValueSupport p)
    {σ τ : Nat → Val} (hs : ∀ i, p i → σ i = τ i) : substKind σ k = substKind τ k
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `local_subst_support_congr`

```lean
private theorem local_subst_support_congr {q : Nat → Prop} (r : LocalRef) (h : localRefValueSupport q r)
    {ρ η : Nat → LocalRef} (hq : ∀ i, q i → ρ i = η i) : r.subst ρ = r.subst η
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `upSubst_support_congr`

```lean
private theorem upSubst_support_congr {p : Nat → Prop} {σ τ : Nat → Val}
    (n : Nat) (hs : ∀ i, p i → σ i = τ i) : ∀ i, upSupport n p i → upSubst n σ i = upSubst n τ i
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `upLocalSubst_support_congr`

```lean
private theorem upLocalSubst_support_congr {q : Nat → Prop} {ρ η : Nat → LocalRef}
    (n : Nat) (hq : ∀ i, q i → ρ i = η i) : ∀ i, upSupport n q i → upLocalSubst n ρ i = upLocalSubst n η i
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Val.SubstSupport.subst_congr`

```lean
theorem Val.SubstSupport.subst_congr {p q : Nat → Prop} (v : Val) (h : v.SubstSupport p q)
      {σ τ : Nat → Val} {ρ η : Nat → LocalRef}
      (hs : ∀ i, p i → σ i = τ i) (hq : ∀ i, q i → ρ i = η i) : v.subst σ ρ = v.subst τ η
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Val.substSupportList_subst_congr`

```lean
theorem Val.substSupportList_subst_congr {p q : Nat → Prop} (vs : List Val) (h : Val.SubstSupportList p q vs)
      {σ τ : Nat → Val} {ρ η : Nat → LocalRef}
      (hs : ∀ i, p i → σ i = τ i) (hq : ∀ i, q i → ρ i = η i) :
      Val.substList σ vs ρ = Val.substList τ vs η
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Comp.SubstSupport.subst_congr`

```lean
theorem Comp.SubstSupport.subst_congr {p q : Nat → Prop} (c : Comp) (h : c.SubstSupport p q)
      {σ τ : Nat → Val} {ρ η : Nat → LocalRef}
      (hs : ∀ i, p i → σ i = τ i) (hq : ∀ i, q i → ρ i = η i) : c.subst σ ρ = c.subst τ η
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Arm.substSupportList_subst_congr`

```lean
theorem Arm.substSupportList_subst_congr {p q : Nat → Prop} (arms : List Arm) (h : Arm.SubstSupportList p q arms)
      {σ τ : Nat → Val} {ρ η : Nat → LocalRef}
      (hs : ∀ i, p i → σ i = τ i) (hq : ∀ i, q i → ρ i = η i) :
      Arm.substList σ arms ρ = Arm.substList τ arms η
```

### `formal/Benitoite/Release/Refinement/ValueReferenceSupport.lean`: `Clause.substSupportList_subst_congr`

```lean
theorem Clause.substSupportList_subst_congr {p q : Nat → Prop} (cs : List Clause) (h : Clause.SubstSupportList p q cs)
      {σ τ : Nat → Val} {ρ η : Nat → LocalRef}
      (hs : ∀ i, p i → σ i = τ i) (hq : ∀ i, q i → ρ i = η i) :
      Clause.substList σ cs ρ = Clause.substList τ cs η
```

### `formal/Benitoite/Release/Refinement/ValueSubstRanges.lean`: `substEffValues_instR_images`

```lean
theorem substEffValues_instR_images (σ : Nat → Val) (rs : List RangeExpr) :
    substEffValues (fun i => (σ i).instR rs) = substEffValues σ
```

## 移した公開名

次の2件は `TypingShift` から `ValueRenameAlgebra` へ同じ署名で移した。

```lean
theorem renameEff_shiftIndex (k c : Nat) : renameEff (shiftIndex k c) = Eff.shiftV k c
```

```lean
theorem renameTy_shiftIndex (k c : Nat) : renameTy (shiftIndex k c) = Ty.shiftV k c
```

