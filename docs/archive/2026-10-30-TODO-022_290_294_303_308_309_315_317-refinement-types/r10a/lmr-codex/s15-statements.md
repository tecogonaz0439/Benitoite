# 段15の新規の定義・補題の完全な言明

基準 `edda68cc5`。既存の宣言の変更は0件である。各項の旧は同名の宣言なし。新は以下のLeanの署名である。証明・定義の本体はリンク先のソースにある。

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: pathTy

旧: 同名宣言なし。

新:

```lean
abbrev pathTy (ix : RangeIx) : Ty
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: method

旧: 同名宣言なし。

新:

```lean
def method : MethSig
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: owner

旧: 同名宣言なし。

新:

```lean
def owner : ClassDecl
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: body

旧: 同名宣言なし。

新:

```lean
def body : Comp
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: implementation

旧: 同名宣言なし。

新:

```lean
def implementation : ImplDecl
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: program

旧: 同名宣言なし。

新:

```lean
def program : Program
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: builtins

旧: 同名宣言なし。

新:

```lean
abbrev builtins
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: telescope

旧: 同名宣言なし。

新:

```lean
def telescope (ix : RangeIx) : Tel
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: context

旧: 同名宣言なし。

新:

```lean
def context (r : RangeExpr) : Ctx
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: call

旧: 同名宣言なし。

新:

```lean
def call (r : RangeExpr) : Comp
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: empty_atoms

旧: 同名宣言なし。

新:

```lean
private theorem empty_atoms (ρ : Nat → RangeIx) :
    mapRangeAtoms ρ (fun _ => false) = (fun _ => false)
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: method_instTel

旧: 同名宣言なし。

新:

```lean
theorem method_instTel (r : RangeExpr) : method.instTel [r] = telescope (.fixed r)
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: instantiated_tel

旧: 同名宣言なし。

新:

```lean
private theorem instantiated_tel (r : RangeExpr) :
    instantiatedTel (telescope (.fixed r)) [.base .unit] [] = telescope (.fixed r)
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: path_annotation

旧: 同名宣言なし。

新:

```lean
private theorem path_annotation (r : RangeExpr) (Γ : Ctx) : Ty.Annotation program [] Γ (pathTy (.fixed r))
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: signature

旧: 同名宣言なし。

新:

```lean
private theorem signature (r : RangeExpr) :
    SignatureInstance program [] (context r) (method.instTel [r]) [.value] [.base .unit] []
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: call_typed

旧: 同名宣言なし。

新:

```lean
theorem call_typed (r : RangeExpr) (hr : RangesFit [r] [.path]) :
    HasTypeC program builtins StoreTy.empty [] (context r) [] none (call r) (pathTy (.fixed r)) Eff.empty
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: body_instR

旧: 同名宣言なし。

新:

```lean
theorem body_instR (r : RangeExpr) : body.instR [r] =
    .app (.lam ["path"] [pathTy (.fixed r)] (.ret (.var 0))) [.var 0]
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: body_typed

旧: 同名宣言なし。

新:

```lean
theorem body_typed (r : RangeExpr) :
    TelBodyTy program builtins StoreTy.empty Qempty [] [] [] (telescope (.fixed r)) (body.instR [r])
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: method_step

旧: 同名宣言なし。

新:

```lean
theorem method_step (r : RangeExpr) :
    Step program builtins RangeProgramExamples.paths
      (.run (Closure.pure (.meth (.dict "store" [] []) "load" [] [] [.checked (.path [])] [.fixed r])) [] Store.empty)
      none
      (.run (.mk (Capture.empty.extendMany [.checked (.path [])]) ((body.instR [r]).substTy [] [])) (markPush []) Store.empty)
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: store_load_two_ranges

旧: 同名宣言なし。

新:

```lean
theorem store_load_two_ranges :
    RangesFit [RangeExpr.top] method.rkinds ∧ RangesFit [RangeExpr.secrets] method.rkinds ∧
    HasTypeC program builtins StoreTy.empty [] (context .top) [] none (call .top) (pathTy (.fixed .top)) Eff.empty ∧
    HasTypeC program builtins StoreTy.empty [] (context .secrets) [] none (call .secrets) (pathTy (.fixed .secrets)) Eff.empty ∧
    pathTy (.fixed .top) ≠ pathTy (.fixed .secrets) ∧
    body.instR [.top] ≠ body.instR [.secrets]
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: pathTy

