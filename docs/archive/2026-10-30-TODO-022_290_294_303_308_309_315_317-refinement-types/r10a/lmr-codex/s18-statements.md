# 段18の定義と補題の旧・新の言明

基準 `f0beba10c`。省略した文脈の前提はない。新規は「旧: 同名宣言なし」である。定義の本体と証明の差は [全差分](s18-definitions.patch) に保存する。

## ClauseCoverage.AtomCovers

旧: 同名宣言なし。

新:

```lean
def AtomCovers (n : Nat) (outer inner : Atom) : Prop
```

## ClauseCoverage.Covers

旧: 同名宣言なし。

新:

```lean
def Covers (n : Nat) (outer inner : Eff) : Prop
```

## ClauseCoverage.of_covers

旧: 同名宣言なし。

新:

```lean
theorem of_covers {Γ Φ n outer inner} (h : Eff.Covers Γ Φ outer inner) : Covers n outer inner
```

## ClauseCoverage.atom_map

旧: 同名宣言なし。

新:

```lean
private theorem atom_map {n a b} (h : AtomCovers n a b) (ρ : Nat → RangeIx)
    (hρ : ∀ i, i < n → ∃ r, ρ i = .fixed r) :
    (mapAtomRanges ρ a).Covers (mapAtomRanges ρ b)
```

## ClauseCoverage.mapRanges

旧: 同名宣言なし。

新:

```lean
theorem mapRanges {n outer inner Γ Φ} (h : Covers n outer inner) (ρ : Nat → RangeIx)
    (hρ : ∀ i, i < n → ∃ r, ρ i = .fixed r) :
    Eff.Covers Γ Φ (Eff.mapRanges ρ outer) (Eff.mapRanges ρ inner)
```

## ClauseCoverage.instR

旧: 同名宣言なし。

新:

```lean
theorem instR {n outer inner Γ Φ} (h : Covers n outer inner) (rs : List RangeExpr)
    (hlen : n ≤ rs.length) : Eff.Covers Γ Φ (Eff.instR rs outer) (Eff.instR rs inner)
```

## CheckCompare.clauseAtomCovers

旧: 同名宣言なし。

新:

```lean
def clauseAtomCovers (n : Nat) (outer inner : Atom) : Bool
```

## CheckCompare.clauseAtomCovers_sound

旧: 同名宣言なし。

新:

```lean
theorem clauseAtomCovers_sound {n outer inner} (h : clauseAtomCovers n outer inner = true) :
    ClauseCoverage.AtomCovers n outer inner
```

## CheckCompare.clauseEffCovers

旧: 同名宣言なし。

新:

```lean
def clauseEffCovers (s : List Atom) (n : Nat) (outer inner : Eff) : Bool
```

## CheckCompare.clauseEffCovers_sound

旧: 同名宣言なし。

新:

```lean
theorem clauseEffCovers_sound {s n outer inner} (hi : inner.Support (· ∈ s))
    (ho : Ty.SupportList (· ∈ s) outer.fails) (h : clauseEffCovers s n outer inner = true) :
    ClauseCoverage.Covers n outer inner
```

## ClauseRangesDesugar.clause_ranges_desugar

旧:

```lean
theorem clause_ranges_desugar {D : Declarations} {P B ks op Q Δ C Γ Φ R eb o od nr n ntys body cs t e ndicts}
    (hR : D.Realizes P) (hA : Builtins.ValueAssumptions P B) (σ : Instance ks)
    (hd : D.ops o = some od) (hl : od.rkinds.length = nr + 1)
    (hn : NamesWF od.names od.params) (hc : ndicts + n = od.params.length) (hk : ntys = od.tparams.length)
    (hsc : od.tel.RangesScoped od.rkinds.length) (hw : od.tel.WF od.rkinds.length od.tparams.length 0)
    (hΓwf : ∀ (i : Nat) (a : Ty), Γ[i]? = some (some a) → a.WF ks.length C.length Γ.length)
    (hΓ : ∀ a ∈ Γ, ∀ t, a = some t → t.RangesScoped ks.length)
    (ht : Ty.AnnotationR D.core ks C Γ t ∧ t.RangesScoped ks.length)
    (he : RowAnnotations D.core ks C Γ [e] ∧ e.RangesScoped ks.length)
    (hr : ∀ r, R = some r → Ty.AnnotationR D.core ks C Γ r ∧ r.RangesScoped ks.length)
    (hb : ∀ τ : Instance (od.rkinds ++ ks),
      BlockCore P B op Q [] ((od.sigR []).tparams ++ C)
        ((od.sigR []).context (Γ.mapRanges (fun i => .rvar (shiftIndex (nr + 1) 0 i)))
          (t.shiftR (nr + 1) 0) (Eff.shiftR (nr + 1) 0 e))
        (liftMany (od.params.length + 1) Φ)
        (R.map (fun r => (shiftTypes od.tparams.length 0 (r.shiftR (nr + 1) 0)).shiftV (od.params.length + 1) 0))
        .other body ((shiftTypes od.tparams.length 0 (t.shiftR (nr + 1) 0)).shiftV (od.params.length + 1) 0)
        ((shiftRowsTypes od.tparams.length 0 (Eff.shiftR (nr + 1) 0 e)).shiftV (od.params.length + 1) 0) τ.val)
    (hrest : ClausesCore P B op Q Δ C Γ Φ R eb cs t e σ.val) :
    ClausesCore P B op Q Δ C Γ Φ R eb
      (.cons (.user o) n ntys body cs ndicts (nr + 1)) t e σ.val
```

