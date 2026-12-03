# 段04の定義・規則の差

基準: `c25cf17a3`。以下の断片はLeanソースから写した。補題の全署名は [言明一覧](s04-statements.md) に記す。

## Typing.lean: | V_Op {

旧:

```lean
    | V_Op {Ψ Q C Γ Φ o od ts} : P.ops o = some od → NamesWF od.names od.params →
        SatAll B C ts od.tparams →
        SignatureInstance P C Γ od.tel (List.replicate od.tparams.length .value) ts [] →
        HasTypeVQ P B Ψ Q C Γ Φ (.op o ts) (.dependentFn (instantiatedTel od.tel ts []))
    /- 範囲パラメータを持つ操作の値。範囲の列が空でない場合だけを受け、空の列は `V_Op` が受ける
    （範囲の列が空の値の分解が、この規則の腕を要求しないため）。署名を閉じた範囲の列で具体化する。 -/
    | V_OpR {Ψ Q C Γ Φ o od ts r rs} : P.ops o = some od → NamesWF od.names od.params →
        RangesFit (r :: rs) od.rkinds → SatAll B C ts od.tparams →
        SignatureInstance P C Γ (od.instTel (r :: rs)) (List.replicate od.tparams.length .value) ts [] →
        HasTypeVQ P B Ψ Q C Γ Φ (.op o ts (.fixed r :: rs.map RangeIx.fixed))
          (.dependentFn (instantiatedTel (od.instTel (r :: rs)) ts []))
```

新:

```lean
    | V_Op {Ψ Q C Γ Φ o od ts} : P.ops o = some od → NamesWF od.names od.params →
        SatAll B C ts od.tparams →
        SignatureInstance P C Γ od.tel (List.replicate od.tparams.length .value) ts [] → od.rkinds = [] →
        HasTypeVQ P B Ψ Q C Γ Φ (.op o ts) (.dependentFn (instantiatedTel od.tel ts []))
    /- 範囲パラメータを持つ操作の値。範囲の列が空でない場合だけを受け、空の列は `V_Op` が受ける
    （範囲の列が空の値の分解が、この規則の腕を要求しないため）。署名を閉じた範囲の列で具体化する。 -/
    | V_OpR {Ψ Q C Γ Φ o od ts r rs} : P.ops o = some od → NamesWF od.names od.params →
        RangesFit (r :: rs) od.rkinds → SatAll B C ts od.tparams →
        SignatureInstance P C Γ (od.instTel (r :: rs)) (List.replicate od.tparams.length .value) ts [] →
        HasTypeVQ P B Ψ Q C Γ Φ (.op o ts (.fixed r :: rs.map RangeIx.fixed))
          (.dependentFn (instantiatedTel (od.instTel (r :: rs)) ts []))
```

## Typing.lean: | C_Meth {

旧:

```lean
    | C_Meth {Ψ Q C Γ Φ Δ R v cl τ cd m ms ss es ws as a ε} :
        HasTypeVQ P B Ψ Q C Γ Φ v (.dict cl τ) → P.classes cl = some cd → cd.methods m = some ms →
        NamesWF ms.names ms.params → SatAll B C ss (TypeCtx.constraints ms.tparams) →
        SignatureInstance P C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
        MethodRowsAdmissible C Γ.length Q ms es →
        Tel.arguments (instantiatedTel ms.tel (ss ++ [τ]) es) ws = some (as, a, ε) →
        HasTypeVsQ P B Ψ Q C Γ Φ ws as → Ty.Annotation P C Γ a →
        HasTypeCQ P B Ψ Q C Γ Φ R (.meth v m ss es ws) a ε Δ
    /- 範囲パラメータを持つメソッドの呼び出し。範囲の列が空でない場合だけを受け、空の列は `C_Meth` が受ける。
    署名を閉じた範囲の列で具体化する。辞書の型付けは範囲の列に依らない。 -/
    | C_MethR {Ψ Q C Γ Φ Δ R v cl τ cd m ms ss es ws as a ε r rs} :
        HasTypeVQ P B Ψ Q C Γ Φ v (.dict cl τ) → P.classes cl = some cd → cd.methods m = some ms →
        NamesWF ms.names ms.params → SatAll B C ss (TypeCtx.constraints ms.tparams) →
        SignatureInstance P C Γ (ms.instTel (r :: rs)) (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
        MethodRowsAdmissible C Γ.length Q ms es →
        Tel.arguments (instantiatedTel (ms.instTel (r :: rs)) (ss ++ [τ]) es) ws = some (as, a, ε) →
        HasTypeVsQ P B Ψ Q C Γ Φ ws as → Ty.Annotation P C Γ a →
        RangesFit (r :: rs) ms.rkinds →
        HasTypeCQ P B Ψ Q C Γ Φ R (.meth v m ss es ws (.fixed r :: rs.map RangeIx.fixed)) a ε Δ
```

