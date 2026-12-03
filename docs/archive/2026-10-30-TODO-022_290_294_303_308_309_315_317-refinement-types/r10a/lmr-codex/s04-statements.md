# 段04の言明の差

基準: `c25cf17a3`。旧の署名を変えた全定理と新規定理を記す。

## HandlerContracts.lean: ClauseSig.of_opSig

旧:

```lean
theorem ClauseSig.of_opSig {P B e o sg} (h : opSig P B o=some sg)
    (hr : ∀ (b : PrimName) (s : PrimSig), o = .prim b → B.sig b = some s →
      s.tel.RowsIn (· < s.neffs)) : ClauseSig P B e o sg
```

新:

```lean
theorem ClauseSig.of_opSig {P B e o sg} (h : opSig P B o=some sg)
    (hr : ∀ (b : PrimName) (s : PrimSig), o = .prim b → B.sig b = some s →
      s.tel.RowsIn (· < s.neffs))
    (hu : ∀ name od, o = .user name → P.ops name = some od → od.rkinds = []) : ClauseSig P B e o sg
```

## Surface/OpenSurfaceCalls.lean: op_core

旧:

```lean
theorem op_core {P B ks Q C Γ Φ o od ts} {D : Declarations}
    (ho : D.ops o = some od) (hn : NamesWF od.names od.params)
    (hsc : od.tel.RangesScoped 0) (hw : od.tel.WF 0 od.tparams.length 0)
    (ha : Satisfies B ks C ts od.tparams)
    (hs : Signature D.core ks C Γ od.tel (List.replicate od.tparams.length .value) ts [])
    (hR : D.Realizes P) (σ : Instance ks) :
    HasTypeVQ P B StoreTy.empty Q C (rangeCtx σ.val Γ) Φ
      ((Val.op o ts).instR σ.val)
      (.dependentFn (rangeTel σ.val (instantiatedTel od.tel ts [])))
```

新:

```lean
theorem op_core {P B ks Q C Γ Φ o od ts} {D : Declarations}
    (ho : D.ops o = some od) (hn : NamesWF od.names od.params)
    (hsc : od.tel.RangesScoped 0) (hw : od.tel.WF 0 od.tparams.length 0)
    (ha : Satisfies B ks C ts od.tparams)
    (hs : Signature D.core ks C Γ od.tel (List.replicate od.tparams.length .value) ts [])
    (hkr : od.rkinds = []) (hR : D.Realizes P) (σ : Instance ks) :
    HasTypeVQ P B StoreTy.empty Q C (rangeCtx σ.val Γ) Φ
      ((Val.op o ts).instR σ.val)
      (.dependentFn (rangeTel σ.val (instantiatedTel od.tel ts [])))
```

## Surface/OpenSurfaceCalls.lean: meth_head_glue_core

旧:

```lean
theorem meth_head_glue_core {P B ks Q C Γ Γ0 k0 Γ' Φ' L k d cl τ cd m ms ss es us ws r e b ε}
    {D : Declarations} {R : Option Ty}
    (hd : DictEv.HasType D B ks C Γ d (.dict cl τ)) (hcl : D.classes cl = some cd)
    (hms : cd.methods m = some ms) (hn : NamesWF ms.names ms.params)
    (hsat : Satisfies B ks C ss (TypeCtx.constraints ms.tparams))
    (hsc : ms.tel.RangesScoped 0) (hw : ms.tel.WF 0 (ms.tparams.length + 1) 0)
    (hsi : Signature D.core ks C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es)
    (hrows : MethodRows ks C Γ.length Q ms es)
    (hR : D.Realizes P) (hA : Builtins.ValueAssumptions P B)
    (hm : ShiftMap k 0 Γ Γ') (hm0 : ShiftMap k0 0 Γ0 Γ')
    (hv : ValsTel D B ks C Γ0 k0 Γ' Φ'
      (us.map (fun d => d.toVal.rename (· + k)) ++ ws)
      (Tel.shiftV k 0 (instantiatedTel ms.tel (ss ++ [τ]) es)) r e)
    (hle : Ty.LeQ D.core Γ' Φ' r b) (hc : Eff.Covers Γ' Φ' ε e)
    (hb : Ty.AnnotationR D.core ks C Γ' b) (σ : Instance ks) :
    HasTypeCQ P B StoreTy.empty Q C (rangeCtx σ.val Γ') Φ' (R.map (rangeTy σ.val))
      ((((CallHead.meth d.toVal m ss es (DictEv.toValList us)).rename (· + k)).apply ws).instR σ.val)
      (rangeTy σ.val b) (rangeEff σ.val ε) (rangeLocal σ.val L)
```

