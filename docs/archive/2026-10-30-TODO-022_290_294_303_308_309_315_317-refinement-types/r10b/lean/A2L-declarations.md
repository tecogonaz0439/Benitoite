# A2Lで追加した定義・補題の言明

以下の宣言は全て新規であり、開始版で対応する宣言はない。定義の本体と証明は各節のLeanのソースを正とする。
既存の規則と主な十言明は同一である。比較の出力は A2L-signatures-audit.log にある。

## LetBindingSource

[LetBindingSource.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingSource.lean)

`Benitoite.Release.Refinement.Surface.LetBindingSource`

```lean
inductive LetOrigin where
  | inferred | written | legacy
  deriving DecidableEq, BEq
```

```lean
inductive LetSite where
  | named | discard | pattern | builder | constant
  deriving DecidableEq, BEq
```

```lean
structure LetSourceInfo where
  origin : LetOrigin := .legacy
  site : LetSite := .named
  deriving DecidableEq, BEq
```

```lean
abbrev LetSourceTable := List (List Nat × LetSourceInfo)
```

```lean
def sourceAt (table : LetSourceTable) (path : List Nat) : LetSourceInfo
```

```lean
def eligibleLet (info : LetSourceInfo) (e : Expr) : Bool
```

```lean
def relation? (constructors : DataName → List ConName) (a : Ty) (e : Expr) : Option Pred
```

```lean
def containsRelation (a : Ty) (p : Pred) : Bool
```

```lean
def completeLetType (constructors : DataName → List ConName) (info : LetSourceInfo)
    (a : Ty) (e : Expr) : Ty
```

```lean
def completeLet (cs : DataName → List ConName) (info : LetSourceInfo) (k : BindKind)
    (a : Ty) (e : Expr) (rest : Block) : Block
```

```lean
def completeLastLet (cs : DataName → List ConName) (info : LetSourceInfo) (k : BindKind)
    (a : Ty) (e : Expr) : Block
```

```lean
theorem completeLetType_unchanged (cs info a e) (h : eligibleLet info e = false) :
    completeLetType cs info a e = a
```

```lean
theorem completeLetType_core (cs info a e) : (completeLetType cs info a e).core = a.core
```

```lean
theorem completeLetType_sort (cs info a e) : (completeLetType cs info a e).sort? = a.sort?
```

```lean
theorem relation_refineNorm (cs a p e) : relation? cs (Ty.refineNorm a p) e = relation? cs a e
```

```lean
theorem containsRelation_refineNorm (a : Ty) (p : Pred) : containsRelation (Ty.refineNorm a p) p = true
```

```lean
theorem completeLetType_idempotent (cs info a e) :
    completeLetType cs info (completeLetType cs info a e) e = completeLetType cs info a e
```

```lean
theorem completeLet_desugar_eq (op p cs info k a e rest) :
    desugarBlock op p (completeLet cs info k a e rest) = desugarBlock op p (.bind k a e rest)
```

```lean
theorem completeLastLet_desugar_eq (op p cs info k a e) :
    desugarBlock op p (completeLastLet cs info k a e) = desugarBlock op p (.lastBind k a e)
```

## LetBindingCompletion

[LetBindingCompletion.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingCompletion.lean)

`Benitoite.Release.Refinement.Surface.LetBindingSource`

```lean
def completeExpr (cs : DataName → List ConName) (table : LetSourceTable) (path : List Nat) : Expr → Expr
```

```lean
def completeExprs (cs : DataName → List ConName) (table : LetSourceTable) (path : List Nat) : Exprs → Exprs
```

```lean
def completeHoles (cs : DataName → List ConName) (table : LetSourceTable) (path : List Nat) : HoleArgs → HoleArgs
```

```lean
def completeArms (cs : DataName → List ConName) (table : LetSourceTable) (path : List Nat) : Arms → Arms
```

```lean
def completeClauses (cs : DataName → List ConName) (table : LetSourceTable) (path : List Nat) : Clauses → Clauses
```

```lean
def completeBlock (cs : DataName → List ConName) (table : LetSourceTable) (path : List Nat) : Block → Block
```