新:

```lean
    | C_Meth {Ψ Q C Γ Φ Δ R v cl τ cd m ms ss es ws as a ε} :
        HasTypeVQ P B Ψ Q C Γ Φ v (.dict cl τ) → P.classes cl = some cd → cd.methods m = some ms →
        NamesWF ms.names ms.params → SatAll B C ss (TypeCtx.constraints ms.tparams) →
        SignatureInstance P C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
        MethodRowsAdmissible C Γ.length Q ms es →
        Tel.arguments (instantiatedTel ms.tel (ss ++ [τ]) es) ws = some (as, a, ε) →
        HasTypeVsQ P B Ψ Q C Γ Φ ws as → Ty.Annotation P C Γ a → ms.rkinds = [] →
        HasTypeCQ P B Ψ Q C Γ Φ R (.meth v m ss es ws) a ε Δ
    /- 範囲パラメータを持つメソッドの呼び出し。範囲の列が空でない場合だけを受け、空の列は `C_Meth` が受ける。
    署名を閉じた範囲の列で具体化する。辞書の型付けは範囲の列に依らない。 -/
    | C_MethR {Ψ Q C Γ Φ Δ R v cl τ cd m ms ss es ws as a ε r rs} :
        HasTypeVQ P B Ψ Q C Γ Φ v (.dict cl τ) → P.classes cl = some cd → cd.methods m = some ms →
        NamesWF ms.names ms.params → SatAll B C ss (TypeCtx.constraints ms.tparams) →
        SignatureInstance P C Γ (ms.instTel (r :: rs)) (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
        MethodRowsAdmissible C Γ.length Q ms es →
        Tel.arguments (instantiatedTel (ms.instTel (r :: rs)) (ss ++ [τ]) es) ws = some (as, a, ε) →
        HasTypeVsQ P B Ψ Q C Γ Φ ws as → Ty.Annotation P C Γ a →
        RangesFit (r :: rs) ms.rkinds →
        HasTypeCQ P B Ψ Q C Γ Φ R (.meth v m ss es ws (.fixed r :: rs.map RangeIx.fixed)) a ε Δ
```

## HandlerContracts.lean: def ClauseSig

旧:

```lean
def ClauseSig (P : Program) (B : Builtins) (e : Eff) (o : OpRef) (sg : OpSig) : Prop :=
  ∃ S,ClauseIxOk B e o S ∧ opSigAt P B S o=some sg ∧
    ∀ (b : PrimName) (s : PrimSig), o = .prim b → B.sig b = some s →
      s.tel.RowsIn (· < s.neffs)
```

新:

```lean
def ClauseSig (P : Program) (B : Builtins) (e : Eff) (o : OpRef) (sg : OpSig) : Prop :=
  ∃ S,ClauseIxOk B e o S ∧ opSigAt P B S o=some sg ∧
    (∀ (b : PrimName) (s : PrimSig), o = .prim b → B.sig b = some s →
      s.tel.RowsIn (· < s.neffs)) ∧
    ∀ name od, o = .user name → P.ops name = some od → od.rkinds = []
```

## Surface/Rules.lean: | op {o od ts}

旧:

```lean
  | op {o od ts} : D.ops o = some od → od.dictParams = [] → NamesWF od.names od.params →
      SatAll B C ts od.tparams →
      SignatureInstance D.core C Γ od.tel (List.replicate od.tparams.length .value) ts [] →
      CallHeadTy D B Q C Γ (.opName o ts) (instantiatedTel od.tel ts []) []
  | opDicts {o od ts ds names ps} : D.ops o = some od → od.dictParams ≠ [] → NamesWF od.names od.params →
      SatAll B C ts od.tparams →
      SignatureInstance D.core C Γ od.tel (List.replicate od.tparams.length .value) ts [] →
      CallHeadTy D B Q C Γ (.opDicts o ts ds names ps) (instantiatedTel od.tel ts []) ds
  | meth {d cl τ cd m ms ss es us names ps} :
      DictEv.HasType D B C Γ d (.dict cl τ) → D.classes cl = some cd → cd.methods m = some ms →
      NamesWF ms.names ms.params → SatAll B C ss (TypeCtx.constraints ms.tparams) →
      SignatureInstance D.core C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
      MethodRowsAdmissible C Γ.length Q ms es →
      CallHeadTy D B Q C Γ (.methName d m ss es us names ps) (instantiatedTel ms.tel (ss ++ [τ]) es) us
```

新:

```lean
  | op {o od ts} : D.ops o = some od → od.dictParams = [] → NamesWF od.names od.params →
      SatAll B C ts od.tparams →
      SignatureInstance D.core C Γ od.tel (List.replicate od.tparams.length .value) ts [] → od.rkinds = [] →
      CallHeadTy D B Q C Γ (.opName o ts) (instantiatedTel od.tel ts []) []
  | opDicts {o od ts ds names ps} : D.ops o = some od → od.dictParams ≠ [] → NamesWF od.names od.params →
      SatAll B C ts od.tparams →
      SignatureInstance D.core C Γ od.tel (List.replicate od.tparams.length .value) ts [] → od.rkinds = [] →
      CallHeadTy D B Q C Γ (.opDicts o ts ds names ps) (instantiatedTel od.tel ts []) ds
  | meth {d cl τ cd m ms ss es us names ps} :
      DictEv.HasType D B C Γ d (.dict cl τ) → D.classes cl = some cd → cd.methods m = some ms →
      NamesWF ms.names ms.params → SatAll B C ss (TypeCtx.constraints ms.tparams) →
      SignatureInstance D.core C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
      MethodRowsAdmissible C Γ.length Q ms es → ms.rkinds = [] →
      CallHeadTy D B Q C Γ (.methName d m ss es us names ps) (instantiatedTel ms.tel (ss ++ [τ]) es) us
```

## Surface/OpenSurface.lean: | op {o od ts}

旧:

```lean
  | op {o od ts} : D.ops o = some od → od.dictParams = [] → NamesWF od.names od.params →
      od.tel.RangesScoped 0 → od.tel.WF 0 od.tparams.length 0 →
      Satisfies B ks C ts od.tparams →
      Signature D.core ks C Γ od.tel (List.replicate od.tparams.length .value) ts [] →
      CallHeadTy D B ks Q C Γ (.opName o ts) (instantiatedTel od.tel ts []) []
  | opDicts {o od ts ds names ps} : D.ops o = some od → od.dictParams ≠ [] → NamesWF od.names od.params →
      od.tel.RangesScoped 0 → od.tel.WF 0 od.tparams.length 0 →
      Satisfies B ks C ts od.tparams →
      Signature D.core ks C Γ od.tel (List.replicate od.tparams.length .value) ts [] →
      CallHeadTy D B ks Q C Γ (.opDicts o ts ds names ps) (instantiatedTel od.tel ts []) ds
  | meth {d cl τ cd m ms ss es us names ps} :
      DictEv.HasType D B ks C Γ d (.dict cl τ) → D.classes cl = some cd → cd.methods m = some ms →
      NamesWF ms.names ms.params → Satisfies B ks C ss (TypeCtx.constraints ms.tparams) →
      ms.tel.RangesScoped 0 → ms.tel.WF 0 (ms.tparams.length + 1) 0 →
      Signature D.core ks C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
      MethodRows ks C Γ.length Q ms es →
      CallHeadTy D B ks Q C Γ (.methName d m ss es us names ps) (instantiatedTel ms.tel (ss ++ [τ]) es) us
```

新:

```lean
  | op {o od ts} : D.ops o = some od → od.dictParams = [] → NamesWF od.names od.params →
      od.tel.RangesScoped 0 → od.tel.WF 0 od.tparams.length 0 →
      Satisfies B ks C ts od.tparams →
      Signature D.core ks C Γ od.tel (List.replicate od.tparams.length .value) ts [] → od.rkinds = [] →
      CallHeadTy D B ks Q C Γ (.opName o ts) (instantiatedTel od.tel ts []) []
  | opDicts {o od ts ds names ps} : D.ops o = some od → od.dictParams ≠ [] → NamesWF od.names od.params →
      od.tel.RangesScoped 0 → od.tel.WF 0 od.tparams.length 0 →
      Satisfies B ks C ts od.tparams →
      Signature D.core ks C Γ od.tel (List.replicate od.tparams.length .value) ts [] → od.rkinds = [] →
      CallHeadTy D B ks Q C Γ (.opDicts o ts ds names ps) (instantiatedTel od.tel ts []) ds
  | meth {d cl τ cd m ms ss es us names ps} :
      DictEv.HasType D B ks C Γ d (.dict cl τ) → D.classes cl = some cd → cd.methods m = some ms →
      NamesWF ms.names ms.params → Satisfies B ks C ss (TypeCtx.constraints ms.tparams) →
      ms.tel.RangesScoped 0 → ms.tel.WF 0 (ms.tparams.length + 1) 0 →
      Signature D.core ks C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
      MethodRows ks C Γ.length Q ms es → ms.rkinds = [] →
      CallHeadTy D B ks Q C Γ (.methName d m ss es us names ps) (instantiatedTel ms.tel (ss ++ [τ]) es) us
```

## Surface/CheckHandler.lean: def clauseSig

旧:

```lean
def clauseSig (q : CheckFormation.Input) (P : Refinement.Program) (B : Builtins) (e : Eff)
    (o : OpRef) (r : RangeExpr) : Option OpSig :=
  if clauseIxCheck q.atoms B e o r then
    match o with
    | .prim b => match B.sig b with
      | none => none
      | some sg => if rowsTelCheck q.atoms sg.neffs sg.tel then opSigAt P B r o else none
    | _ => opSigAt P B r o
  else none
```

新:

```lean
def clauseSig (q : CheckFormation.Input) (P : Refinement.Program) (B : Builtins) (e : Eff)
    (o : OpRef) (r : RangeExpr) : Option OpSig :=
  if userNoRanges P o && clauseIxCheck q.atoms B e o r then
    match o with
    | .prim b => match B.sig b with
      | none => none
      | some sg => if rowsTelCheck q.atoms sg.neffs sg.tel then opSigAt P B r o else none
    | _ => opSigAt P B r o
  else none
```

## Surface/CheckArguments.lean: def head

旧:

```lean
def head (q : CheckFormation.Input) (D : Declarations) (B : Builtins) (sat : SatDec)
    (admits : AdmitsDec) (admitsR : RangeAdmitsDec) (caller : List Bool)
    (C : TypeCtx) (Γ : Ctx) (path : List Nat) : Expr → HeadGuide → Option (Tel × List DictEv)
  | .funName f ts es xs, .plain => do
      let rs ← closedRanges xs
      let fd ← D.funs f
      let t := functionRangeTel q rs fd.tel
      acceptHead (rangesFit rs fd.rangeParams && (decide (fd.dictParams = []) && (decide (NamesWF fd.coreNames fd.coreParams) &&
        (satAll q.atoms sat C ts (TypeCtx.constraints fd.tparams) &&
          (CheckAdmissible.instantiationCheck q caller C Γ.length fd.neffs fd.coreParams fd.ret fd.eff ts es &&
            CheckFormation.signatureInstance q D.core C Γ path t (TypeCtx.kinds fd.tparams) ts es)))))
        (CheckFormation.instTel q t ts es) []
  | .funDicts f ts es ds _names _ps xs, .plain => do
      let rs ← closedRanges xs
      let fd ← D.funs f
      let t := functionRangeTel q rs fd.tel
      acceptHead (rangesFit rs fd.rangeParams && (decide (fd.dictParams ≠ []) && (decide (NamesWF fd.coreNames fd.coreParams) &&
        (satAll q.atoms sat C ts (TypeCtx.constraints fd.tparams) &&
          (CheckAdmissible.instantiationCheck q caller C Γ.length fd.neffs fd.coreParams fd.ret fd.eff ts es &&
            CheckFormation.signatureInstance q D.core C Γ path t (TypeCtx.kinds fd.tparams) ts es)))))
        (CheckFormation.instTel q t ts es) ds
  | .primName b ts es xs, .plain => do
      let rs ← closedRanges xs
      let signature ← B.sig b
      let t := CheckFormation.instRangeTel q rs signature.tel
      acceptHead (rangeAdmissible admitsR b signature rs &&
        (decide (NamesWF signature.names signature.params) &&
          (admits b (TypeCtx.constraints C) (ts.map (Ty.normWith q.atoms)) &&
            (CheckAdmissible.primitiveAdmissibleCheck q caller C Γ.length signature ts es &&
              CheckFormation.signatureInstance q D.core C Γ path t (TypeCtx.kinds signature.tparams) ts es))))
        (CheckFormation.instTel q t ts es) []
  | .opName o ts, .plain => do
      let od ← D.ops o
      acceptHead (decide (od.dictParams = []) && (decide (NamesWF od.names od.params) &&
        (satAll q.atoms sat C ts od.tparams &&
          CheckFormation.signatureInstance q D.core C Γ path od.tel (List.replicate od.tparams.length .value) ts [])))
        (CheckFormation.instTel q od.tel ts []) []
  | .opDicts o ts ds _names _ps, .plain => do
      let od ← D.ops o
      acceptHead (decide (od.dictParams ≠ []) && (decide (NamesWF od.names od.params) &&
        (satAll q.atoms sat C ts od.tparams &&
          CheckFormation.signatureInstance q D.core C Γ path od.tel (List.replicate od.tparams.length .value) ts [])))
        (CheckFormation.instTel q od.tel ts []) ds
  | .methName d m ts es us _names _ps, .method owner target dg => do
      let cd ← D.classes owner
      let ms ← cd.methods m
      acceptHead (dict q D B sat C Γ (path ++ [0]) d (.dict owner target) dg &&
        (decide (NamesWF ms.names ms.params) &&
          (satAll q.atoms sat C ts (TypeCtx.constraints ms.tparams) &&
            (CheckFormation.signatureInstance q D.core C Γ (path ++ [1]) ms.tel
              (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ts ++ [target]) es &&
              CheckAdmissible.methodRowsCheck q caller C Γ.length ms es))))
        (CheckFormation.instTel q ms.tel (ts ++ [target]) es) us
  | .externalName f ts, .plain => do
      let d ← D.core.externalFunction f
      acceptHead (OpenRangeFormationCheck.tel q.atoms 0 d.parameters &&
        (decide (ts.length = d.tparams.length) &&
          (CheckFormation.argsKinded q D.core C ts d.kinds &&
            (satAll q.atoms sat C ts d.tparams &&
              (CheckFormation.annotations q D.core C [] (path ++ [0]) ts &&
                CheckFormation.signatureInstance q D.core C Γ (path ++ [1]) d.parameters d.kinds ts [])))))
        (CheckFormation.instTel q d.parameters ts []) []
  | _, _ => none

private theorem acceptHead_some {ok t ds u us} (h : acceptHead ok t ds = some (u, us)) :
    ok = true ∧ t = u ∧ ds = us := by
  unfold acceptHead at h
  split at h
  · cases h; exact ⟨by assumption, rfl, rfl⟩
  · cases h

/-- 成功した探索は、宣言と実引数の形成・制約・範囲の許容を満たす直接の頭を返す。 -/
```