新:

```lean
theorem meth_head_glue_core {P B ks Q C Γ Γ0 k0 Γ' Φ' L k d cl τ cd m ms ss es us ws r e b ε}
    {D : Declarations} {R : Option Ty}
    (hd : DictEv.HasType D B ks C Γ d (.dict cl τ)) (hcl : D.classes cl = some cd)
    (hms : cd.methods m = some ms) (hn : NamesWF ms.names ms.params)
    (hsat : Satisfies B ks C ss (TypeCtx.constraints ms.tparams))
    (hsc : ms.tel.RangesScoped 0) (hw : ms.tel.WF 0 (ms.tparams.length + 1) 0)
    (hsi : Signature D.core ks C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es)
    (hrows : MethodRows ks C Γ.length Q ms es)
    (hkr : ms.rkinds = []) (hR : D.Realizes P) (hA : Builtins.ValueAssumptions P B)
    (hm : ShiftMap k 0 Γ Γ') (hm0 : ShiftMap k0 0 Γ0 Γ')
    (hv : ValsTel D B ks C Γ0 k0 Γ' Φ'
      (us.map (fun d => d.toVal.rename (· + k)) ++ ws)
      (Tel.shiftV k 0 (instantiatedTel ms.tel (ss ++ [τ]) es)) r e)
    (hle : Ty.LeQ D.core Γ' Φ' r b) (hc : Eff.Covers Γ' Φ' ε e)
    (hb : Ty.AnnotationR D.core ks C Γ' b) (σ : Instance ks) :
    HasTypeCQ P B StoreTy.empty Q C (rangeCtx σ.val Γ') Φ' (R.map (rangeTy σ.val))
      ((((CallHead.meth d.toVal m ss es (DictEv.toValList us)).rename (· + k)).apply ws).instR σ.val)
      (rangeTy σ.val b) (rangeEff σ.val ε) (rangeLocal σ.val L)
```

## TypeSubstCalls.lean: op_subst

旧:

```lean
private theorem op_subst {P B Ψ Q C Γ Φ v a} (h : HasTypeVQ P B Ψ Q C Γ Φ v a) :
    ∀ {C0 C1 o us ts es Q'}, C = C1 ++ C0 → v = .op o us →
    (P.WellFormed ∧ P.WellTyped B ∧ B.CoreAssumptions P ∧ Ψ.WF) →
    TypeSubstInput P B C0 C1 ts es → RowTransport Q Q' es →
    HasTypeVQ P B Ψ Q' C1 (Γ.bindTypes (typeEnvAt C1.length ts es)) Φ
      ((Val.op o us).substTyAt C1.length ts es) (a.substAt C1.length ts es)
```

新:

```lean
private theorem op_subst {P B Ψ Q C Γ Φ v a} (h : HasTypeVQ P B Ψ Q C Γ Φ v a) :
    ∀ {C0 C1 o us ranges ts es Q'}, C = C1 ++ C0 → v = .op o us ranges →
    (P.WellFormed ∧ P.WellTyped B ∧ B.CoreAssumptions P ∧ Ψ.WF) →
    TypeSubstInput P B C0 C1 ts es → RowTransport Q Q' es →
    HasTypeVQ P B Ψ Q' C1 (Γ.bindTypes (typeEnvAt C1.length ts es)) Φ
      ((Val.op o us ranges).substTyAt C1.length ts es) (a.substAt C1.length ts es)
```

## TypeSubstCalls.lean: HasTypeCQ.type_subst_meth

旧:

```lean
theorem HasTypeCQ.type_subst_meth {P B} {Ψ : StoreTy}
    {Q Q' C0 C1 Γ Φ} {R : Option Ty} {L : LocalCtx}
    {v cl τ cd m ms ss fs ws as a e ts es}
    (hf : P.WellFormed ∧ P.WellTyped B ∧ B.CoreAssumptions P ∧ Ψ.WF)
    (hi : TypeSubstInput P B C0 C1 ts es) (hq : RowTransport Q Q' es)
    (hc : P.classes cl = some cd) (hm : cd.methods m = some ms)
    (hn : NamesWF ms.names ms.params)
    (hs : SatAll B (C1 ++ C0) ss (TypeCtx.constraints ms.tparams))
    (hsi : SignatureInstance P (C1 ++ C0) Γ ms.tel
      (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) fs)
    (hr : MethodRowsAdmissible (C1 ++ C0) Γ.length Q ms fs)
    (ha : Tel.arguments (instantiatedTel ms.tel (ss ++ [τ]) fs) ws = some (as, a, e))
    (hann : Ty.Annotation P (C1 ++ C0) Γ a)
    (ihv : HasTypeVQ P B Ψ Q' C1 (Γ.bindTypes (typeEnvAt C1.length ts es)) Φ
      (v.substTyAt C1.length ts es) ((Ty.dict cl τ).substAt C1.length ts es))
    (ihws : HasTypeVsQ P B Ψ Q' C1 (Γ.bindTypes (typeEnvAt C1.length ts es)) Φ
      (ws.map (Val.substTyAt C1.length ts es)) (as.map (Ty.substAt C1.length ts es))) :
    HasTypeCQ P B Ψ Q' C1 (Γ.bindTypes (typeEnvAt C1.length ts es)) Φ
      (R.map (Ty.substAt C1.length ts es))
      ((Comp.meth v m ss fs ws).substTyAt C1.length ts es)
      (a.substAt C1.length ts es) (Eff.substAt C1.length ts es e)
      (L.map (Option.map (fun b => match b with
        | .list a => .list (a.substAt C1.length ts es) | .string => .string | .bytes => .bytes)))
```

新:

```lean
theorem HasTypeCQ.type_subst_meth {P B} {Ψ : StoreTy}
    {Q Q' C0 C1 Γ Φ} {R : Option Ty} {L : LocalCtx}
    {v cl τ cd m ms ss fs ws as a e ts es}
    (hf : P.WellFormed ∧ P.WellTyped B ∧ B.CoreAssumptions P ∧ Ψ.WF)
    (hi : TypeSubstInput P B C0 C1 ts es) (hq : RowTransport Q Q' es)
    (hc : P.classes cl = some cd) (hm : cd.methods m = some ms)
    (hn : NamesWF ms.names ms.params)
    (hs : SatAll B (C1 ++ C0) ss (TypeCtx.constraints ms.tparams))
    (hsi : SignatureInstance P (C1 ++ C0) Γ ms.tel
      (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) fs)
    (hr : MethodRowsAdmissible (C1 ++ C0) Γ.length Q ms fs)
    (ha : Tel.arguments (instantiatedTel ms.tel (ss ++ [τ]) fs) ws = some (as, a, e))
    (hann : Ty.Annotation P (C1 ++ C0) Γ a)
    (hkr : ms.rkinds = [])
    (ihv : HasTypeVQ P B Ψ Q' C1 (Γ.bindTypes (typeEnvAt C1.length ts es)) Φ
      (v.substTyAt C1.length ts es) ((Ty.dict cl τ).substAt C1.length ts es))
    (ihws : HasTypeVsQ P B Ψ Q' C1 (Γ.bindTypes (typeEnvAt C1.length ts es)) Φ
      (ws.map (Val.substTyAt C1.length ts es)) (as.map (Ty.substAt C1.length ts es))) :
    HasTypeCQ P B Ψ Q' C1 (Γ.bindTypes (typeEnvAt C1.length ts es)) Φ
      (R.map (Ty.substAt C1.length ts es))
      ((Comp.meth v m ss fs ws).substTyAt C1.length ts es)
      (a.substAt C1.length ts es) (Eff.substAt C1.length ts es e)
      (L.map (Option.map (fun b => match b with
        | .list a => .list (a.substAt C1.length ts es) | .string => .string | .bytes => .bytes)))
```

## TypeSubstTyping.lean: case_V_Op

旧:

```lean
theorem case_V_Op :
∀ {Ψ : StoreTy} {Q : Benitoite.Release.NoFailCtx} {C : TypeCtx} {Γ : Ctx} {Φ : List Pred} {o : Benitoite.Release.OpName}
  {od : OpDecl} {ts : List Ty},
  P.ops o = some od →
    NamesWF od.names od.params →
      SatAll B C ts od.tparams →
        SignatureInstance P C Γ od.tel (List.replicate od.tparams.length TyKind.value) ts [] →
          VGoal P B Ψ Q C Γ Φ (Val.op o ts) (Ty.dependentFn (instantiatedTel od.tel ts []))
```

新:

```lean
theorem case_V_Op :
∀ {Ψ : StoreTy} {Q : Benitoite.Release.NoFailCtx} {C : TypeCtx} {Γ : Ctx} {Φ : List Pred} {o : Benitoite.Release.OpName}
  {od : OpDecl} {ts : List Ty},
  P.ops o = some od →
    NamesWF od.names od.params →
      SatAll B C ts od.tparams →
        SignatureInstance P C Γ od.tel (List.replicate od.tparams.length TyKind.value) ts [] →
          od.rkinds = [] → VGoal P B Ψ Q C Γ Φ (Val.op o ts) (Ty.dependentFn (instantiatedTel od.tel ts []))
```

## TypeSubstTyping.lean: case_V_OpR

旧:

```lean
theorem case_V_OpR {Ψ Q C Γ Φ o od ts r rs} (hd : P.ops o = some od) (hf : RangesFit (r :: rs) od.rkinds) :
    VGoal P B Ψ Q C Γ Φ (Val.op o ts (.fixed r :: rs.map RangeIx.fixed))
      (Ty.dependentFn (instantiatedTel (od.instTel (r :: rs)) ts []))
```

新:

```lean
theorem case_V_OpR {Ψ Q C Γ Φ o od ts r rs}
    (hd : P.ops o = some od) (hn : NamesWF od.names od.params)
    (hfit : RangesFit (r :: rs) od.rkinds) (hs : SatAll B C ts od.tparams)
    (hsi : SignatureInstance P C Γ (od.instTel (r :: rs))
      (List.replicate od.tparams.length .value) ts []) :
    VGoal P B Ψ Q C Γ Φ (Val.op o ts (.fixed r :: rs.map RangeIx.fixed))
      (Ty.dependentFn (instantiatedTel (od.instTel (r :: rs)) ts []))
```

## TypeSubstTyping.lean: case_C_MethR

旧:

```lean
theorem case_C_MethR {Ψ Q C Γ Φ Δ R v cl cd m ms ss es ws a ε r rs}
    (hc : P.classes cl = some cd) (hm : cd.methods m = some ms) (hf : RangesFit (r :: rs) ms.rkinds) :
    CGoal P B Ψ Q C Γ Φ R (Comp.meth v m ss es ws (.fixed r :: rs.map RangeIx.fixed)) a ε Δ
```

新:

```lean
theorem case_C_MethR {Ψ Q C Γ Φ Δ R v cl τ cd m ms ss es ws as a ε r rs}
    (hv : HasTypeVQ P B Ψ Q C Γ Φ v (.dict cl τ))
    (hcl : P.classes cl = some cd) (hm : cd.methods m = some ms)
    (hn : NamesWF ms.names ms.params) (hs : SatAll B C ss (TypeCtx.constraints ms.tparams))
    (hsi : SignatureInstance P C Γ (ms.instTel (r :: rs))
      (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es)
    (hr : MethodRowsAdmissible C Γ.length Q ms es)
    (ha : Tel.arguments (instantiatedTel (ms.instTel (r :: rs)) (ss ++ [τ]) es) ws = some (as, a, ε))
    (hws : HasTypeVsQ P B Ψ Q C Γ Φ ws as) (hann : Ty.Annotation P C Γ a)
    (hfit : RangesFit (r :: rs) ms.rkinds)
    (ihv : VGoal P B Ψ Q C Γ Φ v (.dict cl τ))
    (ihws : VsGoal P B Ψ Q C Γ Φ ws as) :
    CGoal P B Ψ Q C Γ Φ R (Comp.meth v m ss es ws (.fixed r :: rs.map RangeIx.fixed)) a ε Δ
```