新:

```lean
theorem clause_ranges_desugar {D : Declarations} {P B ks op Q Δ C Γ Φ R eb o od nr n ntys body cs t e δ ndicts}
    (hR : D.Realizes P) (hA : Builtins.ValueAssumptions P B) (σ : Instance ks)
    (hd : D.ops o = some od) (hl : od.rkinds.length = nr + 1)
    (hn : NamesWF od.names od.params) (hc : ndicts + n = od.params.length) (hk : ntys = od.tparams.length)
    (hsc : od.tel.RangesScoped od.rkinds.length) (hw : od.tel.WF od.rkinds.length od.tparams.length 0)
    (hΓwf : ∀ (i : Nat) (a : Ty), Γ[i]? = some (some a) → a.WF ks.length C.length Γ.length)
    (hΓ : ∀ a ∈ Γ, ∀ t, a = some t → t.RangesScoped ks.length)
    (ht : Ty.AnnotationR D.core ks C Γ t ∧ t.RangesScoped ks.length)
    (he : RowAnnotations D.core ks C Γ [e] ∧ e.RangesScoped ks.length)
    (hr : ∀ r, R = some r → Ty.AnnotationR D.core ks C Γ r ∧ r.RangesScoped ks.length)
    (hb : ∀ τ : Instance (od.rkinds ++ ks),
      BlockCore P B op Q [] ((od.sigR []).tparams ++ C)
        ((od.sigR []).context (Γ.mapRanges (fun i => .rvar (shiftIndex (nr + 1) 0 i)))
          (t.shiftR (nr + 1) 0) (Eff.shiftR (nr + 1) 0 e))
        (liftMany (od.params.length + 1) Φ)
        (R.map (fun r => (shiftTypes od.tparams.length 0 (r.shiftR (nr + 1) 0)).shiftV (od.params.length + 1) 0))
        .other body ((shiftTypes od.tparams.length 0 (t.shiftR (nr + 1) 0)).shiftV (od.params.length + 1) 0)
        δ τ.val)
    (hcov : ClauseCoverage.Covers (nr + 1)
      ((shiftRowsTypes od.tparams.length 0 (Eff.shiftR (nr + 1) 0 e)).shiftV (od.params.length + 1) 0) δ)
    (hrest : ClausesCore P B op Q Δ C Γ Φ R eb cs t e σ.val) :
    ClausesCore P B op Q Δ C Γ Φ R eb
      (.cons (.user o) n ntys body cs ndicts (nr + 1)) t e σ.val
```

## OpenSurfaceProperty1.HasClausesQ.desugar

旧:

```lean
theorem HasClausesQ.desugar {D B ks op Q Δ C Γ Φ R eb cs t ε}
      (h : HasClausesQ D B ks op Q Δ C Γ Φ R eb cs t ε) (hR : D.Realizes P)
      (hA : Builtins.ValueAssumptions P B) (σ : Instance ks) :
      ClausesCore P B op Q Δ C Γ Φ R eb cs t ε σ.val
```

新:

```lean
theorem HasClausesQ.desugar {D B ks op Q Δ C Γ Φ R eb cs t ε}
      (h : HasClausesQ D B ks op Q Δ C Γ Φ R eb cs t ε) (hR : D.Realizes P)
      (hA : Builtins.ValueAssumptions P B) (σ : Instance ks) :
      ClausesCore P B op Q Δ C Γ Φ R eb cs t ε σ.val
```

## OpenSurfaceScoped.HasTypeQ.scoped

旧:

```lean
theorem HasTypeQ.scoped {nr : Nat} {D op Q Δ C Γ Φ R p e a ε ne}
      (h : HasTypeQ D B ks op Q Δ C Γ Φ R p e a ε) (hs : e.Scoped C.length ne Γ.length (nr := nr)) :
      (desugarExpr op p e).SourceScoped nr C.length ne Γ.length
```

新:

```lean
theorem HasTypeQ.scoped {nr : Nat} {D op Q Δ C Γ Φ R p e a ε ne}
      (h : HasTypeQ D B ks op Q Δ C Γ Φ R p e a ε) (hs : e.Scoped C.length ne Γ.length (nr := nr)) :
      (desugarExpr op p e).SourceScoped nr C.length ne Γ.length
```

## OpenSurfaceScoped.HasClausesQ.scoped

旧:

```lean
theorem HasClausesQ.scoped {nr : Nat} {D op Q Δ C Γ Φ R εb cs t ε ne}
    (h : HasClausesQ D B ks op Q Δ C Γ Φ R εb cs t ε) (hs : cs.Scoped C.length ne Γ.length (nr := nr)) :
    scopedClauses nr C.length ne Γ.length (desugarClauses op cs)
```

新:

```lean
theorem HasClausesQ.scoped {nr : Nat} {D op Q Δ C Γ Φ R εb cs t ε ne}
    (h : HasClausesQ D B ks op Q Δ C Γ Φ R εb cs t ε) (hs : cs.Scoped C.length ne Γ.length (nr := nr)) :
    scopedClauses nr C.length ne Γ.length (desugarClauses op cs)
```

## OpenSurface.HasClausesQ.rebuild

旧:

```lean
theorem HasClausesQ.rebuild {D B ks opPrim Q Δ C Γ Φ R εb cs t ε}
    (h : HasClausesQ D B ks opPrim Q Δ C Γ Φ R εb cs t ε) : HasClausesQ D B ks opPrim Q Δ C Γ Φ R εb cs t ε
```

新:

```lean
theorem HasClausesQ.rebuild {D B ks opPrim Q Δ C Γ Φ R εb cs t ε}
    (h : HasClausesQ D B ks opPrim Q Δ C Γ Φ R εb cs t ε) : HasClausesQ D B ks opPrim Q Δ C Γ Φ R εb cs t ε
```

## ClauseRangeExamples.clauses_typed

旧:

```lean
theorem clauses_typed (op : OpPrim) :
    OpenSurface.HasClausesQ declarations builtins [.host] op Qempty [] [] outerContext [] none
      Eff.empty clauses outerType Eff.empty
```

新:

```lean
theorem clauses_typed (op : OpPrim) :
    OpenSurface.HasClausesQ declarations builtins [.host] op Qempty [] [] outerContext [] none
      Eff.empty clauses outerType Eff.empty
```

## ClauseRangeExamples.closed_clauses_typed

旧:

```lean
theorem closed_clauses_typed (op : OpPrim) :
    OpenSurface.HasClausesQ declarations builtins [] op Qempty [] [] [] [] none
      Eff.empty closedClauses (.base .unit) Eff.empty
```

新:

```lean
theorem closed_clauses_typed (op : OpPrim) :
    OpenSurface.HasClausesQ declarations builtins [] op Qempty [] [] [] [] none
      Eff.empty closedClauses (.base .unit) Eff.empty
```

## ClauseRangeExamples.closed_clauses_with_return

旧:

```lean
theorem closed_clauses_with_return (op : OpPrim) :
    OpenSurface.HasClausesQ declarations builtins [] op Qempty [] [] [] [] (some (.base .unit))
      Eff.empty closedClauses (.base .unit) Eff.empty
```

新:

```lean
theorem closed_clauses_with_return (op : OpPrim) :
    OpenSurface.HasClausesQ declarations builtins [] op Qempty [] [] [] [] (some (.base .unit))
      Eff.empty closedClauses (.base .unit) Eff.empty
```

## CheckOpenCollectionSound.checkClausesAt_step

旧:

```lean
theorem checkClausesAt_step {g : Guide} (ih : SoundBelow g) : ClausesSoundAt g
```

新:

```lean
theorem checkClausesAt_step {g : Guide} (ih : SoundBelow g) : ClausesSoundAt g
```

## CheckOpen.checkClausesAt

旧:

```lean
def checkClausesAt (q : Input) (rows : List Bool) (Δ : BuilderCtx) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred)
      (R : Option Ty) (εbody : Eff) (path : List Nat) (cs : Clauses) (a : Ty) (ε : Eff) (g : Guide) : Bool
```

新:

```lean
def checkClausesAt (q : Input) (rows : List Bool) (Δ : BuilderCtx) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred)
      (R : Option Ty) (εbody : Eff) (path : List Nat) (cs : Clauses) (a : Ty) (ε : Eff) (g : Guide) : Bool
```

## CheckOpenInfer.inferClausesFuel

旧:

```lean
def inferClausesFuel (fuel : Nat) (q : Check.Input) (certs : Certificates) (rows : List Bool)
      (Δ : BuilderCtx) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (R : Option Ty) (bodyEffect : Eff)
      (path : List Nat) (cs : Clauses) (a : Ty) (ef : Eff) : CheckInfer.Result Branches
```

新:

```lean
def inferClausesFuel (fuel : Nat) (q : Check.Input) (certs : Certificates) (rows : List Bool)
      (Δ : BuilderCtx) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (R : Option Ty) (bodyEffect : Eff)
      (path : List Nat) (cs : Clauses) (a : Ty) (ef : Eff) : CheckInfer.Result Branches
```

## CheckOperationRangeExamples.readEffect

旧: 同名宣言なし。

新:

```lean
def readEffect (ix : RangeIx) : Eff
```

## CheckOperationRangeExamples.fixedPath

旧: 同名宣言なし。

新:

```lean
def fixedPath : RangeIx
```

## CheckOperationRangeExamples.readDecl

旧: 同名宣言なし。

新:

```lean
def readDecl : Def
```

## CheckOperationRangeExamples.input

旧: 同名宣言なし。

新:

```lean
def input : Check.Input
```

## CheckOperationRangeExamples.fixedInput

旧: 同名宣言なし。

新:

```lean
def fixedInput : Check.Input
```

## CheckOperationRangeExamples.outerInput

旧: 同名宣言なし。

新:

```lean
def outerInput : Check.Input
```

## CheckOperationRangeExamples.readCall

旧: 同名宣言なし。

新:

```lean
def readCall (ix : RangeIx) (arg : Nat) : Expr
```

## CheckOperationRangeExamples.clause

旧: 同名宣言なし。

新:

```lean
def clause (ix : RangeIx) (arg : Nat) : Clauses
```

## CheckOperationRangeExamples.caller

旧: 同名宣言なし。

新:

```lean
def caller (ks : List Scope.Domain.Kind) (ix : RangeIx) (eff : Eff) (cs : Clauses) : Def
```

## CheckOperationRangeExamples.resultCaller

旧: 同名宣言なし。

新:

```lean
def resultCaller (arg : Nat) : Def
```

## CheckOperationRangeExamples.top_checked

旧: 同名宣言なし。

新:

```lean
theorem top_checked :
    checkDef input [] (caller [] (.fixed .top) (readEffect (.fixed .top)) (clause (.rvar 0) 1)) = .ok () ∧
    checkDef input [] (caller [.path] (.rvar 0) (readEffect (.fixed .top)) (clause (.rvar 0) 1)) = .ok ()
```

## CheckOperationRangeExamples.fixed_rejected

旧: 同名宣言なし。

新:

```lean
theorem fixed_rejected :
    (let q := {fixedInput with formation := {fixedInput.formation with rangeKinds := [.path]}}
     let Γ := [some (pathTy (.fixed .top)), some (pathTy (.rvar 0))]
     let source : Eff := .mk (fun a => decide (a = .name "Source" (.fixed .top))) []
     match CheckOpenInfer.inferClausesFuel 50 q ⟨q.logicCertificates⟩ [] [] [] Γ [] (some (.base .unit))
         source [] (clause (.rvar 0) 1) (.base .unit) (readEffect fixedPath) with
     | .error _ => false
     | .ok result => !CheckOpen.checkClausesAt q [] [] [] Γ [] (some (.base .unit)) source []
         (clause (.rvar 0) 1) (.base .unit) (readEffect fixedPath)
         (CheckFinite.guide q.formation.atoms (result.build (readEffect fixedPath)))) = true
```

## CheckOperationRangeExamples.outer_rejected

旧: 同名宣言なし。

新:

```lean
theorem outer_rejected :
    (checkDef outerInput [] (caller [.path] (.rvar 0) (readEffect (.fixed .top)) (clause (.rvar 1) 3))).toBool = false
```

## CheckOperationRangeExamples.outer_same_checked

旧: 同名宣言なし。

新:

```lean
theorem outer_same_checked :
    checkDef outerInput [] (caller [.path] (.rvar 0) (readEffect (.rvar 0)) (clause (.rvar 1) 3)) = .ok ()
```

## CheckOperationRangeExamples.result_escape_rejected

旧: 同名宣言なし。

新:

```lean
theorem result_escape_rejected :
    (checkDef CheckOperationRangeExamples.input [] (resultCaller 1)).toBool = false ∧
    checkDef CheckOperationRangeExamples.input [] (resultCaller 2) = .ok ()
```

## OpenSurface.HasClausesQ.consRanges

旧:

```lean
    | consRanges {ks opPrim Q Δ C Γ Φ R εb o od nr n ntys body cs t ε ndicts} :
        D.ops o = some od → od.rkinds.length = nr + 1 →
        NamesWF od.names od.params → ndicts + n = od.params.length → ntys = od.tparams.length →
        od.tel.RangesScoped od.rkinds.length → od.tel.WF od.rkinds.length od.tparams.length 0 →
        (∀ (i : Nat) (a : Ty), Γ[i]? = some (some a) → a.WF ks.length C.length Γ.length) →
        (∀ a ∈ Γ, ∀ t, a = some t → t.RangesScoped ks.length) →
        (Ty.AnnotationR D.core ks C Γ t ∧ t.RangesScoped ks.length) →
        (RowAnnotations D.core ks C Γ [ε] ∧ ε.RangesScoped ks.length) →
        (∀ r, R = some r → Ty.AnnotationR D.core ks C Γ r ∧ r.RangesScoped ks.length) →
        HasBlockQ D B (od.rkinds ++ ks) opPrim Q [] ((od.sigR []).tparams ++ C)
          ((od.sigR []).context (Γ.mapRanges (fun i => .rvar (shiftIndex (nr + 1) 0 i)))
            (t.shiftR (nr + 1) 0) (Eff.shiftR (nr + 1) 0 ε))
          (liftMany (od.params.length + 1) Φ)
          (R.map (fun r => (shiftTypes od.tparams.length 0 (r.shiftR (nr + 1) 0)).shiftV (od.params.length + 1) 0))
          .other body ((shiftTypes od.tparams.length 0 (t.shiftR (nr + 1) 0)).shiftV (od.params.length + 1) 0)
          ((shiftRowsTypes od.tparams.length 0 (Eff.shiftR (nr + 1) 0 ε)).shiftV (od.params.length + 1) 0) →
        HasClausesQ D B ks opPrim Q Δ C Γ Φ R εb cs t ε →
        HasClausesQ D B ks opPrim Q Δ C Γ Φ R εb
          (.cons (.user o) n ntys body cs ndicts (nr + 1)) t ε
```

新:

```lean
    | consRanges {ks opPrim Q Δ C Γ Φ R εb o od nr n ntys body cs t ε δ ndicts} :
        D.ops o = some od → od.rkinds.length = nr + 1 →
        NamesWF od.names od.params → ndicts + n = od.params.length → ntys = od.tparams.length →
        od.tel.RangesScoped od.rkinds.length → od.tel.WF od.rkinds.length od.tparams.length 0 →
        (∀ (i : Nat) (a : Ty), Γ[i]? = some (some a) → a.WF ks.length C.length Γ.length) →
        (∀ a ∈ Γ, ∀ t, a = some t → t.RangesScoped ks.length) →
        (Ty.AnnotationR D.core ks C Γ t ∧ t.RangesScoped ks.length) →
        (RowAnnotations D.core ks C Γ [ε] ∧ ε.RangesScoped ks.length) →
        (∀ r, R = some r → Ty.AnnotationR D.core ks C Γ r ∧ r.RangesScoped ks.length) →
        HasBlockQ D B (od.rkinds ++ ks) opPrim Q [] ((od.sigR []).tparams ++ C)
          ((od.sigR []).context (Γ.mapRanges (fun i => .rvar (shiftIndex (nr + 1) 0 i)))
            (t.shiftR (nr + 1) 0) (Eff.shiftR (nr + 1) 0 ε))
          (liftMany (od.params.length + 1) Φ)
          (R.map (fun r => (shiftTypes od.tparams.length 0 (r.shiftR (nr + 1) 0)).shiftV (od.params.length + 1) 0))
          .other body ((shiftTypes od.tparams.length 0 (t.shiftR (nr + 1) 0)).shiftV (od.params.length + 1) 0)
          δ →
        ClauseCoverage.Covers (nr + 1)
          ((shiftRowsTypes od.tparams.length 0 (Eff.shiftR (nr + 1) 0 ε)).shiftV (od.params.length + 1) 0) δ →
        HasClausesQ D B ks opPrim Q Δ C Γ Φ R εb cs t ε →
        HasClausesQ D B ks opPrim Q Δ C Γ Φ R εb
          (.cons (.user o) n ntys body cs ndicts (nr + 1)) t ε
```
