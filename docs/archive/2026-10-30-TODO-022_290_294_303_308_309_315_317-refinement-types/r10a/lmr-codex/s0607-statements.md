# 段06/07の完全な言明の差

基準: `7bd98ef9c`。署名の空白だけを正規化して比較した。

## `formal/Benitoite/Release/Refinement/RangeScopedRuntime.lean`: `Program.WellFormed.impl_body_rangesScoped`

旧:

```lean
theorem Program.WellFormed.impl_body_rangesScoped {P : Program} (hP : P.WellFormed)
    {i : ImplName} {id : ImplDecl} (hi : P.impls i = some id) {cd : ClassDecl}
    {m : MethName} {ms : MethSig} {body : Comp} (hc : P.classes id.cls = some cd)
    (hm : cd.methods m = some ms) (hb : id.methods m = some body) : body.RangesScoped 0
```

新:

```lean
theorem Program.WellFormed.impl_body_rangesScoped {P : Program} (hP : P.WellFormed)
    {i : ImplName} {id : ImplDecl} (hi : P.impls i = some id) {cd : ClassDecl}
    {m : MethName} {ms : MethSig} {body : Comp} (hc : P.classes id.cls = some cd)
    (hm : cd.methods m = some ms) (hb : id.methods m = some body)
    (hk : ms.rkinds = []) : body.RangesScoped 0
```

## 私用補題の一般化と改名

`method_input_aux` を `method_input_aux_ranges` に一般化した。新しい署名は新規の補題の一覧にある。旧:

```lean
private theorem method_input_aux {P B Ψ Q C Γ Φ R m a e L i us vs name ss fs ws}
    (h : HasTypeCQ P B Ψ Q C Γ Φ R m a e L) :
    C = [] → Γ = [] → m = .meth (.dict i us vs) name ss fs ws →
    (∀ a ∈ us, a.RangesScoped 0) →
    ∃ id cl cd ms, ∃ τ : Ty, P.impls i = some id ∧ P.classes cl = some cd ∧
      cd.methods name = some ms ∧ id.cls = cl ∧
      τ.norm = (id.target.subst us []).norm ∧
      HasTypeVsQ P B Ψ Q [] [] Φ vs (id.dictTys.map (Ty.subst us [])) ∧
      TypeSubstInput P B (ms.tparams ++ TypeCtx.values id.tparams) [] (ss++us) fs ∧
      fs.length = ms.neffs ∧ RowTransport (QTel ms.tel) Q fs
```

## 新規の補題（旧には同名の定理なし）

### `formal/Benitoite/Release/Refinement/CloseApplication.lean`: `HasTypeCQ.close_method_aux_ranges`

```lean
theorem HasTypeCQ.close_method_aux_ranges {P B Ψ Q C Γ Φ Rs m a e L cap R v name ss es ws ixs}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .meth v name ss es ws ixs) (Rt : Option Ty) :
    HasTypeCQ P B Ψ Qempty [] [] [] Rt
      (.meth (closeVal cap v) name (ss.map cap.closeTy) (es.map cap.closeEff) (closeVals cap ws) ixs)
      (cap.closeTy a) (cap.closeEff e) []
```

### `formal/Benitoite/Release/Refinement/CloseApplication.lean`: `ClosureTy.method_view_typed_ranges`

```lean
theorem ClosureTy.method_view_typed_ranges {P B Ψ R q a e v name ss es ws ixs}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : q.view = .meth v name ss es ws ixs) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.meth v name ss es ws ixs) a e []
```

### `formal/Benitoite/Release/Refinement/ComputationInputs.lean`: `HasTypeCQ.meth_ranges`