## TypeSubstTyping.lean: case_C_Meth

旧:

```lean
theorem case_C_Meth :
∀ {Ψ : StoreTy} {Q : Benitoite.Release.NoFailCtx} {C : TypeCtx} {Γ : Ctx} {Φ : List Pred} {Δ : LocalCtx} {R : Option Ty}
  {v : Val} {cl : Benitoite.Release.ClassName} {τ : Ty} {cd : ClassDecl} {m : Benitoite.Release.MethName} {ms : MethSig}
  {ss : List Ty} {es : List Eff} {ws : List Val} {as : List Ty} {a : Ty} {ε : Eff},
  HasTypeVQ P B Ψ Q C Γ Φ v (Ty.dict cl τ) →
    P.classes cl = some cd →
      cd.methods m = some ms →
        NamesWF ms.names ms.params →
          SatAll B C ss (TypeCtx.constraints ms.tparams) →
            SignatureInstance P C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
              MethodRowsAdmissible C (List.length Γ) Q ms es →
                (instantiatedTel ms.tel (ss ++ [τ]) es).arguments ws = some (as, a, ε) →
                  HasTypeVsQ P B Ψ Q C Γ Φ ws as →
                    Ty.Annotation P C Γ a →
                      VGoal P B Ψ Q C Γ Φ v (Ty.dict cl τ) →
                        VsGoal P B Ψ Q C Γ Φ ws as → CGoal P B Ψ Q C Γ Φ R (Comp.meth v m ss es ws) a ε Δ
```

新:

```lean
theorem case_C_Meth :
∀ {Ψ : StoreTy} {Q : Benitoite.Release.NoFailCtx} {C : TypeCtx} {Γ : Ctx} {Φ : List Pred} {Δ : LocalCtx} {R : Option Ty}
  {v : Val} {cl : Benitoite.Release.ClassName} {τ : Ty} {cd : ClassDecl} {m : Benitoite.Release.MethName} {ms : MethSig}
  {ss : List Ty} {es : List Eff} {ws : List Val} {as : List Ty} {a : Ty} {ε : Eff},
  HasTypeVQ P B Ψ Q C Γ Φ v (Ty.dict cl τ) →
    P.classes cl = some cd →
      cd.methods m = some ms →
        NamesWF ms.names ms.params →
          SatAll B C ss (TypeCtx.constraints ms.tparams) →
            SignatureInstance P C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
              MethodRowsAdmissible C (List.length Γ) Q ms es →
                (instantiatedTel ms.tel (ss ++ [τ]) es).arguments ws = some (as, a, ε) →
                  HasTypeVsQ P B Ψ Q C Γ Φ ws as →
                    Ty.Annotation P C Γ a → ms.rkinds = [] →
                      VGoal P B Ψ Q C Γ Φ v (Ty.dict cl τ) →
                        VsGoal P B Ψ Q C Γ Φ ws as → CGoal P B Ψ Q C Γ Φ R (Comp.meth v m ss es ws) a ε Δ
```

## 新規定理

旧には同名の定理が無い。

### HandlerContracts.lean: ClauseSig.user_no_ranges

```lean
theorem ClauseSig.user_no_ranges {P B e o sg name od}
    (h : ClauseSig P B e o sg) (ho : o = .user name) (hd : P.ops name = some od) :
    od.rkinds = []
```

### HandlerContracts.lean: ClauseSig.of_prim_opSig

```lean
theorem ClauseSig.of_prim_opSig {P B e b sg} (h : opSig P B (.prim b) = some sg)
    (hr : ∀ (name : PrimName) (s : PrimSig), (.prim b : OpRef) = .prim name → B.sig name = some s →
      s.tel.RowsIn (· < s.neffs)) : ClauseSig P B e (.prim b) sg
```

### Surface/CheckHandler.lean: userNoRanges_sound

```lean
theorem userNoRanges_sound {P : Refinement.Program} {o : OpRef}
    (h : userNoRanges P o = true) :
    ∀ name od, o = .user name → P.ops name = some od → od.rkinds = []
```

### TypeSubstCalls.lean: TypeSubstInput.rangeFreeTys