新:

```lean
def head (q : CheckFormation.Input) (D : Declarations) (B : Builtins) (sat : SatDec)
    (admits : AdmitsDec) (admitsR : RangeAdmitsDec) (caller : List Bool)
    (C : TypeCtx) (Γ : Ctx) (path : List Nat) : Expr → HeadGuide → Option (Tel × List DictEv)
  | .funName f ts es xs, .plain => do
      let rs ← closedRanges xs
      let fd ← D.funs f
      let t := functionRangeTel q rs fd.tel
      acceptHead (rangesFit rs fd.rangeParams && (decide (fd.dictParams = []) && (decide (NamesWF fd.coreNames fd.coreParams) &&
        (satAll q.atoms sat C ts (TypeCtx.constraints fd.tparams) &&
          (CheckAdmissible.instantiationCheck q caller C Γ.length fd.neffs fd.coreParams fd.ret fd.eff ts es &&
            CheckFormation.signatureInstance q D.core C Γ path t (TypeCtx.kinds fd.tparams) ts es)))))
        (CheckFormation.instTel q t ts es) []
  | .funDicts f ts es ds _names _ps xs, .plain => do
      let rs ← closedRanges xs
      let fd ← D.funs f
      let t := functionRangeTel q rs fd.tel
      acceptHead (rangesFit rs fd.rangeParams && (decide (fd.dictParams ≠ []) && (decide (NamesWF fd.coreNames fd.coreParams) &&
        (satAll q.atoms sat C ts (TypeCtx.constraints fd.tparams) &&
          (CheckAdmissible.instantiationCheck q caller C Γ.length fd.neffs fd.coreParams fd.ret fd.eff ts es &&
            CheckFormation.signatureInstance q D.core C Γ path t (TypeCtx.kinds fd.tparams) ts es)))))
        (CheckFormation.instTel q t ts es) ds
  | .primName b ts es xs, .plain => do
      let rs ← closedRanges xs
      let signature ← B.sig b
      let t := CheckFormation.instRangeTel q rs signature.tel
      acceptHead (rangeAdmissible admitsR b signature rs &&
        (decide (NamesWF signature.names signature.params) &&
          (admits b (TypeCtx.constraints C) (ts.map (Ty.normWith q.atoms)) &&
            (CheckAdmissible.primitiveAdmissibleCheck q caller C Γ.length signature ts es &&
              CheckFormation.signatureInstance q D.core C Γ path t (TypeCtx.kinds signature.tparams) ts es))))
        (CheckFormation.instTel q t ts es) []
  | .opName o ts, .plain => do
      let od ← D.ops o
      acceptHead (decide (od.rkinds = []) && (decide (od.dictParams = []) && (decide (NamesWF od.names od.params) &&
        (satAll q.atoms sat C ts od.tparams &&
          CheckFormation.signatureInstance q D.core C Γ path od.tel (List.replicate od.tparams.length .value) ts []))))
        (CheckFormation.instTel q od.tel ts []) []
  | .opDicts o ts ds _names _ps, .plain => do
      let od ← D.ops o
      acceptHead (decide (od.rkinds = []) && (decide (od.dictParams ≠ []) && (decide (NamesWF od.names od.params) &&
        (satAll q.atoms sat C ts od.tparams &&
          CheckFormation.signatureInstance q D.core C Γ path od.tel (List.replicate od.tparams.length .value) ts []))))
        (CheckFormation.instTel q od.tel ts []) ds
  | .methName d m ts es us _names _ps, .method owner target dg => do
      let cd ← D.classes owner
      let ms ← cd.methods m
      acceptHead (decide (ms.rkinds = []) && (dict q D B sat C Γ (path ++ [0]) d (.dict owner target) dg &&
        (decide (NamesWF ms.names ms.params) &&
          (satAll q.atoms sat C ts (TypeCtx.constraints ms.tparams) &&
            (CheckFormation.signatureInstance q D.core C Γ (path ++ [1]) ms.tel
              (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ts ++ [target]) es &&
              CheckAdmissible.methodRowsCheck q caller C Γ.length ms es)))))
        (CheckFormation.instTel q ms.tel (ts ++ [target]) es) us
  | .externalName f ts, .plain => do
      let d ← D.core.externalFunction f
      acceptHead (OpenRangeFormationCheck.tel q.atoms 0 d.parameters &&
        (decide (ts.length = d.tparams.length) &&
          (CheckFormation.argsKinded q D.core C ts d.kinds &&
            (satAll q.atoms sat C ts d.tparams &&
              (CheckFormation.annotations q D.core C [] (path ++ [0]) ts &&
                CheckFormation.signatureInstance q D.core C Γ (path ++ [1]) d.parameters d.kinds ts [])))))
        (CheckFormation.instTel q d.parameters ts []) []
  | _, _ => none

private theorem acceptHead_some {ok t ds u us} (h : acceptHead ok t ds = some (u, us)) :
    ok = true ∧ t = u ∧ ds = us := by
  unfold acceptHead at h
  split at h
  · cases h; exact ⟨by assumption, rfl, rfl⟩
  · cases h

/-- 成功した探索は、宣言と実引数の形成・制約・範囲の許容を満たす直接の頭を返す。 -/
```