```lean
theorem HasTypeCQ.meth_ranges {P B Ψ Q C Γ Φ Δ R v cl τ cd m ms ss es ws as a ε rs}
    (hv : HasTypeVQ P B Ψ Q C Γ Φ v (.dict cl τ))
    (hc : P.classes cl = some cd) (hm : cd.methods m = some ms)
    (hn : NamesWF ms.names ms.params) (hs : SatAll B C ss (TypeCtx.constraints ms.tparams))
    (hi : SignatureInstance P C Γ (ms.instTel rs)
      (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es)
    (hr : MethodRowsAdmissible C Γ.length Q ms es)
    (ha : Tel.arguments (instantiatedTel (ms.instTel rs) (ss ++ [τ]) es) ws = some (as,a,ε))
    (hws : HasTypeVsQ P B Ψ Q C Γ Φ ws as) (hann : Ty.Annotation P C Γ a)
    (hfit : RangesFit rs ms.rkinds) :
    HasTypeCQ P B Ψ Q C Γ Φ R (.meth v m ss es ws (rs.map RangeIx.fixed)) a ε Δ
```

### `formal/Benitoite/Release/Refinement/ComputationInputs.lean`: `HasTypeCQ.inv_meth_ranges`

```lean
theorem HasTypeCQ.inv_meth_ranges {P B Ψ Q C Γ Φ T R Δ outEff v m ss es ws ixs code}
    (typed : HasTypeCQ P B Ψ Q C Γ Φ R code T outEff Δ)
    (hm : code = .meth v m ss es ws ixs) :
    ∃ rs cl τ cd ms as a ε, ixs = rs.map RangeIx.fixed ∧
      HasTypeVQ P B Ψ Q C Γ Φ v (.dict cl τ) ∧
      P.classes cl = some cd ∧ cd.methods m = some ms ∧ NamesWF ms.names ms.params ∧
      SatAll B C ss (TypeCtx.constraints ms.tparams) ∧
      SignatureInstance P C Γ (ms.instTel rs)
        (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es ∧
      MethodRowsAdmissible C Γ.length Q ms es ∧
      Tel.arguments (instantiatedTel (ms.instTel rs) (ss ++ [τ]) es) ws = some (as,a,ε) ∧
      HasTypeVsQ P B Ψ Q C Γ Φ ws as ∧ Ty.Annotation P C Γ a ∧
      RangesFit rs ms.rkinds ∧ Ty.LeQ P Γ Φ a T ∧ Eff.Covers Γ Φ outEff ε
```

### `formal/Benitoite/Release/Refinement/LeafInputs.lean`: `ImplDecl.WellTyped.method_inputs_ranges`

```lean
theorem ImplDecl.WellTyped.method_inputs_ranges {P B id}
    (h : ImplDecl.WellTyped P B id) {cd m ms}
    (hc : P.classes id.cls = some cd) (hm : cd.methods m = some ms) {rs : List RangeExpr} (hr : RangesFit rs ms.rkinds) :
    let C
```

### `formal/Benitoite/Release/Refinement/LeafInputs.lean`: `StateTyE.method_step_inputs_ranges`

```lean
theorem StateTyE.method_step_inputs_ranges {P B σ Eb q k μ i us vs name ss es ws rs id cd ms body}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (h : StateTyE P B σ Eb (.run q k μ))
    (hv : q.view = .meth (.dict i us vs) name ss es ws (rs.map RangeIx.fixed))
    (hid : P.impls i = some id) (hbody : id.methods name = some body)
    (hcl : P.classes id.cls = some cd) (hm : cd.methods name = some ms)
    (hws : ws.length = ms.params.length) (hvs : vs.length = id.dictTys.length)
    (hus : us.length = id.tparams.length) (hss : ss.length = ms.tparams.length)
    (hes : es.length = ms.neffs) :
    ((State.run q k μ)).Inputs P B σ Eb ∧ ((State.run (.mk (Capture.empty.extendMany (vs++ws)) ((body.instR rs).substTy (ss++us) es)) (markPush k) μ)).Inputs P B σ Eb ∧ (∀ callee callArgs, ((Closure.mk (Capture.empty.extendMany (vs++ws)) ((body.instR rs).substTy (ss++us) es))).view = .app callee callArgs → CallInputs P B callee callArgs)
```

