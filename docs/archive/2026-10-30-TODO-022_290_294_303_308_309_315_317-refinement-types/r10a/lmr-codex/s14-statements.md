# 段14の定義と補題の旧・新

基準 `02aab22dc`。省略せずLeanの署名を収録する。CheckNoRangeClausesは旧Checkからの移動として比較する。

## formal/Benitoite/Release/Refinement/Surface/Check.lean: closedRangeInput

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def closedRangeInput (q : Input) : Input
```

## formal/Benitoite/Release/Refinement/Surface/Check.lean: checkClausesAt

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

## formal/Benitoite/Release/Refinement/Surface/CheckClauseRanges.lean: signature

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def signature (od : OpDecl) : OpSig
```

## formal/Benitoite/Release/Refinement/Surface/CheckClauseRanges.lean: signature_eq

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem signature_eq (od : OpDecl) : signature od = od.sigR []
```

## formal/Benitoite/Release/Refinement/Surface/CheckClauseRanges.lean: input

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def input (q : Check.Input) (od : OpDecl) : Check.Input
```

## formal/Benitoite/Release/Refinement/Surface/CheckClauseRanges.lean: input_sound

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem input_sound {q od} (h : CheckOpen.OpenSound q) : CheckOpen.OpenSound (input q od)
```

## formal/Benitoite/Release/Refinement/Surface/CheckClauseRanges.lean: contextCheck

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def contextCheck (q : Check.Input) (C : TypeCtx) (Γ : Ctx) : Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckClauseRanges.lean: annotationCheck

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def annotationCheck (q : Check.Input) (C : TypeCtx) (Γ : Ctx) (path : List Nat) (a : Ty) : Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckClauseRanges.lean: rowCheck

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def rowCheck (q : Check.Input) (C : TypeCtx) (Γ : Ctx) (path : List Nat) (e : Eff) : Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckClauseRanges.lean: returnCheck

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def returnCheck (q : Check.Input) (C : TypeCtx) (Γ : Ctx) (path : List Nat) (n : Nat) : Option Ty → Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckClauseRanges.lean: check

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def check (q : Check.Input) (C : TypeCtx) (Γ : Ctx) (R : Option Ty) (path : List Nat)
    (od : OpDecl) (a : Ty) (e : Eff) : Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckClauseRanges.lean: Conditions

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
structure Conditions (q : Check.Input) (C : TypeCtx) (Γ : Ctx) (R : Option Ty)
    (od : OpDecl) (a : Ty) (e : Eff) : Prop
```

## formal/Benitoite/Release/Refinement/Surface/CheckClauseRanges.lean: annotationCheck_sound

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem annotationCheck_sound {q C Γ path a} (hq : CheckOpen.OpenSound q)
    (hΓ : CtxSupport q.formation.atoms Γ) (ha : a.Support (· ∈ q.formation.atoms))
    (h : annotationCheck q C Γ path a = true) :
    Ty.AnnotationR q.D.core q.formation.rangeKinds C Γ a ∧ a.RangesScoped q.formation.rangeKinds.length
```

## formal/Benitoite/Release/Refinement/Surface/CheckClauseRanges.lean: check_sound

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem check_sound {q C Γ R path od a e} (hq : CheckOpen.OpenSound q)
    (hΓ : CtxSupport q.formation.atoms Γ) (hR : ReturnSupport q.formation.atoms R)
    (ht : od.tel.Support (· ∈ q.formation.atoms)) (ha : a.Support (· ∈ q.formation.atoms))
    (he : e.Support (· ∈ q.formation.atoms)) (h : check q C Γ R path od a e = true) :
    Conditions q C Γ R od a e
```

## formal/Benitoite/Release/Refinement/Surface/CheckCollectionSound.lean: checkClausesAt_step（廃止又は互換名へ移動）

旧:

```lean
theorem checkClausesAt_step {g : Guide} (ih : SoundBelow g) : ClausesSoundAt g
```

