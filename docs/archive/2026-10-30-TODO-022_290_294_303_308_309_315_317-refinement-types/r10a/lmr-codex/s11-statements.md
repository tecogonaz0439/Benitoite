# 段11の定義・言明の旧と新

基準 `226451883`。完全な定義と構成子の変更は [差分](s11-definitions.patch)を参照する。新規宣言の旧は同名の宣言なし。

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean: checkMethods_body

旧:

```lean
private theorem checkMethods_body {check : BlockChecker} (hs : BlockCheckerSound check)
    {q i path id cd views m ms} (hq : q.Sound) (hi : ImplSupport q id)
    (hcd : q.D.classes id.cls = some cd) (hm : cd.methods m = some ms) (hn : m ∈ q.methods)
    (h : checkMethods check q i path id cd views = true) :
    ∃ body, id.methods m = some body ∧ NamesWF ms.names ms.params ∧
      BodyTy (q.D.withView (views m)) q.B q.opPrim (QTel ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body
```

新:

```lean
private theorem checkMethods_body {check : BlockChecker} (hs : BlockCheckerSound check)
    {q i path id cd views m ms} (hq : q.Sound) (hi : ImplSupport q id)
    (hcd : q.D.classes id.cls = some cd) (hm : cd.methods m = some ms) (hn : m ∈ q.methods)
    (h : checkMethods check q i path id cd views = true) :
    ∃ body, id.methods m = some body ∧ NamesWF ms.names ms.params ∧
      BodyTyR (q.D.withView (views m)) q.B q.opPrim (QTel ms.tel) ms.rkinds (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body
```

## formal/Benitoite/Release/Refinement/Surface/MethodBodyRangeExamples.lean: method

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def method : MethSig
```

## formal/Benitoite/Release/Refinement/Surface/MethodBodyRangeExamples.lean: classDecl

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def classDecl : ClassDecl
```

## formal/Benitoite/Release/Refinement/Surface/MethodBodyRangeExamples.lean: declarations

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def declarations : Declarations
```

## formal/Benitoite/Release/Refinement/Surface/MethodBodyRangeExamples.lean: implementation

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def implementation : ImplDecl
```

## formal/Benitoite/Release/Refinement/Surface/MethodBodyRangeExamples.lean: body_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem body_typed (B : Builtins) (op : OpPrim) :
    BodyTyR declarations B op (QTel method.tel) method.rkinds [] [] [] method.tel .empty
```

## formal/Benitoite/Release/Refinement/Surface/MethodBodyRangeExamples.lean: implementation_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem implementation_typed (B : Builtins) (op : OpPrim) :
    ImplDecl.WellTyped declarations B op implementation
```

## formal/Benitoite/Release/Refinement/Surface/MethodBodyRangeExamples.lean: body_desugar

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem body_desugar {P B op} (hR : declarations.Realizes P)
    (hA : Builtins.ValueAssumptions P B) :
    TelBodyTyR P B StoreTy.empty (QTel method.tel) method.rkinds [] [] [] method.tel
      (desugarBlock op .tail .empty)
