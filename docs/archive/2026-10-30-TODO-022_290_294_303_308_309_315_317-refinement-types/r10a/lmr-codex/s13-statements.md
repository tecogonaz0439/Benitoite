# 段13の定義と補題の旧・新

基準 `db211208c`。新規宣言には旧の同名宣言は無い。

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean: checkBodyTel_congr

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem checkBodyTel_congr {f g : BlockChecker} {q rows C path body}
    (he : ∀ Γ Φ a e, f q rows C Γ Φ path body a e = g q rows C Γ Φ path body a e)
    (t : Tel) (Γ : Ctx) (Φ : List Pred) :
    checkBodyTel f q rows C Γ Φ path t body = checkBodyTel g q rows C Γ Φ path t body
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean: methodInput

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def methodInput (q : Check.Input) (i : ImplName) (m : MethName)
    (ms : MethSig) (view : CoverageView) : Check.Input
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean: methodInput_sound

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem methodInput_sound {q i m ms view} (h : q.Sound) : (methodInput q i m ms view).Sound
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean: RangeBodyCheckerSound

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def RangeBodyCheckerSound (check : BlockChecker) : Prop
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean: checkMethods_body

旧:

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

新:

```lean
private theorem checkMethods_body {check : BlockChecker} (hs : RangeBodyCheckerSound check)
    {q i path id cd views m ms} (hq : q.Sound) (hi : ImplSupport q id)
    (hcomplete : CheckVariance.CtorsComplete q.D.core q.ctorNames)
    (hcd : q.D.classes id.cls = some cd) (hm : cd.methods m = some ms) (hn : m ∈ q.methods)
    (h : checkMethods check q i path id cd views = true) :
    ∃ body, id.methods m = some body ∧ NamesWF ms.names ms.params ∧
      BodyTyR (q.D.withView (views m)) q.B q.opPrim (QTel ms.tel) ms.rkinds (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean: checkMethods_body_closed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem checkMethods_body_closed {check : BlockChecker} (hs : BlockCheckerSound check)
    {q i path id cd views m ms} (hq : q.Sound) (hi : ImplSupport q id)
    (hk : ms.rkinds = []) (hcd : q.D.classes id.cls = some cd) (hm : cd.methods m = some ms) (hn : m ∈ q.methods)
    (h : checkMethods check q i path id cd views = true) :
    ∃ body, id.methods m = some body ∧ NamesWF ms.names ms.params ∧
      BodyTyR (q.D.withView (views m)) q.B q.opPrim (QTel ms.tel) ms.rkinds (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (Ty.shift ms.tparams.length 0))) []
        (Tel.shiftV id.dictTys.length 0 (Tel.bind (typeEnvAt ms.tparams.length [id.target] []) ms.tel)) body
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean: checkImplWith_ranges_sound

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem checkImplWith_ranges_sound {check : BlockChecker} (hs : RangeBodyCheckerSound check) {q i path id views}
    (hq : q.Sound) (hi : ImplSupport q id) (hn : ImplNamesComplete q id)
    (hcomplete : CheckVariance.CtorsComplete q.D.core q.ctorNames)
    (h : checkImplWith check q i path id views = .ok ()) : id.WellTyped q.D q.B q.opPrim views
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean: checkImplWith_sound

旧:

```lean
theorem checkImplWith_sound {check : BlockChecker} (hs : BlockCheckerSound check) {q i path id views}
    (hq : q.Sound) (hi : ImplSupport q id) (hn : ImplNamesComplete q id)
    (h : checkImplWith check q i path id views = .ok ()) : id.WellTyped q.D q.B q.opPrim views
```

新:

```lean
theorem checkImplWith_sound {check : BlockChecker} (hs : BlockCheckerSound check) {q i path id views}
    (hq : q.Sound) (hi : ImplSupport q id) (hn : ImplNamesComplete q id)
    (hk : ∀ cd, q.D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = [])
    (h : checkImplWith check q i path id views = .ok ()) : id.WellTyped q.D q.B q.opPrim views
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: methodBodyResult

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def methodBodyResult (q : Check.Input) (rows : List Bool) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred)
    (path : List Nat) (body : Block) (a : Ty) (e : Eff) : Check.Result Unit
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: methodBodyChecker

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def methodBodyChecker : BlockChecker
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: methodBodyTelResult

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def methodBodyTelResult (q : Check.Input) (rows : List Bool) (C : TypeCtx)
    (Γ : Ctx) (Φ : List Pred) (path : List Nat) : Tel → Block → Check.Result Unit
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: MethodBodyTelStopped

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def MethodBodyTelStopped (q : Check.Input) (rows : List Bool) (C : TypeCtx)
    (Γ : Ctx) (Φ : List Pred) (path : List Nat) (t : Tel) (body : Block) : Prop
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: checkImpl_ranges_ok

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem checkImpl_ranges_ok {q i path id views} (h : checkImpl q i path id views = .ok ()) :
    checkImplWith methodBodyChecker q i path id views = .ok ()
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: checkImpl_ok

旧:

```lean
theorem checkImpl_ok {q i path id views} (h : checkImpl q i path id views = .ok ()) :
    checkImplWith bodyChecker q i path id views = .ok ()
```

新:

```lean
theorem checkImpl_ok {q i path id views}
    (hk : ∀ cd, q.D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = [])
    (h : checkImpl q i path id views = .ok ()) :
    checkImplWith bodyChecker q i path id views = .ok ()
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: methodBodyResult_unknown

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem methodBodyResult_unknown {q rows C Γ Φ path body a e error}
    (h : methodBodyResult q rows C Γ Φ path body a e = .error error) (hu : error.kind = .unknown) :
    MethodBodyTelStopped q rows C Γ Φ path (.done a e) body
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: methodBodyTelResult_unknown

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem methodBodyTelResult_unknown {q rows C Γ Φ path t body error}
    (h : methodBodyTelResult q rows C Γ Φ path t body = .error error) (hu : error.kind = .unknown) :
    MethodBodyTelStopped q rows C Γ Φ path t body
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarations.lean: methodsResult_unknown

旧:

```lean
private theorem methodsResult_unknown {q i path id cd views methods error}
    (h : methodsResult q i path id cd views methods = .error error) (hu : error.kind = .unknown) :
    ∃ m ∈ methods, ∃ ms body, cd.methods m = some ms ∧ id.methods m = some body ∧
      BodyTelStopped {q with D := q.D.withView (views m), proofSteps := q.methodSteps i m}
        (telQ ms.neffs ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (shiftType q ms.tparams.length))) []
        (path ++ [q.methods.idxOf m]) (methodTel q id ms) body
```

新:

```lean
private theorem methodsResult_unknown {q i path id cd views methods error}
    (h : methodsResult q i path id cd views methods = .error error) (hu : error.kind = .unknown) :
    ∃ m ∈ methods, ∃ ms body, cd.methods m = some ms ∧ id.methods m = some body ∧
      MethodBodyTelStopped (methodInput q i m ms (views m))
        (telQ ms.neffs ms.tel) (ms.tparams ++ TypeCtx.values id.tparams)
        (bindParams [] (id.dictTys.map (shiftType q ms.tparams.length))) []
        (path ++ [q.methods.idxOf m]) (methodTel q id ms) body
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationsSound.lean: methodBodyTel_open_sound

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem methodBodyTel_open_sound {q rows C Γ Φ path t body}
    (hk : q.formation.rangeKinds ≠ []) (hq : q.Sound)
    (hcomplete : CheckVariance.CtorsComplete q.D.core q.ctorNames)
    (hΓ : CheckFormation.CtxSupport q.formation.atoms Γ)
    (ht : t.Support (· ∈ q.formation.atoms)) (hb : Check.BlockSupport q body)
    (h : checkBodyTel methodBodyChecker q rows C Γ Φ path t body = true) :
    OpenSurface.BodyTy q.D q.B q.formation.rangeKinds q.opPrim (CheckAdmissible.NoFailCtxOf rows) C Γ Φ t body
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationsSound.lean: methodBodyTel_sound

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem methodBodyTel_sound : RangeBodyCheckerSound methodBodyChecker
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationsSound.lean: checkImpl_sound

旧:

```lean
theorem checkImpl_sound {q i path id views} (hq : q.Sound) (hi : ImplSupport q id)
    (hn : ImplNamesComplete q id)
    (h : checkImpl q i path id views = .ok ()) : id.WellTyped q.D q.B q.opPrim views
```

新:

```lean
theorem checkImpl_sound {q i path id views} (hq : q.Sound) (hi : ImplSupport q id)
    (hn : ImplNamesComplete q id)
    (hcomplete : CheckVariance.CtorsComplete q.D.core q.ctorNames)
    (h : checkImpl q i path id views = .ok ()) : id.WellTyped q.D q.B q.opPrim views
```

