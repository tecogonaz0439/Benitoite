# 段11の定義・規則と前提の供給

基準は `226451883`。既存の核の規則・主な言明・信頼条件の定義は変えない。[全差分](s11-definitions.patch)と[補題の完全な署名](s11-statements.md)も参照する。

## formal/Benitoite/Release/Refinement/Surface/Rules.lean: CallHeadTyのメソッド

旧:

```lean
  | meth {d cl τ cd m ms ss es us names ps} :
      DictEv.HasType D B C Γ d (.dict cl τ) → D.classes cl = some cd → cd.methods m = some ms →
      NamesWF ms.names ms.params → SatAll B C ss (TypeCtx.constraints ms.tparams) →
      SignatureInstance D.core C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
      MethodRowsAdmissible C Γ.length Q ms es → ms.rkinds = [] →
      CallHeadTy D B Q C Γ (.methName d m ss es us names ps) (instantiatedTel ms.tel (ss ++ [τ]) es) us
```

新:

```lean
  | methRanges {d cl τ cd m ms ss es us names ps rs} :
      DictEv.HasType D B C Γ d (.dict cl τ) → D.classes cl = some cd → cd.methods m = some ms →
      NamesWF ms.names ms.params → SatAll B C ss (TypeCtx.constraints ms.tparams) →
      SignatureInstance D.core C Γ (ms.instTel rs) (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
      MethodRowsAdmissible C Γ.length Q ms es → RangesFit rs ms.rkinds →
      CallHeadTy D B Q C Γ (.methName d m ss es us names ps (rs.map RangeIx.fixed)) (instantiatedTel (ms.instTel rs) (ss ++ [τ]) es) us
```

## formal/Benitoite/Release/Refinement/Surface/Rules.lean: 名前の値化

旧:

```lean
    | E_MethName {Δ C Γ Φ R p d m ss es us names ps t r ε r' e'} :
        CallHeadTy D B Q C Γ (.methName d m ss es us names ps) t us →
        NamesWF names ps → Ty.Annotation D.core C Γ (.fn names ps r ε) →
        ValsTel D B C (hideConts Γ) ps.length (bindParams (hideConts Γ) ps) (liftMany ps.length Φ)
          (us.map (fun u => u.toVal.rename (· + ps.length)) ++ boundVars ps.length)
          (Tel.shiftV ps.length 0 t) r' e' →
        Ty.LeQ D.core (bindParams (hideConts Γ) ps) (liftMany ps.length Φ) r' (r.shiftV ps.length 0) →
        Eff.Covers (bindParams (hideConts Γ) ps) (liftMany ps.length Φ) (Eff.shiftV ps.length 0 ε) e' →
        HasTypeQ D B opPrim Q Δ C Γ Φ R p (.methName d m ss es us names ps) (.fn names ps r ε) Eff.empty
    /-- 01-12「名前とリテラル」: prelude の関数 M.g。型検査器が選んだ範囲の列で具体化する。 -/
```

新:

```lean
    | E_MethName {Δ C Γ Φ R p d m ss es us names ps rs t r ε r' e'} :
        CallHeadTy D B Q C Γ (.methName d m ss es us names ps rs) t us →
        NamesWF names ps → Ty.Annotation D.core C Γ (.fn names ps r ε) →
        ValsTel D B C (hideConts Γ) ps.length (bindParams (hideConts Γ) ps) (liftMany ps.length Φ)
          (us.map (fun u => u.toVal.rename (· + ps.length)) ++ boundVars ps.length)
          (Tel.shiftV ps.length 0 t) r' e' →
        Ty.LeQ D.core (bindParams (hideConts Γ) ps) (liftMany ps.length Φ) r' (r.shiftV ps.length 0) →
        Eff.Covers (bindParams (hideConts Γ) ps) (liftMany ps.length Φ) (Eff.shiftV ps.length 0 ε) e' →
        HasTypeQ D B opPrim Q Δ C Γ Φ R p (.methName d m ss es us names ps rs) (.fn names ps r ε) Eff.empty
    /-- 01-12「名前とリテラル」: prelude の関数 M.g。型検査器が選んだ範囲の列で具体化する。 -/
```

## formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean: CallHeadTyのメソッド

旧:

```lean
  | meth {d cl τ cd m ms ss es us names ps} :
      DictEv.HasType D B ks C Γ d (.dict cl τ) → D.classes cl = some cd → cd.methods m = some ms →
      NamesWF ms.names ms.params → Satisfies B ks C ss (TypeCtx.constraints ms.tparams) →
      ms.tel.RangesScoped 0 → ms.tel.WF 0 (ms.tparams.length + 1) 0 →
      Signature D.core ks C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
      MethodRows ks C Γ.length Q ms es → ms.rkinds = [] →
      CallHeadTy D B ks Q C Γ (.methName d m ss es us names ps) (instantiatedTel ms.tel (ss ++ [τ]) es) us
```

新:

```lean
  | methRanges {d cl τ cd m ms ss es us names ps xs} :
      DictEv.HasType D B ks C Γ d (.dict cl τ) → D.classes cl = some cd → cd.methods m = some ms →
      NamesWF ms.names ms.params → Satisfies B ks C ss (TypeCtx.constraints ms.tparams) →
      ms.tel.RangesScoped ms.rkinds.length → ms.tel.WF ms.rkinds.length (ms.tparams.length + 1) 0 →
      Signature D.core ks C Γ (openRangeTel xs ms.tel) (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es →
      MethodRows ks C Γ.length Q ms es → RangeArguments ks xs ms.rkinds →
      CallHeadTy D B ks Q C Γ (.methName d m ss es us names ps xs)
        (instantiatedTel (openRangeTel xs ms.tel) (ss ++ [τ]) es) us
```

## formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean: 名前の値化

旧:

```lean
    | E_MethName {ks opPrim Q Δ C Γ Φ R p d m ss es us names ps t r ε r' e'} :
        CallHeadTy D B ks Q C Γ (.methName d m ss es us names ps) t us →
        NamesWF names ps → Ty.AnnotationR D.core ks C Γ (.fn names ps r ε) →
        ValsTel D B ks C (hideConts Γ) ps.length (bindParams (hideConts Γ) ps) (liftMany ps.length Φ)
          (us.map (fun u => u.toVal.rename (· + ps.length)) ++ boundVars ps.length)
          (Tel.shiftV ps.length 0 t) r' e' →
        Ty.LeQ D.core (bindParams (hideConts Γ) ps) (liftMany ps.length Φ) r' (r.shiftV ps.length 0) →
        Eff.Covers (bindParams (hideConts Γ) ps) (liftMany ps.length Φ) (Eff.shiftV ps.length 0 ε) e' →
        HasTypeQ D B ks opPrim Q Δ C Γ Φ R p (.methName d m ss es us names ps) (.fn names ps r ε) Eff.empty
    /-- 01-12「名前とリテラル」: prelude の関数 M.g。型検査器が選んだ範囲の列で具体化する。 -/
```

新:

```lean
    | E_MethName {ks opPrim Q Δ C Γ Φ R p d m ss es us names ps xs t r ε r' e'} :
        CallHeadTy D B ks Q C Γ (.methName d m ss es us names ps xs) t us →
        NamesWF names ps → Ty.AnnotationR D.core ks C Γ (.fn names ps r ε) →
        ValsTel D B ks C (hideConts Γ) ps.length (bindParams (hideConts Γ) ps) (liftMany ps.length Φ)
          (us.map (fun u => u.toVal.rename (· + ps.length)) ++ boundVars ps.length)
          (Tel.shiftV ps.length 0 t) r' e' →
        Ty.LeQ D.core (bindParams (hideConts Γ) ps) (liftMany ps.length Φ) r' (r.shiftV ps.length 0) →
        Eff.Covers (bindParams (hideConts Γ) ps) (liftMany ps.length Φ) (Eff.shiftV ps.length 0 ε) e' →
        HasTypeQ D B ks opPrim Q Δ C Γ Φ R p (.methName d m ss es us names ps xs) (.fn names ps r ε) Eff.empty
    /-- 01-12「名前とリテラル」: prelude の関数 M.g。型検査器が選んだ範囲の列で具体化する。 -/
```