```

## formal/Benitoite/Release/Refinement/Surface/MethodBodyRangeExamples.lean: implementation_desugar

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem implementation_desugar {P B op}
    (hR : ∀ v, (declarations.withView v).Realizes P) (hD : declarations.Realizes P)
    (hA : Builtins.ValueAssumptions P B) :
    Refinement.ImplDecl.WellTyped P B (desugarImpl op implementation)
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeCheck.lean: MethodRangeCheck

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
abbrev MethodRangeCheck (ks : List Scope.Domain.Kind) (ms : MethSig) (xs : List RangeIx) : Prop
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeCheck.lean: MethodRangeCheck.sound

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem MethodRangeCheck.sound {ks ms xs} (h : MethodRangeCheck ks ms xs)
    (σ : OpenSurface.Instance ks) :
    RangesFit (xs.map (OpenSurface.closeRange σ.val)) ms.rkinds
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeCheck.lean: MethodRangeCheck.close

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem MethodRangeCheck.close {ks ms xs} (h : MethodRangeCheck ks ms xs)
    (σ : OpenSurface.Instance ks) :
    xs.map (fun ix => ix.inst σ.val) =
      (xs.map (OpenSurface.closeRange σ.val)).map RangeIx.fixed
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeCheck.lean: MethodRangeCheck.no_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem MethodRangeCheck.no_ranges {ks ms xs} (hk : ms.rkinds = []) :
    MethodRangeCheck ks ms xs ↔ xs = []
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeCheck.lean: MethodRangeCheck.of_fixed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem MethodRangeCheck.of_fixed {ks ms rs} (h : RangesFit rs ms.rkinds) :
    MethodRangeCheck ks ms (rs.map RangeIx.fixed)
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeCheck.lean: method

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def method : MethSig
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeCheck.lean: caller_variable

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem caller_variable : MethodRangeCheck [.host, .path] method [.rvar 1]
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeCheck.lean: wrong_kind

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem wrong_kind : ¬ MethodRangeCheck [.host, .path] method [.rvar 0]
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeCheck.lean: wrong_count

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem wrong_count : ¬ MethodRangeCheck [.path] method []
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeCheck.lean: all_instances

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem all_instances (σ : OpenSurface.Instance [.host, .path]) :
    RangesFit ([RangeIx.rvar 1].map (OpenSurface.closeRange σ.val)) method.rkinds
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: unitTy

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
abbrev unitTy : Ty
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: signature

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def signature : MethSig
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: owner

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def owner : ClassDecl
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: declarations

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def declarations : Declarations
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: builtins

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def builtins : Builtins
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: context

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def context : Ctx
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: telescope

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def telescope : Tel
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: source

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def source : Expr
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: functionType

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def functionType : Ty
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: empty_atoms

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem empty_atoms (ρ : Nat → RangeIx) :
    mapRangeAtoms ρ (fun _ => false) = (fun _ => false)
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: inst_tel

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem inst_tel : signature.instTel [.top] = telescope
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: instantiate_tel

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem instantiate_tel : instantiatedTel telescope [unitTy] [] = telescope
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: unit_annotation

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem unit_annotation (Γ : Ctx) : Ty.Annotation declarations.core [] Γ unitTy
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: tel_annotation

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem tel_annotation (Γ : Ctx) : Ty.Annotation declarations.core [] Γ (.dependentFn telescope)
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: done_annotation

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem done_annotation (Γ : Ctx) :
    Ty.Annotation declarations.core [] Γ (.dependentFn (.done unitTy Eff.empty))
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: fn_annotation

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem fn_annotation (Γ : Ctx) : Ty.Annotation declarations.core [] Γ functionType
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: head_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem head_typed : CallHeadTy declarations builtins Qempty [] context source telescope []
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: one_argument

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem one_argument {Γ0 Γ : Ctx} {k : Nat}
    (hv : Γ[0]? = some (some unitTy)) :
    ValsTel declarations builtins [] Γ0 k Γ [] [.var 0] telescope unitTy Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: value_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem value_typed (op : OpPrim) :
    HasTypeQ declarations builtins op Qempty [] [] context [] none .other source functionType Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: call_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem call_typed (op : OpPrim) :
    HasTypeQ declarations builtins op Qempty [] [] context [] none .other
      (.call source [none] [0] (.cons .unit .nil)) unitTy Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean: pipe_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem pipe_typed (op : OpPrim) :
    HasTypeQ declarations builtins op Qempty [] [] context [] none .other
      (.pipe .unit source) unitTy Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: signature

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def signature : MethSig
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: classDecl

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def classDecl : ClassDecl
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: declarations

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def declarations : Declarations
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: builtins

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def builtins : Builtins
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: typeArg

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def typeArg : Ty
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: rowArg

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def rowArg : Eff
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: context

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def context : Ctx
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: empty_atoms

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem empty_atoms (ρ : Nat → RangeIx) :
    mapRangeAtoms ρ (fun _ => false) = (fun _ => false)
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: open_tel

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem open_tel : openRangeTel [.rvar 0] signature.tel = signature.tel
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: instantiated_tel

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem instantiated_tel : instantiatedTel signature.tel [typeArg, .base .unit] [rowArg] =
    .done (.map (.scoped "Target" .path (.rvar 0)) typeArg) Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: signature_check

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem signature_check : OpenLeafFormation.SignatureCheck declarations.core [.path] [] context
    (openRangeTel [.rvar 0] signature.tel) [.value, .value] [typeArg, .base .unit] [rowArg]
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: rows_check

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem rows_check : OpenLeafFormation.MethodRowsCheck [.path] [] context.length Qempty signature [rowArg]
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: method_head

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem method_head : OpenSurface.CallHeadTy declarations builtins [.path] Qempty [] context
    (.methName (.local 0) "get" [typeArg] [rowArg] [] [] [] [.rvar 0])
    (.done (.map (.scoped "Target" .path (.rvar 0)) typeArg) Eff.empty) []
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: caller_inputs_open

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem caller_inputs_open : ¬ typeArg.RangesScoped 0 ∧ ¬ rowArg.RangesScoped 0
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: resultType

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def resultType : Ty
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: methodExpr

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def methodExpr : Expr
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: result_annotation

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem result_annotation (Γ : Ctx) :
    Ty.AnnotationR declarations.core [.path] [] Γ (.dependentFn (.done resultType Eff.empty))
```

## formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean: method_value

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem method_value (op : OpPrim) {R p} :
    OpenSurface.HasTypeQ declarations builtins [.path] op Qempty [] [] context [] R p
      methodExpr (.fn [] [] resultType Eff.empty) Eff.empty
```

## formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean: CallHeadTy.meth

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem CallHeadTy.meth {D B ks Q C Γ d cl τ cd m ms ss es us names ps}
    (hd : DictEv.HasType D B ks C Γ d (.dict cl τ))
    (hc : D.classes cl = some cd) (hm : cd.methods m = some ms)
    (hn : NamesWF ms.names ms.params) (hs : Satisfies B ks C ss (TypeCtx.constraints ms.tparams))
    (hsc : ms.tel.RangesScoped 0) (hw : ms.tel.WF 0 (ms.tparams.length + 1) 0)
    (hi : Signature D.core ks C Γ ms.tel (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es)
    (hr : MethodRows ks C Γ.length Q ms es) (hk : ms.rkinds = []) :
    CallHeadTy D B ks Q C Γ (.methName d m ss es us names ps)
      (instantiatedTel ms.tel (ss ++ [τ]) es) us
```

## formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean: CallHeadTy.meth_ranges_view

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem CallHeadTy.meth_ranges_view {D B ks Q C Γ d m ss es us names ps xs t ds}
    (h : CallHeadTy D B ks Q C Γ (.methName d m ss es us names ps xs) t ds) :
    ∃ cl τ cd ms,
      DictEv.HasType D B ks C Γ d (.dict cl τ) ∧ D.classes cl = some cd ∧ cd.methods m = some ms ∧
      NamesWF ms.names ms.params ∧ Satisfies B ks C ss (TypeCtx.constraints ms.tparams) ∧
      ms.tel.RangesScoped ms.rkinds.length ∧ ms.tel.WF ms.rkinds.length (ms.tparams.length + 1) 0 ∧
      Signature D.core ks C Γ (openRangeTel xs ms.tel)
        (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es ∧
      MethodRows ks C Γ.length Q ms es ∧ RangeArguments ks xs ms.rkinds ∧
      t = instantiatedTel (openRangeTel xs ms.tel) (ss ++ [τ]) es ∧ ds = us
```

## formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean: CallHeadTy.meth_ranges_nil

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem CallHeadTy.meth_ranges_nil {D B ks Q C Γ d m ss es us names ps xs t ds}
    (h : CallHeadTy D B ks Q C Γ (.methName d m ss es us names ps xs) t ds)
    (hk : ∀ cl cd, D.classes cl = some cd → ∀ ms, cd.methods m = some ms → ms.rkinds = []) :
    xs = []
```

## formal/Benitoite/Release/Refinement/Surface/OpenSurfaceCalls.lean: meth_head_glue_core_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem meth_head_glue_core_ranges {P B ks Q C Γ Γ0 k0 Γ' Φ' L k d cl τ cd m ms ss es us ws r e b ε xs}
    {D : Declarations} {R : Option Ty}
    (hd : DictEv.HasType D B ks C Γ d (.dict cl τ)) (hcl : D.classes cl = some cd)
    (hms : cd.methods m = some ms) (hn : NamesWF ms.names ms.params)
    (hsat : Satisfies B ks C ss (TypeCtx.constraints ms.tparams))
    (hsc : ms.tel.RangesScoped ms.rkinds.length)
    (hw : ms.tel.WF ms.rkinds.length (ms.tparams.length + 1) 0)
    (hsi : Signature D.core ks C Γ (openRangeTel xs ms.tel) (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es)
    (hrows : MethodRows ks C Γ.length Q ms es)
    (hx : RangeArguments ks xs ms.rkinds) (hR : D.Realizes P) (hA : Builtins.ValueAssumptions P B)
    (hm : ShiftMap k 0 Γ Γ') (hm0 : ShiftMap k0 0 Γ0 Γ')
    (hv : ValsTel D B ks C Γ0 k0 Γ' Φ'
      (us.map (fun d => d.toVal.rename (· + k)) ++ ws)
      (Tel.shiftV k 0 (instantiatedTel (openRangeTel xs ms.tel) (ss ++ [τ]) es)) r e)
    (hle : Ty.LeQ D.core Γ' Φ' r b) (hc : Eff.Covers Γ' Φ' ε e)
    (hb : Ty.AnnotationR D.core ks C Γ' b) (σ : Instance ks) :
    HasTypeCQ P B StoreTy.empty Q C (rangeCtx σ.val Γ') Φ' (R.map (rangeTy σ.val))
      ((((CallHead.meth d.toVal m ss es (DictEv.toValList us) xs).rename (· + k)).apply ws).instR σ.val)
      (rangeTy σ.val b) (rangeEff σ.val ε) (rangeLocal σ.val L)
```

## formal/Benitoite/Release/Refinement/Surface/OpenSurfaceSequence.lean: comp_meth_instR_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem comp_meth_instR_ranges (rs : List RangeExpr) (d : Val) (m : MethName) (ts : List Ty)
    (es : List Eff) (vs : List Val) (xs : List RangeIx) :
    (Comp.meth d m ts es vs xs).instR rs =
      .meth (d.instR rs) m (ts.map (rangeTy rs)) (es.map (rangeEff rs))
        (vs.map (Val.instR rs)) (xs.map (fun ix => ix.inst rs))
```

## formal/Benitoite/Release/Refinement/Surface/Program.lean: ImplDecl.wellTyped_no_ranges

旧:

```lean
-- 同名の宣言なし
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
      BodyTy (D.withView (views m)) B op (QTel ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body) ∧
    (∀ s ∈ cd.supers, ∃ u, id.supers s = some u ∧
      DictEv.HasType D B (TypeCtx.values id.tparams) (bindParams [] id.dictTys) u (.dict s id.target))
```

## formal/Benitoite/Release/Refinement/Surface/Program.lean: ImplDecl.WellTyped.desugar

旧:

```lean
theorem ImplDecl.WellTyped.desugar {D op id views} (h : ImplDecl.WellTyped D B op id views)
    (hR : ∀ v, (D.withView v).Realizes P) (hD : D.Realizes P)
    (hA : Builtins.ValueAssumptions P B)
    (hkr : ∀ cl cd, D.classes cl = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = []) :
    Refinement.ImplDecl.WellTyped P B (desugarImpl op id)
```

新:

```lean
theorem ImplDecl.WellTyped.desugar {D op id views} (h : ImplDecl.WellTyped D B op id views)
    (hR : ∀ v, (D.withView v).Realizes P) (hD : D.Realizes P)
    (hA : Builtins.ValueAssumptions P B) :
    Refinement.ImplDecl.WellTyped P B (desugarImpl op id)
```

## formal/Benitoite/Release/Refinement/Surface/Program.lean: ImplDecl.WellTyped.desugar_no_ranges

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem ImplDecl.WellTyped.desugar_no_ranges {D op id views} (h : ImplDecl.WellTyped D B op id views)
    (hR : ∀ v, (D.withView v).Realizes P) (hD : D.Realizes P)
    (hA : Builtins.ValueAssumptions P B)
    (_hkr : ∀ cl cd, D.classes cl = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = []) :
    Refinement.ImplDecl.WellTyped P B (desugarImpl op id)
```

## formal/Benitoite/Release/Refinement/Surface/Rules.lean: CallHeadTy.meth

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem CallHeadTy.meth {D B Q C Γ d cl τ cd m ms ss es us names ps}
    (hd : DictEv.HasType D B C Γ d (.dict cl τ)) (hc : D.classes cl = some cd)
    (hm : cd.methods m = some ms) (hn : NamesWF ms.names ms.params)
    (hs : SatAll B C ss (TypeCtx.constraints ms.tparams))
    (hi : SignatureInstance D.core C Γ ms.tel
      (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es)
    (hr : MethodRowsAdmissible C Γ.length Q ms es) (hkr : ms.rkinds = []) :
    CallHeadTy D B Q C Γ (.methName d m ss es us names ps) (instantiatedTel ms.tel (ss ++ [τ]) es) us
```

## formal/Benitoite/Release/Refinement/Surface/Rules.lean: CallHeadTy.meth_ranges_view

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem CallHeadTy.meth_ranges_view {D B Q C Γ d m ss es us names ps xs t ds}
    (h : CallHeadTy D B Q C Γ (.methName d m ss es us names ps xs) t ds) :
    ∃ cl τ cd ms rs,
      DictEv.HasType D B C Γ d (.dict cl τ) ∧ D.classes cl = some cd ∧ cd.methods m = some ms ∧
      NamesWF ms.names ms.params ∧ SatAll B C ss (TypeCtx.constraints ms.tparams) ∧
      SignatureInstance D.core C Γ (ms.instTel rs)
        (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es ∧
      MethodRowsAdmissible C Γ.length Q ms es ∧ RangesFit rs ms.rkinds ∧
      xs = rs.map RangeIx.fixed ∧ t = instantiatedTel (ms.instTel rs) (ss ++ [τ]) es ∧ ds = us
```

## formal/Benitoite/Release/Refinement/Surface/Rules.lean: CallHeadTy.meth_ranges_nil

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem CallHeadTy.meth_ranges_nil {D B Q C Γ d m ss es us names ps xs t ds}
    (h : CallHeadTy D B Q C Γ (.methName d m ss es us names ps xs) t ds)
    (hk : ∀ cl cd, D.classes cl = some cd → ∀ ms, cd.methods m = some ms → ms.rkinds = []) :
    xs = []
```

## formal/Benitoite/Release/Refinement/Surface/Rules.lean: CallHeadTy.meth_no_ranges_view

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem CallHeadTy.meth_no_ranges_view {D B Q C Γ d m ss es us names ps t ds}
    (h : CallHeadTy D B Q C Γ (.methName d m ss es us names ps) t ds) :
    ∃ cl τ cd ms,
      DictEv.HasType D B C Γ d (.dict cl τ) ∧ D.classes cl = some cd ∧ cd.methods m = some ms ∧
      NamesWF ms.names ms.params ∧ SatAll B C ss (TypeCtx.constraints ms.tparams) ∧
      SignatureInstance D.core C Γ ms.tel
        (TypeCtx.kinds ms.tparams ++ [cd.argumentKind]) (ss ++ [τ]) es ∧
      MethodRowsAdmissible C Γ.length Q ms es ∧ ms.rkinds = [] ∧
      t = instantiatedTel ms.tel (ss ++ [τ]) es ∧ ds = us
```