## Surface/CheckOpenArguments.lean: def head

旧:

```lean
def head (q : CheckFormation.Input) (D : Declarations) (builtinSource : BuiltinSource) (sat : SatDec)
    (admits : AdmitsDec) (admitsR : RangeAdmitsDec) (caller : List Bool)
    (C : TypeCtx) (Γ : Ctx) (path : List Nat) : Expr → HeadGuide → Option (Tel × List DictEv)
  | .funName f ts es xs, .plain => do
      let fd ← D.funs f
      let t := openRangeTel q xs fd.tel
      acceptHead ((rangeSupport q.atoms xs &&
        (rangeArguments q.rangeKinds xs fd.rangeParams &&
          (OpenRangeFormationCheck.tel q.atoms fd.rangeParams.length fd.tel &&
            CheckFormation.wfTel q fd.rangeParams.length fd.tparams.length 0 fd.tel))) && (decide (fd.dictParams = []) && (decide (NamesWF fd.coreNames fd.coreParams) &&
        (satAll q builtinSource sat C ts (TypeCtx.constraints fd.tparams) &&
          (CheckOpenAdmissible.instantiationCheck q caller C Γ.length fd.neffs fd.coreParams fd.ret fd.eff ts es &&
            CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ path t (TypeCtx.kinds fd.tparams) ts es)))))
        (CheckFormation.instTel q t ts es) []
  | .funDicts f ts es ds _names _ps xs, .plain => do
      let fd ← D.funs f
      let t := openRangeTel q xs fd.tel
      acceptHead ((rangeSupport q.atoms xs &&
        (rangeArguments q.rangeKinds xs fd.rangeParams &&
          (OpenRangeFormationCheck.tel q.atoms fd.rangeParams.length fd.tel &&
            CheckFormation.wfTel q fd.rangeParams.length fd.tparams.length 0 fd.tel))) && (decide (fd.dictParams ≠ []) && (decide (NamesWF fd.coreNames fd.coreParams) &&
        (satAll q builtinSource sat C ts (TypeCtx.constraints fd.tparams) &&
          (CheckOpenAdmissible.instantiationCheck q caller C Γ.length fd.neffs fd.coreParams fd.ret fd.eff ts es &&
            CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ path t (TypeCtx.kinds fd.tparams) ts es)))))
        (CheckFormation.instTel q t ts es) ds
  | .primName b ts es xs, .plain => do
      let signature ← builtinSource.builtins.sig b
      let t := openRangeTel q xs signature.tel
      acceptHead ((rangeSupport q.atoms xs &&
        (rangeArguments q.rangeKinds xs signature.rkinds &&
          (CheckOpenFormation.primScopedCheck q D.core signature &&
            ranges builtinSource admitsR b signature xs))) &&
        (decide (NamesWF signature.names signature.params) &&
          ((admits b (TypeCtx.constraints C) (ts.map (Ty.normWith q.atoms)) && typeArguments q builtinSource ts) &&
            (CheckOpenAdmissible.primitiveAdmissibleCheck q caller C Γ.length signature ts es &&
              CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ path t (TypeCtx.kinds signature.tparams) ts es))))
        (CheckFormation.instTel q t ts es) []
  | .opName o ts, .plain => do
      let od ← D.ops o
      acceptHead ((OpenRangeFormationCheck.tel q.atoms 0 od.tel &&
        CheckFormation.wfTel q 0 od.tparams.length 0 od.tel) && (decide (od.dictParams = []) && (decide (NamesWF od.names od.params) &&
        (satAll q builtinSource sat C ts od.tparams &&
          CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ path od.tel (List.replicate od.tparams.length .value) ts []))))
        (CheckFormation.instTel q od.tel ts []) []
  | .opDicts o ts ds _names _ps, .plain => do
      let od ← D.ops o
      acceptHead ((OpenRangeFormationCheck.tel q.atoms 0 od.tel &&
        CheckFormation.wfTel q 0 od.tparams.length 0 od.tel) && (decide (od.dictParams ≠ []) && (decide (NamesWF od.names od.params) &&
        (satAll q builtinSource sat C ts od.tparams &&
          CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ path od.tel (List.replicate od.tparams.length .value) ts []))))
        (CheckFormation.instTel q od.tel ts []) ds
  | .methName d m ts es us _names _ps, .method owner target dg => do
      let cd ← D.classes owner
      let ms ← cd.methods m
      acceptHead ((OpenRangeFormationCheck.tel q.atoms 0 ms.tel &&
        CheckFormation.wfTel q 0 (ms.tparams.length + 1) 0 ms.tel) && (dict q D builtinSource sat C Γ (path ++ [0]) d (.dict owner target) dg &&
        (decide (NamesWF ms.names ms.params) &&
          (satAll q builtinSource sat C ts (TypeCtx.constraints ms.tparams) &&
            (CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ (path ++ [1]) ms.tel
              (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ts ++ [target]) es &&
              CheckOpenAdmissible.methodRowsCheck q caller C Γ.length ms es)))))
        (CheckFormation.instTel q ms.tel (ts ++ [target]) es) us
  | .externalName f ts, .plain => do
      let d ← D.core.externalFunction f
      acceptHead ((decide (d.tparams = []) && OpenRangeFormationCheck.tel q.atoms 0 d.parameters) &&
        (decide (ts.length = d.tparams.length) &&
        (CheckFormation.argsKinded q D.core C ts d.kinds &&
          (CheckArguments.satAll q.atoms sat C ts d.tparams &&
            (CheckFormation.annotations q D.core C [] (path ++ [0]) ts &&
              CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ (path ++ [1]) d.parameters d.kinds ts [])))))
        (CheckFormation.instTel q d.parameters ts []) []
  | _, _ => none

private theorem acceptHead_some {ok t ds u us} (h : acceptHead ok t ds = some (u, us)) :
    ok = true ∧ t = u ∧ ds = us := by
  unfold acceptHead at h
  split at h
  · cases h; exact ⟨by assumption, rfl, rfl⟩
  · cases h


/-- 開いた範囲文脈の頭は、有限の形成と許容の検査から表層の導出を返す。 -/
```

