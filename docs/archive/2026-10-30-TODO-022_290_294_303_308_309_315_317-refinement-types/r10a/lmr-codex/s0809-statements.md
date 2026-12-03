# 段08/09の完全な言明の差

基準: `349a13fc4`。署名の空白だけを正規化して比較した。既存の公開補題の署名は全て維持する。

## `formal/Benitoite/Release/Refinement/HandlerCalls.lean`: `op_annotation`

旧:

```lean
private theorem op_annotation {P B Ψ Q C Γ Φ v T o ts}
    (h : HasTypeVQ P B Ψ Q C Γ Φ v T) (hv : v = .op o ts) :
    Ty.Annotation P C Γ T
```

新:

```lean
private theorem op_annotation {P B Ψ Q C Γ Φ v T o ts ixs}
    (h : HasTypeVQ P B Ψ Q C Γ Φ v T) (hv : v = .op o ts ixs) :
    Ty.Annotation P C Γ T
```

## `formal/Benitoite/Release/Refinement/HandlerGeneral.lean`: `clause_selected`

旧:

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

新:

```lean
private theorem clause_selected {P B Ψ Q Γ Φ R eb cs t ec b c}
    (hcs : HasTypeClausesQ P B Ψ Q [] Γ Φ R eb cs t ec [])
    (hc : findClause cs (.prim b) = some c) :
    ∃ (sg : OpSig) (body : Comp), c = .mk (.prim b) sg.params.length sg.tparams.length body ∧
      ClauseSig P B eb (.prim b) sg ∧ NamesWF sg.names sg.params ∧ sg.WF ∧
      HasTypeCQ P B (hideBuilders Ψ) Q sg.tparams (sg.context Γ t ec)
        (liftMany (sg.params.length+1) Φ)
        (R.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0)) body
        ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
        ((shiftRowsTypes sg.tparams.length 0 ec).shiftV (sg.params.length+1) 0) []
```

## `formal/Benitoite/Release/Refinement/HandlerGeneral.lean`: `clause_closed`

旧:

```lean
private theorem clause_closed {cs : List Clause} {op ar nty body nt nv}
    (h : Clause.ClosedList nt nv cs) (hc : Clause.mk op ar nty body ∈ cs) :
    body.ClosedAt (nt+nty) (nv+ar+1)
```

新:

```lean
private theorem clause_closed {cs : List Clause} {op ar nty body nt nv nr nrange}
    (h : Clause.ClosedList nt nv cs nr) (hc : Clause.mk op ar nty body nrange ∈ cs) :
    body.ClosedAt (nt+nty) (nv+ar+1) (nr+nrange)
```

## `formal/Benitoite/Release/Refinement/HandlerGeneral.lean`: `clause_rangesScoped`

旧:

```lean
private theorem clause_rangesScoped {cs : List Clause} {op ar nty body nr}
    (h : Clause.RangesScopedList nr cs) (hc : Clause.mk op ar nty body ∈ cs) :
    body.RangesScoped nr
```

新:

```lean
private theorem clause_rangesScoped {cs : List Clause} {op ar nty body nr nrange}
    (h : Clause.RangesScopedList nr cs) (hc : Clause.mk op ar nty body nrange ∈ cs) :
    body.RangesScoped (nr+nrange)
```

## `formal/Benitoite/Release/Refinement/MainProgress.lean`: `operation_effect`

旧:

```lean
private theorem operation_effect {P B σ Eb q k μ o ts ws}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (h : StateTyE P B σ Eb (.run q k μ)) (hv : q.view = .app (.op o ts) ws) :
    ∃ Ψ R a b e od jx, ContTy P B σ Ψ R e k a b Eb none ∧ P.ops o = some od ∧
      e.mem (.name od.eff jx)
```

新:

```lean
private theorem operation_effect {P B σ Eb q k μ o ts ixs ws}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (h : StateTyE P B σ Eb (.run q k μ)) (hv : q.view = .app (.op o ts ixs) ws) :
    ∃ Ψ R a b e od jx, ContTy P B σ Ψ R e k a b Eb none ∧ P.ops o = some od ∧
      e.mem (.name od.eff jx)
```