## formal/Benitoite/Release/Refinement/Surface/CheckDeclarationsSound.lean: checkImpl_no_ranges_sound

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem checkImpl_no_ranges_sound {q i path id views} (hq : q.Sound) (hi : ImplSupport q id)
    (hn : ImplNamesComplete q id)
    (hk : ∀ cd, q.D.classes id.cls = some cd → ∀ m ms, cd.methods m = some ms → ms.rkinds = [])
    (h : checkImpl q i path id views = .ok ()) : id.WellTyped q.D q.B q.opPrim views
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: pathTy

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def pathTy (ix : RangeIx) : Ty
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: method

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def method : MethSig
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: classDecl

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def classDecl : ClassDecl
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: declarations

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def declarations : Declarations
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: builtins

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def builtins : Builtins
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: input

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def input : Check.Input
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: implementation

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def implementation : ImplDecl
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: implementation_checked

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem implementation_checked : checkImpl input "paths" [] implementation = .ok ()
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: input_sound

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem input_sound : input.Sound
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: implementation_support

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem implementation_support : ImplSupport input implementation
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: implementation_names

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
private theorem implementation_names : ImplNamesComplete input implementation
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: implementation_typed

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem implementation_typed : implementation.WellTyped input.D input.B input.opPrim
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: name

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def name (xs : List RangeIx) (ix : RangeIx) : Expr
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: closedName

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def closedName : Expr
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: callerCtx

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def callerCtx : Ctx
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: closed_name_checked

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem closed_name_checked :
    (Check.checkExpr input [] callerCtx [] none .other [] closedName).toBool = true
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: wrong_ranges_rejected

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem wrong_ranges_rejected :
    CheckArguments.head input.formation input.D input.B input.satDec input.admitsDec input.admitsRDec [] [] callerCtx []
      (name [] (.fixed .top)) (.method "Paths" (.base .unit) .local) = none ∧
    CheckOpenArguments.head {input.formation with rangeKinds := [.host]} input.D input.builtinSource
      input.satDec input.admitsDec input.admitsRDec [] [] callerCtx []
      (name [.rvar 0] (.rvar 0)) (.method "Paths" (.base .unit) .local) = none
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: caller

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def caller : Def
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: open_caller_checked

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem open_caller_checked : checkDef input [] caller = .ok ()
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: call_forms_checked

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem call_forms_checked :
    let Γ
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: materials

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
def materials : CheckTables.Materials
```

## formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean: program_checked

旧:

```lean
-- 同名の宣言なし
```

新:

```lean
theorem program_checked :
    CheckTables.checkProgram (materials.input input) materials.program = .ok () ∧
    CheckTables.NamesComplete (materials.input input) materials.program
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenDeclarations.lean: bodyResult_sound

旧:

```lean
private theorem bodyResult_sound {q rows C Γ Φ path body a e}
    (hq : CheckOpen.OpenSound q) (hΓ : CheckFormation.CtxSupport q.formation.atoms Γ)
    (hb : Check.BlockSupport q body) (ha : a.Support (· ∈ q.formation.atoms))
    (he : e.Support (· ∈ q.formation.atoms)) (h : bodyResult q rows C Γ Φ path body a e = .ok ()) :
    OpenSurface.HasBlockQ q.D q.B q.formation.rangeKinds q.opPrim (NoFailCtxOf rows) [] C Γ Φ
      (some a) .tail body a e
```

新:

```lean
theorem bodyResult_sound {q rows C Γ Φ path body a e}
    (hq : CheckOpen.OpenSound q) (hΓ : CheckFormation.CtxSupport q.formation.atoms Γ)
    (hb : Check.BlockSupport q body) (ha : a.Support (· ∈ q.formation.atoms))
    (he : e.Support (· ∈ q.formation.atoms)) (h : bodyResult q rows C Γ Φ path body a e = .ok ()) :
    OpenSurface.HasBlockQ q.D q.B q.formation.rangeKinds q.opPrim (NoFailCtxOf rows) [] C Γ Φ
      (some a) .tail body a e
```

## formal/Benitoite/Release/Refinement/Surface/CheckOpenDeclarations.lean: bodyResult_unknown

旧:

```lean
private theorem bodyResult_unknown {q rows C Γ Φ path body a e error}
    (h : bodyResult q rows C Γ Φ path body a e = .error error) (hu : error.kind = .unknown) :
    InferenceStopped q
      (CheckOpenInfer.inferBlockExpected q ⟨q.logicCertificates⟩ rows [] C Γ Φ (some a) .tail path body a e)
```

新:

```lean
theorem bodyResult_unknown {q rows C Γ Φ path body a e error}
    (h : bodyResult q rows C Γ Φ path body a e = .error error) (hu : error.kind = .unknown) :
    InferenceStopped q
      (CheckOpenInfer.inferBlockExpected q ⟨q.logicCertificates⟩ rows [] C Γ Φ (some a) .tail path body a e)
```

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: checkOpen_methName_nonempty_ranges（廃止）

旧:

```lean
theorem checkOpen_methName_nonempty_ranges {q D source sat admits admitsR rows C Γ path d m ts es ds ns ps r rs}
    (g : CheckArguments.HeadGuide) :
    CheckOpenArguments.head q D source sat admits admitsR rows C Γ path
      (.methName d m ts es ds ns ps (r :: rs)) g = none
```

新: メソッドの非空checkerの受理拡張により成り立たない暫定の拒否補題を廃止。CheckMethodRangeExamplesの実際の受理・不正範囲の拒否へ置き換えた。

## formal/Benitoite/Release/Refinement/Surface/RangeCheckBoundary.lean: check_methName_nonempty_ranges（廃止）

旧:

```lean
theorem check_methName_nonempty_ranges {q D B sat admits admitsR rows C Γ path d m ts es ds ns ps r rs}
    (g : CheckArguments.HeadGuide) :
    CheckArguments.head q D B sat admits admitsR rows C Γ path
      (.methName d m ts es ds ns ps (r :: rs)) g = none
```

新: メソッドの非空checkerの受理拡張により成り立たない暫定の拒否補題を廃止。CheckMethodRangeExamplesの実際の受理・不正範囲の拒否へ置き換えた。