### `formal/Benitoite/Release/Refinement/LeafInputs.lean`: `StateTyE.super_step_inputs_ranges`

```lean
theorem StateTyE.super_step_inputs_ranges {P B σ Eb q k μ v w name ss es ws rs}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (h : StateTyE P B σ Eb (.run q k μ))
    (hv : q.view = .meth v name ss es ws rs) (hstep : v.superStep P = some w) :
    ((State.run q k μ)).Inputs P B σ Eb ∧ ((State.run (Closure.pure (.meth w name ss es ws rs)) k μ)).Inputs P B σ Eb ∧ (∀ callee callArgs, ((Closure.pure (.meth w name ss es ws rs))).view = .app callee callArgs → CallInputs P B callee callArgs)
```

### `formal/Benitoite/Release/Refinement/MainProgress.lean`: `StateTyE.method_progress_ranges`

```lean
theorem StateTyE.method_progress_ranges {P B σ Eb q k μ v m ss es ws ixs}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (h : StateTyE P B σ Eb (.run q k μ)) (hv : q.view = .meth v m ss es ws ixs) :
    ∃ l s', Step P B σ (.run q k μ) l s'
```

### `formal/Benitoite/Release/Refinement/MethodClosure.lean`: `MethSig.instTel_names`

```lean
@[simp] theorem MethSig.instTel_names (ms : MethSig) (rs : List RangeExpr) :
    (ms.instTel rs).names = ms.tel.names
```

### `formal/Benitoite/Release/Refinement/MethodClosure.lean`: `HasTypeCQ.method_apply_all_ranges`

```lean
theorem HasTypeCQ.method_apply_all_ranges {P B σ Ψ μ Q C Γ Φ R code a e L i us vs name ss es ws rs}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hs : StoreOk P B σ Ψ μ)
    (h : HasTypeCQ P B Ψ Q C Γ Φ R code a e L)
    (hQ : Q = Qempty) (hC : C = []) (hΓ : Γ = []) (hΦ : Φ = [])
    (hc : code = .meth (.dict i us vs) name ss es ws (rs.map RangeIx.fixed))
    (hgv : ∀ v ∈ vs, v.Ground) (hgw : ∀ w ∈ ws, w.Ground)
    (huranges : ∀ a ∈ us, a.RangesScoped 0) :
    ∃ id cd ms body r g,
      P.impls i = some id ∧ P.classes id.cls = some cd ∧ cd.methods name = some ms ∧
      id.methods name = some body ∧
      ClosureTy P B Ψ [] (some r)
        (.mk (Capture.empty.extendMany (vs++ws)) ((body.instR rs).substTy (ss++us) es)) r g ∧
      Ty.LeQ P [] [] r a ∧ Eff.Covers [] [] e g
```

### `formal/Benitoite/Release/Refinement/ProgramTyping.lean`: `ImplDecl.WellTyped.method_body_instR`

```lean
theorem ImplDecl.WellTyped.method_body_instR {P : Program} {B : Builtins} {id : ImplDecl}
    (h : id.WellTyped P B) {cd : ClassDecl} {m : MethName} {ms : MethSig}
    (hc : P.classes id.cls = some cd) (hm : cd.methods m = some ms)
    {rs : List RangeExpr} (hr : RangesFit rs ms.rkinds) :
    ∃ body, id.methods m = some body ∧ NamesWF ms.names ms.params ∧
      TelBodyTy P B StoreTy.empty (Qsig ms.params ms.ret ms.eff)
        (ms.tparams ++ TypeCtx.values id.tparams)
        (rangeCtx rs (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0)))) []
        (rangeTel rs (Tel.shiftV id.dictTys.length 0
          (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel))) (body.instR rs)
```

### `formal/Benitoite/Release/Refinement/ProgramWellFormed.lean`: `MethSig.Scoped.no_ranges`