```lean
theorem TypeSubstInput.rangeFreeTys {P B C0 C1 ts es}
    (h : TypeSubstInput P B C0 C1 ts es) : RangeFreeTys ts
```

### TypeSubstCalls.lean: TypeSubstInput.rangeFreeEffs

```lean
theorem TypeSubstInput.rangeFreeEffs {P B C0 C1 ts es}
    (h : TypeSubstInput P B C0 C1 ts es) : RangeFreeEffs es
```

### TypeSubstCalls.lean: Tel.instR_substAt

```lean
theorem Tel.instR_substAt {P B C0 C1 ts es}
    (h : TypeSubstInput P B C0 C1 ts es) (t : Tel) (rs : List RangeExpr) (c : Nat) :
    Tel.instR rs (t.substAt c ts es) = (Tel.instR rs t).substAt c ts es
```

### TypeSubstCalls.lean: gate_op_case_ranges

```lean
theorem gate_op_case_ranges {P B} {Ψ : StoreTy} {Q Q' C0 C1 Γ Φ o us ranges a ts es}
    (hf : P.WellFormed ∧ P.WellTyped B ∧ B.CoreAssumptions P ∧ Ψ.WF)
    (hi : TypeSubstInput P B C0 C1 ts es)
    (_hc : TypeSubstCode es (fun nr nt ne nv => (Val.op o us ranges).SourceScoped nr nt ne nv))
    (hq : RowTransport Q Q' es)
    (h : HasTypeVQ P B Ψ Q (C1 ++ C0) Γ Φ (.op o us ranges) a) :
    HasTypeVQ P B Ψ Q' C1 (Γ.bindTypes (typeEnvAt C1.length ts es)) Φ
      ((Val.op o us ranges).substTyAt C1.length ts es) (a.substAt C1.length ts es)
```

### TypeSubstCalls.lean: HasTypeCQ.type_subst_meth_ranges

```lean
theorem HasTypeCQ.type_subst_meth_ranges {P B} {Ψ : StoreTy}
    {Q Q' C0 C1 Γ Φ} {R : Option Ty} {L : LocalCtx}
    {v cl τ cd m ms ss fs ws as a e ts es rs}
    (hf : P.WellFormed ∧ P.WellTyped B ∧ B.CoreAssumptions P ∧ Ψ.WF)
    (hi : TypeSubstInput P B C0 C1 ts es) (hq : RowTransport Q Q' es)
    (hc : P.classes cl = some cd) (hm : cd.methods m = some ms)
    (hn : NamesWF ms.names ms.params)
    (hs : SatAll B (C1 ++ C0) ss (TypeCtx.constraints ms.tparams))
    (hsi : SignatureInstance P (C1 ++ C0) Γ (ms.instTel rs)
      (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) fs)
    (hr : MethodRowsAdmissible (C1 ++ C0) Γ.length Q ms fs)
    (ha : Tel.arguments (instantiatedTel (ms.instTel rs) (ss ++ [τ]) fs) ws = some (as, a, e))
    (hann : Ty.Annotation P (C1 ++ C0) Γ a)
    (hfit : RangesFit rs ms.rkinds)
    (ihv : HasTypeVQ P B Ψ Q' C1 (Γ.bindTypes (typeEnvAt C1.length ts es)) Φ
      (v.substTyAt C1.length ts es) ((Ty.dict cl τ).substAt C1.length ts es))
    (ihws : HasTypeVsQ P B Ψ Q' C1 (Γ.bindTypes (typeEnvAt C1.length ts es)) Φ
      (ws.map (Val.substTyAt C1.length ts es)) (as.map (Ty.substAt C1.length ts es))) :
    HasTypeCQ P B Ψ Q' C1 (Γ.bindTypes (typeEnvAt C1.length ts es)) Φ
      (R.map (Ty.substAt C1.length ts es))
      ((Comp.meth v m ss fs ws (rs.map RangeIx.fixed)).substTyAt C1.length ts es)
      (a.substAt C1.length ts es) (Eff.substAt C1.length ts es e)
      (L.map (Option.map (fun b => match b with
        | .list a => .list (a.substAt C1.length ts es) | .string => .string | .bytes => .bytes)))
```
