# 段15の新しい定義と証拠の供給

既存の定義・言明は変更していない。新規の定義の旧は同名宣言なしであり、新は下記のソースと同じ定義である。新規の定理の完全な署名は[s15-statements.md](s15-statements.md)、受理・拒否ごとの供給源は[s15-handoff.md](s15-handoff.md)にある。

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: pathTy

旧: 同名宣言なし。

新:

```lean
abbrev pathTy (ix : RangeIx) : Ty := .scoped "Scope.PathIn" .path ix
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: method

旧: 同名宣言なし。

新:

```lean
def method : MethSig := ⟨[], 0, ["path"], [pathTy (.rvar 0)], pathTy (.rvar 0), Eff.empty, [.path]⟩
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: owner

旧: 同名宣言なし。

新:

```lean
def owner : ClassDecl := ⟨.value, [], fun m => if m = "load" then some method else none⟩
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: body

旧: 同名宣言なし。

新:

```lean
def body : Comp := .app (.lam ["path"] [pathTy (.rvar 0)] (.ret (.var 0))) [.var 0]
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: implementation

旧: 同名宣言なし。

新:

```lean
def implementation : ImplDecl where
  tparams := []
  dictParams := []
  cls := "Store"
  target := .base .unit
  supers := fun _ => none
  methods := fun m => if m = "load" then some body else none
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: program

旧: 同名宣言なし。

新:

```lean
def program : Program where
  defs := fun _ => none
  cons := fun _ => none
  ops := fun _ => none
  effects := fun _ => none
  classes := fun c => if c = "Store" then some owner else none
  impls := fun i => if i = "store" then some implementation else none
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: builtins

旧: 同名宣言なし。

新:

```lean
abbrev builtins := RangeProgramExamples.builtins
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: telescope

旧: 同名宣言なし。

新:

```lean
def telescope (ix : RangeIx) : Tel := .param "path" (pathTy ix) (.done (pathTy ix) Eff.empty)
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: context

旧: 同名宣言なし。

新:

```lean
def context (r : RangeExpr) : Ctx := [some (.dict "Store" (.base .unit)), some (pathTy (.fixed r))]
```

## formal/Benitoite/Release/Refinement/MethodRangeExamples.lean: call

旧: 同名宣言なし。

新:

```lean
def call (r : RangeExpr) : Comp := .meth (.var 0) "load" [] [] [.var 1] [.fixed r]
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: pathTy

旧: 同名宣言なし。

新:

```lean
abbrev pathTy := MethodRangeExamples.pathTy
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: operation

旧: 同名宣言なし。

新:

```lean
def operation : OpDecl where
  eff := "Source"
  tparams := []
  names := ["paths"]
  params := [.list (pathTy (.rvar 0))]
  ret := .list (pathTy (.rvar 0))
  rkinds := [.path]
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: resumeContext

旧: 同名宣言なし。

新:

```lean
def resumeContext (r : RangeExpr) : Ctx :=
  [some (.cont (.list (pathTy (.fixed r))) (.base .unit) Eff.empty),
    some (.list (pathTy (.fixed r)))]
```

## formal/Benitoite/Release/Refinement/OperationRangeExamples.lean: nestedCode

旧: 同名宣言なし。

新:

```lean
def nestedCode : Comp := .handle (.ret (.const .unit))
  [.mk (.user "fetch") 1 0
    (.handle (.ret (.const .unit))
      [.mk (.user "fetch") 1 0
        (.ret (.lam ["inner", "outer", "caller"]
          [pathTy (.rvar 0), pathTy (.rvar 1), .scoped "Scope.HostIn" .host (.rvar 2)]
          (.ret (.const .unit)))) 1]) 1]
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: methodContext

旧: 同名宣言なし。

新:

```lean
def methodContext : Ctx := callerCtx ++ [some (pathTy (.fixed .top))]
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: methodForms

旧: 同名宣言なし。

新:

```lean
def methodForms : List (Expr × Ty) :=
  [(closedName, .fn ["path"] [pathTy (.fixed .top)] (pathTy (.fixed .top)) Eff.empty),
   (.call closedName [some "path"] [0] (.cons (.local 1) .nil), pathTy (.fixed .top)),
   (.partialCall closedName ["path"] (.hole none 0 (pathTy (.fixed .top)) .nil)
     (pathTy (.fixed .top)) Eff.empty, .fn ["path"] [pathTy (.fixed .top)] (pathTy (.fixed .top)) Eff.empty),
   (.pipe (.local 1) closedName, pathTy (.fixed .top))]
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: badImplementation

旧: 同名宣言なし。

新:

```lean
def badImplementation : ImplDecl := {implementation with target := pathTy (.rvar 0)}
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: input

旧: 同名宣言なし。

新:

```lean
abbrev input := CheckOperationRangeExamples.input
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: declarations

旧: 同名宣言なし。

新:

```lean
abbrev declarations := CheckOperationRangeExamples.declarations
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: operation

旧: 同名宣言なし。

新:

```lean
abbrev operation := CheckOperationRangeExamples.operation
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: builtins

旧: 同名宣言なし。

新:

```lean
abbrev builtins := CheckOperationRangeExamples.builtins
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: path

旧: 同名宣言なし。

新:

```lean
def path : Ty := CheckOperationRangeExamples.pathTy (.fixed .top)
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: sourceEff

旧: 同名宣言なし。

新:

```lean
def sourceEff : Eff := .mk (fun a => decide (a = .name "Source" (.fixed .top))) []
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: opName

旧: 同名宣言なし。

新:

```lean
def opName : Expr := .opName "fetch" [] [.fixed .top]
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: opContext

旧: 同名宣言なし。

新:

```lean
def opContext : Ctx := [some path]
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: operationForms

旧: 同名宣言なし。

新:

```lean
def operationForms : List (Expr × Ty × Eff) :=
  [(opName, .dependentFn (.param "path" path (.done path sourceEff)), Eff.empty),
   (.partialCall opName ["path"] (.hole none 0 path .nil) path sourceEff,
     .fn ["path"] [path] path sourceEff, Eff.empty),
   (.pipe (.local 0) opName, path, sourceEff)]
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: input

旧: 同名宣言なし。

新:

```lean
abbrev input := CheckOperationRangeExamples.input
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: operation

旧: 同名宣言なし。

新:

```lean
def operation : OpDecl := {CheckOperationRangeExamples.operation with
  params := [.list (CheckOperationRangeExamples.pathTy (.rvar 0))]
  ret := .list (CheckOperationRangeExamples.pathTy (.rvar 0))}
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: nestedInput

旧: 同名宣言なし。

新:

```lean
def nestedInput : Check.Input := {input with D := {input.D with
  ops := fun o => if o = "fetch" then some operation else none}}
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: caller

旧: 同名宣言なし。

新:

```lean
def caller : Def := {CheckOperationRangeExamples.caller [.host] (.rvar 0) with
  params := [hostTy (.rvar 0), .list (CheckOperationRangeExamples.pathTy (.fixed .top))]}
```

## formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean: wrongOuter

旧: 同名宣言なし。

新:

```lean
def wrongOuter : Clauses := .cons (.user "fetch") 1 0
  (.discard (.local 3) (.last (.handleE
    (.discard (callFetch (.rvar 0) 1) (.last (.resume 0 (.local 3)))) innerClause))) .nil 0 1
```