## 新規の補題（旧には同名の定理なし）

### `formal/Benitoite/Release/Refinement/HandlerCalls.lean`: `op_inv_ranges`

```lean
private theorem op_inv_ranges {P B Ψ Q C Γ Φ v T o ts ixs}
    (h : HasTypeVQ P B Ψ Q C Γ Φ v T) (hv : v = .op o ts ixs) :
    ∃ od u rs, P.ops o = some od ∧ ixs = rs.map RangeIx.fixed ∧
      RangesFit rs od.rkinds ∧
      SignatureInstance P C Γ (od.instTel rs) (List.replicate od.tparams.length .value) ts [] ∧
      T.fnCore = some u ∧ TelClosure P Γ Φ (instantiatedTel (od.instTel rs) ts []) u
```

### `formal/Benitoite/Release/Refinement/HandlerCalls.lean`: `HasTypeVQ.op_signature_ranges`

```lean
theorem HasTypeVQ.op_signature_ranges {P B Ψ Q C Γ Φ o ts ixs a}
    (h : HasTypeVQ P B Ψ Q C Γ Φ (.op o ts ixs) a) :
    ∃ od rs, P.ops o = some od ∧ ixs = rs.map RangeIx.fixed ∧
      RangesFit rs od.rkinds ∧
      SignatureInstance P C Γ (od.instTel rs) (List.replicate od.tparams.length .value) ts []
```

### `formal/Benitoite/Release/Refinement/HandlerCalls.lean`: `HasTypeVQ.op_typeScope_ranges`

```lean
theorem HasTypeVQ.op_typeScope_ranges {P B Ψ Q C Γ Φ o ts ixs a}
    (h : HasTypeVQ P B Ψ Q C Γ Φ (.op o ts ixs) a) :
    ∀ t ∈ ts, t.WF 0 C.length Γ.length ∧ Ordinary t
```

### `formal/Benitoite/Release/Refinement/HandlerCalls.lean`: `operation_call_aux_ranges`

```lean
private theorem operation_call_aux_ranges {P B Ψ Q C Γ Φ R code a e L o ws od ts rs}
    (h : HasTypeCQ P B Ψ Q C Γ Φ R code a e L)
    (hQ : Q = Qempty) (hC : C = []) (hΓ : Γ = []) (hΦ : Φ = [])
    (hc : code = .app (.op o ts (rs.map RangeIx.fixed)) ws) (hd : P.ops o = some od) :
    ∃ r f, HasTypeTelArgsQ P B Ψ Qempty [] [] [] ws
      (instantiatedTel (od.instTel rs) ts []) r f ∧ Ty.LeQ P [] [] r a ∧ Eff.Covers [] [] e f
```

### `formal/Benitoite/Release/Refinement/HandlerCalls.lean`: `HasTypeCQ.operation_call_all_ranges`

```lean
theorem HasTypeCQ.operation_call_all_ranges {P B Ψ R o ws a e L od ts rs}
    (h : HasTypeCQ P B Ψ Qempty [] [] [] R (.app (.op o ts (rs.map RangeIx.fixed)) ws) a e L)
    (hd : P.ops o = some od) :
    ∃ r f, HasTypeTelArgsQ P B Ψ Qempty [] [] [] ws
      (instantiatedTel (od.instTel rs) ts []) r f ∧
      Ty.LeQ P [] [] r a ∧ Eff.Covers [] [] e f
```

### `formal/Benitoite/Release/Refinement/MainProgress.lean`: `StateTyE.operation_progress_ranges`

```lean
theorem StateTyE.operation_progress_ranges {P B σ Eb q k μ o ts ixs ws}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hdecl : P.EffectsOk B) (hB : B.CoreAssumptions P)
    (hEb : BuiltinOnly P B Eb) (h : StateTyE P B σ Eb (.run q k μ))
    (hv : q.view = .app (.op o ts ixs) ws) :
    ∃ l s', Step P B σ (.run q k μ) l s'
```

### `formal/Benitoite/Release/Refinement/ProgramWellFormed.lean`: `OpDecl.Scoped.no_ranges`

