# 段12aの定義と補題の旧・新

基準 `1c3bb83a0`。新規宣言には旧の同名宣言は無い。規則の本文は [差分](s12a-definitions.patch)に保存する。

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: ReturnEq

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
structure ReturnEq (P : Refinement.Program) (C : TypeCtx) (Γ : Ctx) (R S : Option Ty) : Prop
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: annotation_many

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem annotation_many {P C Γ a} (ha : Ty.Annotation P C Γ a) (ps : List Ty) :
    Ty.Annotation P C (Γ.extendMany ps) (a.shiftV ps.length 0)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: ReturnEq.shift

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem ReturnEq.shift {P C Γ Δ R S k} (h : ReturnEq P C Γ R S)
    (hm : ShiftMap k 0 Γ Δ) :
    ReturnEq P C Δ (R.map (Ty.shiftV k 0)) (S.map (Ty.shiftV k 0))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: ReturnEq.poly

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem ReturnEq.poly {P C Γ R S} (h : ReturnEq P C Γ R S)
    (extra : TypeCtx) (ps : List Ty) (tail : Option Ty) :
    ReturnEq P (extra ++ C) (tail :: (((Γ.shiftE extra.length).extendMany ps).map (Option.map (Ty.shiftV 1 0))))
      (R.map (fun r => (shiftTypes extra.length 0 r).shiftV (ps.length+1) 0))
      (S.map (fun r => (shiftTypes extra.length 0 r).shiftV (ps.length+1) 0))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: annotation_clause

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem annotation_clause {P C Γ a} (ha : Ty.Annotation P C Γ a)
    (sg : OpSig) (t : Ty) (e : Eff) :
    Ty.Annotation P (sg.tparams ++ C) (sg.context Γ t e)
      ((shiftTypes sg.tparams.length 0 a).shiftV (sg.params.length+1) 0)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: row_annotation_clause

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem row_annotation_clause {P C Γ e} (ha : RowAnnotations P C Γ [e])
    (sg : OpSig) (t : Ty) (f : Eff) :
    RowAnnotations P (sg.tparams ++ C) (sg.context Γ t f)
      [((shiftRowsTypes sg.tparams.length 0 e).shiftV (sg.params.length+1) 0)]
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: NoCont

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def NoCont (Ψ : StoreTy) : Prop
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: NoCont.hide

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem NoCont.hide {Ψ} (h : NoCont Ψ) : NoCont (hideBuilders Ψ)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: comp_return

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem comp_return {P B Ψ Q C Γ Φ R m a e L}
      (h : HasTypeCQ P B Ψ Q C Γ Φ R m a e L) (hs : NoCont Ψ) {S}
      (hr : ReturnEq P C Γ R S) : HasTypeCQ P B Ψ Q C Γ Φ S m a e L
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: arms_return

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem arms_return {P B Ψ Q C Γ Φ R obs arms a b e L}
      (h : HasTypeArmsQ P B Ψ Q C Γ Φ R obs arms a b e L) (hs : NoCont Ψ) {S}
      (hr : ReturnEq P C Γ R S) : HasTypeArmsQ P B Ψ Q C Γ Φ S obs arms a b e L
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: clauses_return

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem clauses_return {P B Ψ Q C Γ Φ R eb cs t e L}
      (h : HasTypeClausesQ P B Ψ Q C Γ Φ R eb cs t e L) (hs : NoCont Ψ) {S}
      (hr : ReturnEq P C Γ R S) : HasTypeClausesQ P B Ψ Q C Γ Φ S eb cs t e L
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: failure_return

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem failure_return {P B Ψ Q C Γ Φ E R cs t e L}
      (h : HasFailureClause P B Ψ Q C Γ Φ E R cs t e L) (hs : NoCont Ψ) {S}
      (hr : ReturnEq P C Γ R S) : HasFailureClause P B Ψ Q C Γ Φ E S cs t e L
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: context_shape_of_wf

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem context_shape_of_wf {nr nt nv : Nat} {Γ : Ctx}
    (hw : ∀ (i : Nat) (a : Ty), Γ[i]? = some (some a) → a.WF nr nt nv) :
    ∀ (i : Nat) (a : Ty), Γ[i]? = some (some a) →
      a.Ordinary ∨ (∃ b t e, a = .cont b t e) ∨ a.norm = a
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: NoCont.empty

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem NoCont.empty : NoCont StoreTy.empty
```

## formal/Benitoite/Release/Refinement/Surface/ClauseNormalTransport.lean: comp_result

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem comp_result {P B Ψ Q C Γ Φ R S m a b e f L}
    (h : HasTypeCQ P B Ψ Q C Γ Φ R m a e L) (hs : NoCont Ψ)
    (hr : ReturnEq P C Γ R S) (ha : a.norm = b.norm) (he : e.norm = f.norm)
    (hb : Ty.Annotation P C Γ b) :
    HasTypeCQ P B Ψ Q C Γ Φ S m b f L
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: context_rangeTy_shiftV

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem context_rangeTy_shiftV (rs : List RangeExpr) (a : Ty) (k c : Nat) :
    rangeTy rs (a.shiftV k c) = (rangeTy rs a).shiftV k c
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: context_rangeEff_shiftV

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem context_rangeEff_shiftV (rs : List RangeExpr) (e : Eff) (k c : Nat) :
    rangeEff rs (Eff.shiftV k c e) = Eff.shiftV k c (rangeEff rs e)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: context_rangeCtx_extend

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem context_rangeCtx_extend (rs : List RangeExpr) (Γ : Ctx) (a : Ty) :
    rangeCtx rs (Γ.extend a) = (rangeCtx rs Γ).extend (rangeTy rs a)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: context_rangeTy_cont

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem context_rangeTy_cont (rs : List RangeExpr) (b t : Ty) (e : Eff) :
    rangeTy rs (.cont b t e) = .cont (rangeTy rs b) (rangeTy rs t) (rangeEff rs e)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: context_rangeTy_shiftTypes

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem context_rangeTy_shiftTypes (rs : List RangeExpr) (a : Ty) (k c : Nat) :
    rangeTy rs (shiftTypes k c a) = shiftTypes k c (rangeTy rs a)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: context_rangeEff_shiftTypes

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem context_rangeEff_shiftTypes (rs : List RangeExpr) (e : Eff) (k c : Nat) :
    rangeEff rs (shiftRowsTypes k c e) = shiftRowsTypes k c (rangeEff rs e)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: context_rangeCtx_shiftE

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem context_rangeCtx_shiftE (rs : List RangeExpr) (Γ : Ctx) (k : Nat) :
    rangeCtx rs (Γ.shiftE k) = (rangeCtx rs Γ).shiftE k
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: context_context_rangeCtx_extendMany

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem context_context_rangeCtx_extendMany (rs : List RangeExpr) (Γ : Ctx) (ps : List Ty) :
    rangeCtx rs (Γ.extendMany ps) = (rangeCtx rs Γ).extendMany (ps.map (rangeTy rs))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: context_rangeCtx_clauseContext

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem context_rangeCtx_clauseContext (rs : List RangeExpr) (sg : OpSig) (Γ : Ctx) (t : Ty) (e : Eff) :
    rangeCtx rs (sg.context Γ t e) =
      {sg with params := sg.params.map (rangeTy rs), ret := rangeTy rs sg.ret}.context
        (rangeCtx rs Γ) (rangeTy rs t) (rangeEff rs e)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: normCtx_extendMany

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem normCtx_extendMany (Γ : Ctx) (ps : List Ty) :
    (Γ.extendMany ps).map (Option.map Ty.norm) =
      Ctx.extendMany (Γ.map (Option.map Ty.norm)) (ps.map Ty.norm)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: normCtx_shiftE

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem normCtx_shiftE (Γ : Ctx) (k : Nat) :
    (Γ.shiftE k).map (Option.map Ty.norm) = Ctx.shiftE (Γ.map (Option.map Ty.norm)) k
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: normCtx_extend

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem normCtx_extend (Γ : Ctx) (a : Ty) :
    (Γ.extend a).map (Option.map Ty.norm) = Ctx.extend (Γ.map (Option.map Ty.norm)) a.norm
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: normCtx_clause

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem normCtx_clause (sg : OpSig) (Γ : Ctx) (t : Ty) (e : Eff) :
    (sg.context Γ t e).map (Option.map Ty.norm) =
      Ctx.extend ((Ctx.shiftE (Γ.map (Option.map Ty.norm)) sg.tparams.length).extendMany
        (sg.params.map Ty.norm))
        (.cont sg.ret.norm ((shiftTypes sg.tparams.length 0 t.norm).shiftV sg.params.length 0)
          ((shiftRowsTypes sg.tparams.length 0 e.norm).shiftV sg.params.length 0))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: clause_context_outer_inner

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem clause_context_outer_inner (od : OpDecl) (Γ : Ctx) (t : Ty) (e : Eff)
    (us rs : List RangeExpr) (hu : us ≠ [])
    (hp : ∀ a ∈ od.params, a.RangesScoped us.length)
    (hr : od.ret.RangesScoped us.length)
    (hΓ : ∀ a ∈ Γ, ∀ t, a = some t → t.RangesScoped rs.length)
    (ht : t.RangesScoped rs.length) (he : e.RangesScoped rs.length) :
    (rangeCtx (us ++ rs) ((od.sigR []).context
      (Γ.mapRanges (fun i => .rvar (shiftIndex us.length 0 i)))
      (t.shiftR us.length 0) (e.shiftR us.length 0))).NormEq
      ((od.sigR us).context (rangeCtx rs Γ) (rangeTy rs t) (rangeEff rs e))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: ClauseShape

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private def ClauseShape (a : Ty) : Prop
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: ClauseShape.of_wf

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem ClauseShape.of_wf {nr nt nv a} (hw : a.WF nr nt nv) : ClauseShape a
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: ClauseShape.shiftV

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem ClauseShape.shiftV {a : Ty} (h : ClauseShape a) (k c : Nat) : ClauseShape (a.shiftV k c)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: ContextClauseShape

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private def ContextClauseShape (Γ : Ctx) : Prop
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: ContextClauseShape.extend

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem ContextClauseShape.extend {Γ a} (h : ContextClauseShape Γ) (ha : ClauseShape a) :
    ContextClauseShape (Γ.extend a)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: ContextClauseShape.many

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem ContextClauseShape.many {Γ nt n ps} (h : ContextClauseShape Γ)
    (hw : BinderTypes.LocalWF nt n ps) : ContextClauseShape (Γ.extendMany ps)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeContext.lean: clause_shape_of_context

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem clause_shape_of_context {sg : OpSig} (hw : sg.WF) {Γ : Ctx}
    (hn : ∀ (i : Nat) (a : Ty), Γ[i]? = some (some a) →
      a.Ordinary ∨ (∃ b t e, a = .cont b t e) ∨ a.norm = a) (t : Ty) (e : Eff) :
    ∀ (i : Nat) (a : Ty), (sg.context Γ t e)[i]? = some (some a) →
      a.Ordinary ∨ (∃ b t e, a = .cont b t e) ∨ a.norm = a
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: innerType

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
abbrev innerType : Ty
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: outerType

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
abbrev outerType : Ty
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: shiftedOuterType

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
abbrev shiftedOuterType : Ty
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: declaration

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def declaration : OpDecl
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: declarations

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def declarations : Declarations
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: builtins

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
abbrev builtins
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: outerContext

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def outerContext : Ctx
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: innerContext

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def innerContext : Ctx
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: body

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def body : Block
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: clauses

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def clauses : Clauses
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: empty_atoms

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem empty_atoms (ρ : Nat → RangeIx) :
    mapRangeAtoms ρ (fun _ => false) = (fun _ => false)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: clause_context

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem clause_context :
    (declaration.sigR []).context (outerContext.mapRanges (fun i => .rvar (shiftIndex 1 0 i)))
      (outerType.shiftR 1 0) (Eff.shiftR 1 0 Eff.empty) = innerContext
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: body_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem body_typed (op : OpPrim) :
    OpenSurface.HasBlockQ declarations builtins [.path, .host] op Qempty [] [] innerContext [] none
      .other body shiftedOuterType Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: clauses_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem clauses_typed (op : OpPrim) :
    OpenSurface.HasClausesQ declarations builtins [.host] op Qempty [] [] outerContext [] none
      Eff.empty clauses outerType Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: inner_outer_distinct

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem inner_outer_distinct : innerType ≠ shiftedOuterType
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: clauses_desugar

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem clauses_desugar {P : Refinement.Program} (op : OpPrim)
    (hR : declarations.Realizes P) (hA : Builtins.ValueAssumptions P builtins)
    (σ : Instance [.host]) :
    ClausesCore P builtins op Qempty [] [] outerContext [] none Eff.empty clauses outerType Eff.empty σ.val
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: closedInnerContext

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
abbrev closedInnerContext : Ctx
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: closedBody

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def closedBody : Block
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: closedClauses

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def closedClauses : Clauses
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: closed_clause_context

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem closed_clause_context :
    (declaration.sigR []).context (Ctx.mapRanges [] (fun i => .rvar (shiftIndex 1 0 i)))
      ((Ty.base .unit).shiftR 1 0) (Eff.shiftR 1 0 Eff.empty) = closedInnerContext
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: closed_body_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem closed_body_typed (op : OpPrim) :
    OpenSurface.HasBlockQ declarations builtins [.path] op Qempty [] [] closedInnerContext [] none
      .other closedBody (.base .unit) Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: closed_clauses_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem closed_clauses_typed (op : OpPrim) :
    OpenSurface.HasClausesQ declarations builtins [] op Qempty [] [] [] [] none
      Eff.empty closedClauses (.base .unit) Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: closed_clauses_desugar

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem closed_clauses_desugar {P : Refinement.Program} (op : OpPrim)
    (hR : declarations.Realizes P) (hA : Builtins.ValueAssumptions P builtins) :
    ClausesCore P builtins op Qempty [] [] [] [] none Eff.empty closedClauses (.base .unit) Eff.empty []
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: closed_body_with_return

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem closed_body_with_return (op : OpPrim) :
    OpenSurface.HasBlockQ declarations builtins [.path] op Qempty [] [] closedInnerContext [] (some (.base .unit))
      .other closedBody (.base .unit) Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: closed_clauses_with_return

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem closed_clauses_with_return (op : OpPrim) :
    OpenSurface.HasClausesQ declarations builtins [] op Qempty [] [] [] [] (some (.base .unit))
      Eff.empty closedClauses (.base .unit) Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: handledBody

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def handledBody : Block
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: handled_body_open

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem handled_body_open (op : OpPrim) :
    OpenSurface.BodyTy declarations builtins [] op Qempty [] [] []
      (.done (.base .unit) Eff.empty) handledBody
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: handled_body_range

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem handled_body_range (op : OpPrim) :
    BodyTyR declarations builtins op Qempty [] [] [] []
      (.done (.base .unit) Eff.empty) handledBody
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean: handled_body_desugar

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem handled_body_desugar {P : Refinement.Program} (op : OpPrim)
    (hR : declarations.Realizes P) (hA : Builtins.ValueAssumptions P builtins) :
    TelBodyTyR P builtins StoreTy.empty Qempty [] [] [] []
      (.done (.base .unit) Eff.empty) (desugarBlock op .tail handledBody)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: ix_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem ix_comp (ρ τ : Nat → RangeIx) (ix : RangeIx) :
    mapIx τ (mapIx ρ ix) = mapIx (fun i => mapIx τ (ρ i)) ix
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: atom_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem atom_comp (ρ τ : Nat → RangeIx) (a : Atom) :
    mapAtomRanges τ (mapAtomRanges ρ a) = mapAtomRanges (fun i => mapIx τ (ρ i)) a
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: atoms_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem atoms_comp (ρ τ : Nat → RangeIx) (a : Atom → Bool) :
    mapRangeAtoms τ (mapRangeAtoms ρ a) = mapRangeAtoms (fun i => mapIx τ (ρ i)) a
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Ty.rawMapRanges_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Ty.rawMapRanges_comp (a : Ty) (ρ τ : Nat → RangeIx) :
      (a.rawMapRanges ρ).rawMapRanges τ = a.rawMapRanges (fun i => mapIx τ (ρ i))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: tys_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem tys_comp (as : List Ty) (ρ τ : Nat → RangeIx) :
      mapRangesTys τ (mapRangesTys ρ as) = mapRangesTys (fun i => mapIx τ (ρ i)) as
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Eff.rawMapRanges_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Eff.rawMapRanges_comp (e : Eff) (ρ τ : Nat → RangeIx) :
      Eff.rawMapRanges τ (Eff.rawMapRanges ρ e) = Eff.rawMapRanges (fun i => mapIx τ (ρ i)) e
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Tel.rawMapRanges_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Tel.rawMapRanges_comp (t : Tel) (ρ τ : Nat → RangeIx) :
      Tel.rawMapRanges τ (Tel.rawMapRanges ρ t) = Tel.rawMapRanges (fun i => mapIx τ (ρ i)) t
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Ty.mapRanges_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Ty.mapRanges_comp (a : Ty) (ρ τ : Nat → RangeIx) :
    (a.mapRanges ρ).mapRanges τ = a.mapRanges (fun i => mapIx τ (ρ i))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Eff.mapRanges_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Eff.mapRanges_comp (e : Eff) (ρ τ : Nat → RangeIx) :
    (e.mapRanges ρ).mapRanges τ = e.mapRanges (fun i => mapIx τ (ρ i))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Tel.mapRanges_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Tel.mapRanges_comp (t : Tel) (ρ τ : Nat → RangeIx) :
    (t.mapRanges ρ).mapRanges τ = t.mapRanges (fun i => mapIx τ (ρ i))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: lift_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem lift_comp (n : Nat) (ρ τ : Nat → RangeIx) :
    (fun i => mapIx (liftRanges n τ) (liftRanges n ρ i)) =
      liftRanges n (fun i => mapIx τ (ρ i))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: kind_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem kind_comp (k : BuilderKind) (ρ τ : Nat → RangeIx) :
    (k.mapRangesN ρ).mapRangesN τ = k.mapRangesN (fun i => mapIx τ (ρ i))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Val.mapRangesN_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Val.mapRangesN_comp (v : Val) (ρ τ : Nat → RangeIx) :
      (v.mapRangesN ρ).mapRangesN τ = v.mapRangesN (fun i => mapIx τ (ρ i))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Val.mapRangesListN_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Val.mapRangesListN_comp (vs : List Val) (ρ τ : Nat → RangeIx) :
      Val.mapRangesListN τ (Val.mapRangesListN ρ vs) =
        Val.mapRangesListN (fun i => mapIx τ (ρ i)) vs
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Comp.mapRangesN_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Comp.mapRangesN_comp (m : Comp) (ρ τ : Nat → RangeIx) :
      (m.mapRangesN ρ).mapRangesN τ = m.mapRangesN (fun i => mapIx τ (ρ i))
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Arm.mapRangesListN_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Arm.mapRangesListN_comp (arms : List Arm) (ρ τ : Nat → RangeIx) :
      Arm.mapRangesListN τ (Arm.mapRangesListN ρ arms) =
        Arm.mapRangesListN (fun i => mapIx τ (ρ i)) arms
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Clause.mapRangesListN_comp

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Clause.mapRangesListN_comp (cs : List Clause) (ρ τ : Nat → RangeIx) :
      Clause.mapRangesListN τ (Clause.mapRangesListN ρ cs) =
        Clause.mapRangesListN (fun i => mapIx τ (ρ i)) cs
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: rangeAt_outer_inner

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem rangeAt_outer_inner (us rs : List RangeExpr) :
    (fun i => mapIx (rangeAt 0 us) (liftRanges us.length (rangeAt 0 rs) i)) =
      rangeAt 0 (us ++ rs)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Comp.instR_clause_outer_inner

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Comp.instR_clause_outer_inner (body : Comp) (us rs : List RangeExpr)
    (hne : us ≠ []) :
    (body.mapRangesN (liftRanges us.length (rangeAt 0 rs))).instR us =
      body.instR (us ++ rs)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: Comp.instR_clause_outer_nil

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem Comp.instR_clause_outer_nil (body : Comp) (us : List RangeExpr) :
    body.instR us = body.instR (us ++ [])
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: shifted_rangeAt

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem shifted_rangeAt {us rs : List RangeExpr} {i : Nat} (hi : i < rs.length) :
    mapIx (rangeAt 0 (us ++ rs)) (.rvar (shiftIndex us.length 0 i)) = rangeAt 0 rs i
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: rangeTy_shiftR_outer

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem rangeTy_shiftR_outer (a : Ty) (us rs : List RangeExpr) (hu : us ≠ [])
    (ha : a.RangesScoped rs.length) :
    rangeTy (us ++ rs) (a.shiftR us.length 0) = (rangeTy rs a).norm
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: rangeEff_shiftR_outer

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem rangeEff_shiftR_outer (e : Eff) (us rs : List RangeExpr) (hu : us ≠ [])
    (he : e.RangesScoped rs.length) :
    rangeEff (us ++ rs) (e.shiftR us.length 0) = (rangeEff rs e).norm
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: rangeCtx_shiftR_outer

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem rangeCtx_shiftR_outer (Γ : Ctx) (us rs : List RangeExpr) (hu : us ≠ [])
    (hΓ : ∀ a ∈ Γ, ∀ t, a = some t → t.RangesScoped rs.length) :
    (rangeCtx (us ++ rs) (Γ.mapRanges (fun i => .rvar (shiftIndex us.length 0 i)))).NormEq
      (rangeCtx rs Γ)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: rangeAt_append_inner

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem rangeAt_append_inner {us rs : List RangeExpr} {i : Nat} (hi : i < us.length) :
    rangeAt 0 (us ++ rs) i = rangeAt 0 us i
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: rangeTy_append_inner

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem rangeTy_append_inner (a : Ty) (us rs : List RangeExpr) (hu : us ≠ [])
    (ha : a.RangesScoped us.length) :
    rangeTy (us ++ rs) a = rangeTy us a
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangeExchange.lean: rangeEff_append_inner

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem rangeEff_append_inner (e : Eff) (us rs : List RangeExpr) (hu : us ≠ [])
    (he : e.RangesScoped us.length) :
    rangeEff (us ++ rs) e = rangeEff us e
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangesDesugar.lean: fit_append

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem fit_append {us vs ks ls} (hu : RangesFit us ks) (hv : RangesFit vs ls) :
    RangesFit (us ++ vs) (ks ++ ls)
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangesDesugar.lean: signature_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem signature_ranges {ns ps r e nr} (hn : NamesWF ns ps)
    (hs : (signatureTel ns ps r e).RangesScoped nr) :
    (∀ a ∈ ps, a.RangesScoped nr) ∧ r.RangesScoped nr
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangesDesugar.lean: instantiated_signature_wf

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem instantiated_signature_wf {od : OpDecl} {us : List RangeExpr}
    (hw : od.tel.WF od.rkinds.length od.tparams.length 0)
    (hu : RangesFit us od.rkinds) (hne : us ≠ []) :
    (od.instTel us).WF 0 od.tparams.length 0
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangesDesugar.lean: context_normal

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem context_normal (rs : List RangeExpr) (hne : rs ≠ []) (Γ : Ctx) :
    ∀ (i : Nat) (a : Ty), (rangeCtx rs Γ)[i]? = some (some a) → a.norm = a
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangesDesugar.lean: outer_shape

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem outer_shape {Γ : Ctx} {nr nt nv} (rs : List RangeExpr)
    (hΓ : ∀ (i : Nat) (a : Ty), Γ[i]? = some (some a) → a.WF nr nt nv) :
    ∀ (i : Nat) (a : Ty), (rangeCtx rs Γ)[i]? = some (some a) →
      a.Ordinary ∨ (∃ b t e, a = .cont b t e) ∨ a.norm = a
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangesDesugar.lean: clauses_ranges_instR

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem clauses_ranges_instR (rs : List RangeExpr) (o : OpRef) (n k nr : Nat) (m : Comp) (cs : List Clause) :
    Clause.instRList rs (.mk o n k m nr :: cs) =
      .mk o n k (match rs with | [] => m | _ => m.mapRangesN (liftRanges nr (rangeAt 0 rs))) nr ::
        Clause.instRList rs cs
```