```lean
structure ProgramSource where
  functions : FunName → LetSourceTable := fun _ => []
  methods : ImplName → MethName → LetSourceTable := fun _ _ => []
```

```lean
def completeProgram (info : ProgramSource) (p : Program) : Program
```

```lean
theorem completeExpr_valueOf (cs table path e) :
    (completeExpr cs table path e).valueOf? = e.valueOf?
```

```lean
theorem completeExpr_directCallee (cs table path e) :
    directCallee (completeExpr cs table path e) = directCallee e
```

## LetBindingSourceSound

[LetBindingSourceSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingSourceSound.lean)

`Benitoite.Release.Refinement.Surface.LetBindingSource`

```lean
theorem completeLetType_ranges (cs info a e nr) :
    (completeLetType cs info a e).RangesScoped nr ↔ a.RangesScoped nr
```

```lean
theorem completeLetType_support (cs info a e atoms) (h : a.Support atoms) :
    (completeLetType cs info a e).Support atoms
```

```lean
theorem relation_spec {cs a e p} (h : relation? cs a e = some p) :
    ∃ v u s, e.valueOf? = some v ∧ v.toTerm? = some u ∧ a.HasSort s ∧
      p = fieldRelation s (match a.core with | .data d _ => cs d | _ => []) none
        (.var 0) (termBind (fun i => some (.var (i+1))) u)
```

```lean
theorem relation_from_value {cs a e p v u sort} (h : relation? cs a e = some p)
    (hv : e.valueOf? = some v) (hu : v.toTerm? = some u) (hs : a.HasSort sort) :
    p = fieldRelation sort (match a.core with | .data d _ => cs d | _ => []) none
      (.var 0) (termBind (fun i => some (.var (i+1))) u)
```

```lean
theorem relation_sorted_wf {cs a e p v u sort Γ} (h : relation? cs a e = some p)
    (hv : e.valueOf? = some v) (hu : v.toTerm? = some u) (hs : a.HasSort sort)
    (ht : u.HasSort Γ sort) : p.Sorted Γ (some a) ∧ p.WF (Γ.length+1)
```

```lean
theorem relation_declared {P C Γ cs a e p v u sort} (h : relation? cs a e = some p)
    (hv : e.valueOf? = some v) (hu : v.toTerm? = some u) (hs : a.HasSort sort)
    (hd : (termBind (fun i => some (.var (i+1))) u).Declared P C (Γ.extend a))
    (constructors : ∀ c ∈ (match a.core with | .data d _ => cs d | _ => []),
      (Pred.constructorIs (.var 0) c).Declared P C (Γ.extend a) none ∧
      (Pred.constructorIs (termBind (fun i => some (.var (i+1))) u) c).Declared P C (Γ.extend a) none) :
    p.Declared P C Γ (some a)
```

```lean
theorem relation_entails {cs a e p v u} (h : relation? cs a e = some p)
    (hv : e.valueOf? = some v) (hu : v.toTerm? = some u) (Φ : List Pred) : Entails Φ (p.open u)
```

```lean
theorem completeLetType_formation {P C Γ cs info a e} (ha : Ty.Annotation P C Γ a)
    (formed : ∀ p, relation? cs a e = some p →
      p.Sorted Γ (some a) ∧ p.WF (Γ.length+1) ∧ p.Declared P C Γ (some a)) :
    Ty.Annotation P C Γ (completeLetType cs info a e)
```

```lean
theorem completeLetType_formation_open {P ks C Γ cs info a e} (ha : Ty.AnnotationR P ks C Γ a)
    (formed : ∀ p, relation? cs a e = some p →
      p.Sorted Γ (some a) ∧ p.WF (Γ.length+1) ∧ p.Declared P C Γ (some a)) :
    Ty.AnnotationR P ks C Γ (completeLetType cs info a e)
```

```lean
theorem completeLetType_typed {D B op Q Δ C Γ Φ R pos cs info a e ε}
    (he : HasTypeQ D B op Q Δ C Γ Φ R pos e a ε) (ha : Ty.Annotation D.core C Γ a)
    (formed : ∀ p, relation? cs a e = some p →
      p.Sorted Γ (some a) ∧ p.WF (Γ.length+1) ∧ p.Declared D.core C Γ (some a)) :
    HasTypeQ D B op Q Δ C Γ Φ R pos e (completeLetType cs info a e) ε
```