```lean
theorem OpDecl.Scoped.no_ranges {P : Program} {od : OpDecl}
    (h : od.Scoped P) (hk : od.rkinds = []) :
    NamesWF od.names od.params ∧
      (∀ p ∈ od.dictParams, p.2 < od.tparams.length) ∧
      od.params.take od.dictParams.length = od.dictParams.map (fun p => .dict p.1 (.tvar p.2)) ∧
      SignatureScoped P (TypeCtx.values od.tparams) 0 od.tel
```

### `formal/Benitoite/Release/Refinement/ProgramWellFormed.lean`: `Program.WellFormed.op_scoped_no_ranges`

```lean
theorem Program.WellFormed.op_scoped_no_ranges {P : Program} (hP : P.WellFormed)
    {o : OpName} {od : OpDecl} (ho : P.ops o = some od) (hk : od.rkinds = []) :
    NamesWF od.names od.params ∧
      (∀ p ∈ od.dictParams, p.2 < od.tparams.length) ∧
      od.params.take od.dictParams.length = od.dictParams.map (fun p => .dict p.1 (.tvar p.2)) ∧
      SignatureScoped P (TypeCtx.values od.tparams) 0 od.tel
```

### `formal/Benitoite/Release/Refinement/RangeClauseContracts.lean`: `OpDecl.rangeEff_top`

```lean
theorem OpDecl.rangeEff_top (od : OpDecl) (rs : List RangeExpr) :
    rangeEff rs (.mk (fun a => match a with
      | .name n (.fixed .top) => decide (n = od.eff) | _ => false) []) =
      (.mk (fun a => match a with
        | .name n (.fixed .top) => decide (n = od.eff) | _ => false) [] : Eff)
```

### `formal/Benitoite/Release/Refinement/RangeClauseContracts.lean`: `OpDecl.sigR_instTel_top`

```lean
theorem OpDecl.sigR_instTel_top (od : OpDecl) (rs : List RangeExpr) :
    od.instTel rs = signatureTel (od.sigR rs).names (od.sigR rs).params (od.sigR rs).ret
      (.mk (fun a => match a with
        | .name n (.fixed .top) => decide (n = od.eff) | _ => false) [])
```

### `formal/Benitoite/Release/Refinement/RangeClauseContracts.lean`: `HasTypeClausesQ.user_clause_selected_ranges`

```lean
theorem HasTypeClausesQ.user_clause_selected_ranges
    {P B Ψ Q C Γ Φ Δ R eb cs t ε o od c rs}
    (h : HasTypeClausesQ P B Ψ Q C Γ Φ R eb cs t ε Δ)
    (hd : P.ops o = some od) (hr : RangesFit rs od.rkinds)
    (hc : findClause cs (.user o) = some c) :
    ∃ body, c = .mk (.user o) od.params.length od.tparams.length body od.rkinds.length ∧
      NamesWF od.names od.params ∧ (od.sigR rs).WF ∧
      HasTypeCQ P B (hideBuilders Ψ) Q ((od.sigR rs).tparams++C) ((od.sigR rs).context Γ t ε)
        (liftMany ((od.sigR rs).params.length+1) Φ)
        (R.map (fun r => (shiftTypes (od.sigR rs).tparams.length 0 r).shiftV ((od.sigR rs).params.length+1) 0))
        (body.instR rs) ((shiftTypes (od.sigR rs).tparams.length 0 t).shiftV ((od.sigR rs).params.length+1) 0)
        ((shiftRowsTypes (od.sigR rs).tparams.length 0 ε).shiftV ((od.sigR rs).params.length+1) 0) []
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_types_closed`

```lean
private theorem runtime_types_closed {n m nt nv : Nat} {as : List Ty} {ρ : Nat → RangeIx}
    (h : ∀ a ∈ as, a.WF n nt nv) (hρ : RangeMapOk n m ρ) :
    ∀ a ∈ as.map (Ty.mapRanges ρ), a.WF m nt nv
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_rows_closed`