## formal/Benitoite/Release/Refinement/Surface/ClauseRangesDesugar.lean: clause_ranges_desugar

旧:

```lean
-- 同名の宣言なし
```

新:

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

## formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean: CallHeadTy.op

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem CallHeadTy.op {D B ks Q C Γ o od ts}
    (ho : D.ops o = some od) (hd : od.dictParams = []) (hn : NamesWF od.names od.params)
    (hsc : od.tel.RangesScoped 0) (hw : od.tel.WF 0 od.tparams.length 0)
    (ha : Satisfies B ks C ts od.tparams)
    (hs : Signature D.core ks C Γ od.tel (List.replicate od.tparams.length .value) ts [])
    (hk : od.rkinds = []) :
    CallHeadTy D B ks Q C Γ (.opName o ts) (instantiatedTel od.tel ts []) []
```

## formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean: CallHeadTy.opDicts

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem CallHeadTy.opDicts {D B ks Q C Γ o od ts ds names ps}
    (ho : D.ops o = some od) (hd : od.dictParams ≠ []) (hn : NamesWF od.names od.params)
    (hsc : od.tel.RangesScoped 0) (hw : od.tel.WF 0 od.tparams.length 0)
    (ha : Satisfies B ks C ts od.tparams)
    (hs : Signature D.core ks C Γ od.tel (List.replicate od.tparams.length .value) ts [])
    (hk : od.rkinds = []) :
    CallHeadTy D B ks Q C Γ (.opDicts o ts ds names ps) (instantiatedTel od.tel ts []) ds
```