```lean
theorem completeLetType_open_typed {D B ks op Q Δ C Γ Φ R pos cs info a e ε}
    (he : OpenSurface.HasTypeQ D B ks op Q Δ C Γ Φ R pos e a ε) (ha : Ty.AnnotationR D.core ks C Γ a)
    (formed : ∀ p, relation? cs a e = some p →
      p.Sorted Γ (some a) ∧ p.WF (Γ.length+1) ∧ p.Declared D.core C Γ (some a)) :
    OpenSurface.HasTypeQ D B ks op Q Δ C Γ Φ R pos e (completeLetType cs info a e) ε
```

```lean
theorem completeLet_typed {D B op Q Δ C Γ Φ R pos cs info seed e rest result ε k}
    (he : HasTypeQ D B op Q Δ C Γ Φ R .other e (completeLetType cs info seed e) ε)
    (hr : HasBlockQ D B op Q (localExtend 1 Δ) C (Γ.extend (completeLetType cs info seed e))
      (Φ.map Pred.lift) (R.map (Ty.shiftV 1 0)) pos rest (result.shiftV 1 0) (Eff.shiftV 1 0 ε))
    (hd : result.Declared D.core C Γ) :
    HasBlockQ D B op Q Δ C Γ Φ R pos (completeLet cs info k seed e rest) result ε
```

```lean
theorem completeLastLet_typed {D B op Q Δ C Γ Φ R pos cs info seed e ε k}
    (he : HasTypeQ D B op Q Δ C Γ Φ R .other e (completeLetType cs info seed e) ε) :
    HasBlockQ D B op Q Δ C Γ Φ R pos (completeLastLet cs info k seed e) (.base .unit) ε
```

```lean
theorem completeLet_open_typed {D B ks op Q Δ C Γ Φ R pos cs info seed e rest result ε k}
    (he : OpenSurface.HasTypeQ D B ks op Q Δ C Γ Φ R .other e (completeLetType cs info seed e) ε)
    (hr : OpenSurface.HasBlockQ D B ks op Q (localExtend 1 Δ) C (Γ.extend (completeLetType cs info seed e))
      (Φ.map Pred.lift) (R.map (Ty.shiftV 1 0)) pos rest (result.shiftV 1 0) (Eff.shiftV 1 0 ε))
    (hd : result.Declared D.core C Γ) :
    OpenSurface.HasBlockQ D B ks op Q Δ C Γ Φ R pos (completeLet cs info k seed e rest) result ε
```

```lean
theorem completeLastLet_open_typed {D B ks op Q Δ C Γ Φ R pos cs info seed e ε k}
    (he : OpenSurface.HasTypeQ D B ks op Q Δ C Γ Φ R .other e (completeLetType cs info seed e) ε) :
    OpenSurface.HasBlockQ D B ks op Q Δ C Γ Φ R pos (completeLastLet cs info k seed e) (.base .unit) ε
```

```lean
theorem completeExprs_length (cs table path es) :
    (completeExprs cs table path es).length = es.length
```

```lean
theorem completeHoles_types (cs table path args) :
    (completeHoles cs table path args).holeTypes = args.holeTypes
```

```lean
theorem completeHoles_positions (cs table path args) :
    (completeHoles cs table path args).positions = args.positions
```

```lean
theorem completeHoles_names (cs table path args names) :
    (completeHoles cs table path args).holeNames names = args.holeNames names
```

```lean
theorem completeExpr_callComp (cs table path shift inserted e callee positions values) :
    callComp shift inserted (completeExpr cs table path e) callee positions values =
      callComp shift inserted e callee positions values
```

```lean
theorem completeExpr_callArgs (cs table path shift e callee positions values) :
    callArgs shift (completeExpr cs table path e) callee positions values =
      callArgs shift e callee positions values
```