```lean
theorem MethSig.Scoped.no_ranges {P : Program} {argumentKind : TyKind} {ms : MethSig}
    (h : ms.Scoped P argumentKind) (hk : ms.rkinds = []) :
    NamesWF ms.names ms.params ∧
      SignatureScoped P (ms.tparams ++ [⟨{}, argumentKind⟩]) ms.neffs ms.tel
```

### `formal/Benitoite/Release/Refinement/ProgramWellFormed.lean`: `Program.WellFormed.meth_scoped_no_ranges`

```lean
theorem Program.WellFormed.meth_scoped_no_ranges {P : Program} (hP : P.WellFormed)
    {cl : ClassName} {cd : ClassDecl} {m : MethName} {ms : MethSig}
    (hc : P.classes cl = some cd) (hm : cd.methods m = some ms) (hk : ms.rkinds = []) :
    NamesWF ms.names ms.params ∧
      SignatureScoped P (ms.tparams ++ [⟨{}, cd.argumentKind⟩]) ms.neffs ms.tel
```

### `formal/Benitoite/Release/Refinement/RangeScopedRuntime.lean`: `Program.WellFormed.impl_body_instR_rangesScoped`

```lean
theorem Program.WellFormed.impl_body_instR_rangesScoped {P : Program} (hP : P.WellFormed)
    {i : ImplName} {id : ImplDecl} (hi : P.impls i = some id) {cd : ClassDecl}
    {m : MethName} {ms : MethSig} {body : Comp} (hc : P.classes id.cls = some cd)
    (hm : cd.methods m = some ms) (hb : id.methods m = some body)
    {rs : List RangeExpr} (hr : RangesFit rs ms.rkinds) : (body.instR rs).RangesScoped 0
```

### `formal/Benitoite/Release/Refinement/SuperClosure.lean`: `HasTypeCQ.method_super_aux_ranges`

```lean
theorem HasTypeCQ.method_super_aux_ranges {P B σ Ψ μ Q C Γ Φ R code a e L v w name ss es ws ixs}
    (h : HasTypeCQ P B Ψ Q C Γ Φ R code a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hs : StoreOk P B σ Ψ μ)
    (hQ : Q = Qempty) (hC : C = []) (hΓ : Γ = []) (hΦ : Φ = [])
    (hc : code = .meth v name ss es ws ixs) (hstep : v.superStep P = some w)
    (hg : v.Ground) (had : v.Adequate σ) (hranges : v.RangesScoped 0) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.meth w name ss es ws ixs) a e L ∧
      w.Ground ∧ w.Adequate σ ∧ (∀ t ∈ ss, t.WF 0 0 0) ∧ (∀ e ∈ es, e.WF 0 0 0 ∧ e.Canonical)
```

### `formal/Benitoite/Release/Refinement/Surface/Transport.lean`: `SignatureScopedR.sameTypes`

```lean
theorem SignatureScopedR.sameTypes {ks C ne t} (h : SignatureScopedR P ks C ne t)
    (hs : P.SameTypes Q) : SignatureScopedR Q ks C ne t
```

### `formal/Benitoite/Release/Refinement/TypeSubstCallSites.lean`: `ImplDecl.dictTys_rangesScoped`

```lean
theorem ImplDecl.dictTys_rangesScoped (id : ImplDecl) :
    ∀ a ∈ id.dictTys, a.RangesScoped 0
```

### `formal/Benitoite/Release/Refinement/TypeSubstCallSites.lean`: `ImplDecl.method_context_range_fixed`

```lean
theorem ImplDecl.method_context_range_fixed (id : ImplDecl) (n : Nat) (rs : List RangeExpr) :
    rangeCtx rs (bindParams [] (id.dictTys.map (Ty.shift n 0))) =
      bindParams [] (id.dictTys.map (Ty.shift n 0))
```

### `formal/Benitoite/Release/Refinement/TypeSubstCallSites.lean`: `ImplDecl.method_tel_range`