新: 対応と理由はs14-definitions.mdに記す。

## formal/Benitoite/Release/Refinement/Surface/CheckCollectionSound.lean: checkClausesAt_no_ranges_step

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem checkClausesAt_no_ranges_step {g : Guide} (ih : SoundBelow g) : ClausesNoRangesSoundAt g
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: checkDef_ok

旧:

```lean
theorem checkDef_ok {q path d} (hk : d.rangeParams = []) (h : checkDef q path d = .ok ()) :
    checkDefWith bodyChecker (definitionInput q d) path d = .ok ()
```

新:

```lean
theorem checkDef_ok {q path d} (hk : d.rangeParams = []) (hb : RangeClauseSource.block d.body = false) (h : checkDef q path d = .ok ()) :
    checkDefWith bodyChecker (definitionInput q d) path d = .ok ()
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: checkImpl_ok

旧:

```lean
theorem checkImpl_ok {q i path id views}
    (hk : ∀ cd, q.D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = [])
    (h : checkImpl q i path id views = .ok ()) :
    checkImplWith bodyChecker q i path id views = .ok ()
```

新:

```lean
theorem checkImpl_ok {q i path id views}
    (hk : ∀ cd, q.D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = [])
    (hb : ∀ m body, id.methods m = some body → RangeClauseSource.block body = false)
    (h : checkImpl q i path id views = .ok ()) :
    checkImplWith bodyChecker q i path id views = .ok ()
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: checkDef_closed_unknown

旧:

```lean
private theorem checkDef_closed_unknown {q path d error} (hk : d.rangeParams = []) (h : checkDef q path d = .error error)
    (hu : error.kind = .unknown) :
    BodyTelStopped (definitionInput q d) (telQ d.neffs d.toFunDecl.tel) d.tparams [] []
      (path ++ [1]) d.toFunDecl.tel d.body
```

新:

```lean
private theorem checkDef_closed_unknown {q path d error} (hk : d.rangeParams = []) (hb : RangeClauseSource.block d.body = false) (h : checkDef q path d = .error error)
    (hu : error.kind = .unknown) :
    BodyTelStopped (definitionInput q d) (telQ d.neffs d.toFunDecl.tel) d.tparams [] []
      (path ++ [1]) d.toFunDecl.tel d.body
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: checkDef_no_ranges_unknown

旧:

```lean
theorem checkDef_no_ranges_unknown {q path d error} (hk : d.rangeParams = [])
    (h : checkDef q path d = .error error) (hu : error.kind = .unknown) :
    BodyTelStopped (definitionInput q d) (telQ d.neffs d.toFunDecl.tel) d.tparams [] []
      (path ++ [1]) d.toFunDecl.tel d.body
```

新:

```lean
theorem checkDef_no_ranges_unknown {q path d error} (hk : d.rangeParams = []) (hb : RangeClauseSource.block d.body = false)
    (h : checkDef q path d = .error error) (hu : error.kind = .unknown) :
    BodyTelStopped (definitionInput q d) (telQ d.neffs d.toFunDecl.tel) d.tparams [] []
      (path ++ [1]) d.toFunDecl.tel d.body
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationsSound.lean: checkDef_sound

旧:

```lean
theorem checkDef_sound {q path d} (hq : q.Sound) (hd : DefSupport q d)
    (hc : d.rangeParams ≠ [] → CheckVariance.CtorsComplete q.D.core q.ctorNames)
    (h : checkDef q path d = .ok ()) : d.WellTyped q.D q.B q.opPrim
```

新:

```lean
theorem checkDef_sound {q path d} (hq : q.Sound) (hd : DefSupport q d)
    (hc : CheckVariance.CtorsComplete q.D.core q.ctorNames)
    (h : checkDef q path d = .ok ()) : d.WellTyped q.D q.B q.opPrim
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationsSound.lean: checkDef_no_ranges_sound

旧:

```lean
theorem checkDef_no_ranges_sound {q path d} (hq : q.Sound) (hd : DefSupport q d)
    (hk : d.rangeParams = []) (h : checkDef q path d = .ok ()) : d.WellTyped q.D q.B q.opPrim