## formal/Benitoite/Release/Refinement/Surface/OpenSurfaceCalls.lean: op_ranges_core

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem op_ranges_core {P B ks Q C Γ Φ o od ts xs} {D : Declarations}
    (ho : D.ops o = some od) (hn : NamesWF od.names od.params)
    (hsc : od.tel.RangesScoped od.rkinds.length) (hw : od.tel.WF od.rkinds.length od.tparams.length 0)
    (ha : Satisfies B ks C ts od.tparams)
    (hs : Signature D.core ks C Γ (openRangeTel xs od.tel) (List.replicate od.tparams.length .value) ts [])
    (hx : RangeArguments ks xs od.rkinds) (hR : D.Realizes P) (σ : Instance ks) :
    HasTypeVQ P B StoreTy.empty Q C (rangeCtx σ.val Γ) Φ
      ((Val.op o ts xs).instR σ.val)
      (.dependentFn (rangeTel σ.val (instantiatedTel (openRangeTel xs od.tel) ts [])))
```

## formal/Benitoite/Release/Refinement/Surface/OpenSurfaceScoped.lean: clause_extendMany_length

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem clause_extendMany_length (Γ : Ctx) (ps : List Ty) :
    (Γ.extendMany ps).length = Γ.length + ps.length
```

## formal/Benitoite/Release/Refinement/Surface/OpenSurfaceScoped.lean: clause_context_length

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem clause_context_length (sg : OpSig) (Γ : Ctx) (t : Ty) (e : Eff) :
    (sg.context Γ t e).length = Γ.length + sg.params.length + 1
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: declaration

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def declaration : OpDecl
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: declarations

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def declarations : Declarations
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: builtins

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def builtins : Builtins
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: source_atoms

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem source_atoms (ρ : Nat → RangeIx) :
    mapRangeAtoms ρ (fun a => match a with | .name n (.fixed .top) => decide (n = "Source") | _ => false) =
      (fun a => match a with | .name n (.fixed .top) => decide (n = "Source") | _ => false)
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: open_tel

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem open_tel : openRangeTel [.rvar 0] declaration.tel = declaration.tel
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: instantiated_tel

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem instantiated_tel : instantiatedTel declaration.tel [] [] = declaration.tel
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: signature_check

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem signature_check : OpenLeafFormation.SignatureCheck declarations.core [.path] [] []
    (openRangeTel [.rvar 0] declaration.tel) [] [] []
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: range_arguments

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem range_arguments : RangeArguments [.path] [.rvar 0] declaration.rkinds
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: operation_head

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem operation_head : OpenSurface.CallHeadTy declarations builtins [.path] Qempty [] []
    (.opName "fetch" [] [.rvar 0]) declaration.tel []
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: operation_value

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem operation_value (op : OpPrim) {R p} :
    OpenSurface.HasTypeQ declarations builtins [.path] op Qempty [] [] [] [] R p
      (.opName "fetch" [] [.rvar 0]) (.dependentFn declaration.tel) Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: wrong_kind

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem wrong_kind : ¬ RangeArguments [.host] [.rvar 0] declaration.rkinds
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: wrong_count

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem wrong_count : ¬ RangeArguments [.path] [] declaration.rkinds
```

## formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean: operation_has_range

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem operation_has_range : declaration.rkinds ≠ []
```