```lean
theorem completeExprs_heads (cs table path es) :
    directHeads (completeExprs cs table path es) = directHeads es
```

```lean
theorem complete_directValueCall (cs table path e hp args) :
    directValueCall? (completeExpr cs table path e) (completeHoles cs table hp args) = directValueCall? e args
```

```lean
theorem completeExpr_desugar_eq (cs table path prim p e) :
      desugarExpr prim p (completeExpr cs table path e) = desugarExpr prim p e
```

```lean
theorem completeExprs_desugar_eq (cs table path prim es) :
      desugarExprs prim (completeExprs cs table path es) = desugarExprs prim es
```

```lean
theorem completeHoles_desugar_eq (cs table path prim n args) :
      desugarHoleArgs prim n (completeHoles cs table path args) = desugarHoleArgs prim n args
```

```lean
theorem completeArms_desugar_eq (cs table path prim p arms) :
      desugarArms prim p (completeArms cs table path arms) = desugarArms prim p arms
```

```lean
theorem completeClauses_desugar_eq (cs table path prim clauses) :
      desugarClauses prim (completeClauses cs table path clauses) = desugarClauses prim clauses
```

```lean
theorem completeBlock_desugar_eq (cs table path prim p body) :
      desugarBlock prim p (completeBlock cs table path body) = desugarBlock prim p body
```

```lean
theorem completeProgram_lookup (prim info p f) :
    (completeProgram info p).lookupFun (desugarDef prim) (@accessorDef) testerDef f =
      p.lookupFun (desugarDef prim) (@accessorDef) testerDef f
```

```lean
theorem completeImpl_desugar_eq (cs : DataName → List ConName) (info : ProgramSource) (i : ImplName) (prim : OpPrim) (d : ImplDecl) :
    desugarImpl prim {d with methods
```

```lean
theorem completeProgram_desugar_eq (info p prim) :
    desugarProgram prim (completeProgram info p) = desugarProgram prim p
```

## LetBindingExamples

[LetBindingExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingExamples.lean)

`Benitoite.Release.Refinement.Surface.LetBindingExamples`

```lean
theorem positive_let : checked proved (body five) = true ∧ checked proved (body zero) = false
```

```lean
theorem positive_let_open : checkedOpen proved (body five) = true ∧ checkedOpen proved (body zero) = false
```

```lean
theorem unused_certificate_preserved :
    checked unusedProofInput (.bind .bind int five (.last .unit)) = true ∧
    checked unusedProofInput (completeLet input.D.dataConstructors inferred .bind int five (.last .unit)) = true
```

```lean
theorem letBinding_checked : independentRecheck = true
```

## LetBindingCases

[LetBindingCases.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingCases.lean)

`Benitoite.Release.Refinement.Surface.LetBindingCases`

```lean
theorem written_and_legacy :
    checked proved (body five ⟨.written,.named⟩) = false ∧
    checked proved (body five ⟨.legacy,.named⟩) = false ∧
    checked input (.lastBind .bind positive zero) = false
```

```lean
theorem non_value_rhs :
    checked proved (body (.block (.last five))) = false ∧
    checked proved (body (.paren five)) = false ∧
    checked proved (body (.constE int five)) = false ∧
    checked proved (body (.call (.funName "value" [] []) [] [] .nil)) = false
```

```lean
theorem existing_refinement :
    checked proved (completeLet input.D.dataConstructors ⟨.written,.named⟩ .bind eqFive five (.last (call (.local 0)))) = true ∧
    checked proved (completeLet input.D.dataConstructors inferred .bind eqFive
      (.call (.funName "precise" [] []) [] [] .nil) (.last (call (.local 0)))) = true
```

```lean
theorem alias_and_shadow :
    checked aliasInput (aliasBody .bind) = true ∧ checked aliasInput (aliasBody .shadow) = true ∧
    checkedOpen aliasInput (aliasBody .shadow) = true
```

```lean
theorem alias_relation_index :
    completeLetType input.D.dataConstructors inferred int (.local 0) =
      .refined int (.eq (.var 0) (.var 1))
```