```

新:

```lean
theorem checkDef_no_ranges_sound {q path d} (hq : q.Sound) (hd : DefSupport q d)
    (hk : d.rangeParams = []) (hb : RangeClauseSource.block d.body = false)
    (h : checkDef q path d = .ok ()) : d.WellTyped q.D q.B q.opPrim
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationsSound.lean: methodBodyTel_open_sound

旧:

```lean
private theorem methodBodyTel_open_sound {q rows C Γ Φ path t body}
    (hk : q.formation.rangeKinds ≠ []) (hq : q.Sound)
    (hcomplete : CheckVariance.CtorsComplete q.D.core q.ctorNames)
    (hΓ : CheckFormation.CtxSupport q.formation.atoms Γ)
    (ht : t.Support (· ∈ q.formation.atoms)) (hb : Check.BlockSupport q body)
    (h : checkBodyTel methodBodyChecker q rows C Γ Φ path t body = true) :
    OpenSurface.BodyTy q.D q.B q.formation.rangeKinds q.opPrim (CheckAdmissible.NoFailCtxOf rows) C Γ Φ t body
```

新:

```lean
private theorem methodBodyTel_open_sound {q rows C Γ Φ path t body}
    (hk : ¬ (q.formation.rangeKinds = [] ∧ RangeClauseSource.block body = false)) (hq : q.Sound)
    (hcomplete : CheckVariance.CtorsComplete q.D.core q.ctorNames)
    (hΓ : CheckFormation.CtxSupport q.formation.atoms Γ)
    (ht : t.Support (· ∈ q.formation.atoms)) (hb : Check.BlockSupport q body)
    (h : checkBodyTel methodBodyChecker q rows C Γ Φ path t body = true) :
    OpenSurface.BodyTy q.D q.B q.formation.rangeKinds q.opPrim (CheckAdmissible.NoFailCtxOf rows) C Γ Φ t body
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationsSound.lean: checkImpl_no_ranges_sound

旧:

```lean
theorem checkImpl_no_ranges_sound {q i path id views} (hq : q.Sound) (hi : ImplSupport q id)
    (hn : ImplNamesComplete q id)
    (hk : ∀ cd, q.D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = [])
    (h : checkImpl q i path id views = .ok ()) : id.WellTyped q.D q.B q.opPrim views
```

新:

```lean
theorem checkImpl_no_ranges_sound {q i path id views} (hq : q.Sound) (hi : ImplSupport q id)
    (hn : ImplNamesComplete q id)
    (hk : ∀ cd, q.D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = [])
    (hb : ∀ m body, id.methods m = some body → RangeClauseSource.block body = false)
    (h : checkImpl q i path id views = .ok ()) : id.WellTyped q.D q.B q.opPrim views
```

## formal/Benitoite/Release/Refinement/Surface/CheckInferRequests.lean: dropRanges

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
private def dropRanges (atoms : List Atom) (n : Nat) (requests : ResumeRequests) : ResumeRequests
```

## formal/Benitoite/Release/Refinement/Surface/CheckInferRequests.lean: exprRequests

旧:

```lean
def exprRequests (depth : Nat) (e : Expr) (g : Guide) : ResumeRequests
```

新:

```lean
def exprRequests (atoms : List Atom) (depth : Nat) (e : Expr) (g : Guide) : ResumeRequests
```

## formal/Benitoite/Release/Refinement/Surface/CheckInferRequests.lean: exprsRequests

旧:

```lean
def exprsRequests (depth : Nat) (es : Exprs) (g : Guide) : ResumeRequests
```

新:

```lean
def exprsRequests (atoms : List Atom) (depth : Nat) (es : Exprs) (g : Guide) : ResumeRequests
```