## formal/Benitoite/Release/Refinement/Surface/Program.lean: bodyTyR_nil

旧:

```lean
@[simp] theorem bodyTyR_nil {D B op Q C Γ Φ t body} :
    BodyTyR D B op Q [] C Γ Φ t body ↔ BodyTy D B op Q C Γ Φ t body
```

新:

```lean
@[simp] theorem bodyTyR_nil {D B op Q C Γ Φ t body} :
    BodyTyR D B op Q [] C Γ Φ t body ↔
      BodyTy D B op Q C Γ Φ t body ∨ OpenSurface.BodyTy D B [] op Q C Γ Φ t body
```

## formal/Benitoite/Release/Refinement/Surface/Program.lean: BodyTy.toBodyTyR

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem BodyTy.toBodyTyR {D B op Q C Γ Φ t body}
    (h : BodyTy D B op Q C Γ Φ t body) : BodyTyR D B op Q [] C Γ Φ t body
```

## formal/Benitoite/Release/Refinement/Surface/Program.lean: BodyTyR.of_open

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem BodyTyR.of_open {D B op Q ks C Γ Φ t body}
    (h : OpenSurface.BodyTy D B ks op Q C Γ Φ t body) : BodyTyR D B op Q ks C Γ Φ t body
```

## formal/Benitoite/Release/Refinement/Surface/Program.lean: ImplDecl.wellTyped_no_ranges