```lean
theorem ImplDecl.method_tel_range (id : ImplDecl) (ms : MethSig) (rs : List RangeExpr)
    (h : id.target.RangesScoped 0) :
    rangeTel rs (Tel.shiftV id.dictTys.length 0
      (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) =
    Tel.shiftV id.dictTys.length 0
      (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) (ms.instTel rs))
```

### `formal/Benitoite/Release/Refinement/TypeSubstCallSites.lean`: `type_subst_method_body_ranges`

```lean
theorem type_subst_method_body_ranges {P B Ψ Q Φ R a e L i us vs name ss fs ws rs}
    (hf : P.WellFormed ∧ P.WellTyped B ∧ B.CoreAssumptions P ∧ Ψ.WF)
    (hcall : HasTypeCQ P B Ψ Q [] [] Φ R (.meth (.dict i us vs) name ss fs ws (rs.map RangeIx.fixed)) a e L)
    (hus : ∀ a ∈ us, a.RangesScoped 0) :
    ∃ id cl cd ms body,
      P.impls i = some id ∧ P.classes cl = some cd ∧ cd.methods name = some ms ∧
      id.cls = cl ∧ id.methods name = some body ∧
      TelBodyTy P B StoreTy.empty Q []
        ((bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))).bindTypes (typeEnvAt 0 (ss++us) fs)) []
        (Tel.substAt 0 (ss++us) fs (Tel.shiftV id.dictTys.length 0
          (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) (ms.instTel rs))))
        ((body.instR rs).substTy (ss++us) fs)
```

### `formal/Benitoite/Release/Refinement/TypeSubstCalls.lean`: `method_input_aux_ranges`

```lean
private theorem method_input_aux_ranges {P B Ψ Q C Γ Φ R m a e L i us vs name ss fs ws rs}
    (h : HasTypeCQ P B Ψ Q C Γ Φ R m a e L) :
    C = [] → Γ = [] → m = .meth (.dict i us vs) name ss fs ws (rs.map RangeIx.fixed) →
    (∀ a ∈ us, a.RangesScoped 0) →
    ∃ id cl cd ms, ∃ τ : Ty, P.impls i = some id ∧ P.classes cl = some cd ∧
      cd.methods name = some ms ∧ id.cls = cl ∧
      τ.norm = (id.target.subst us []).norm ∧
      HasTypeVsQ P B Ψ Q [] [] Φ vs (id.dictTys.map (Ty.subst us [])) ∧
      TypeSubstInput P B (ms.tparams ++ TypeCtx.values id.tparams) [] (ss++us) fs ∧
      fs.length = ms.neffs ∧ RowTransport (QTel ms.tel) Q fs ∧ RangesFit rs ms.rkinds
```

### `formal/Benitoite/Release/Refinement/TypeSubstCalls.lean`: `HasTypeCQ.method_body_input_ranges`

```lean
theorem HasTypeCQ.method_body_input_ranges {P B Ψ Q Φ R m a e L i us vs name ss fs ws rs}
    (h : HasTypeCQ P B Ψ Q [] [] Φ R m a e L)
    (hm : m = .meth (.dict i us vs) name ss fs ws (rs.map RangeIx.fixed))
    (hus : ∀ a ∈ us, a.RangesScoped 0) :
    ∃ id cl cd ms, ∃ τ : Ty, P.impls i = some id ∧ P.classes cl = some cd ∧
      cd.methods name = some ms ∧ id.cls = cl ∧
      τ.norm = (id.target.subst us []).norm ∧
      HasTypeVsQ P B Ψ Q [] [] Φ vs (id.dictTys.map (Ty.subst us [])) ∧
      TypeSubstInput P B (ms.tparams ++ TypeCtx.values id.tparams) [] (ss++us) fs ∧
      fs.length = ms.neffs ∧ RowTransport (QTel ms.tel) Q fs ∧ RangesFit rs ms.rkinds
```