## formal/Benitoite/Release/Refinement/Surface/CheckInferRequests.lean: fixedRequests

旧:

```lean
def fixedRequests (depth : Nat) (args : HoleArgs) (g : Guide) : ResumeRequests
```

新:

```lean
def fixedRequests (atoms : List Atom) (depth : Nat) (args : HoleArgs) (g : Guide) : ResumeRequests
```

## formal/Benitoite/Release/Refinement/Surface/CheckInferRequests.lean: armsRequests

旧:

```lean
def armsRequests (depth : Nat) (arms : Arms) (g : Guide) : ResumeRequests
```

新:

```lean
def armsRequests (atoms : List Atom) (depth : Nat) (arms : Arms) (g : Guide) : ResumeRequests
```

## formal/Benitoite/Release/Refinement/Surface/CheckInferRequests.lean: clausesRequests

旧:

```lean
def clausesRequests (depth : Nat) (cs : Clauses) (g : Guide) : ResumeRequests
```

新:

```lean
def clausesRequests (atoms : List Atom) (depth : Nat) (cs : Clauses) (g : Guide) : ResumeRequests
```

## formal/Benitoite/Release/Refinement/Surface/CheckInferRequests.lean: blockRequests

旧:

```lean
def blockRequests (depth : Nat) (body : Block) (g : Guide) : ResumeRequests
```

新:

```lean
def blockRequests (atoms : List Atom) (depth : Nat) (body : Block) (g : Guide) : ResumeRequests
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenDeclarations.lean: checkDef_sound

旧:

```lean
theorem checkDef_sound {q path d} (hq : q.Sound) (hd : CheckDeclarations.DefSupport q d)
    (hc : CheckVariance.CtorsComplete q.D.core q.ctorNames) (hk : d.rangeParams ≠ [])
    (h : checkDef q path d = .ok ()) : d.WellTyped q.D q.B q.opPrim
```

新:

```lean
theorem checkDef_sound {q path d} (hq : q.Sound) (hd : CheckDeclarations.DefSupport q d)
    (hc : CheckVariance.CtorsComplete q.D.core q.ctorNames)
    (h : checkDef q path d = .ok ()) : d.WellTyped q.D q.B q.opPrim
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean: ensure

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
private def ensure (path : List Nat) (reason : String) (ok : Bool) : CheckInfer.Result Unit
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenRangeSupport.lean: mapTypeRanges

旧:

```lean
private def mapTypeRanges (atoms : List Atom) (ρ : Nat → RangeIx) : Ty → Ty
```

新:

```lean
def mapTypeRanges (atoms : List Atom) (ρ : Nat → RangeIx) : Ty → Ty
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenRangeSupport.lean: mapTelRanges

旧:

```lean
private def mapTelRanges (atoms : List Atom) (ρ : Nat → RangeIx) : Tel → Tel
```

新:

```lean
def mapTelRanges (atoms : List Atom) (ρ : Nat → RangeIx) : Tel → Tel
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenRangeSupport.lean: mapTypeRangesList

旧:

```lean
private def mapTypeRangesList (atoms : List Atom) (ρ : Nat → RangeIx) : List Ty → List Ty
```

新:

```lean
def mapTypeRangesList (atoms : List Atom) (ρ : Nat → RangeIx) : List Ty → List Ty
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenRangeSupport.lean: mapEffectRanges

旧:

```lean
private def mapEffectRanges (atoms : List Atom) (ρ : Nat → RangeIx) : Eff → Eff
```

新:

```lean
def mapEffectRanges (atoms : List Atom) (ρ : Nat → RangeIx) : Eff → Eff
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenRangeSupport.lean: mapTypeRanges_eq

旧:

```lean
private theorem mapTypeRanges_eq {atoms : List Atom} {ρ : Nat → RangeIx} (a : Ty)
      (h : a.Support (· ∈ atoms)) : mapTypeRanges atoms ρ a = a.rawMapRanges ρ
```

新:

```lean
theorem mapTypeRanges_eq {atoms : List Atom} {ρ : Nat → RangeIx} (a : Ty)
      (h : a.Support (· ∈ atoms)) : mapTypeRanges atoms ρ a = a.rawMapRanges ρ
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenRangeSupport.lean: mapTypeRangesList_eq

旧:

```lean
private theorem mapTypeRangesList_eq {atoms : List Atom} {ρ : Nat → RangeIx} (as : List Ty)
      (h : Ty.SupportList (· ∈ atoms) as) : mapTypeRangesList atoms ρ as = mapRangesTys ρ as
```

新:

```lean
theorem mapTypeRangesList_eq {atoms : List Atom} {ρ : Nat → RangeIx} (as : List Ty)
      (h : Ty.SupportList (· ∈ atoms) as) : mapTypeRangesList atoms ρ as = mapRangesTys ρ as
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenRangeSupport.lean: mapTelRanges_eq

旧:

```lean
private theorem mapTelRanges_eq {atoms : List Atom} {ρ : Nat → RangeIx} (t : Tel)
      (h : t.Support (· ∈ atoms)) : mapTelRanges atoms ρ t = Tel.rawMapRanges ρ t
```

新:

```lean
theorem mapTelRanges_eq {atoms : List Atom} {ρ : Nat → RangeIx} (t : Tel)
      (h : t.Support (· ∈ atoms)) : mapTelRanges atoms ρ t = Tel.rawMapRanges ρ t
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenRangeSupport.lean: mapEffectRanges_eq

旧:

```lean
private theorem mapEffectRanges_eq {atoms : List Atom} {ρ : Nat → RangeIx} (e : Eff)
      (h : e.Support (· ∈ atoms)) : mapEffectRanges atoms ρ e = Eff.rawMapRanges ρ e