旧:

```lean
theorem ImplDecl.wellTyped_no_ranges {D B op id views}
    (hkr : ∀ cd, D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = []) :
    ImplDecl.WellTyped D B op id views ↔
  ∃ cd, D.classes id.cls = some cd ∧
    (∀ m, (id.methods m).isSome = (cd.methods m).isSome) ∧
    (∀ s, (id.supers s).isSome = decide (s ∈ cd.supers)) ∧
    Ty.HasKind D.core (TypeCtx.kinds (TypeCtx.values id.tparams)) id.target cd.argumentKind ∧
    TypeAnnotations D.core (TypeCtx.values id.tparams) [] id.dictTys ∧
    (∀ m ms, cd.methods m = some ms → ∃ body, id.methods m = some body ∧
      NamesWF ms.names ms.params ∧
      BodyTy (D.withView (views m)) B op (QTel ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body) ∧
    (∀ s ∈ cd.supers, ∃ u, id.supers s = some u ∧
      DictEv.HasType D B (TypeCtx.values id.tparams) (bindParams [] id.dictTys) u (.dict s id.target))
```

新:

```lean
theorem ImplDecl.wellTyped_no_ranges {D B op id views}
    (hkr : ∀ cd, D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = []) :
    ImplDecl.WellTyped D B op id views ↔
  ∃ cd, D.classes id.cls = some cd ∧
    (∀ m, (id.methods m).isSome = (cd.methods m).isSome) ∧
    (∀ s, (id.supers s).isSome = decide (s ∈ cd.supers)) ∧
    Ty.HasKind D.core (TypeCtx.kinds (TypeCtx.values id.tparams)) id.target cd.argumentKind ∧
    TypeAnnotations D.core (TypeCtx.values id.tparams) [] id.dictTys ∧
    (∀ m ms, cd.methods m = some ms → ∃ body, id.methods m = some body ∧
      NamesWF ms.names ms.params ∧
      (BodyTy (D.withView (views m)) B op (QTel ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body ∨
      OpenSurface.BodyTy (D.withView (views m)) B [] op (QTel ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body)) ∧
    (∀ s ∈ cd.supers, ∃ u, id.supers s = some u ∧
      DictEv.HasType D B (TypeCtx.values id.tparams) (bindParams [] id.dictTys) u (.dict s id.target))
```