旧: 同名宣言なし。

新:

```lean
abbrev pathTy
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: operation

旧: 同名宣言なし。

新:

```lean
def operation : OpDecl
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: resumeContext

旧: 同名宣言なし。

新:

```lean
def resumeContext (r : RangeExpr) : Ctx
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: empty_atoms

旧: 同名宣言なし。

新:

```lean
private theorem empty_atoms (ρ : Nat → RangeIx) :
    mapRangeAtoms ρ (fun _ => false) = (fun _ => false)
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: source_signature

旧: 同名宣言なし。

新:

```lean
theorem source_signature (r : RangeExpr) :
    (operation.sigR [r]).params = [.list (pathTy (.fixed r))] ∧
    (operation.sigR [r]).ret = .list (pathTy (.fixed r)) ∧
    (operation.sigR [r]).context [] (.base .unit) Eff.empty = resumeContext r
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: source_fetch_resume_same_range

旧: 同名宣言なし。

新:

```lean
theorem source_fetch_resume_same_range (r : RangeExpr) :
    (operation.sigR [r]).params = [.list (pathTy (.fixed r))] ∧
    (operation.sigR [r]).ret = .list (pathTy (.fixed r)) ∧
    HasTypeC MethodRangeExamples.program MethodRangeExamples.builtins StoreTy.empty []
      ((operation.sigR [r]).context [] (.base .unit) Eff.empty) [] none
      (.resume (.var 0) (.var 1)) (.base .unit) Eff.empty
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: nested_clause_keeps_outer_range

旧: 同名宣言なし。

新:

```lean
theorem nested_clause_keeps_outer_range :
    Surface.CheckDeclarations.checkDef Surface.CheckOperationRangeExamples.input []
      (Surface.CheckOperationRangeExamples.caller [.host] (.rvar 0)) = .ok () ∧
    Surface.CheckOperationRangeExamples.hostTy (.rvar 0) ≠
      Surface.CheckOperationRangeExamples.pathTy (.rvar 0)
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: nestedCode

旧: 同名宣言なし。

新:

```lean
def nestedCode : Comp
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: nested_code_keeps_two_binders

旧: 同名宣言なし。

新:

```lean
theorem nested_code_keeps_two_binders (r : RangeExpr) : nestedCode.instR [r] =
    .handle (.ret (.const .unit))
      [.mk (.user "fetch") 1 0
        (.handle (.ret (.const .unit))
          [.mk (.user "fetch") 1 0
            (.ret (.lam ["inner", "outer", "caller"]
              [pathTy (.rvar 0), pathTy (.rvar 1), .scoped "Scope.HostIn" .host (.fixed r)]
              (.ret (.const .unit)))) 1]) 1]
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: wrong_ranges_not_fit

旧: 同名宣言なし。

新:

```lean
theorem wrong_ranges_not_fit : ¬ RangesFit [] operation.rkinds ∧ ¬ RangesFit [.secrets] [.host]
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: method_input_sound

旧: 同名宣言なし。

新:

```lean
private theorem method_input_sound : input.Sound
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: methodContext

旧: 同名宣言なし。

新:

```lean
def methodContext : Ctx
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: methodForms

旧: 同名宣言なし。

新:

```lean
def methodForms : List (Expr × Ty)
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: method_context_support

旧: 同名宣言なし。

新:

```lean
private theorem method_context_support : CheckFormation.CtxSupport input.formation.atoms methodContext
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: method_checked_typed

旧: 同名宣言なし。

新:

```lean
private theorem method_checked_typed {e a}
    (hs : Check.ExprSupport input e) (ha : a.Support (· ∈ input.formation.atoms))
    (hc : Check.checkExpr input [] methodContext [] none .other [] e = .ok (a, Eff.empty)) :
    HasTypeQ input.D input.B input.opPrim Qempty [] [] methodContext [] none .other e a Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: method_forms_typed

旧: 同名宣言なし。

新:

```lean
theorem method_forms_typed : ∀ e a, (e,a) ∈ methodForms →
    Check.checkExpr input [] methodContext [] none .other [] e = .ok (a, Eff.empty) ∧
    HasTypeQ input.D input.B input.opPrim Qempty [] [] methodContext [] none .other e a Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: wrong_range_count_rejected

旧: 同名宣言なし。

新:

```lean
theorem wrong_range_count_rejected :
    ¬ RangeArguments [.path] [] [.path] ∧
    CheckArguments.head input.formation input.D input.B input.satDec input.admitsDec input.admitsRDec [] [] callerCtx []
      (name [] (.fixed .top)) (.method "Paths" (.base .unit) .local) = none
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: wrong_range_kind_rejected

旧: 同名宣言なし。

新:

```lean
theorem wrong_range_kind_rejected :
    ¬ RangeArguments [.host] [.rvar 0] [.path] ∧
    CheckOpenArguments.head {input.formation with rangeKinds := [.host]} input.D input.builtinSource
      input.satDec input.admitsDec input.admitsRDec [] [] callerCtx []
      (name [.rvar 0] (.rvar 0)) (.method "Paths" (.base .unit) .local) = none
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: badImplementation

旧: 同名宣言なし。

新:

```lean
def badImplementation : ImplDecl
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: implementation_head_not_scoped

旧: 同名宣言なし。

新:

```lean
theorem implementation_head_not_scoped : ¬ badImplementation.Scoped declarations
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: implementation_head_rejected

旧: 同名宣言なし。

新:

```lean
theorem implementation_head_rejected :
    OpenRangeFormationCheck.ty [] 0 badImplementation.target = false
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: implementation_body_mismatch_rejected

旧: 同名宣言なし。

新:

```lean
theorem implementation_body_mismatch_rejected :
    (checkImpl input "paths" [] {implementation with methods := (fun m =>
      if m = "id" then some (.last .unit) else none)}).toBool = false
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: method_forms_desugar

旧: 同名宣言なし。

新:

```lean
theorem method_forms_desugar :
    desugarExpr input.opPrim .other closedName =
      .ret (.lam ["path"] [pathTy (.fixed .top)] (.meth (.var 1) "id" [] [] [.var 0] [.fixed .top])) ∧
    desugarExpr input.opPrim .other
      (.partialCall closedName ["path"] (.hole none 0 (pathTy (.fixed .top)) .nil) (pathTy (.fixed .top)) Eff.empty) =
      .ret (.lam ["path"] [pathTy (.fixed .top)] (.meth (.var 1) "id" [] [] [.var 0] [.fixed .top])) ∧
    desugarExpr input.opPrim .other (.pipe (.local 1) closedName) =
      .letIn (.ret (.var 1)) (.meth (.var 1) "id" [] [] [.var 0] [.fixed .top])
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: input

旧: 同名宣言なし。

新:

```lean
abbrev input
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: declarations

旧: 同名宣言なし。

新:

```lean
abbrev declarations
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: operation

旧: 同名宣言なし。

新:

```lean
abbrev operation
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: builtins

旧: 同名宣言なし。

新:

```lean
abbrev builtins
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: operation_input_sound

旧: 同名宣言なし。

新:

```lean
private theorem operation_input_sound : input.Sound
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: path

旧: 同名宣言なし。

新:

```lean
def path : Ty
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: sourceEff

旧: 同名宣言なし。

新:

```lean
def sourceEff : Eff
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: opName

旧: 同名宣言なし。

新:

```lean
def opName : Expr
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: opContext

旧: 同名宣言なし。

新:

```lean
def opContext : Ctx
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: operationForms

旧: 同名宣言なし。

新:

```lean
def operationForms : List (Expr × Ty × Eff)
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: source_support

旧: 同名宣言なし。

新:

```lean
private theorem source_support : sourceEff.Support (· ∈ input.formation.atoms)
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: operation_checked_typed

旧: 同名宣言なし。

新:

```lean
private theorem operation_checked_typed {e a ε}
    (hs : Check.ExprSupport input e) (ha : a.Support (· ∈ input.formation.atoms))
    (he : ε.Support (· ∈ input.formation.atoms))
    (hc : Check.checkExpr input [] opContext [] none .other [] e = .ok (a, ε)) :
    HasTypeQ input.D input.B input.opPrim Qempty [] [] opContext [] none .other e a ε
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: operation_forms_typed

旧: 同名宣言なし。

新:

```lean
theorem operation_forms_typed : ∀ e a ε, (e,a,ε) ∈ operationForms →
    Check.checkExpr input [] opContext [] none .other [] e = .ok (a, ε) ∧
    HasTypeQ input.D input.B input.opPrim Qempty [] [] opContext [] none .other e a ε
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: operation_forms_desugar

旧: 同名宣言なし。

新:

```lean
theorem operation_forms_desugar :
    desugarExpr input.opPrim .other opName = .ret (.op "fetch" [] [.fixed .top]) ∧
    desugarExpr input.opPrim .other (.partialCall opName ["path"] (.hole none 0 path .nil) path sourceEff) =
      .ret (.lam ["path"] [path] (.app (.op "fetch" [] [.fixed .top]) [.var 0])) ∧
    desugarExpr input.opPrim .other (.pipe (.local 0) opName) =
      .letIn (.ret (.var 0)) (.app (.op "fetch" [] [.fixed .top]) [.var 0])
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: resume_range_checked

旧: 同名宣言なし。

新:

```lean
theorem resume_range_checked :
    (Check.checkExpr input []
      [some (.cont (CheckOperationRangeExamples.pathTy (.fixed .secrets)) (.base .unit) Eff.empty),
        some (CheckOperationRangeExamples.pathTy (.fixed .secrets))] [] none .other []
      (.resume 0 (.local 1))).toBool = true ∧
    (Check.checkExpr input []
      [some (.cont (CheckOperationRangeExamples.pathTy (.fixed .secrets)) (.base .unit) Eff.empty),
        some (CheckOperationRangeExamples.pathTy (.fixed .top))] [] none .other []
      (.resume 0 (.local 1))).toBool = false
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: input

旧: 同名宣言なし。

新:

```lean
abbrev input
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: operation

旧: 同名宣言なし。

新:

```lean
def operation : OpDecl
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: nestedInput

旧: 同名宣言なし。

新:

```lean
def nestedInput : Check.Input
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: caller

旧: 同名宣言なし。

新:

```lean
def caller : Def
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: nested_lists_checked

旧: 同名宣言なし。

新:

```lean
theorem nested_lists_checked : checkDef nestedInput [] caller = .ok ()
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: wrongOuter

旧: 同名宣言なし。

新:

```lean
def wrongOuter : Clauses
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: wrong_resume_rejected

旧: 同名宣言なし。

新:

```lean
theorem wrong_resume_rejected :
    (checkDef nestedInput [] {caller with body := .last (.handleE
      (.discard (callFetch (.fixed .top) 0) (.last (.local 1))) wrongOuter)}).toBool = false
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: outer_dictionary_typed

旧: 同名宣言なし。

新:

```lean
theorem outer_dictionary_typed :
    OpenSurface.DictEv.HasType declarations builtins [.path] []
      [some (.dict "Paths" (pathTy (.rvar 0)))] (.local 0) (.dict "Paths" (pathTy (.rvar 0)))
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: outer_dictionary_checked

旧: 同名宣言なし。

新:

```lean
theorem outer_dictionary_checked :
    checkDef input [] {CheckMethodRangeExamples.caller with
      params := [.dict "Paths" (pathTy (.rvar 1))]} = .ok ()
```