```

新:

```lean
theorem mapEffectRanges_eq {atoms : List Atom} {ρ : Nat → RangeIx} (e : Eff)
      (h : e.Support (· ∈ atoms)) : mapEffectRanges atoms ρ e = Eff.rawMapRanges ρ e
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenSound.lean: checkClausesAt_sound

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem checkClausesAt_sound {g : Guide} : ClausesSoundAt g
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenSound.lean: _root_.Benitoite.Release.Refinement.Surface.Check.checkClausesAt_sound

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem _root_.Benitoite.Release.Refinement.Surface.Check.checkClausesAt_sound
    {q rows Δ C Γ Φ R εbody path cs a ε g} (hq : OpenSound q)
    (hΔ : BuilderSupport q.formation.atoms Δ) (hΓ : CheckFormation.CtxSupport q.formation.atoms Γ)
    (hR : ReturnSupport q.formation.atoms R) (hs : ClausesSupport q cs)
    (heb : εbody.Support (· ∈ q.formation.atoms)) (ha : a.Support (· ∈ q.formation.atoms))
    (he : ε.Support (· ∈ q.formation.atoms)) (hg : g.Support q.formation.atoms)
    (h : Check.checkClausesAt q rows Δ C Γ Φ R εbody path cs a ε g = true) :
    OpenSurface.HasClausesQ q.D q.B [] q.opPrim (CheckAdmissible.NoFailCtxOf rows) Δ C Γ Φ R εbody cs a ε
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: pathTy

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def pathTy (ix : RangeIx) : Ty
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: hostTy

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def hostTy (ix : RangeIx) : Ty
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: operation

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def operation : OpDecl
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: declarations

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def declarations : Declarations
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: builtins

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
abbrev builtins
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: input

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def input : Check.Input
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: callFetch

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def callFetch (ix : RangeIx) (arg : Nat) : Expr
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: innerClause

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def innerClause : Clauses
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: outerClause

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def outerClause : Clauses
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: nestedBody

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def nestedBody : Block
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: caller

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def caller (ks : List Scope.Domain.Kind) (ix : RangeIx) : Def
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: nested_open_checked

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem nested_open_checked : checkDef input [] (caller [.host] (.rvar 0)) = .ok ()
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: nested_closed_checked

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem nested_closed_checked : checkDef input [] (caller [] (.fixed .top)) = .ok ()
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: input_sound

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
private theorem input_sound : input.Sound
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: caller_support

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
private theorem caller_support (ks ix) : DefSupport input (caller ks ix)
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: nested_typed

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem nested_typed :
    (caller [.host] (.rvar 0)).WellTyped input.D input.B input.opPrim ∧
    (caller [] (.fixed .top)).WellTyped input.D input.B input.opPrim
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: closed_clause_entry_checked

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem closed_clause_entry_checked :
    (match CheckOpenInfer.inferClausesFuel 50 input ⟨input.logicCertificates⟩ [] [] []
        [some (pathTy (.fixed .top)), some (hostTy (.fixed .top))] [] none
        (.mk (fun a => decide (a = .name "Source" (.fixed .top))) []) [] outerClause (hostTy (.fixed .top)) Eff.empty with
      | .error _ => false
      | .ok result => Check.checkClausesAt input [] [] []
          [some (pathTy (.fixed .top)), some (hostTy (.fixed .top))] [] none
          (.mk (fun a => decide (a = .name "Source" (.fixed .top))) []) [] outerClause (hostTy (.fixed .top)) Eff.empty
          (CheckFinite.guide input.formation.atoms (result.build Eff.empty))) = true
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: rangedEffect

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def rangedEffect : Eff
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: effectInput

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def effectInput : Check.Input
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: shifted_effect_checked

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem shifted_effect_checked :
    checkDef effectInput [] {caller [.host] (.rvar 0) with eff := rangedEffect} = .ok ()
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: missing_shifted_atom_rejected

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem missing_shifted_atom_rejected :
    CheckClauseRanges.check {input with formation := {input.formation with
      rangeKinds := [.host]
      atoms := [.name "Source" (.fixed .top), .name "File.Read" (.rvar 0)]}}
      [] [] none [] operation (.base .unit) rangedEffect = false
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: operation_forms_checked

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem operation_forms_checked :
    (Check.checkExpr input [] [] [] none .other [] (.opName "fetch" [] [.fixed .top])).toBool = true ∧
    (Check.checkExpr input [] [some (pathTy (.fixed .top))] [] none .other [] (callFetch (.fixed .top) 0)).toBool = true ∧
    (Check.checkExpr input [] [] [] none .other []
      (.partialCall (.opName "fetch" [] [.fixed .top]) ["path"] (.hole none 0 (pathTy (.fixed .top)) .nil)
        (pathTy (.fixed .top)) (.mk (fun a => decide (a = .name "Source" (.fixed .top))) []))).toBool = true ∧
    (Check.checkExpr input [] [some (pathTy (.fixed .top))] [] none .other []
      (.pipe (.local 0) (.opName "fetch" [] [.fixed .top]))).toBool = true
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: wrong_ranges_rejected

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem wrong_ranges_rejected :
    CheckArguments.head input.formation input.D input.B input.satDec input.admitsDec input.admitsRDec [] [] [] []
      (.opName "fetch" [] []) .plain = none ∧
    CheckOpenArguments.head {input.formation with rangeKinds := [.host]} input.D input.builtinSource
      input.satDec input.admitsDec input.admitsRDec [] [] [] [] (.opName "fetch" [] [.rvar 0]) .plain = none
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: materials

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def materials : CheckTables.Materials
```

## formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean: program_checked

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem program_checked : CheckTables.checkProgram (materials.input input) materials.program = .ok () ∧
    CheckTables.NamesComplete (materials.input input) materials.program
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: ty

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def ty (s : List Atom) (p : Atom → Bool) : Ty → Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: tys

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def tys (s : List Atom) (p : Atom → Bool) : List Ty → Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: tel

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def tel (s : List Atom) (p : Atom → Bool) : Tel → Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: eff

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def eff (s : List Atom) (p : Atom → Bool) : Eff → Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: ty_sound

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem ty_sound {s p} (a : Ty) (ha : a.Support (· ∈ s)) (h : ty s p a = true) :
      a.Support (fun a => p a = true)
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: tys_sound

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem tys_sound {s p} (as : List Ty) (ha : Ty.SupportList (· ∈ s) as) (h : tys s p as = true) :
      Ty.SupportList (fun a => p a = true) as
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: tel_sound

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem tel_sound {s p} (t : Tel) (ha : t.Support (· ∈ s)) (h : tel s p t = true) :
      t.Support (fun a => p a = true)
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: eff_sound

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem eff_sound {s p} (e : Eff) (ha : e.Support (· ∈ s)) (h : eff s p e = true) :
      e.Support (fun a => p a = true)
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: image

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def image (s : List Atom) (n : Nat) (a : Atom) : Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: typeCheck

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def typeCheck (q : Input) (n : Nat) (a : Ty) : Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: effectCheck

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def effectCheck (q : Input) (n : Nat) (e : Eff) : Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: type

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def type (q : Input) (n : Nat) (a : Ty) : Ty
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: effect

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def effect (q : Input) (n : Nat) (e : Eff) : Eff
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: context

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def context (q : Input) (n : Nat) (Γ : Ctx) : Ctx
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: contextCheck

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def contextCheck (q : Input) (n : Nat) (Γ : Ctx) : Bool
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: type_checked

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem type_checked {q n a} (ha : a.Support (· ∈ q.atoms)) (h : typeCheck q n a = true) :
    type q n a = a.shiftR n 0 ∧ (type q n a).Support (· ∈ q.atoms)
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: effect_checked

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem effect_checked {q n e} (he : e.Support (· ∈ q.atoms)) (h : effectCheck q n e = true) :
    effect q n e = Eff.shiftR n 0 e ∧ (effect q n e).Support (· ∈ q.atoms)
```