## formal/Benitoite/Release/Refinement/Surface/Program.lean: Def.wellTyped_no_ranges

旧:

```lean
theorem Def.wellTyped_no_ranges {D op d} (hr : d.rangeParams = []) :
    Def.WellTyped D B op d ↔ NamesWF d.coreNames d.coreParams ∧
      Ty.HasKind D.core (TypeCtx.kinds d.tparams) (.dependentFn d.toFunDecl.tel) .value ∧
      Ty.Annotation D.core d.tparams [] (.dependentFn d.toFunDecl.tel) ∧
      BodyTy D B op (QTel d.toFunDecl.tel) d.tparams [] [] d.toFunDecl.tel d.body
```

新:

```lean
theorem Def.wellTyped_no_ranges {D op d} (hr : d.rangeParams = []) :
    Def.WellTyped D B op d ↔ NamesWF d.coreNames d.coreParams ∧
      Ty.HasKind D.core (TypeCtx.kinds d.tparams) (.dependentFn d.toFunDecl.tel) .value ∧
      Ty.Annotation D.core d.tparams [] (.dependentFn d.toFunDecl.tel) ∧
      (BodyTy D B op (QTel d.toFunDecl.tel) d.tparams [] [] d.toFunDecl.tel d.body ∨
        OpenSurface.BodyTy D B [] op (QTel d.toFunDecl.tel) d.tparams [] [] d.toFunDecl.tel d.body)
```