```lean
private theorem runtime_rows_closed {n m nt nv : Nat} {es : List Eff} {ρ : Nat → RangeIx}
    (h : ∀ e ∈ es, Eff.WF n nt nv e ∧ e.Canonical) (hρ : RangeMapOk n m ρ) :
    ∀ e ∈ es.map (Eff.mapRanges ρ), Eff.WF m nt nv e ∧ e.Canonical
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_arguments_closed`

```lean
private theorem runtime_arguments_closed {n m : Nat} {args : List RangeIx} {ρ : Nat → RangeIx}
    (h : ∀ ix ∈ args, ix.WF n ∧ ∀ r, ix = .fixed r → r.WF)
    (hρ : RangeMapOk n m ρ) :
    ∀ ix ∈ args.map (mapIx ρ), ix.WF m ∧ ∀ r, ix = .fixed r → r.WF
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_builder_closed`

```lean
private theorem runtime_builder_closed {n m nt nv : Nat} {k : BuilderKind} {ρ : Nat → RangeIx}
    (h : match k with | .list a => a.WF n nt nv | _ => True) (hρ : RangeMapOk n m ρ) :
    match k.mapRangesN ρ with | .list a => a.WF m nt nv | _ => True
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_tel_binders`

```lean
private theorem runtime_tel_binders (t : Tel) (ρ : Nat → RangeIx) :
    telBinders (Tel.mapRanges ρ t) = telBinders t
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Val.ClosedAt.mapRangesN_of`

```lean
theorem Val.ClosedAt.mapRangesN_of {n m nt nv : Nat} {v : Val} {ρ : Nat → RangeIx}
      (h : v.ClosedAt nt nv n) (hρ : RangeMapOk n m ρ) :
      (v.mapRangesN ρ).ClosedAt nt nv m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Val.ClosedList.mapRangesListN_of`

```lean
theorem Val.ClosedList.mapRangesListN_of {n m nt nv : Nat} {vs : List Val} {ρ : Nat → RangeIx}
      (h : Val.ClosedList nt nv vs n) (hρ : RangeMapOk n m ρ) :
      Val.ClosedList nt nv (Val.mapRangesListN ρ vs) m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Comp.ClosedAt.mapRangesN_of`

```lean
theorem Comp.ClosedAt.mapRangesN_of {n m nt nv : Nat} {c : Comp} {ρ : Nat → RangeIx}
      (h : c.ClosedAt nt nv n) (hρ : RangeMapOk n m ρ) :
      (c.mapRangesN ρ).ClosedAt nt nv m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Arm.ClosedList.mapRangesListN_of`

```lean
theorem Arm.ClosedList.mapRangesListN_of {n m nt nv : Nat} {arms : List Arm} {ρ : Nat → RangeIx}
      (h : Arm.ClosedList nt nv arms n) (hρ : RangeMapOk n m ρ) :
      Arm.ClosedList nt nv (Arm.mapRangesListN ρ arms) m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Clause.ClosedList.mapRangesListN_of`

```lean
theorem Clause.ClosedList.mapRangesListN_of {n m nt nv : Nat} {cs : List Clause} {ρ : Nat → RangeIx}
      (h : Clause.ClosedList nt nv cs n) (hρ : RangeMapOk n m ρ) :
      Clause.ClosedList nt nv (Clause.mapRangesListN ρ cs) m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Val.ClosedAt.instR`

```lean
theorem Val.ClosedAt.instR {nr nt nv : Nat} {v : Val} {rs : List RangeExpr}
    (h : v.ClosedAt nt nv nr) (hn : rs.length = nr)
    (hr : ∀ r ∈ rs, r.WF ∧ r.Canonical) : (v.instR rs).ClosedAt nt nv 0
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Comp.ClosedAt.instR`

```lean
theorem Comp.ClosedAt.instR {nr nt nv : Nat} {c : Comp} {rs : List RangeExpr}
    (h : c.ClosedAt nt nv nr) (hn : rs.length = nr)
    (hr : ∀ r ∈ rs, r.WF ∧ r.Canonical) : (c.instR rs).ClosedAt nt nv 0
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Val.Adequate.mapRangesN`

