# 段03の言明の差

基準: `0c55a9d0f`。省略記法を使わず、変更した既存の全定理の署名を記す。結論は全件で同じである。

## AtStateInputs.lean: AtCallAdmissible.closed_input

旧:

```lean
theorem AtCallAdmissible.closed_input {P B Ψ R Γ Φ cap kind name shape bases pattern input index}
    (h : AtCallAdmissible P B Ψ Qempty [] Γ Φ kind name shape bases pattern input index)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) :
    ∃ inputTy,
      (inputTy = .base .string ∧ B.valContent name = none ∨
        B.valContent name = some inputTy ∧ inputTy.WF 0 0 0 ∧ inputTy.RowsIn (· < 0)) ∧
      HasTypeV P B Ψ [] [] [] (closeVal cap input) inputTy.norm
```

新:

```lean
theorem AtCallAdmissible.closed_input {P B Ψ R Γ Φ cap kind name shape bases pattern input index}
    (h : AtCallAdmissible P B Ψ Qempty [] Γ Φ kind name shape bases pattern input index)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed) :
    ∃ inputTy,
      (inputTy = .base .string ∧ B.valContent name = none ∨
        B.valContent name = some inputTy ∧ inputTy.WF 0 0 0 ∧ inputTy.RowsIn (· < 0)) ∧
      HasTypeV P B Ψ [] [] [] (closeVal cap input) inputTy.norm
```

## BuilderStateLeaves.lean: close_builder_operation

旧:

```lean
private theorem close_builder_operation {P B Ψ Q C Γ Φ Rs m a e L cap R kind op ref args ρ}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hl : CaptureLocals Ψ cap.env L ρ)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .builderOp kind op ref args) :
    HasTypeCQ P B Ψ Qempty [] [] [] R
      (.builderOp (substKind cap.env kind) op (ref.subst ρ) (closeVals cap args))
      (cap.closeTy a) (cap.closeEff e) []
```

新:

```lean
private theorem close_builder_operation {P B Ψ Q C Γ Φ Rs m a e L cap R kind op ref args ρ}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed) (hl : CaptureLocals Ψ cap.env L ρ)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .builderOp kind op ref args) :
    HasTypeCQ P B Ψ Qempty [] [] [] R
      (.builderOp (substKind cap.env kind) op (ref.subst ρ) (closeVals cap args))
      (cap.closeTy a) (cap.closeEff e) []
```

## BuilderStateLeaves.lean: builder_view_operation

旧:

```lean
theorem builder_view_operation {P B Ψ R q a e kind op ref args}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hv : q.view = .builderOp kind op ref args) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.builderOp kind op ref args) a e []
```

新:

```lean
theorem builder_view_operation {P B Ψ R q a e kind op ref args}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : q.view = .builderOp kind op ref args) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.builderOp kind op ref args) a e []
```

## CloseApplication.lean: HasTypeTelArgsQ.close_typed

旧:

```lean
theorem HasTypeTelArgsQ.close_typed {P B Ψ R Γ Φ cap vs t a e}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap)
    (ht : Ty.Annotation P [] Γ (.dependentFn t))
    (hv : HasTypeTelArgsQ P B Ψ Qempty [] Γ Φ vs t a e) :
    HasTypeTelArgsQ P B Ψ Qempty [] [] [] (closeVals cap vs) (cap.closeTel t)
      (cap.closeTy a) (cap.closeEff e)
```

新:

```lean
theorem HasTypeTelArgsQ.close_typed {P B Ψ R Γ Φ cap vs t a e}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
    (ht : Ty.Annotation P [] Γ (.dependentFn t))
    (hv : HasTypeTelArgsQ P B Ψ Qempty [] Γ Φ vs t a e) :
    HasTypeTelArgsQ P B Ψ Qempty [] [] [] (closeVals cap vs) (cap.closeTel t)
      (cap.closeTy a) (cap.closeEff e)
```

## CloseApplication.lean: HasTypeCQ.close_app_aux

旧:

```lean
theorem HasTypeCQ.close_app_aux {P B Ψ Q C Γ Φ Rs m a e L cap R f vs}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .app f vs) (Rt : Option Ty) :
    HasTypeCQ P B Ψ Qempty [] [] [] Rt (.app (closeVal cap f) (closeVals cap vs))
      (cap.closeTy a) (cap.closeEff e) []
```

新:

```lean
theorem HasTypeCQ.close_app_aux {P B Ψ Q C Γ Φ Rs m a e L cap R f vs}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .app f vs) (Rt : Option Ty) :
    HasTypeCQ P B Ψ Qempty [] [] [] Rt (.app (closeVal cap f) (closeVals cap vs))
      (cap.closeTy a) (cap.closeEff e) []
```

## CloseApplication.lean: ClosureTy.app_view_typed

旧:

```lean
theorem ClosureTy.app_view_typed {P B Ψ R q a e f vs}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hv : q.view = .app f vs) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.app f vs) a e []
```

新:

```lean
theorem ClosureTy.app_view_typed {P B Ψ R q a e f vs}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : q.view = .app f vs) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.app f vs) a e []
```

## CloseApplication.lean: ClosureTy.ret_view_typed

旧:

```lean
theorem ClosureTy.ret_view_typed {P B Ψ R q a e v}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hv : q.view = .ret v) :
    HasTypeVQ P B Ψ Qempty [] [] [] v a
```

新:

```lean
theorem ClosureTy.ret_view_typed {P B Ψ R q a e v}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : q.view = .ret v) :
    HasTypeVQ P B Ψ Qempty [] [] [] v a
```

## CloseApplication.lean: HasTypeCQ.close_method_aux

旧:

```lean
theorem HasTypeCQ.close_method_aux {P B Ψ Q C Γ Φ Rs m a e L cap R v name ss es ws}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .meth v name ss es ws) (Rt : Option Ty) :
    HasTypeCQ P B Ψ Qempty [] [] [] Rt
      (.meth (closeVal cap v) name (ss.map cap.closeTy) (es.map cap.closeEff) (closeVals cap ws))
      (cap.closeTy a) (cap.closeEff e) []
```

新:

```lean
theorem HasTypeCQ.close_method_aux {P B Ψ Q C Γ Φ Rs m a e L cap R v name ss es ws}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .meth v name ss es ws) (Rt : Option Ty) :
    HasTypeCQ P B Ψ Qempty [] [] [] Rt
      (.meth (closeVal cap v) name (ss.map cap.closeTy) (es.map cap.closeEff) (closeVals cap ws))
      (cap.closeTy a) (cap.closeEff e) []
```

## CloseApplication.lean: ClosureTy.method_view_typed

旧:

```lean
theorem ClosureTy.method_view_typed {P B Ψ R q a e v name ss es ws}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hv : q.view = .meth v name ss es ws) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.meth v name ss es ws) a e []
```

新:

```lean
theorem ClosureTy.method_view_typed {P B Ψ R q a e v name ss es ws}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : q.view = .meth v name ss es ws) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.meth v name ss es ws) a e []
```

## CloseTyping.lean: close_value_aux

旧:

```lean
theorem close_value_aux
      {P : Program} {B : Builtins} {Ψ : StoreTy} {R : Option Ty}
      {Q : NoFailCtx} {C : TypeCtx} {Γ : Ctx} {Φ : List Pred} {cap : Capture} {v : Val} {a : Ty}
      (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
      (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
      (hc : CaptureOk P B Ψ R Γ Φ cap)
      (hv : HasTypeVQ P B Ψ Q C Γ Φ v a) (hQ : Q = Qempty) (hC : C = []) :
      HasTypeVQ P B Ψ Qempty [] [] [] (closeVal cap v) (cap.closeTy a)
```

新:

```lean
theorem close_value_aux
      {P : Program} {B : Builtins} {Ψ : StoreTy} {R : Option Ty}
      {Q : NoFailCtx} {C : TypeCtx} {Γ : Ctx} {Φ : List Pred} {cap : Capture} {v : Val} {a : Ty}
      (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
      (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
      (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
      (hv : HasTypeVQ P B Ψ Q C Γ Φ v a) (hQ : Q = Qempty) (hC : C = []) :
      HasTypeVQ P B Ψ Qempty [] [] [] (closeVal cap v) (cap.closeTy a)
```