## formal/Benitoite/Release/Refinement/Surface/Property1Calls.lean: _root_.Benitoite.Release.Refinement.HasTypeVQ.operation_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem _root_.Benitoite.Release.Refinement.HasTypeVQ.operation_ranges {P B Ψ Q C Γ Φ o od ts rs}
    (ho : P.ops o = some od) (hn : NamesWF od.names od.params)
    (ha : SatAll B C ts od.tparams)
    (hs : SignatureInstance P C Γ (od.instTel rs) (List.replicate od.tparams.length .value) ts [])
    (hr : RangesFit rs od.rkinds) :
    HasTypeVQ P B Ψ Q C Γ Φ (.op o ts (rs.map RangeIx.fixed))
      (.dependentFn (instantiatedTel (od.instTel rs) ts []))
```

## formal/Benitoite/Release/Refinement/Surface/Rules.lean: CallHeadTy.op

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem CallHeadTy.op {D B Q C Γ o od ts}
    (ho : D.ops o = some od) (hd : od.dictParams = []) (hn : NamesWF od.names od.params)
    (ha : SatAll B C ts od.tparams)
    (hs : SignatureInstance D.core C Γ od.tel (List.replicate od.tparams.length .value) ts [])
    (hk : od.rkinds = []) :
    CallHeadTy D B Q C Γ (.opName o ts) (instantiatedTel od.tel ts []) []
```

## formal/Benitoite/Release/Refinement/Surface/Rules.lean: CallHeadTy.opDicts

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem CallHeadTy.opDicts {D B Q C Γ o od ts ds names ps}
    (ho : D.ops o = some od) (hd : od.dictParams ≠ []) (hn : NamesWF od.names od.params)
    (ha : SatAll B C ts od.tparams)
    (hs : SignatureInstance D.core C Γ od.tel (List.replicate od.tparams.length .value) ts [])
    (hk : od.rkinds = []) :
    CallHeadTy D B Q C Γ (.opDicts o ts ds names ps) (instantiatedTel od.tel ts []) ds
```
