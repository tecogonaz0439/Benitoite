# 段17の追加宣言の言明

基準 `8b187486f`。旧は全て同名宣言なし。既存宣言はバイト単位で不変である。

## Execution.resultTy

```lean
abbrev resultTy : Ty
```

## Execution.builtins

```lean
abbrev builtins : Builtins
```

## Execution.paths

```lean
abbrev paths : PathEnv
```

## Execution.program

```lean
def program : Program
```

## Execution.external_wf

```lean
private theorem external_wf : program.ExternalWF
```

## Execution.wellFormed

```lean
theorem wellFormed : program.WellFormed
```

## Execution.wellTyped

```lean
theorem wellTyped : program.WellTyped builtins
```

## Execution.effectsOk

```lean
theorem effectsOk : program.EffectsOk builtins
```

## Execution.core

```lean
theorem core : builtins.CoreAssumptions program
```

## Execution.clause

```lean
def clause : Clause
```

## Execution.call

```lean
def call : Comp
```

## Execution.source

```lean
def source : Comp
```

## Execution.closure

```lean
def closure : Closure
```

## Execution.result_annotation

```lean
private theorem result_annotation {C Γ} : Ty.Annotation program C Γ resultTy
```

## Execution.tel_eq

```lean
private theorem tel_eq : operation.instTel [.top] =
    .param "paths" resultTy (.done resultTy (Eff.single "Source"))
```

## Execution.instantiated_eq

```lean
private theorem instantiated_eq : instantiatedTel (operation.instTel [.top]) [] [] =
    .param "paths" resultTy (.done resultTy (Eff.single "Source"))
```

## Execution.signature_instance

```lean
private theorem signature_instance :
    SignatureInstance program [] [] (operation.instTel [.top]) [] [] []
```

## Execution.call_typed

```lean
theorem call_typed : HasTypeC program builtins StoreTy.empty [] [] [] none
    call resultTy (Eff.single "Source")
```

## Execution.fit_singleton

```lean
private theorem fit_singleton {us : List RangeExpr} (h : RangesFit us operation.rkinds) :
    ∃ r, us = [r]
```

## Execution.source_typed

```lean
theorem source_typed : HasTypeC program builtins StoreTy.empty [] [] [] none
    source resultTy Eff.empty
```

## Execution.prepared

```lean
theorem prepared : InitialPrepared program builtins paths (.run closure [] Store.empty)
```

## Execution.start

```lean
theorem start : StartCondition program builtins paths closure
```

## Execution.closure_typed

```lean
theorem closure_typed : ClosureTy program builtins StoreTy.empty [] none closure resultTy Eff.empty
```

## Execution.initial

```lean
theorem initial : StateTyE program builtins paths Eff.empty (.run closure [] Store.empty)
```

## Execution.calling

```lean
def calling : State
```

## Execution.capturedStore

```lean
def capturedStore : Store
```

## Execution.captured

```lean
def captured : State
```

## Execution.resumed

```lean
def resumed : State
```

## Execution.handle_step

```lean
theorem handle_step : Step program builtins paths (.run closure [] Store.empty) none calling
```

## Execution.operation_step

```lean
theorem operation_step : Step program builtins paths calling none captured
```

## Execution.captured_view

```lean
theorem captured_view :
    (Closure.mk (Capture.empty.extendMany [.list [], .loc 0])
      ((clause.body.instR [.top]).substTy [] [])).view =
      .resume (.loc 0) (.list [])
```

## Execution.resume_step

```lean
theorem resume_step : Step program builtins paths captured none resumed
```

## Execution.guarantees

```lean
theorem guarantees :
    StateTy program builtins paths (.run closure [] Store.empty) ∧
    ((.run closure [] Store.empty : State).Final ∨
      ∃ l s', Step program builtins paths (.run closure [] Store.empty) l s') ∧
    Steps program builtins paths (.run closure [] Store.empty) [] resumed ∧
    StateTy program builtins paths captured ∧ StateTy program builtins paths resumed
```