## CloseTyping.lean: close_values_aux

旧:

```lean
theorem close_values_aux
      {P : Program} {B : Builtins} {Ψ : StoreTy} {R : Option Ty}
      {Q : NoFailCtx} {C : TypeCtx} {Γ : Ctx} {Φ : List Pred} {cap : Capture} {vs : List Val} {as : List Ty}
      (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
      (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
      (hc : CaptureOk P B Ψ R Γ Φ cap)
      (hv : HasTypeVsQ P B Ψ Q C Γ Φ vs as) (hQ : Q = Qempty) (hC : C = []) :
      HasTypeVsQ P B Ψ Qempty [] [] [] (closeVals cap vs) (as.map cap.closeTy)
```

新:

```lean
theorem close_values_aux
      {P : Program} {B : Builtins} {Ψ : StoreTy} {R : Option Ty}
      {Q : NoFailCtx} {C : TypeCtx} {Γ : Ctx} {Φ : List Pred} {cap : Capture} {vs : List Val} {as : List Ty}
      (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
      (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
      (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
      (hv : HasTypeVsQ P B Ψ Q C Γ Φ vs as) (hQ : Q = Qempty) (hC : C = []) :
      HasTypeVsQ P B Ψ Qempty [] [] [] (closeVals cap vs) (as.map cap.closeTy)
```

## CloseTyping.lean: close_each_aux

旧:

```lean
theorem close_each_aux
      {P : Program} {B : Builtins} {Ψ : StoreTy} {R : Option Ty}
      {Q : NoFailCtx} {C : TypeCtx} {Γ : Ctx} {Φ : List Pred} {cap : Capture} {vs : List Val} {a : Ty}
      (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
      (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
      (hc : CaptureOk P B Ψ R Γ Φ cap)
      (hv : HasTypeEachQ P B Ψ Q C Γ Φ vs a) (hQ : Q = Qempty) (hC : C = []) :
      HasTypeEachQ P B Ψ Qempty [] [] [] (closeVals cap vs) (cap.closeTy a)
```

新:

```lean
theorem close_each_aux
      {P : Program} {B : Builtins} {Ψ : StoreTy} {R : Option Ty}
      {Q : NoFailCtx} {C : TypeCtx} {Γ : Ctx} {Φ : List Pred} {cap : Capture} {vs : List Val} {a : Ty}
      (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
      (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
      (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
      (hv : HasTypeEachQ P B Ψ Q C Γ Φ vs a) (hQ : Q = Qempty) (hC : C = []) :
      HasTypeEachQ P B Ψ Qempty [] [] [] (closeVals cap vs) (cap.closeTy a)
```

## CloseTyping.lean: close_value_typed

旧:

```lean
theorem close_value_typed
      {P : Program} {B : Builtins} {Ψ : StoreTy} {R : Option Ty}
      {Γ : Ctx} {Φ : List Pred} {cap : Capture} {v : Val} {a : Ty}
      (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
      (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
      (hc : CaptureOk P B Ψ R Γ Φ cap)
      (hv : HasTypeVQ P B Ψ Qempty [] Γ Φ v a) :
      HasTypeVQ P B Ψ Qempty [] [] [] (closeVal cap v) (cap.closeTy a)
```

新:

```lean
theorem close_value_typed
      {P : Program} {B : Builtins} {Ψ : StoreTy} {R : Option Ty}
      {Γ : Ctx} {Φ : List Pred} {cap : Capture} {v : Val} {a : Ty}
      (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
      (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
      (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
      (hv : HasTypeVQ P B Ψ Qempty [] Γ Φ v a) :
      HasTypeVQ P B Ψ Qempty [] [] [] (closeVal cap v) (cap.closeTy a)
```

## CloseTyping.lean: close_values_typed

旧:

```lean
theorem close_values_typed
      {P : Program} {B : Builtins} {Ψ : StoreTy} {R : Option Ty}
      {Γ : Ctx} {Φ : List Pred} {cap : Capture} {vs : List Val} {as : List Ty}
      (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
      (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
      (hc : CaptureOk P B Ψ R Γ Φ cap)
      (hv : HasTypeVsQ P B Ψ Qempty [] Γ Φ vs as) :
      HasTypeVsQ P B Ψ Qempty [] [] [] (closeVals cap vs) (as.map cap.closeTy)
```

新:

```lean
theorem close_values_typed
      {P : Program} {B : Builtins} {Ψ : StoreTy} {R : Option Ty}
      {Γ : Ctx} {Φ : List Pred} {cap : Capture} {vs : List Val} {as : List Ty}
      (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
      (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
      (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
      (hv : HasTypeVsQ P B Ψ Qempty [] Γ Φ vs as) :
      HasTypeVsQ P B Ψ Qempty [] [] [] (closeVals cap vs) (as.map cap.closeTy)
```

## CloseTyping.lean: close_each_typed

旧:

```lean
theorem close_each_typed
      {P : Program} {B : Builtins} {Ψ : StoreTy} {R : Option Ty}
      {Γ : Ctx} {Φ : List Pred} {cap : Capture} {vs : List Val} {a : Ty}
      (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
      (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
      (hc : CaptureOk P B Ψ R Γ Φ cap)
      (hv : HasTypeEachQ P B Ψ Qempty [] Γ Φ vs a) :
      HasTypeEachQ P B Ψ Qempty [] [] [] (closeVals cap vs) (cap.closeTy a)
```

新:

```lean
theorem close_each_typed
      {P : Program} {B : Builtins} {Ψ : StoreTy} {R : Option Ty}
      {Γ : Ctx} {Φ : List Pred} {cap : Capture} {vs : List Val} {a : Ty}
      (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
      (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
      (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
      (hv : HasTypeEachQ P B Ψ Qempty [] Γ Φ vs a) :
      HasTypeEachQ P B Ψ Qempty [] [] [] (closeVals cap vs) (cap.closeTy a)
```

## ClosureViewTyping.lean: ClosureTy.view_typed

旧:

```lean
theorem ClosureTy.view_typed {P B Ψ R q a e}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) : ClosureViewTy P B Ψ R q a e
```

新:

```lean
theorem ClosureTy.view_typed {P B Ψ R q a e}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) : ClosureViewTy P B Ψ R q a e
```

## ClosureViewTyping.lean: ClosureTy.view_read_typed

旧:

```lean
theorem ClosureTy.view_read_typed {P B Ψ R q a e v}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hv : v ∈ q.view.readValues) :
    ∃ t, HasTypeVQ P B Ψ Qempty [] [] [] v t
```

新:

```lean
theorem ClosureTy.view_read_typed {P B Ψ R q a e v}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : v ∈ q.view.readValues) :
    ∃ t, HasTypeVQ P B Ψ Qempty [] [] [] v t
```

## CoverageRefinement.lean: CaptureOk.variable_coverage

旧:

```lean
theorem CaptureOk.variable_coverage {P B Ψ R Γ Φ cap i a ps}
    (hc : CaptureOk P B Ψ R Γ Φ cap)
    (hv : HasTypeVQ P B Ψ Qempty [] Γ Φ (.var i) a)
    (hA : Builtins.SubstitutionAssumptions P B) (hstore : Ψ.WF)
    (coverage : Exhaustive P a ps) :
    HasTypeVQ P B Ψ Qempty [] [] [] (closeVal cap (.var i)) (cap.closeTy a) ∧
    (ValueMeaning P (fun _ => none) (cap.closeTy a) (closeVal cap (.var i)) →
      ∃ p ∈ ps, (matchVal p (closeVal cap (.var i))).isSome)
```

新:

```lean
theorem CaptureOk.variable_coverage {P B Ψ R Γ Φ cap i a ps}
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
    (hv : HasTypeVQ P B Ψ Qempty [] Γ Φ (.var i) a)
    (hA : Builtins.SubstitutionAssumptions P B) (hstore : Ψ.WF)
    (coverage : Exhaustive P a ps) :
    HasTypeVQ P B Ψ Qempty [] [] [] (closeVal cap (.var i)) (cap.closeTy a) ∧
    (ValueMeaning P (fun _ => none) (cap.closeTy a) (closeVal cap (.var i)) →
      ∃ p ∈ ps, (matchVal p (closeVal cap (.var i))).isSome)
```

## DependentBeta.lean: HasTypeCQ.open_one

旧:

```lean
theorem HasTypeCQ.open_one {P B Ψ Q C Γ Φ R body a e x v}
    (hb : HasTypeCQ P B Ψ Q C (Γ.extend x) (Φ.map Pred.lift) R body a e [])
    (hA : Builtins.SubstitutionAssumptions P B) (hΨ : Ψ.WF)
    (hx : Ty.Annotation P C Γ x) (hΓ : Ctx.WF 0 C.length Γ)
    (hv : HasTypeVQ P B Ψ Q C Γ Φ v x) :
    HasTypeCQ P B Ψ Q C Γ Φ (R.map (substTyValues (openValue v)))
      (body.subst (openValue v) LocalRef.bound)
      (substTyValues (openValue v) a) (substEffValues (openValue v) e) []
```

新:

```lean
theorem HasTypeCQ.open_one {P B Ψ Q C Γ Φ R body a e x v}
    (hb : HasTypeCQ P B Ψ Q C (Γ.extend x) (Φ.map Pred.lift) R body a e [])
    (hA : Builtins.SubstitutionAssumptions P B) (hΨ : Ψ.WF)
    (hx : Ty.Annotation P C Γ x) (hΓ : Ctx.WF 0 C.length Γ)
    (hv : HasTypeVQ P B Ψ Q C Γ Φ v x) (hranges : v.RangesScoped 0) :
    HasTypeCQ P B Ψ Q C Γ Φ (R.map (substTyValues (openValue v)))
      (body.subst (openValue v) LocalRef.bound)
      (substTyValues (openValue v) a) (substEffValues (openValue v) e) []
```

## ExternalStateLeaves.lean: close_external

旧:

```lean
private theorem close_external {P B Ψ Q C Γ Φ Rs m a e L cap R f ts vs}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .externalCall f ts vs) (Rt : Option Ty) :
    HasTypeCQ P B Ψ Qempty [] [] [] Rt (.externalCall f (ts.map cap.closeTy) (closeVals cap vs))
      (cap.closeTy a) (cap.closeEff e) []
```

新:

```lean
private theorem close_external {P B Ψ Q C Γ Φ Rs m a e L cap R f ts vs}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .externalCall f ts vs) (Rt : Option Ty) :
    HasTypeCQ P B Ψ Qempty [] [] [] Rt (.externalCall f (ts.map cap.closeTy) (closeVals cap vs))
      (cap.closeTy a) (cap.closeEff e) []
```

## ExternalStateLeaves.lean: ClosureTy.external_view_typed

旧:

```lean
theorem ClosureTy.external_view_typed {P B Ψ R q a e f ts vs}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hv : q.view = .externalCall f ts vs) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.externalCall f ts vs) a e []
```

新:

```lean
theorem ClosureTy.external_view_typed {P B Ψ R q a e f ts vs}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : q.view = .externalCall f ts vs) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.externalCall f ts vs) a e []
```

## ExternalStateLeaves.lean: ClosureTy.external_view_inputs

旧:

```lean
theorem ClosureTy.external_view_inputs {P B Ψ R q a e f ts vs d}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hc : q.ClosedAt 0)
    (hv : q.view = .externalCall f ts vs) (hf : P.externalFunction f = some d) :
    ∃ r ef, ExternalArgs P B Ψ d ts vs r ef ∧ Ty.LeQ P [] [] r a ∧ Eff.Covers [] [] e ef
```

新:

```lean
theorem ClosureTy.external_view_inputs {P B Ψ R q a e f ts vs d}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hc : q.ClosedAt 0)
    (hv : q.view = .externalCall f ts vs) (hf : P.externalFunction f = some d) :
    ∃ r ef, ExternalArgs P B Ψ d ts vs r ef ∧ Ty.LeQ P [] [] r a ∧ Eff.Covers [] [] e ef
```

## FunctionViewGeneral.lean: HasTypeVQ.captured_observation

旧:

```lean
theorem HasTypeVQ.captured_observation {P B Ψ R Γ Φ cap v a t sort}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hv : HasTypeV P B Ψ [] Γ Φ v a)
    (ho : v.toTerm? = some t) (ht : t.HasSort Γ sort) :
    ∃ u, (closeVal cap v).toTerm? = some u ∧
      termBind (valEnv cap.env).values t = u ∧ u.HasSort [] sort ∧
      HasTypeV P B Ψ [] [] [] (closeVal cap v) (cap.closeTy a)
```

新:

```lean
theorem HasTypeVQ.captured_observation {P B Ψ R Γ Φ cap v a t sort}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed) (hv : HasTypeV P B Ψ [] Γ Φ v a)
    (ho : v.toTerm? = some t) (ht : t.HasSort Γ sort) :
    ∃ u, (closeVal cap v).toTerm? = some u ∧
      termBind (valEnv cap.env).values t = u ∧ u.HasSort [] sort ∧
      HasTypeV P B Ψ [] [] [] (closeVal cap v) (cap.closeTy a)
```

## HandlerGeneral.lean: close_resume_aux

旧:

```lean
private theorem close_resume_aux {P B Ψ Q C Γ Φ Rs m a e L cap R kv v}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hr : cap.closeR Rs = R)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .resume kv v) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.resume (closeVal cap kv) (closeVal cap v))
      (cap.closeTy a) (cap.closeEff e) []
```

新:

```lean
private theorem close_resume_aux {P B Ψ Q C Γ Φ Rs m a e L cap R kv v}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed) (hr : cap.closeR Rs = R)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .resume kv v) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.resume (closeVal cap kv) (closeVal cap v))
      (cap.closeTy a) (cap.closeEff e) []
```

## HandlerGeneral.lean: resume_view_typed

旧:

```lean
private theorem resume_view_typed {P B Ψ R q a e l v}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hv : q.view = .resume (.loc l) v) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.resume (.loc l) v) a e []
```

新:

```lean
private theorem resume_view_typed {P B Ψ R q a e l v}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : q.view = .resume (.loc l) v) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.resume (.loc l) v) a e []
```

## HandlerGeneral.lean: return_destination

旧:

```lean
private theorem return_destination {P B σ Ψ R q a e k b Eb v}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hv : q.view = .ret v)
    {ε : Eff} (hk : ContTy P B σ Ψ R ε k a b Eb none) :
    ∃ R', ClosureTy P B Ψ [] R' (Closure.pure (.ret v)) a Eff.empty ∧
      ContTy P B σ Ψ R' ε k a b Eb none
```

新:

```lean
private theorem return_destination {P B σ Ψ R q a e k b Eb v}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : q.view = .ret v)
    {ε : Eff} (hk : ContTy P B σ Ψ R ε k a b Eb none) :
    ∃ R', ClosureTy P B Ψ [] R' (Closure.pure (.ret v)) a Eff.empty ∧
      ContTy P B σ Ψ R' ε k a b Eb none
```

## HandlerGeneral.lean: close_escape_all

旧:

```lean
private theorem close_escape_all {P B Ψ Q C Γ Φ Rs m a e L cap R v}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hr : cap.closeR Rs = R)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .escape v) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.escape (closeVal cap v))
      (cap.closeTy a) (cap.closeEff e) []
```

新:

```lean
private theorem close_escape_all {P B Ψ Q C Γ Φ Rs m a e L cap R v}
    (h : HasTypeCQ P B Ψ Q C Γ Φ Rs m a e L)
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed) (hr : cap.closeR Rs = R)
    (hQ : Q = Qempty) (hC : C = []) (hm : m = .escape v) :
    HasTypeCQ P B Ψ Qempty [] [] [] R (.escape (closeVal cap v))
      (cap.closeTy a) (cap.closeEff e) []
```