## formal/Benitoite/Release/Refinement/Surface/CheckRangeShift.lean: context_checked

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem context_checked {q n Γ} (hΓ : CtxSupport q.atoms Γ) (h : contextCheck q n Γ = true) :
    context q n Γ = Γ.mapRanges (fun i => .rvar (shiftIndex n 0 i)) ∧ CtxSupport q.atoms (context q n Γ)
```

## formal/Benitoite/Release/Refinement/Surface/CheckSound.lean: checkClausesAt_sound（廃止又は互換名へ移動）

旧:

```lean
theorem checkClausesAt_sound {g : Guide} : ClausesSoundAt g
```

新: 対応と理由はs14-definitions.mdに記す。

## formal/Benitoite/Release/Refinement/Surface/CheckSound.lean: checkClausesAt_no_ranges_sound

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem checkClausesAt_no_ranges_sound {g : Guide} : ClausesNoRangesSoundAt g
```

## formal/Benitoite/Release/Refinement/Surface/CheckSoundBase.lean: ClausesNoRangesSoundAt

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
abbrev ClausesNoRangesSoundAt (g : Guide) : Prop
```

## formal/Benitoite/Release/Refinement/Surface/CheckSource.lean: clausesSupport_rangeKinds

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
theorem clausesSupport_rangeKinds {q : CheckFormation.Input} {B ks cs} :
    ClausesSupport {q with rangeKinds := ks} B cs ↔ ClausesSupport q B cs
```

## formal/Benitoite/Release/Refinement/Surface/CheckTables.lean: programStopped_no_ranges

旧:

```lean
theorem programStopped_no_ranges {q p}
    (hk : ∀ n d, p.defs n = some d → d.rangeParams = [])
    (h : ProgramStopped q p) : ClosedProgramStopped q p
```

新:

```lean
theorem programStopped_no_ranges {q p}
    (hk : ∀ n d, p.defs n = some d → d.rangeParams = [])
    (hb : ∀ n d, p.defs n = some d → RangeClauseSource.block d.body = false)
    (h : ProgramStopped q p) : ClosedProgramStopped q p
```

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: checkOpen_op_nonempty_ranges（廃止又は互換名へ移動）