```lean
theorem Val.Adequate.mapRangesN {σ : PathEnv} {v : Val} (h : v.Adequate σ) (ρ : Nat → RangeIx) :
      (v.mapRangesN ρ).Adequate σ
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `adequateVals_mapRangesListN`

```lean
theorem adequateVals_mapRangesListN {σ : PathEnv} {vs : List Val} (h : adequateVals σ vs)
      (ρ : Nat → RangeIx) : adequateVals σ (Val.mapRangesListN ρ vs)
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Comp.Adequate.mapRangesN`

```lean
theorem Comp.Adequate.mapRangesN {σ : PathEnv} {c : Comp} (h : c.Adequate σ) (ρ : Nat → RangeIx) :
      (c.mapRangesN ρ).Adequate σ
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `adequateArms_mapRangesListN`

```lean
theorem adequateArms_mapRangesListN {σ : PathEnv} {arms : List Arm} (h : adequateArms σ arms)
      (ρ : Nat → RangeIx) : adequateArms σ (Arm.mapRangesListN ρ arms)
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `adequateClauses_mapRangesListN`

```lean
theorem adequateClauses_mapRangesListN {σ : PathEnv} {cs : List Clause} (h : adequateClauses σ cs)
      (ρ : Nat → RangeIx) : adequateClauses σ (Clause.mapRangesListN ρ cs)
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Val.Adequate.instR`

```lean
theorem Val.Adequate.instR {σ : PathEnv} {v : Val} (h : v.Adequate σ) (rs : List RangeExpr) :
    (v.instR rs).Adequate σ
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Comp.Adequate.instR`

```lean
theorem Comp.Adequate.instR {σ : PathEnv} {c : Comp} (h : c.Adequate σ) (rs : List RangeExpr) :
    (c.instR rs).Adequate σ
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_range_ix`

```lean
private theorem runtime_range_ix {n m : Nat} {ρ : Nat → RangeIx}
    (hρ : ∀ i, i < n → (ρ i).WF m) {ix : RangeIx} (h : ix.WF n) :
    (mapIx ρ ix).WF m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_range_lift`

```lean
private theorem runtime_range_lift {n m : Nat} {ρ : Nat → RangeIx}
    (hρ : ∀ i, i < n → (ρ i).WF m) (k : Nat) :
    ∀ i, i < n + k → (liftRanges k ρ i).WF (m + k)
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_raw_type_ranges`

```lean
private theorem runtime_raw_type_ranges {n m : Nat} {ρ : Nat → RangeIx} (a : Ty)
      (h : a.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
      (a.rawMapRanges ρ).RangesScoped m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_raw_types_ranges`

```lean
private theorem runtime_raw_types_ranges {n m : Nat} {ρ : Nat → RangeIx} (as : List Ty)
      (h : rangesScopedTypes n as) (hρ : ∀ i, i < n → (ρ i).WF m) :
      rangesScopedTypes m (mapRangesTys ρ as)
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_raw_row_ranges`

```lean
private theorem runtime_raw_row_ranges {n m : Nat} {ρ : Nat → RangeIx} (e : Eff)
      (h : e.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
      (e.rawMapRanges ρ).RangesScoped m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_raw_tel_ranges`

```lean
private theorem runtime_raw_tel_ranges {n m : Nat} {ρ : Nat → RangeIx} (t : Tel)
      (h : t.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
      (t.rawMapRanges ρ).RangesScoped m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_type_ranges`

```lean
private theorem runtime_type_ranges {n m : Nat} {ρ : Nat → RangeIx} {a : Ty}
    (h : a.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
    (a.mapRanges ρ).RangesScoped m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_types_ranges`

```lean
private theorem runtime_types_ranges {n m : Nat} {ρ : Nat → RangeIx} {as : List Ty}
    (h : ∀ a ∈ as, a.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
    ∀ a ∈ as.map (Ty.mapRanges ρ), a.RangesScoped m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_rows_ranges`

```lean
private theorem runtime_rows_ranges {n m : Nat} {ρ : Nat → RangeIx} {es : List Eff}
    (h : ∀ e ∈ es, e.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
    ∀ e ∈ es.map (Eff.mapRanges ρ), e.RangesScoped m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_arguments_ranges`

```lean
private theorem runtime_arguments_ranges {n m : Nat} {ρ : Nat → RangeIx} {rs : List RangeIx}
    (h : ∀ ix ∈ rs, ix.WF n) (hρ : ∀ i, i < n → (ρ i).WF m) :
    ∀ ix ∈ rs.map (mapIx ρ), ix.WF m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_builder_ranges`

```lean
private theorem runtime_builder_ranges {n m : Nat} {ρ : Nat → RangeIx} {k : BuilderKind}
    (h : k.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
    (k.mapRangesN ρ).RangesScoped m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Val.RangesScoped.mapRangesN_of`

```lean
theorem Val.RangesScoped.mapRangesN_of {n m : Nat} {v : Val} {ρ : Nat → RangeIx}
      (h : v.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
      (v.mapRangesN ρ).RangesScoped m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Val.RangesScopedList.mapRangesListN_of`

```lean
theorem Val.RangesScopedList.mapRangesListN_of {n m : Nat} {vs : List Val} {ρ : Nat → RangeIx}
      (h : Val.RangesScopedList n vs) (hρ : ∀ i, i < n → (ρ i).WF m) :
      Val.RangesScopedList m (Val.mapRangesListN ρ vs)
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Comp.RangesScoped.mapRangesN_of`

```lean
theorem Comp.RangesScoped.mapRangesN_of {n m : Nat} {c : Comp} {ρ : Nat → RangeIx}
      (h : c.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
      (c.mapRangesN ρ).RangesScoped m
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Arm.RangesScopedList.mapRangesListN_of`

```lean
theorem Arm.RangesScopedList.mapRangesListN_of {n m : Nat} {arms : List Arm} {ρ : Nat → RangeIx}
      (h : Arm.RangesScopedList n arms) (hρ : ∀ i, i < n → (ρ i).WF m) :
      Arm.RangesScopedList m (Arm.mapRangesListN ρ arms)
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Clause.RangesScopedList.mapRangesListN_of`

```lean
theorem Clause.RangesScopedList.mapRangesListN_of {n m : Nat} {cs : List Clause} {ρ : Nat → RangeIx}
      (h : Clause.RangesScopedList n cs) (hρ : ∀ i, i < n → (ρ i).WF m) :
      Clause.RangesScopedList m (Clause.mapRangesListN ρ cs)
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `runtime_rangeAt_wf`

```lean
private theorem runtime_rangeAt_wf (rs : List RangeExpr) :
    ∀ i, i < rs.length → (rangeAt 0 rs i).WF 0
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Val.RangesScoped.instR`

```lean
theorem Val.RangesScoped.instR {nr : Nat} {v : Val} {rs : List RangeExpr}
    (h : v.RangesScoped nr) (hn : rs.length = nr) : (v.instR rs).RangesScoped 0
```

### `formal/Benitoite/Release/Refinement/RuntimeRangeClosure.lean`: `Comp.RangesScoped.instR`

```lean
theorem Comp.RangesScoped.instR {nr : Nat} {c : Comp} {rs : List RangeExpr}
    (h : c.RangesScoped nr) (hn : rs.length = nr) : (c.instR rs).RangesScoped 0
```

### `formal/Benitoite/Release/Refinement/TypeSubstCallSites.lean`: `HasTypeVQ.op_body_input_ranges`

```lean
theorem HasTypeVQ.op_body_input_ranges {P B Ψ Q C Γ Φ v a o ts ixs od}
    (h : HasTypeVQ P B Ψ Q C Γ Φ v a) (hC : C = []) (hΓ : Γ = []) (hv : v = .op o ts ixs)
    (hl : P.ops o = some od) : TypeSubstInput P B (TypeCtx.values od.tparams) [] ts []
```

### `formal/Benitoite/Release/Refinement/TypeSubstCallSites.lean`: `type_subst_op_body_ranges`

```lean
theorem type_subst_op_body_ranges {P B Ψ Q Φ0 Γ Φ t e ts callerTy o od rs} {body : Comp} {R : Option Ty} {sg : OpSig}
    (hf : P.WellFormed ∧ P.WellTyped B ∧ B.CoreAssumptions P ∧ Ψ.WF)
    (hcall : HasTypeVQ P B Ψ Q [] [] Φ0 (.op o ts (rs.map RangeIx.fixed)) callerTy)
    (hd : P.ops o = some od) (hsg : sg = od.sigR rs)
    (hb : HasTypeCQ P B (hideBuilders Ψ) Q sg.tparams (sg.context Γ t e)
      (liftMany (sg.params.length+1) Φ)
      (R.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0)) (body.instR rs)
      ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
      ((shiftRowsTypes sg.tparams.length 0 e).shiftV (sg.params.length+1) 0) []) :
    HasTypeCQ P B (hideBuilders Ψ) Q [] ((sg.context Γ t e).bindTypes (typeEnvAt 0 ts []))
      (liftMany (sg.params.length+1) Φ)
      ((R.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0)).map (Ty.substAt 0 ts []))
      ((body.instR rs).substTy ts [])
      (((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0).substAt 0 ts [])
      (Eff.substAt 0 ts [] ((shiftRowsTypes sg.tparams.length 0 e).shiftV (sg.params.length+1) 0)) []
```

## 証明を変更した既存公開入口（旧・新の言明は同一）

### `HandlerCalls.lean: HasTypeVQ.op_signature`

旧・新共通:

```lean
theorem HasTypeVQ.op_signature {P B Ψ Q C Γ Φ o ts a}
    (h : HasTypeVQ P B Ψ Q C Γ Φ (.op o ts) a) :
    ∃ od, P.ops o = some od ∧
      SignatureInstance P C Γ od.tel (List.replicate od.tparams.length .value) ts []
```

### `HandlerCalls.lean: HasTypeVQ.op_typeScope`

旧・新共通:

```lean
theorem HasTypeVQ.op_typeScope {P B Ψ Q C Γ Φ o ts a}
    (h : HasTypeVQ P B Ψ Q C Γ Φ (.op o ts) a) :
    ∀ t ∈ ts, t.WF 0 C.length Γ.length ∧ Ordinary t
```

### `HandlerCalls.lean: HasTypeCQ.operation_call_all`

旧・新共通:

```lean
theorem HasTypeCQ.operation_call_all {P B Ψ R o ws a e L od ts}
    (h : HasTypeCQ P B Ψ Qempty [] [] [] R (.app (.op o ts) ws) a e L)
    (hd : P.ops o = some od) :
    ∃ r f, HasTypeTelArgsQ P B Ψ Qempty [] [] [] ws
      (instantiatedTel od.tel ts []) r f ∧
      Ty.LeQ P [] [] r a ∧ Eff.Covers [] [] e f
```

### `TypeSubstCallSites.lean: HasTypeVQ.op_body_input`

旧・新共通:

```lean
theorem HasTypeVQ.op_body_input {P B Ψ Q C Γ Φ v a o ts od}
    (h : HasTypeVQ P B Ψ Q C Γ Φ v a) (hC : C = []) (hΓ : Γ = []) (hv : v = .op o ts)
    (hl : P.ops o = some od) : TypeSubstInput P B (TypeCtx.values od.tparams) [] ts []
```

### `TypeSubstCallSites.lean: type_subst_op_body`

旧・新共通:

```lean
theorem type_subst_op_body {P B Ψ Q Φ0 Γ Φ body t e ts callerTy o eb} {R : Option Ty} {sg : OpSig}
    (hf : P.WellFormed ∧ P.WellTyped B ∧ B.CoreAssumptions P ∧ Ψ.WF)
    (hcall : HasTypeVQ P B Ψ Q [] [] Φ0 (.op o ts) callerTy)
    (hselected : ClauseSig P B eb (.user o) sg)
    (hb : HasTypeCQ P B (hideBuilders Ψ) Q sg.tparams (sg.context Γ t e)
      (liftMany (sg.params.length+1) Φ)
      (R.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0)) body
      ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
      ((shiftRowsTypes sg.tparams.length 0 e).shiftV (sg.params.length+1) 0) []) :
    HasTypeCQ P B (hideBuilders Ψ) Q [] ((sg.context Γ t e).bindTypes (typeEnvAt 0 ts []))
      (liftMany (sg.params.length+1) Φ)
      ((R.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0)).map (Ty.substAt 0 ts []))
      (body.substTy ts [])
      (((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0).substAt 0 ts [])
      (Eff.substAt 0 ts [] ((shiftRowsTypes sg.tparams.length 0 e).shiftV (sg.params.length+1) 0)) []
```

### `HandlerGeneral.lean: StateTyE.operation_all_ranges`

旧・新共通:

```lean
theorem StateTyE.operation_all_ranges {P B σ Eb q o ts rs ws k μ k1 cs k2 c l hcap}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (h : StateTyE P B σ Eb (.run q k μ)) (hv : q.view = .app (.op o ts (List.map RangeIx.fixed rs)) ws)
    (hsp : SplitAt (.user o) k k1 hcap cs k2) (hc : findClause cs (.user o) = some c)
    (hf : μ l = none) :
    StateTyE P B σ Eb (.run (.mk (hcap.extendMany (ws ++ [.loc l])) ((c.body.instR rs).substTy ts []))
      (.drop l :: k2) (μ.set l (.cont (k1 ++ [.handleF hcap cs]))))
```

### `HandlerGeneral.lean: StateTyE.operation_all`

旧・新共通:

```lean
theorem StateTyE.operation_all {P B σ Eb q o ts ws k μ k1 cs k2 c l hcap}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (h : StateTyE P B σ Eb (.run q k μ)) (hv : q.view = .app (.op o ts) ws)
    (hsp : SplitAt (.user o) k k1 hcap cs k2) (hc : findClause cs (.user o) = some c)
    (hf : μ l = none) :
    StateTyE P B σ Eb (.run (.mk (hcap.extendMany (ws ++ [.loc l])) (c.body.substTy ts []))
      (.drop l :: k2) (μ.set l (.cont (k1 ++ [.handleF hcap cs]))))
```

### `HandlerGeneral.lean: StateTyE.operation_primitive`

旧・新共通:

```lean
theorem StateTyE.operation_primitive {P B σ Eb q b s ts es rs ws k μ k1 cs k2 c l hcap}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hdecl : P.EffectsOk B)
    (h : StateTyE P B σ Eb (.run q k μ)) (hv : q.view = .app (.prim b ts es (List.map RangeIx.fixed rs)) ws)
    (hsig : B.sig b = some s) (hkind : s.kind = .io ∨ s.kind = .exit)
    (hsp : SplitAt (.prim b) k k1 hcap cs k2) (hc : findClause cs (.prim b) = some c)
    (hf : μ l = none) :
    StateTyE P B σ Eb (.run (.mk (hcap.extendMany (ws ++ [.loc l])) (c.body.substTy ts []))
      (.drop l :: k2) (μ.set l (.cont (k1 ++ [.handleF hcap cs]))))
```

### `MainProgress.lean: StateTyE.operation_progress`

旧・新共通:

```lean
theorem StateTyE.operation_progress {P B σ Eb q k μ o ts ws}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hdecl : P.EffectsOk B) (hB : B.CoreAssumptions P)
    (hEb : BuiltinOnly P B Eb) (h : StateTyE P B σ Eb (.run q k μ))
    (hv : q.view = .app (.op o ts) ws) :
    ∃ l s', Step P B σ (.run q k μ) l s'
```

### `MainProgress.lean: StateTyE.app_progress`

旧・新共通:

```lean
theorem StateTyE.app_progress {P B σ Eb q k μ f ws}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hdecl : P.EffectsOk B) (hB : B.CoreAssumptions P)
    (hEb : BuiltinOnly P B Eb) (h : StateTyE P B σ Eb (.run q k μ)) (hv : q.view = .app f ws) :
    ∃ l s', Step P B σ (.run q k μ) l s'
```