## HandlerGeneral.lean: escape_destination

旧:

```lean
private theorem escape_destination {P B Ψ R q a e v}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hv : q.view = .escape v)
    (hret : ∀ r, R = some r → Ty.Annotation P [] [] r) :
    ClosureTy P B Ψ [] R (Closure.pure (.escape v)) a e
```

新:

```lean
private theorem escape_destination {P B Ψ R q a e v}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : q.view = .escape v)
    (hret : ∀ r, R = some r → Ty.Annotation P [] [] r) :
    ClosureTy P B Ψ [] R (Closure.pure (.escape v)) a e
```

## HandlerGeneral.lean: ClosureTy.escape_view_value

旧:

```lean
theorem ClosureTy.escape_view_value {P B Ψ R q a e v}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (h : ClosureTy P B Ψ [] R q a e) (hv : q.view = .escape v)
    : ∃ r, R = some r ∧ HasTypeV P B Ψ [] [] [] v r
```

新:

```lean
theorem ClosureTy.escape_view_value {P B Ψ R q a e v}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (h : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : q.view = .escape v)
    : ∃ r, R = some r ∧ HasTypeV P B Ψ [] [] [] v r
```

## HandlerPreservation.lean: resume_closed

旧:

```lean
private theorem resume_closed {P B Ψ R q l c a e}
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF)
    (hq : ClosureTy P B Ψ [] R q a e) (hv : q.view = .resume (.loc l) (.const c)) :
    HasTypeC P B Ψ [] [] [] R (.resume (.loc l) (.const c)) a e
```

新:

```lean
private theorem resume_closed {P B Ψ R q l c a e}
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : q.view = .resume (.loc l) (.const c)) :
    HasTypeC P B Ψ [] [] [] R (.resume (.loc l) (.const c)) a e
```

## LeafInputs.lean: ClosureTy.ite_value

旧:

```lean
private theorem ClosureTy.ite_value {P B Ψ R q a e v m n}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (h : ClosureTy P B Ψ [] R q a e) (view : q.view = .ite v m n) :
    ∃ b, v = .const (.boolean b)
```

新:

```lean
private theorem ClosureTy.ite_value {P B Ψ R q a e v m n}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (h : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (view : q.view = .ite v m n) :
    ∃ b, v = .const (.boolean b)
```

## MatchPaths.lean: ClosureTy.ret_const

旧:

```lean
theorem ClosureTy.ret_const {P B Ψ R q a e c}
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF)
    (hq : ClosureTy P B Ψ [] R q a e) (hv : q.view = .ret (.const c)) :
    HasTypeV P B Ψ [] [] [] (.const c) a
```

新:

```lean
theorem ClosureTy.ret_const {P B Ψ R q a e c}
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hv : q.view = .ret (.const c)) :
    HasTypeV P B Ψ [] [] [] (.const c) a
```

## ReplyState.lean: ClosureTy.primitive_view_inputs

旧:

```lean
theorem ClosureTy.primitive_view_inputs {P B Ψ R q a e b ts es rs ws s}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hc : q.ClosedAt 0)
    (hv : q.view = .app (.prim b ts es (List.map RangeIx.fixed rs)) ws) (hb : B.sig b = some s) :
    ∃ r ef, BuiltinArgs P B Ψ b s (Ty.normTys ts) (es.map Eff.norm) rs ws r ef ∧
      Ty.LeQ P [] [] r a ∧ Eff.Covers [] [] e ef
```

新:

```lean
theorem ClosureTy.primitive_view_inputs {P B Ψ R q a e b ts es rs ws s}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hw : Ψ.WF) (hs : Ψ.Sorted) (hd : StoreTy.Declared P Ψ)
    (hq : ClosureTy P B Ψ [] R q a e) (hranges : q.RangesClosed) (hc : q.ClosedAt 0)
    (hv : q.view = .app (.prim b ts es (List.map RangeIx.fixed rs)) ws) (hb : B.sig b = some s) :
    ∃ r ef, BuiltinArgs P B Ψ b s (Ty.normTys ts) (es.map Eff.norm) rs ws r ef ∧
      Ty.LeQ P [] [] r a ∧ Eff.Covers [] [] e ef
```

## SubstTyping.lean: subst_value

旧:

```lean
private theorem subst_value {P B store Q C Γ Φ v a}
      (h : HasTypeVQ P B store Q C Γ Φ v a) (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : StoreTy.WF store) {Δ Ξ σ} (ρ : Nat → LocalRef)
      (ht : TypedImages P B store Q C Γ Δ Ξ σ)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      HasTypeVQ P B store Q C Δ Ξ (v.subst σ ρ) (substTyValues σ a)
```

新:

```lean
private theorem subst_value {P B store Q C Γ Φ v a}
      (h : HasTypeVQ P B store Q C Γ Φ v a) (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : StoreTy.WF store) {Δ Ξ σ} (ρ : Nat → LocalRef)
      (ht : TypedImages P B store Q C Γ Δ Ξ σ)
      (hσranges : ∀ i, (σ i).RangesScoped 0)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      HasTypeVQ P B store Q C Δ Ξ (v.subst σ ρ) (substTyValues σ a)
```

## SubstTyping.lean: subst_values

旧:

```lean
private theorem subst_values {P B store Q C Γ Φ vs as}
      (h : HasTypeVsQ P B store Q C Γ Φ vs as) (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : StoreTy.WF store) {Δ Ξ σ} (ρ : Nat → LocalRef)
      (ht : TypedImages P B store Q C Γ Δ Ξ σ)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      HasTypeVsQ P B store Q C Δ Ξ (Val.substList σ vs ρ) (as.map (substTyValues σ))
```

新:

```lean
private theorem subst_values {P B store Q C Γ Φ vs as}
      (h : HasTypeVsQ P B store Q C Γ Φ vs as) (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : StoreTy.WF store) {Δ Ξ σ} (ρ : Nat → LocalRef)
      (ht : TypedImages P B store Q C Γ Δ Ξ σ)
      (hσranges : ∀ i, (σ i).RangesScoped 0)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      HasTypeVsQ P B store Q C Δ Ξ (Val.substList σ vs ρ) (as.map (substTyValues σ))
```

## SubstTyping.lean: subst_each

旧:

```lean
private theorem subst_each {P B store Q C Γ Φ vs a}
      (h : HasTypeEachQ P B store Q C Γ Φ vs a) (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : StoreTy.WF store) {Δ Ξ σ} (ρ : Nat → LocalRef)
      (ht : TypedImages P B store Q C Γ Δ Ξ σ)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      HasTypeEachQ P B store Q C Δ Ξ (Val.substList σ vs ρ) (substTyValues σ a)
```

新:

```lean
private theorem subst_each {P B store Q C Γ Φ vs a}
      (h : HasTypeEachQ P B store Q C Γ Φ vs a) (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : StoreTy.WF store) {Δ Ξ σ} (ρ : Nat → LocalRef)
      (ht : TypedImages P B store Q C Γ Δ Ξ σ)
      (hσranges : ∀ i, (σ i).RangesScoped 0)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      HasTypeEachQ P B store Q C Δ Ξ (Val.substList σ vs ρ) (substTyValues σ a)
```

## SubstTyping.lean: subst_comp

旧:

```lean
private theorem subst_comp {P B store Q C Γ Φ R m a e L}
      (h : HasTypeCQ P B store Q C Γ Φ R m a e L) (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : StoreTy.WF store) {Δ Ξ σ L'} (ρ : Nat → LocalRef)
      (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
      (hL : LocalSubstOk store L σ ρ L')
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      HasTypeCQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (m.subst σ ρ)
        (substTyValues σ a) (substEffValues σ e) L'
```

新:

```lean
private theorem subst_comp {P B store Q C Γ Φ R m a e L}
      (h : HasTypeCQ P B store Q C Γ Φ R m a e L) (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : StoreTy.WF store) {Δ Ξ σ L'} (ρ : Nat → LocalRef)
      (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
      (hL : LocalSubstOk store L σ ρ L')
      (hσranges : ∀ i, (σ i).RangesScoped 0)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      HasTypeCQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (m.subst σ ρ)
        (substTyValues σ a) (substEffValues σ e) L'
```

## SubstTyping.lean: subst_arms

旧:

```lean
private theorem subst_arms {P B store Q C Γ Φ R obs arms a b e L}
      (h : HasTypeArmsQ P B store Q C Γ Φ R obs arms a b e L)
      (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : StoreTy.WF store) {Δ Ξ σ L'} (ρ : Nat → LocalRef)
      (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
      (hL : LocalSubstOk store L σ ρ L')
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      HasTypeArmsQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (obs.bind (termBind? (valEnv σ).values)) (Arm.substList σ arms ρ)
        (substTyValues σ a) (substTyValues σ b) (substEffValues σ e) L'
```

新:

```lean
private theorem subst_arms {P B store Q C Γ Φ R obs arms a b e L}
      (h : HasTypeArmsQ P B store Q C Γ Φ R obs arms a b e L)
      (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : StoreTy.WF store) {Δ Ξ σ L'} (ρ : Nat → LocalRef)
      (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
      (hL : LocalSubstOk store L σ ρ L')
      (hσranges : ∀ i, (σ i).RangesScoped 0)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      HasTypeArmsQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (obs.bind (termBind? (valEnv σ).values)) (Arm.substList σ arms ρ)
        (substTyValues σ a) (substTyValues σ b) (substEffValues σ e) L'
```

## SubstTyping.lean: subst_clauses

旧:

```lean
private theorem subst_clauses {P B store Q C Γ Φ R eb cs t e L}
      (h : HasTypeClausesQ P B store Q C Γ Φ R eb cs t e L)
      (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : store.WF)
      {Δ Ξ σ L'} (ρ : Nat → LocalRef)
      (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
      (hL : LocalSubstOk store L σ ρ L')
      (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p)) :
      HasTypeClausesQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (substEffValues σ eb)
        (Clause.substList σ cs ρ) (substTyValues σ t) (substEffValues σ e) L'
```

新:

```lean
private theorem subst_clauses {P B store Q C Γ Φ R eb cs t e L}
      (h : HasTypeClausesQ P B store Q C Γ Φ R eb cs t e L)
      (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : store.WF)
      {Δ Ξ σ L'} (ρ : Nat → LocalRef)
      (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
      (hL : LocalSubstOk store L σ ρ L')
      (hσranges : ∀ i, (σ i).RangesScoped 0)
      (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p)) :
      HasTypeClausesQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (substEffValues σ eb)
        (Clause.substList σ cs ρ) (substTyValues σ t) (substEffValues σ e) L'
```

## SubstTyping.lean: subst_failure

旧:

```lean
private theorem subst_failure {P B store Q C Γ Φ E R cs t e L}
      (h : HasFailureClause P B store Q C Γ Φ E R cs t e L)
      (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : store.WF)
      {Δ Ξ σ L'} (ρ : Nat → LocalRef)
      (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
      (_hL : LocalSubstOk store L σ ρ L')
      (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p)) :
      HasFailureClause P B store Q C Δ Ξ (substTyValues σ E) (R.map (substTyValues σ))
        (Clause.substList σ cs ρ) (substTyValues σ t) (substEffValues σ e) L'
```

新:

```lean
private theorem subst_failure {P B store Q C Γ Φ E R cs t e L}
      (h : HasFailureClause P B store Q C Γ Φ E R cs t e L)
      (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : store.WF)
      {Δ Ξ σ L'} (ρ : Nat → LocalRef)
      (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
      (_hL : LocalSubstOk store L σ ρ L')
      (hσranges : ∀ i, (σ i).RangesScoped 0)
      (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p)) :
      HasFailureClause P B store Q C Δ Ξ (substTyValues σ E) (R.map (substTyValues σ))
        (Clause.substList σ cs ρ) (substTyValues σ t) (substEffValues σ e) L'
```

## SubstTyping.lean: subst_telArgs

旧:

```lean
private theorem subst_telArgs {P B store Q C Γ Φ vs t a e}
      (h : HasTypeTelArgsQ P B store Q C Γ Φ vs t a e)
      (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : store.WF) {Δ Ξ σ} (ρ : Nat → LocalRef)
      (ht : TypedImages P B store Q C Γ Δ Ξ σ)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      HasTypeTelArgsQ P B store Q C Δ Ξ (Val.substList σ vs ρ) (Tel.bind (valEnv σ) t)
        (substTyValues σ a) (substEffValues σ e)
```

新:

```lean
private theorem subst_telArgs {P B store Q C Γ Φ vs t a e}
      (h : HasTypeTelArgsQ P B store Q C Γ Φ vs t a e)
      (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : store.WF) {Δ Ξ σ} (ρ : Nat → LocalRef)
      (ht : TypedImages P B store Q C Γ Δ Ξ σ)
      (hσranges : ∀ i, (σ i).RangesScoped 0)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      HasTypeTelArgsQ P B store Q C Δ Ξ (Val.substList σ vs ρ) (Tel.bind (valEnv σ) t)
        (substTyValues σ a) (substEffValues σ e)
```

## SubstTyping.lean: subst_telBody

旧:

```lean
private theorem subst_telBody {P B store Q C Γ Φ t body}
      (h : TelBodyTy P B store Q C Γ Φ t body)
      (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hw : store.WF) (ρ : Nat → LocalRef)
      {Δ Ξ σ} (ht : ReturnFreeImages P B store Q C Γ Δ Ξ σ)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      TelBodyTy P B store Q C Δ Ξ (Tel.bind (valEnv σ) t)
        (body.subst (upSubst (telBinders t) σ) (upLocalSubst (telBinders t) ρ))
```

新:

```lean
private theorem subst_telBody {P B store Q C Γ Φ t body}
      (h : TelBodyTy P B store Q C Γ Φ t body)
      (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hw : store.WF) (ρ : Nat → LocalRef)
      {Δ Ξ σ} (ht : ReturnFreeImages P B store Q C Γ Δ Ξ σ)
      (hσranges : ∀ i, (σ i).RangesScoped 0)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      TelBodyTy P B store Q C Δ Ξ (Tel.bind (valEnv σ) t)
        (body.subst (upSubst (telBinders t) σ) (upLocalSubst (telBinders t) ρ))
```

## SubstTyping.lean: subst_at_call

旧:

```lean
private theorem subst_at_call {P B store Q C Γ Φ kind name shape bases pattern input index}
      (h : AtCallAdmissible P B store Q C Γ Φ kind name shape bases pattern input index)
      (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : store.WF) {Δ Ξ σ} (ρ : Nat → LocalRef)
      (ht : TypedImages P B store Q C Γ Δ Ξ σ)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      AtCallAdmissible P B store Q C Δ Ξ kind name
        {shape with errorType := substTyValues σ shape.errorType}
        (match bases with | none => none | some b => some (b.subst σ ρ))
        (pattern.subst σ ρ) (input.subst σ ρ) index
```

新:

```lean
private theorem subst_at_call {P B store Q C Γ Φ kind name shape bases pattern input index}
      (h : AtCallAdmissible P B store Q C Γ Φ kind name shape bases pattern input index)
      (hA : Builtins.ValueAssumptions P B) (hT : Builtins.TypeAssumptions P B) (hstore : store.WF) {Δ Ξ σ} (ρ : Nat → LocalRef)
      (ht : TypedImages P B store Q C Γ Δ Ξ σ)
      (hσranges : ∀ i, (σ i).RangesScoped 0)
      (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p)) :
      AtCallAdmissible P B store Q C Δ Ξ kind name
        {shape with errorType := substTyValues σ shape.errorType}
        (match bases with | none => none | some b => some (b.subst σ ρ))
        (pattern.subst σ ρ) (input.subst σ ρ) index
```