旧:

```lean
theorem checkOpen_op_nonempty_ranges {q D source sat admits admitsR rows C Γ path o ts r rs}
    (g : CheckArguments.HeadGuide) :
    CheckOpenArguments.head q D source sat admits admitsR rows C Γ path
      (.opName o ts (r :: rs)) g = none
```

新: 対応と理由はs14-definitions.mdに記す。

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: checkOpen_clauses_nonzero_ranges（廃止又は互換名へ移動）

旧:

```lean
theorem checkOpen_clauses_nonzero_ranges {q rows Δ C Γ Φ R eb path o n k body rest nd nr a e}
    (g : Check.Guide) :
    CheckOpen.checkClausesAt q rows Δ C Γ Φ R eb path (.cons o n k body rest nd (nr + 1)) a e g = false
```

新: 対応と理由はs14-definitions.mdに記す。

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: check_opDicts_nonempty_ranges（廃止又は互換名へ移動）

旧:

```lean
theorem check_opDicts_nonempty_ranges {q D B sat admits admitsR rows C Γ path o ts ds ns ps r rs}
    (g : CheckArguments.HeadGuide) :
    CheckArguments.head q D B sat admits admitsR rows C Γ path
      (.opDicts o ts ds ns ps (r :: rs)) g = none
```

新: 対応と理由はs14-definitions.mdに記す。

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: check_op_nonempty_ranges（廃止又は互換名へ移動）

旧:

```lean
theorem check_op_nonempty_ranges {q D B sat admits admitsR rows C Γ path o ts r rs}
    (g : CheckArguments.HeadGuide) :
    CheckArguments.head q D B sat admits admitsR rows C Γ path (.opName o ts (r :: rs)) g = none
```

新: 対応と理由はs14-definitions.mdに記す。

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: check_clauses_nonzero_ranges（廃止又は互換名へ移動）

旧:

```lean
theorem check_clauses_nonzero_ranges {q rows Δ C Γ Φ R eb path o n k body rest nd nr a e}
    (g : Check.Guide) :
    Check.checkClausesAt q rows Δ C Γ Φ R eb path (.cons o n k body rest nd (nr + 1)) a e g = false
```

新: 対応と理由はs14-definitions.mdに記す。

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: checkOpen_opDicts_nonempty_ranges（廃止又は互換名へ移動）

旧:

```lean
theorem checkOpen_opDicts_nonempty_ranges {q D source sat admits admitsR rows C Γ path o ts ds ns ps r rs}
    (g : CheckArguments.HeadGuide) :
    CheckOpenArguments.head q D source sat admits admitsR rows C Γ path
      (.opDicts o ts ds ns ps (r :: rs)) g = none
```

新: 対応と理由はs14-definitions.mdに記す。

## formal/Benitoite/Release/Refinement/Surface/RangeClauseSource.lean: expr

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def expr : Expr → Bool
```

## formal/Benitoite/Release/Refinement/Surface/RangeClauseSource.lean: exprs

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def exprs : Exprs → Bool
```

## formal/Benitoite/Release/Refinement/Surface/RangeClauseSource.lean: holes

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def holes : HoleArgs → Bool
```

## formal/Benitoite/Release/Refinement/Surface/RangeClauseSource.lean: message

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def message : Option Expr → Bool
```

## formal/Benitoite/Release/Refinement/Surface/RangeClauseSource.lean: arms

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def arms : Arms → Bool
```

## formal/Benitoite/Release/Refinement/Surface/RangeClauseSource.lean: clauses

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def clauses : Clauses → Bool
```

## formal/Benitoite/Release/Refinement/Surface/RangeClauseSource.lean: block

旧:

```lean
-- 同名宣言なし。互換名への移動は定義差の表を参照
```

新:

```lean
def block : Block → Bool
```
