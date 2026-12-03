# 段06/07: 本体の具体化・型代入の完全な言明

基準: `7bd98ef9c`。署名の空白のみを正規化して比較した。

## `ProgramTyping.lean`: `ImplDecl.WellTyped.method_body_instR`

旧: 同名の定理なし。

新:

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

## `TypeSubstCalls.lean`: `method_input_aux_ranges`

旧: 同名の定理なし。

新:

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

## `TypeSubstCalls.lean`: `HasTypeCQ.method_body_input_ranges`

旧: 同名の定理なし。

新:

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

## `TypeSubstCallSites.lean`: `ImplDecl.dictTys_rangesScoped`

旧: 同名の定理なし。

新:

```lean
theorem ImplDecl.dictTys_rangesScoped (id : ImplDecl) :
    ∀ a ∈ id.dictTys, a.RangesScoped 0
```

## `TypeSubstCallSites.lean`: `ImplDecl.method_context_range_fixed`

旧: 同名の定理なし。

新:

```lean
theorem ImplDecl.method_context_range_fixed (id : ImplDecl) (n : Nat) (rs : List RangeExpr) :
    rangeCtx rs (bindParams [] (id.dictTys.map (Ty.shift n 0))) =
      bindParams [] (id.dictTys.map (Ty.shift n 0))
```

## `TypeSubstCallSites.lean`: `ImplDecl.method_tel_range`

旧: 同名の定理なし。

新:

```lean
theorem ImplDecl.method_tel_range (id : ImplDecl) (ms : MethSig) (rs : List RangeExpr)
    (h : id.target.RangesScoped 0) :
    rangeTel rs (Tel.shiftV id.dictTys.length 0
      (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) =
    Tel.shiftV id.dictTys.length 0
      (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) (ms.instTel rs))
```

## `TypeSubstCallSites.lean`: `type_subst_method_body_ranges`

旧: 同名の定理なし。

新:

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

## `LeafInputs.lean`: `ImplDecl.WellTyped.method_inputs_ranges`

旧: 同名の定理なし。

新:

```lean
theorem ImplDecl.WellTyped.method_inputs_ranges {P B id}
    (h : ImplDecl.WellTyped P B id) {cd m ms}
    (hc : P.classes id.cls = some cd) (hm : cd.methods m = some ms) {rs : List RangeExpr} (hr : RangesFit rs ms.rkinds) :
    let C
```

## `LeafInputs.lean`: `StateTyE.method_step_inputs_ranges`

旧: 同名の定理なし。

新:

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

## `LeafInputs.lean`: `StateTyE.super_step_inputs_ranges`

旧: 同名の定理なし。

新:

```lean
theorem StateTyE.super_step_inputs_ranges {P B σ Eb q k μ v w name ss es ws rs}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (h : StateTyE P B σ Eb (.run q k μ))
    (hv : q.view = .meth v name ss es ws rs) (hstep : v.superStep P = some w) :
    ((State.run q k μ)).Inputs P B σ Eb ∧ ((State.run (Closure.pure (.meth w name ss es ws rs)) k μ)).Inputs P B σ Eb ∧ (∀ callee callArgs, ((Closure.pure (.meth w name ss es ws rs))).view = .app callee callArgs → CallInputs P B callee callArgs)
```

## 旧の言明を保つ系

`ImplDecl.WellTyped.method_body`・`HasTypeCQ.method_body_input`・`type_subst_method_body`・`ImplDecl.WellTyped.method_inputs` は、開始版と同じ署名を保つ。実装は上の一般形の空列から導く。メソッドと上位辞書の遷移の入力を確かめる既存の匿名の例も、元の言明を保ち、新しい範囲一般形の空列の系とした。

## 供給源

`RangesFit` は旧 `C_Meth` の局所空条件か `C_MethR` の前提から取り出す。実装の頭の範囲閉性は `P.WellFormed.impls` の `id.target.SourceScoped 0`、辞書文脈の固定は `ImplDecl.dictTys` の構造から得る。呼出しの型引数 `ss ++ [τ]` と本体の代入像 `ss ++ us` は `method_body_input` の既存の合成を使って区別する。型・行代入の構文条件は、形成の `body.SourceScoped ms.rkinds.length` を適格な範囲列で具体化した後の `SourceScoped 0` から供給する。一般経路は `methRanges` を使わない。

## 改名した非公開の補助の旧の言明

`method_input_aux` は、上記の `method_input_aux_ranges` へ改名した。旧の完全な言明は次のとおりである。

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