## SubstTyping.lean: HasTypeVQ.subst

旧:

```lean
theorem HasTypeVQ.subst {P B store Q C Γ Φ v a Δ Ξ R σ}
    (h : HasTypeVQ P B store Q C Γ Φ v a)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeVQ P B store Q C Δ Ξ (v.subst σ ρ) (substTyValues σ a)
```

新:

```lean
theorem HasTypeVQ.subst {P B store Q C Γ Φ v a Δ Ξ R σ}
    (h : HasTypeVQ P B store Q C Γ Φ v a)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeVQ P B store Q C Δ Ξ (v.subst σ ρ) (substTyValues σ a)
```

## SubstTyping.lean: HasTypeVsQ.subst

旧:

```lean
theorem HasTypeVsQ.subst {P B store Q C Γ Φ vs as Δ Ξ R σ}
    (h : HasTypeVsQ P B store Q C Γ Φ vs as)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeVsQ P B store Q C Δ Ξ (Val.substList σ vs ρ) (as.map (substTyValues σ))
```

新:

```lean
theorem HasTypeVsQ.subst {P B store Q C Γ Φ vs as Δ Ξ R σ}
    (h : HasTypeVsQ P B store Q C Γ Φ vs as)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeVsQ P B store Q C Δ Ξ (Val.substList σ vs ρ) (as.map (substTyValues σ))
```

## SubstTyping.lean: HasTypeEachQ.subst

旧:

```lean
theorem HasTypeEachQ.subst {P B store Q C Γ Φ vs a Δ Ξ R σ}
    (h : HasTypeEachQ P B store Q C Γ Φ vs a)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeEachQ P B store Q C Δ Ξ (Val.substList σ vs ρ) (substTyValues σ a)
```

新:

```lean
theorem HasTypeEachQ.subst {P B store Q C Γ Φ vs a Δ Ξ R σ}
    (h : HasTypeEachQ P B store Q C Γ Φ vs a)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeEachQ P B store Q C Δ Ξ (Val.substList σ vs ρ) (substTyValues σ a)
```

## SubstTyping.lean: HasTypeCQ.subst

旧:

```lean
theorem HasTypeCQ.subst {P B store Q C Γ Φ R m a e L L' Δ Ξ σ}
    (h : HasTypeCQ P B store Q C Γ Φ R m a e L)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L σ ρ L') :
    HasTypeCQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (m.subst σ ρ)
      (substTyValues σ a) (substEffValues σ e) L'
```

新:

```lean
theorem HasTypeCQ.subst {P B store Q C Γ Φ R m a e L L' Δ Ξ σ}
    (h : HasTypeCQ P B store Q C Γ Φ R m a e L)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L σ ρ L') :
    HasTypeCQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (m.subst σ ρ)
      (substTyValues σ a) (substEffValues σ e) L'
```

## SubstTyping.lean: HasTypeTelArgsQ.subst

旧:

```lean
theorem HasTypeTelArgsQ.subst {P B store Q C Γ Φ vs t a e Δ Ξ R0 σ}
    (h : HasTypeTelArgsQ P B store Q C Γ Φ vs t a e)
    (hA : Builtins.SubstitutionAssumptions P B) (hstore : store.WF)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R0 σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeTelArgsQ P B store Q C Δ Ξ (Val.substList σ vs ρ) (Tel.bind (valEnv σ) t)
      (substTyValues σ a) (substEffValues σ e)
```

新:

```lean
theorem HasTypeTelArgsQ.subst {P B store Q C Γ Φ vs t a e Δ Ξ R0 σ}
    (h : HasTypeTelArgsQ P B store Q C Γ Φ vs t a e)
    (hA : Builtins.SubstitutionAssumptions P B) (hstore : store.WF)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R0 σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeTelArgsQ P B store Q C Δ Ξ (Val.substList σ vs ρ) (Tel.bind (valEnv σ) t)
      (substTyValues σ a) (substEffValues σ e)
```

## SubstTyping.lean: HasTypeArmsQ.subst

旧:

```lean
theorem HasTypeArmsQ.subst {P B store Q C Γ Φ R obs arms a b e L L' Δ Ξ σ}
    (h : HasTypeArmsQ P B store Q C Γ Φ R obs arms a b e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hstore : StoreTy.WF store)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L σ ρ L') :
    HasTypeArmsQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (obs.bind (termBind? (valEnv σ).values)) (Arm.substList σ arms ρ)
      (substTyValues σ a) (substTyValues σ b) (substEffValues σ e) L'
```

新:

```lean
theorem HasTypeArmsQ.subst {P B store Q C Γ Φ R obs arms a b e L L' Δ Ξ σ}
    (h : HasTypeArmsQ P B store Q C Γ Φ R obs arms a b e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hstore : StoreTy.WF store)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L σ ρ L') :
    HasTypeArmsQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (obs.bind (termBind? (valEnv σ).values)) (Arm.substList σ arms ρ)
      (substTyValues σ a) (substTyValues σ b) (substEffValues σ e) L'
```

## SubstTyping.lean: TelBodyTy.subst

旧:

```lean
theorem TelBodyTy.subst {P B Ψ Q C Γ Φ t body Δ Ξ ν}
    (h : TelBodyTy P B Ψ Q C Γ Φ t body) (hA : Builtins.SubstitutionAssumptions P B)
    (hw : Ψ.WF) (ht : ∀ R0, SubstOk P B Ψ Q C Γ Φ Δ Ξ R0 ν)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv ν).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    TelBodyTy P B Ψ Q C Δ Ξ (Tel.bind (valEnv ν) t)
      (body.subst (upSubst (telBinders t) ν) (upLocalSubst (telBinders t) ρ))
```

新:

```lean
theorem TelBodyTy.subst {P B Ψ Q C Γ Φ t body Δ Ξ ν}
    (h : TelBodyTy P B Ψ Q C Γ Φ t body) (hA : Builtins.SubstitutionAssumptions P B)
    (hw : Ψ.WF) (hσranges : ∀ i, (ν i).RangesScoped 0) (ht : ∀ R0, SubstOk P B Ψ Q C Γ Φ Δ Ξ R0 ν)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv ν).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    TelBodyTy P B Ψ Q C Δ Ξ (Tel.bind (valEnv ν) t)
      (body.subst (upSubst (telBinders t) ν) (upLocalSubst (telBinders t) ρ))
```

## SubstTyping.lean: HasTypeClausesQ.subst

旧:

```lean
theorem HasTypeClausesQ.subst {P B store Q C Γ Φ R eb cs t e L L' Δ Ξ σ}
    (h : HasTypeClausesQ P B store Q C Γ Φ R eb cs t e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : store.WF)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L σ ρ L') :
    HasTypeClausesQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (substEffValues σ eb)
      (Clause.substList σ cs ρ) (substTyValues σ t) (substEffValues σ e) L'
```

新:

```lean
theorem HasTypeClausesQ.subst {P B store Q C Γ Φ R eb cs t e L L' Δ Ξ σ}
    (h : HasTypeClausesQ P B store Q C Γ Φ R eb cs t e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : store.WF)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L σ ρ L') :
    HasTypeClausesQ P B store Q C Δ Ξ (R.map (substTyValues σ)) (substEffValues σ eb)
      (Clause.substList σ cs ρ) (substTyValues σ t) (substEffValues σ e) L'
```

## SubstTyping.lean: HasFailureClause.subst

旧:

```lean
theorem HasFailureClause.subst {P B store Q C Γ Φ E R cs t e L L' Δ Ξ σ}
    (h : HasFailureClause P B store Q C Γ Φ E R cs t e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : store.WF)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L σ ρ L') :
    HasFailureClause P B store Q C Δ Ξ (substTyValues σ E) (R.map (substTyValues σ))
      (Clause.substList σ cs ρ) (substTyValues σ t) (substEffValues σ e) L'
```

新:

```lean
theorem HasFailureClause.subst {P B store Q C Γ Φ E R cs t e L L' Δ Ξ σ}
    (h : HasFailureClause P B store Q C Γ Φ E R cs t e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : store.WF)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L σ ρ L') :
    HasFailureClause P B store Q C Δ Ξ (substTyValues σ E) (R.map (substTyValues σ))
      (Clause.substList σ cs ρ) (substTyValues σ t) (substEffValues σ e) L'
```

## SubstTyping.lean: HasTypeVQ.subst_under_none

旧:

```lean
theorem HasTypeVQ.subst_under_none {P B store Q C Γ Φ v a Δ Ξ R σ}
    (h : HasTypeVQ P B store Q C Γ.extendNone (Φ.map Pred.lift) v a)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeVQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      (v.subst (upSubst 1 σ) (upLocalSubst 1 ρ)) (substTyValues (upSubst 1 σ) a)
```

新:

```lean
theorem HasTypeVQ.subst_under_none {P B store Q C Γ Φ v a Δ Ξ R σ}
    (h : HasTypeVQ P B store Q C Γ.extendNone (Φ.map Pred.lift) v a)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeVQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      (v.subst (upSubst 1 σ) (upLocalSubst 1 ρ)) (substTyValues (upSubst 1 σ) a)
```

## SubstTyping.lean: HasTypeVsQ.subst_under_none

旧:

```lean
theorem HasTypeVsQ.subst_under_none {P B store Q C Γ Φ vs as Δ Ξ R σ}
    (h : HasTypeVsQ P B store Q C Γ.extendNone (Φ.map Pred.lift) vs as)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeVsQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      (Val.substList (upSubst 1 σ) vs (upLocalSubst 1 ρ)) (as.map (substTyValues (upSubst 1 σ)))
```

新:

```lean
theorem HasTypeVsQ.subst_under_none {P B store Q C Γ Φ vs as Δ Ξ R σ}
    (h : HasTypeVsQ P B store Q C Γ.extendNone (Φ.map Pred.lift) vs as)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeVsQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      (Val.substList (upSubst 1 σ) vs (upLocalSubst 1 ρ)) (as.map (substTyValues (upSubst 1 σ)))
```

## SubstTyping.lean: HasTypeEachQ.subst_under_none

旧:

```lean
theorem HasTypeEachQ.subst_under_none {P B store Q C Γ Φ vs a Δ Ξ R σ}
    (h : HasTypeEachQ P B store Q C Γ.extendNone (Φ.map Pred.lift) vs a)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeEachQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      (Val.substList (upSubst 1 σ) vs (upLocalSubst 1 ρ)) (substTyValues (upSubst 1 σ) a)
```

新:

```lean
theorem HasTypeEachQ.subst_under_none {P B store Q C Γ Φ vs a Δ Ξ R σ}
    (h : HasTypeEachQ P B store Q C Γ.extendNone (Φ.map Pred.lift) vs a)
    (hA : Builtins.SubstitutionAssumptions P B)
    (hstore : StoreTy.WF store)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeEachQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      (Val.substList (upSubst 1 σ) vs (upLocalSubst 1 ρ)) (substTyValues (upSubst 1 σ) a)
```

## SubstTyping.lean: HasTypeCQ.subst_under_none

旧:

```lean
theorem HasTypeCQ.subst_under_none {P B store Q C Γ Φ m a e L L' Δ Ξ σ} {R : Option Ty}
    (h : HasTypeCQ P B store Q C Γ.extendNone (Φ.map Pred.lift) (R.map (Ty.shiftV 1 0)) m a e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hstore : store.WF)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L (upSubst 1 σ) (upLocalSubst 1 ρ) L') :
    HasTypeCQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      ((R.map (substTyValues σ)).map (Ty.shiftV 1 0))
      (m.subst (upSubst 1 σ) (upLocalSubst 1 ρ))
      (substTyValues (upSubst 1 σ) a) (substEffValues (upSubst 1 σ) e) L'
```

新:

```lean
theorem HasTypeCQ.subst_under_none {P B store Q C Γ Φ m a e L L' Δ Ξ σ} {R : Option Ty}
    (h : HasTypeCQ P B store Q C Γ.extendNone (Φ.map Pred.lift) (R.map (Ty.shiftV 1 0)) m a e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hstore : store.WF)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L (upSubst 1 σ) (upLocalSubst 1 ρ) L') :
    HasTypeCQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      ((R.map (substTyValues σ)).map (Ty.shiftV 1 0))
      (m.subst (upSubst 1 σ) (upLocalSubst 1 ρ))
      (substTyValues (upSubst 1 σ) a) (substEffValues (upSubst 1 σ) e) L'
```

## SubstTyping.lean: HasTypeTelArgsQ.subst_under_none

旧:

```lean
theorem HasTypeTelArgsQ.subst_under_none {P B store Q C Γ Φ vs t a e Δ Ξ R0 σ}
    (h : HasTypeTelArgsQ P B store Q C Γ.extendNone (Φ.map Pred.lift) vs t a e)
    (hA : Builtins.SubstitutionAssumptions P B) (hstore : store.WF)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R0 σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeTelArgsQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      (Val.substList (upSubst 1 σ) vs (upLocalSubst 1 ρ)) (Tel.bind (valEnv (upSubst 1 σ)) t)
      (substTyValues (upSubst 1 σ) a) (substEffValues (upSubst 1 σ) e)
```

新:

```lean
theorem HasTypeTelArgsQ.subst_under_none {P B store Q C Γ Φ vs t a e Δ Ξ R0 σ}
    (h : HasTypeTelArgsQ P B store Q C Γ.extendNone (Φ.map Pred.lift) vs t a e)
    (hA : Builtins.SubstitutionAssumptions P B) (hstore : store.WF)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ R0 σ)
    (hf : ∀ p ∈ Φ, Entails (Δ.facts ++ Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef := LocalRef.bound) :
    HasTypeTelArgsQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      (Val.substList (upSubst 1 σ) vs (upLocalSubst 1 ρ)) (Tel.bind (valEnv (upSubst 1 σ)) t)
      (substTyValues (upSubst 1 σ) a) (substEffValues (upSubst 1 σ) e)
```

## SubstTyping.lean: HasTypeArmsQ.subst_under_none

旧:

```lean
theorem HasTypeArmsQ.subst_under_none {P B store Q C Γ Φ obs cs a t e L L' Δ Ξ σ} {R : Option Ty}
    (h : HasTypeArmsQ P B store Q C Γ.extendNone (Φ.map Pred.lift) (R.map (Ty.shiftV 1 0)) obs cs a t e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : store.WF)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L (upSubst 1 σ) (upLocalSubst 1 ρ) L') :
    HasTypeArmsQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      ((R.map (substTyValues σ)).map (Ty.shiftV 1 0))
      (obs.bind (termBind? (valEnv (upSubst 1 σ)).values)) (Arm.substList (upSubst 1 σ) cs (upLocalSubst 1 ρ))
      (substTyValues (upSubst 1 σ) a) (substTyValues (upSubst 1 σ) t) (substEffValues (upSubst 1 σ) e) L'
```

新:

```lean
theorem HasTypeArmsQ.subst_under_none {P B store Q C Γ Φ obs cs a t e L L' Δ Ξ σ} {R : Option Ty}
    (h : HasTypeArmsQ P B store Q C Γ.extendNone (Φ.map Pred.lift) (R.map (Ty.shiftV 1 0)) obs cs a t e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : store.WF)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L (upSubst 1 σ) (upLocalSubst 1 ρ) L') :
    HasTypeArmsQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      ((R.map (substTyValues σ)).map (Ty.shiftV 1 0))
      (obs.bind (termBind? (valEnv (upSubst 1 σ)).values)) (Arm.substList (upSubst 1 σ) cs (upLocalSubst 1 ρ))
      (substTyValues (upSubst 1 σ) a) (substTyValues (upSubst 1 σ) t) (substEffValues (upSubst 1 σ) e) L'
```

## SubstTyping.lean: HasTypeClausesQ.subst_under_none

旧:

```lean
theorem HasTypeClausesQ.subst_under_none {P B store Q C Γ Φ cs eb t e L L' Δ Ξ σ} {R : Option Ty}
    (h : HasTypeClausesQ P B store Q C Γ.extendNone (Φ.map Pred.lift) (R.map (Ty.shiftV 1 0)) eb cs t e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : store.WF)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L (upSubst 1 σ) (upLocalSubst 1 ρ) L') :
    HasTypeClausesQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      ((R.map (substTyValues σ)).map (Ty.shiftV 1 0)) (substEffValues (upSubst 1 σ) eb)
      (Clause.substList (upSubst 1 σ) cs (upLocalSubst 1 ρ))
      (substTyValues (upSubst 1 σ) t) (substEffValues (upSubst 1 σ) e) L'
```

新:

```lean
theorem HasTypeClausesQ.subst_under_none {P B store Q C Γ Φ cs eb t e L L' Δ Ξ σ} {R : Option Ty}
    (h : HasTypeClausesQ P B store Q C Γ.extendNone (Φ.map Pred.lift) (R.map (Ty.shiftV 1 0)) eb cs t e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : store.WF)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L (upSubst 1 σ) (upLocalSubst 1 ρ) L') :
    HasTypeClausesQ P B store Q C Δ.extendNone (Ξ.map Pred.lift)
      ((R.map (substTyValues σ)).map (Ty.shiftV 1 0)) (substEffValues (upSubst 1 σ) eb)
      (Clause.substList (upSubst 1 σ) cs (upLocalSubst 1 ρ))
      (substTyValues (upSubst 1 σ) t) (substEffValues (upSubst 1 σ) e) L'
```

## SubstTyping.lean: HasFailureClause.subst_under_none

旧:

```lean
theorem HasFailureClause.subst_under_none {P B store Q C Γ Φ E cs t e L L' Δ Ξ σ} {R : Option Ty}
    (h : HasFailureClause P B store Q C Γ.extendNone (Φ.map Pred.lift) E (R.map (Ty.shiftV 1 0)) cs t e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : store.WF)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L (upSubst 1 σ) (upLocalSubst 1 ρ) L') :
    HasFailureClause P B store Q C Δ.extendNone (Ξ.map Pred.lift) (substTyValues (upSubst 1 σ) E)
      ((R.map (substTyValues σ)).map (Ty.shiftV 1 0)) (Clause.substList (upSubst 1 σ) cs (upLocalSubst 1 ρ))
      (substTyValues (upSubst 1 σ) t) (substEffValues (upSubst 1 σ) e) L'
```

新:

```lean
theorem HasFailureClause.subst_under_none {P B store Q C Γ Φ E cs t e L L' Δ Ξ σ} {R : Option Ty}
    (h : HasFailureClause P B store Q C Γ.extendNone (Φ.map Pred.lift) E (R.map (Ty.shiftV 1 0)) cs t e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : store.WF)
    (hσranges : ∀ i, (σ i).RangesScoped 0)
    (ht : SubstOk P B store Q C Γ Φ Δ Ξ (R.map (substTyValues σ)) σ)
    (hf : ∀ p∈Φ,Entails (Δ.facts++Ξ) (predBind (valEnv σ).values p))
    (ρ : Nat → LocalRef) (hL : LocalSubstOk store L (upSubst 1 σ) (upLocalSubst 1 ρ) L') :
    HasFailureClause P B store Q C Δ.extendNone (Ξ.map Pred.lift) (substTyValues (upSubst 1 σ) E)
      ((R.map (substTyValues σ)).map (Ty.shiftV 1 0)) (Clause.substList (upSubst 1 σ) cs (upLocalSubst 1 ρ))
      (substTyValues (upSubst 1 σ) t) (substEffValues (upSubst 1 σ) e) L'
```

## Surface/PredicateSimulationAt.lean: at_inputs_equal

旧:

```lean
theorem at_inputs_equal {externals P B Ψ R Γ Φ source rows cap cap' kind name shape
    bases bases' pattern pattern' input input' index} [RowLookup B]
    (included : Includes externals P) (formed : P.WellFormed) (valid : P.VarianceValid) (typedProgram : P.WellTyped B)
    (core : B.CoreAssumptions P) (storeWF : Ψ.WF) (sorted : Ψ.Sorted) (declared : StoreTy.Declared P Ψ)
    (capture : CaptureOk P B Ψ R Γ Φ cap')
    (admissible : AtCallAdmissible P B Ψ Qempty [] Γ Φ kind name shape bases' pattern' input' index)
    (captures : Captures source rows cap cap') (basesRelated : OptionalValue source rows bases bases')
    (patternRelated : Value source rows pattern pattern') (inputRelated : Value source rows input input') :
    bases.map (closeVal cap) = bases'.map (closeVal cap') ∧
      closeVal cap pattern = closeVal cap' pattern' ∧ closeVal cap input = closeVal cap' input'
```

新:

```lean
theorem at_inputs_equal {externals P B Ψ R Γ Φ source rows cap cap' kind name shape
    bases bases' pattern pattern' input input' index} [RowLookup B]
    (included : Includes externals P) (formed : P.WellFormed) (valid : P.VarianceValid) (typedProgram : P.WellTyped B)
    (core : B.CoreAssumptions P) (storeWF : Ψ.WF) (sorted : Ψ.Sorted) (declared : StoreTy.Declared P Ψ)
    (capture : CaptureOk P B Ψ R Γ Φ cap') (hranges : cap'.RangesClosed)
    (admissible : AtCallAdmissible P B Ψ Qempty [] Γ Φ kind name shape bases' pattern' input' index)
    (captures : Captures source rows cap cap') (basesRelated : OptionalValue source rows bases bases')
    (patternRelated : Value source rows pattern pattern') (inputRelated : Value source rows input input') :
    bases.map (closeVal cap) = bases'.map (closeVal cap') ∧
      closeVal cap pattern = closeVal cap' pattern' ∧ closeVal cap input = closeVal cap' input'
```

## TypedCoverage.lean: CaptureOk.typed_variable_coverage

旧:

```lean
theorem CaptureOk.typed_variable_coverage {P : Program} {B Ψ R Γ Φ cap i a ps}
    (valid : P.VarianceValid) (hc : CaptureOk P B Ψ R Γ Φ cap)
    (hv : HasTypeVQ P B Ψ Qempty [] Γ Φ (.var i) a)
    (hA : Builtins.SubstitutionAssumptions P B) (hstore : Ψ.WF)
    (coverage : Exhaustive P a ps) :
    ∃ p ∈ ps, (matchVal p (closeVal cap (.var i))).isSome
```

新:

```lean
theorem CaptureOk.typed_variable_coverage {P : Program} {B Ψ R Γ Φ cap i a ps}
    (valid : P.VarianceValid) (hc : CaptureOk P B Ψ R Γ Φ cap) (hranges : cap.RangesClosed)
    (hv : HasTypeVQ P B Ψ Qempty [] Γ Φ (.var i) a)
    (hA : Builtins.SubstitutionAssumptions P B) (hstore : Ψ.WF)
    (coverage : Exhaustive P a ps) :
    ∃ p ∈ ps, (matchVal p (closeVal cap (.var i))).isSome
```

## 新規の補題

旧には同名の補題は無い。

```lean
theorem valEnv_instR (σ : Nat → Val) (rs : List RangeExpr) :
    valEnv (fun i => (σ i).instR rs) = valEnv σ
```

```lean
theorem substTyValues_instR_images (σ : Nat → Val) (rs : List RangeExpr) :
    substTyValues (fun i => (σ i).instR rs) = substTyValues σ
```

```lean
theorem SubstOk.instR_closed_images {P B Ψ Q C Γ Φ Δ Ξ R σ}
    (h : SubstOk P B Ψ Q C Γ Φ Δ Ξ R σ)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF)
    (hranges : ∀ i, (σ i).RangesScoped 0) (rs : List RangeExpr) :
    SubstOk P B Ψ Q C Γ Φ Δ Ξ R (fun i => (σ i).instR rs)
```
