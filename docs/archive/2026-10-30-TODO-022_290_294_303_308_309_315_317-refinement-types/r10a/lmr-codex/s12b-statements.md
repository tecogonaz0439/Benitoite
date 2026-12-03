# 段12bの定義と補題の旧・新

基準 `1b2fd636c`。新規宣言には旧の同名宣言は無い。

## formal/Benitoite/Release/Refinement/CloseApplication.lean: ClosureTy.meth_view_ranges_nil

旧:

```lean
theorem ClosureTy.meth_view_ranges_nil {P B Ψ R q a e v name ss es ws rs} (hP : P.WellFormed)
    (hq : ClosureTy P B Ψ [] R q a e) (hv : q.view = .meth v name ss es ws rs) : rs = []
```

新:

```lean
theorem ClosureTy.meth_view_ranges_nil {P B Ψ R q a e v name ss es ws rs} (hk : ∀ cl cd, P.classes cl = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = [])
    (hq : ClosureTy P B Ψ [] R q a e) (hv : q.view = .meth v name ss es ws rs) : rs = []
```

## formal/Benitoite/Release/Refinement/ProgramWellFormed.lean: Program.WellFormed.op_no_ranges

旧:

```lean
theorem Program.WellFormed.op_no_ranges {P : Program} (hP : P.WellFormed) {o : OpName} {od : OpDecl}
    {r : RangeExpr} {rs : List RangeExpr} (hl : P.ops o = some od) (hf : RangesFit (r :: rs) od.rkinds) : False
```

新:

```lean
theorem Program.WellFormed.op_no_ranges {P : Program} (hP : P.WellFormed) {o : OpName} {od : OpDecl}
    {r : RangeExpr} {rs : List RangeExpr} (hl : P.ops o = some od) (hk : od.rkinds = []) (hf : RangesFit (r :: rs) od.rkinds) : False
```

## formal/Benitoite/Release/Refinement/ProgramWellFormed.lean: Program.WellFormed.meth_no_ranges

旧:

```lean
theorem Program.WellFormed.meth_no_ranges {P : Program} (hP : P.WellFormed) {cl : ClassName} {cd : ClassDecl}
    {m : MethName} {ms : MethSig} {r : RangeExpr} {rs : List RangeExpr}
    (hc : P.classes cl = some cd) (hm : cd.methods m = some ms) (hf : RangesFit (r :: rs) ms.rkinds) : False
```

新:

```lean
theorem Program.WellFormed.meth_no_ranges {P : Program} (hP : P.WellFormed) {cl : ClassName} {cd : ClassDecl}
    {m : MethName} {ms : MethSig} {r : RangeExpr} {rs : List RangeExpr}
    (hc : P.classes cl = some cd) (hm : cd.methods m = some ms) (hk : ms.rkinds = []) (hf : RangesFit (r :: rs) ms.rkinds) : False
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: unitTy

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
abbrev unitTy : Ty
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: method

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def method : MethSig
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: owner

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def owner : ClassDecl
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: implementation

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def implementation : ImplDecl
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: operation

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def operation : OpDecl
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: program

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def program : Program
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: nonempty_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem nonempty_ranges : operation.rkinds ≠ [] ∧ method.rkinds ≠ []
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: builtins

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
abbrev builtins : Builtins
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: external_wf

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem external_wf : program.ExternalWF
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: unit_annotation

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem unit_annotation {C Γ} : Ty.Annotation program C Γ unitTy
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: empty_atoms

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem empty_atoms (ρ : Nat → RangeIx) :
    mapRangeAtoms ρ (fun _ => false) = (fun _ => false)
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: range_done

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem range_done (rs : List RangeExpr) :
    rangeTel rs (.done unitTy Eff.empty) = .done unitTy Eff.empty
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: wellFormed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem wellFormed : program.WellFormed
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: wellTyped

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem wellTyped : program.WellTyped builtins
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: effectsOk

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem effectsOk : program.EffectsOk builtins
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: core

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem core : builtins.CoreAssumptions program
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: source

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def source : Comp
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: closure

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def closure : Closure
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: source_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem source_typed : HasTypeC program builtins StoreTy.empty [] [] [] none source unitTy Eff.empty
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: paths

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def paths : PathEnv
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: prepared

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem prepared : InitialPrepared program builtins paths (.run closure [] Store.empty)
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: start

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem start : StartCondition program builtins paths closure
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: closure_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem closure_typed : ClosureTy program builtins StoreTy.empty [] none closure unitTy Eff.empty
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: initial

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem initial : StateTyE program builtins paths Eff.empty (.run closure [] Store.empty)
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: method_step

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem method_step : ∃ s', Step program builtins paths (.run closure [] Store.empty) none s'
```

## formal/Benitoite/Release/Refinement/RangeProgramExamples.lean: guarantees

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem guarantees :
    StateTy program builtins paths (.run closure [] Store.empty) ∧
    ((.run closure [] Store.empty : State).Final ∨ ∃ l s', Step program builtins paths (.run closure [] Store.empty) l s') ∧
    ∃ s', Step program builtins paths (.run closure [] Store.empty) none s' ∧ StateTy program builtins paths s'
```

## formal/Benitoite/Release/Refinement/TypeSubstCallSites.lean: HasTypeVQ.op_empty_kinds

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem HasTypeVQ.op_empty_kinds {P B Ψ Q C Γ Φ v a o ts od}
    (h : HasTypeVQ P B Ψ Q C Γ Φ v a) (hv : v = .op o ts)
    (hd : P.ops o = some od) : od.rkinds = []
```

## formal/Benitoite/Release/Refinement/TypeSubstCallSites.lean: HasTypeClausesQ.findClause_body_of_wellFormed

旧:

```lean
theorem HasTypeClausesQ.findClause_body_of_wellFormed {P B Ψ Q Γ Φ Rs eb cs t ecs o c}
    (hp : P.WellFormed) (hcs : HasTypeClausesQ P B Ψ Q [] Γ Φ Rs eb cs t ecs [])
    (hc : findClause cs o = some c) :
    ∃ (sg : OpSig) (n k : Nat) (body : Comp), c = .mk o n k body ∧ ClauseSig P B eb o sg ∧
      HasTypeCQ P B (hideBuilders Ψ) Q sg.tparams (sg.context Γ t ecs)
        (liftMany (sg.params.length+1) Φ)
        (Rs.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0)) body
        ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
        ((shiftRowsTypes sg.tparams.length 0 ecs).shiftV (sg.params.length+1) 0) []
```

新:

```lean
theorem HasTypeClausesQ.findClause_body_of_wellFormed {P B Ψ Q Γ Φ Rs eb cs t ecs o c}
    (_hp : P.WellFormed) (hkinds : ∀ name od, o = .user name → P.ops name = some od → od.rkinds = [])
    (hcs : HasTypeClausesQ P B Ψ Q [] Γ Φ Rs eb cs t ecs [])
    (hc : findClause cs o = some c) :
    ∃ (sg : OpSig) (n k : Nat) (body : Comp), c = .mk o n k body ∧ ClauseSig P B eb o sg ∧
      HasTypeCQ P B (hideBuilders Ψ) Q sg.tparams (sg.context Γ t ecs)
        (liftMany (sg.params.length+1) Φ)
        (Rs.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0)) body
        ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
        ((shiftRowsTypes sg.tparams.length 0 ecs).shiftV (sg.params.length+1) 0) []
```