## formal/Benitoite/Release/Refinement/Surface/Program.lean: def ImplDecl.WellTyped

旧:

```lean
def ImplDecl.WellTyped (D : Declarations) (B : Builtins) (opPrim : OpPrim) (id : ImplDecl)
    (views : MethName → CoverageView := fun _ => D.view) : Prop :=
  ∃ cd, D.classes id.cls = some cd ∧
    (∀ m, (id.methods m).isSome = (cd.methods m).isSome) ∧
    (∀ s, (id.supers s).isSome = decide (s ∈ cd.supers)) ∧
    Ty.HasKind D.core (TypeCtx.kinds (TypeCtx.values id.tparams)) id.target cd.argumentKind ∧
    TypeAnnotations D.core (TypeCtx.values id.tparams) [] id.dictTys ∧
    (∀ m ms, cd.methods m = some ms → ∃ body, id.methods m = some body ∧
      NamesWF ms.names ms.params ∧
      BodyTy (D.withView (views m)) B opPrim (QTel ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body) ∧
    (∀ s ∈ cd.supers, ∃ u, id.supers s = some u ∧
      DictEv.HasType D B (TypeCtx.values id.tparams) (bindParams [] id.dictTys) u (.dict s id.target))

theorem BodyTy.desugar {D op Q C Γ Φ t body} (h : BodyTy D B op Q C Γ Φ t body) (hR : D.Realizes P)
    (hA : Builtins.ValueAssumptions P B) :
    TelBodyTy P B StoreTy.empty Q C Γ Φ t (desugarBlock op .tail body) := by
  induction h with
  | done hb => exact .done (hb.desugar hR hA)
  | param _ ih => exact .param ih
```

新:

```lean
def ImplDecl.WellTyped (D : Declarations) (B : Builtins) (opPrim : OpPrim) (id : ImplDecl)
    (views : MethName → CoverageView := fun _ => D.view) : Prop :=
  ∃ cd, D.classes id.cls = some cd ∧
    (∀ m, (id.methods m).isSome = (cd.methods m).isSome) ∧
    (∀ s, (id.supers s).isSome = decide (s ∈ cd.supers)) ∧
    Ty.HasKind D.core (TypeCtx.kinds (TypeCtx.values id.tparams)) id.target cd.argumentKind ∧
    TypeAnnotations D.core (TypeCtx.values id.tparams) [] id.dictTys ∧
    (∀ m ms, cd.methods m = some ms → ∃ body, id.methods m = some body ∧
      NamesWF ms.names ms.params ∧
      BodyTyR (D.withView (views m)) B opPrim (QTel ms.tel) ms.rkinds (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body) ∧
    (∀ s ∈ cd.supers, ∃ u, id.supers s = some u ∧
      DictEv.HasType D B (TypeCtx.values id.tparams) (bindParams [] id.dictTys) u (.dict s id.target))
```

## formal/Benitoite/Release/Refinement/Surface/Theorems.lean: def ImplDecl.Scoped

旧:

```lean
def ImplDecl.Scoped (D : Declarations) (id : ImplDecl) : Prop :=
  (∀ p ∈ id.dictParams, p.2 < id.tparams.length) ∧
    id.target.SourceScoped 0 id.tparams.length 0 0 ∧
    Ty.Annotation D.core (TypeCtx.values id.tparams) [] id.target ∧
    TypeAnnotations D.core (TypeCtx.values id.tparams) [] id.dictTys ∧
    (∀ a ∈ id.dictTys, a.HasKind D.core (List.replicate id.tparams.length .value) .value) ∧
    (∀ s u, id.supers s = some u → u.Scoped id.tparams.length 0 id.dictTys.length) ∧
    (∀ cd m ms body, D.classes id.cls = some cd → cd.methods m = some ms → id.methods m = some body →
      body.Scoped (ms.tparams.length + id.tparams.length) ms.neffs (id.dictTys.length + ms.params.length))
```

新:

```lean
def ImplDecl.Scoped (D : Declarations) (id : ImplDecl) : Prop :=
  (∀ p ∈ id.dictParams, p.2 < id.tparams.length) ∧
    id.target.SourceScoped 0 id.tparams.length 0 0 ∧
    Ty.Annotation D.core (TypeCtx.values id.tparams) [] id.target ∧
    TypeAnnotations D.core (TypeCtx.values id.tparams) [] id.dictTys ∧
    (∀ a ∈ id.dictTys, a.HasKind D.core (List.replicate id.tparams.length .value) .value) ∧
    (∀ s u, id.supers s = some u → u.Scoped id.tparams.length 0 id.dictTys.length) ∧
    (∀ cd m ms body, D.classes id.cls = some cd → cd.methods m = some ms → id.methods m = some body →
      body.Scoped (ms.tparams.length + id.tparams.length) ms.neffs (id.dictTys.length + ms.params.length)
        (nr := ms.rkinds.length))
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean: def checkMethods

旧:

```lean
def checkMethods (check : BlockChecker) (q : Check.Input) (i : ImplName) (path : List Nat)
    (id : ImplDecl) (cd : ClassDecl) (views : MethName → CoverageView) : Bool :=
  q.methods.all fun m => match cd.methods m, id.methods m with
  | none, none => true
  | some ms, some body =>
      let bodyQ := {q with D := q.D.withView (views m), proofSteps := q.methodSteps i m}
      decide (q.methodParamNames i m = ms.names) &&
        (decide (NamesWF ms.names ms.params) &&
          (rowsTelCheck q.formation.atoms ms.neffs ms.tel &&
            checkBodyTel check bodyQ (telQ ms.neffs ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
              (bindParams [] (id.dictTys.map (shiftType q ms.tparams.length))) []
              (path ++ [q.methods.idxOf m]) (methodTel q id ms) body))
  | _, _ => false
```

新:

```lean
def checkMethods (check : BlockChecker) (q : Check.Input) (i : ImplName) (path : List Nat)
    (id : ImplDecl) (cd : ClassDecl) (views : MethName → CoverageView) : Bool :=
  q.methods.all fun m => match cd.methods m, id.methods m with
  | none, none => true
  | some ms, some body =>
      let bodyQ := {q with D := q.D.withView (views m), proofSteps := q.methodSteps i m}
      decide (q.methodParamNames i m = ms.names) &&
        (decide (NamesWF ms.names ms.params) &&
          (rowsTelCheck q.formation.atoms ms.neffs ms.tel &&
            (decide (ms.rkinds = []) && checkBodyTel check bodyQ (telQ ms.neffs ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
              (bindParams [] (id.dictTys.map (shiftType q ms.tparams.length))) []
              (path ++ [q.methods.idxOf m]) (methodTel q id ms) body)))
  | _, _ => false
```

## 前提の供給と境界

- 閉じた頭は、選んだ `rs` の `RangesFit` と `ms.instTel rs` の `SignatureInstance` を使う。開いた頭は、元の `ks` の `RangeArguments` を使う。`MethodRangeCheck.sound/close` は既存の具体化の保存から全具体化の適合と項の列の一致を供給する。
- 開いた型・行実引数の深さは `ks.length` のままであり、J1の深さ0の閉性は各具体化の後に `SignatureCheck.sound` から得る。辞書の選択にはメソッド自身の範囲列を加えず、`MethodRowsCheck.ks` を取り替えない。
- 本体の型付けとscopeは `ms.rkinds` を使う。`BodyTyR.desugar` が同じ本体の全具体化を返し、実装の脱糖の `hkr` は不要になる。上位辞書は同じ判断である。
- checkerの非空の実装の受理はまだ実装していない。既存の閉じた本体の検査だけで新しい非空の `BodyTyR` を作ることを避け、`checkMethods` の空種類の検査成功から通常の `BodyTy` を `BodyTyR []` へ供給する。閉じた・開いた呼出し頭のcheckerの受理は従来の空列だけであり、プログラム全体の暫定拒否も維持する。
- `StateTyE/StartCondition/CoreAssumptions` は段開始版と同一である。本段に新しい閉性契約や応答の信頼条件は無い。既存の正常応答の実証明も変更していない。