```lean
theorem pattern_excluded :
    completeBlock input.D.dataConstructors [([],inferred)] [] patternBody = patternBody ∧
    checked input patternBody = false ∧
    checked input (.lastPat .bind .unit (.base .unit) .unit) = true
```

```lean
theorem builder_and_constant_excluded :
    completeBlock input.D.dataConstructors [([],inferred)] [] (.builderBind .string (.last .unit)) =
      .builderBind .string (.last .unit) ∧
    checked input (.builderBind .string (.last .unit)) = true ∧
    checked input (.builderBind .string (.last (.local 0))) = false ∧
    completeExpr input.D.dataConstructors [([0,0],inferred)] []
      (.constE (.base .unit) (.block (.bind .bind int five (.last .unit)))) =
      .constE (.base .unit) (.block (.bind .bind int five (.last .unit)))
```

```lean
theorem supported_sorts :
    [int,.base .character,.base .float,.base .float32,.base .decimal,.base .boolean,
      .base .string,.base .unit,.list int,.bytes,.map int int,.set int,.data "Box" []].all
      (fun a => savedLocal input a a) = true
```

```lean
theorem float_precise_alias :
    savedLocal input (.refined (.base .float) (.floatClass .binary64 .finite (.var 0))) (.base .float) = true ∧
    savedLocal input (.refined (.base .float32) (.floatClass .binary32 .finite (.var 0))) (.base .float32) = true
```

```lean
theorem nan_and_signed_zero :
    checked input (completeLastLet input.D.dataConstructors inferred .bind (.base .float32)
      (.literal (.float32 0x7fc00001))) = true ∧
    checked input (.lastBind .bind (valueBindingType (.base .float32) [] (.float32 0x80000000))
      (.literal (.float32 0))) = false
```

```lean
theorem forged_binding_rejected :
    checked input (completeLastLet input.D.dataConstructors inferred .bind (.base .boolean) five) = false ∧
    checked input (.lastBind .bind (valueBindingType int [] (.integer 0)) five) = false
```

```lean
theorem open_range : checkedOpen rangeInput rangeBody pathTy [some pathTy] = true
```

```lean
theorem bool_layers :
    (Check.checkBlock input [] boolContext [] none .other [] (boolBody false)).toBool = true ∧
    (Check.checkBlock input [] boolContext [] none .other [] (boolBody true)).toBool = true ∧
    checkedOpen input (boolBody false) (.base .unit) boolContext = true
```

```lean
theorem join_completed_values :
    (Check.checkBlock input [] [some (.base .boolean)] [] none .other [] joinBody).toBool = true ∧
    checkedOpen input joinBody (.base .unit) [some (.base .boolean)] = true
```

```lean
theorem function_effect_join : joinedFunctions = true
```

## LetBindingProgramExamples

[LetBindingProgramExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingProgramExamples.lean)

`Benitoite.Release.Refinement.Surface.LetBindingProgramExamples`

```lean
theorem completed_program_accepted :
    CheckAccept.checkProgramAccepted (material.input proved) acceptance completed = .ok ()
```

`CheckValueBinding.bindingPredicatesEq` / `bindingSeed?` / `bindingAs?`:

[CheckValueBinding.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckValueBinding.lean)

## LetBindingCases (guard_layers)

`Benitoite.Release.Refinement.Surface.LetBindingCases`

```lean
theorem guard_layers :
    (Check.checkBlock input [] guardContext [] none .other [] (guardBody false)).toBool = true ∧
    (Check.checkBlock input [] guardContext [] none .other [] (guardBody true)).toBool = true ∧
    checkedOpen input (guardBody true) (.base .unit) guardContext = true
```

## CheckValueBinding

`Benitoite.Release.Refinement.Surface.CheckValueBinding`

```lean
def bindingPredicatesEq : List Pred → List Pred → Bool

def bindingSeed? (D : Declarations) (e : Expr) (target : Ty) : Option Ty

def bindingAs? (atoms : List Atom) (D : Declarations) (Γ : Ctx) (Φ : List Pred) (path : List Nat)
    (e : Expr) (effect : Eff) (target : Ty) (asType : Ty → Check.Guide) : Option Check.Guide
```