新:

```lean
def head (q : CheckFormation.Input) (D : Declarations) (builtinSource : BuiltinSource) (sat : SatDec)
    (admits : AdmitsDec) (admitsR : RangeAdmitsDec) (caller : List Bool)
    (C : TypeCtx) (Γ : Ctx) (path : List Nat) : Expr → HeadGuide → Option (Tel × List DictEv)
  | .funName f ts es xs, .plain => do
      let fd ← D.funs f
      let t := openRangeTel q xs fd.tel
      acceptHead ((rangeSupport q.atoms xs &&
        (rangeArguments q.rangeKinds xs fd.rangeParams &&
          (OpenRangeFormationCheck.tel q.atoms fd.rangeParams.length fd.tel &&
            CheckFormation.wfTel q fd.rangeParams.length fd.tparams.length 0 fd.tel))) && (decide (fd.dictParams = []) && (decide (NamesWF fd.coreNames fd.coreParams) &&
        (satAll q builtinSource sat C ts (TypeCtx.constraints fd.tparams) &&
          (CheckOpenAdmissible.instantiationCheck q caller C Γ.length fd.neffs fd.coreParams fd.ret fd.eff ts es &&
            CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ path t (TypeCtx.kinds fd.tparams) ts es)))))
        (CheckFormation.instTel q t ts es) []
  | .funDicts f ts es ds _names _ps xs, .plain => do
      let fd ← D.funs f
      let t := openRangeTel q xs fd.tel
      acceptHead ((rangeSupport q.atoms xs &&
        (rangeArguments q.rangeKinds xs fd.rangeParams &&
          (OpenRangeFormationCheck.tel q.atoms fd.rangeParams.length fd.tel &&
            CheckFormation.wfTel q fd.rangeParams.length fd.tparams.length 0 fd.tel))) && (decide (fd.dictParams ≠ []) && (decide (NamesWF fd.coreNames fd.coreParams) &&
        (satAll q builtinSource sat C ts (TypeCtx.constraints fd.tparams) &&
          (CheckOpenAdmissible.instantiationCheck q caller C Γ.length fd.neffs fd.coreParams fd.ret fd.eff ts es &&
            CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ path t (TypeCtx.kinds fd.tparams) ts es)))))
        (CheckFormation.instTel q t ts es) ds
  | .primName b ts es xs, .plain => do
      let signature ← builtinSource.builtins.sig b
      let t := openRangeTel q xs signature.tel
      acceptHead ((rangeSupport q.atoms xs &&
        (rangeArguments q.rangeKinds xs signature.rkinds &&
          (CheckOpenFormation.primScopedCheck q D.core signature &&
            ranges builtinSource admitsR b signature xs))) &&
        (decide (NamesWF signature.names signature.params) &&
          ((admits b (TypeCtx.constraints C) (ts.map (Ty.normWith q.atoms)) && typeArguments q builtinSource ts) &&
            (CheckOpenAdmissible.primitiveAdmissibleCheck q caller C Γ.length signature ts es &&
              CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ path t (TypeCtx.kinds signature.tparams) ts es))))
        (CheckFormation.instTel q t ts es) []
  | .opName o ts, .plain => do
      let od ← D.ops o
      acceptHead (decide (od.rkinds = []) && ((OpenRangeFormationCheck.tel q.atoms 0 od.tel &&
        CheckFormation.wfTel q 0 od.tparams.length 0 od.tel) && (decide (od.dictParams = []) && (decide (NamesWF od.names od.params) &&
        (satAll q builtinSource sat C ts od.tparams &&
          CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ path od.tel (List.replicate od.tparams.length .value) ts [])))))
        (CheckFormation.instTel q od.tel ts []) []
  | .opDicts o ts ds _names _ps, .plain => do
      let od ← D.ops o
      acceptHead (decide (od.rkinds = []) && ((OpenRangeFormationCheck.tel q.atoms 0 od.tel &&
        CheckFormation.wfTel q 0 od.tparams.length 0 od.tel) && (decide (od.dictParams ≠ []) && (decide (NamesWF od.names od.params) &&
        (satAll q builtinSource sat C ts od.tparams &&
          CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ path od.tel (List.replicate od.tparams.length .value) ts [])))))
        (CheckFormation.instTel q od.tel ts []) ds
  | .methName d m ts es us _names _ps, .method owner target dg => do
      let cd ← D.classes owner
      let ms ← cd.methods m
      acceptHead (decide (ms.rkinds = []) && ((OpenRangeFormationCheck.tel q.atoms 0 ms.tel &&
        CheckFormation.wfTel q 0 (ms.tparams.length + 1) 0 ms.tel) && (dict q D builtinSource sat C Γ (path ++ [0]) d (.dict owner target) dg &&
        (decide (NamesWF ms.names ms.params) &&
          (satAll q builtinSource sat C ts (TypeCtx.constraints ms.tparams) &&
            (CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ (path ++ [1]) ms.tel
              (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ts ++ [target]) es &&
              CheckOpenAdmissible.methodRowsCheck q caller C Γ.length ms es))))))
        (CheckFormation.instTel q ms.tel (ts ++ [target]) es) us
  | .externalName f ts, .plain => do
      let d ← D.core.externalFunction f
      acceptHead ((decide (d.tparams = []) && OpenRangeFormationCheck.tel q.atoms 0 d.parameters) &&
        (decide (ts.length = d.tparams.length) &&
        (CheckFormation.argsKinded q D.core C ts d.kinds &&
          (CheckArguments.satAll q.atoms sat C ts d.tparams &&
            (CheckFormation.annotations q D.core C [] (path ++ [0]) ts &&
              CheckOpenFormation.signatureInstance q q.rangeKinds D.core C Γ (path ++ [1]) d.parameters d.kinds ts [])))))
        (CheckFormation.instTel q d.parameters ts []) []
  | _, _ => none

private theorem acceptHead_some {ok t ds u us} (h : acceptHead ok t ds = some (u, us)) :
    ok = true ∧ t = u ∧ ds = us := by
  unfold acceptHead at h
  split at h
  · cases h; exact ⟨by assumption, rfl, rfl⟩
  · cases h


/-- 開いた範囲文脈の頭は、有限の形成と許容の検査から表層の導出を返す。 -/
```

## 新規の検査

旧には同名の定義が無い。

```lean
def userNoRanges (P : Refinement.Program) : OpRef → Bool
  | .user name => match P.ops name with
    | none => false
    | some od => decide (od.rkinds = [])
  | _ => true
```
