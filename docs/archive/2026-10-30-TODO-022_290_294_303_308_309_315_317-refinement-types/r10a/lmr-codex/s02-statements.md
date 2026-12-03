# 段02の新規の言明

基準は `d0ef9748102569d1229177dd48cb8d5f65ba2c69`。以下の宣言は全て新規であり、旧版に同名の言明は無い。既存の定義・規則・補題の署名は変えていない。署名は実際に型検査したソースから抽出した。暗黙引数と名前空間を除き、省略記号は使っていない。

`AnnotationNormalizeTyping` の私用の `NormalMap` は、正規形の一致と元の継続位置に対する対象文脈の継続の存在を要求する。供給元は文脈の構造だけであり、信頼条件ではない。`value_normal` 等は型・return契約・局所kindを正規化する内部補題、`value_exact/comp_exact` 等は公開する元の型・文脈を保つ証明である。`failure_exact` と公開の失敗節の補題だけは、構文の `.fail E` の正規化に合わせて判断の失敗型を `E.norm` にする。計算の公開結論では元の効果を保つ。

## AnnotationNormalizeTyping

### substTyValues_identity

旧: 無し。新:

```lean
private theorem substTyValues_identity : substTyValues Val.var = Ty.norm
```

### satAll_norm

旧: 無し。新:

```lean
private theorem satAll_norm {B C ts ks} (h : SatAll B C ts ks) :
    SatAll B C (ts.map Ty.norm) ks
```

### list_length

旧: 無し。新:

```lean
private theorem list_length (vs : List Val) :
    (Val.mapRangesListN RangeIx.rvar vs).length = vs.length
```

### NormalMap

旧: 無し。新:

```lean
private structure NormalMap (Γ Δ : Ctx) : Prop where
  eq : Γ.NormEq Δ
  cont : ∀ (i : Nat) (b t : Ty) (e : Eff), Γ[i]? = some (some (.cont b t e)) →
    ∃ (b' t' : Ty) (e' : Eff), Δ[i]? = some (some (.cont b' t' e'))
```

### NormalMap.refl

旧: 無し。新:

```lean
private theorem NormalMap.refl (Γ : Ctx) : NormalMap Γ Γ
```

### NormalMap.hide

旧: 無し。新:

```lean
private theorem NormalMap.hide {Γ Δ} (h : NormalMap Γ Δ) :
    NormalMap (hideConts Γ) (hideConts Δ)
```

### NormalMap.params

旧: 無し。新:

```lean
private theorem NormalMap.params {Γ Δ} (h : NormalMap Γ Δ) (ps : List Ty) :
    NormalMap (bindParams Γ ps) (bindParams Δ (ps.map Ty.norm))
```

### NormalMap.one

旧: 無し。新:

```lean
private theorem NormalMap.one {Γ Δ} (h : NormalMap Γ Δ) (a : Ty) :
    NormalMap (Γ.extend a) (Δ.extend a.norm)
```

### NormalMap.none

旧: 無し。新:

```lean
private theorem NormalMap.none {Γ Δ} (h : NormalMap Γ Δ) :
    NormalMap Γ.extendNone Δ.extendNone
```

### NormalMap.annotation

旧: 無し。新:

```lean
private theorem NormalMap.annotation {Γ Δ} (h : NormalMap Γ Δ) {P C a} {B : Builtins}
    (ha : Ty.Annotation P C Γ a) : Ty.Annotation P C Δ a.norm
```

### NormalMap.telAnnotation

旧: 無し。新:

```lean
private theorem NormalMap.telAnnotation {Γ Δ} (h : NormalMap Γ Δ) {P C t} {B : Builtins}
    (ha : Ty.Annotation P C Γ (.dependentFn t)) :
    Ty.Annotation P C Δ (.dependentFn t.norm)
```

### NormalMap.signature

旧: 無し。新:

```lean
private theorem NormalMap.signature {Γ Δ} (h : NormalMap Γ Δ) {P C t ks ts es} {B : Builtins}
    (hi : SignatureInstance P C Γ t ks ts es) :
    SignatureInstance P C Δ t ks (ts.map Ty.norm) (es.map Eff.norm)
```

### rowTransport_norm

旧: 無し。新:

```lean
private theorem rowTransport_norm {Q Q' es} (h : RowTransport Q Q' es) :
    RowTransport Q Q' (es.map Eff.norm)
```

### admissible_norm

旧: 無し。新:

```lean
private theorem admissible_norm {B C nv tps ne Q Q' ts es e}
    (h : Admissible B C nv tps ne Q Q' ts es e) :
    Admissible B C nv tps ne Q Q' (ts.map Ty.norm) (es.map Eff.norm) e
```

### methodRows_norm

旧: 無し。新:

```lean
private theorem methodRows_norm {C nv Q ms es} (h : MethodRowsAdmissible C nv Q ms es) :
    MethodRowsAdmissible C nv Q ms (es.map Eff.norm)
```

### NormalMap.shiftE

旧: 無し。新:

```lean
private theorem NormalMap.shiftE {Γ Δ} (h : NormalMap Γ Δ) (k : Nat) :
    NormalMap (Γ.shiftE k) (Δ.shiftE k)
```

### NormalMap.fixedOne

旧: 無し。新:

```lean
private theorem NormalMap.fixedOne {Γ Δ} (h : NormalMap Γ Δ) (a : Ty) :
    NormalMap (Γ.extend a) (Δ.extend a)
```

### NormalMap.transport

旧: 無し。新:

```lean
private theorem NormalMap.transport {Γ Δ} (h : NormalMap Γ Δ) (Φ : List Pred) :
    Transport (renEnv id) Γ Φ Δ Φ
```

### NormalMap.le

旧: 無し。新:

```lean
private theorem NormalMap.le {Γ Δ} (h : NormalMap Γ Δ) {P Φ a b}
    (ha : Ty.LeQ P Γ Φ a b) : Ty.LeQ P Δ Φ a.norm b.norm
```

### NormalMap.covers

旧: 無し。新:

```lean
private theorem NormalMap.covers {Γ Δ} (_h : NormalMap Γ Δ) {Φ e f}
    (he : Eff.Covers Γ Φ e f) : Eff.Covers Δ Φ e.norm f.norm
```

### norm_return_shift

旧: 無し。新:

```lean
private theorem norm_return_shift (R : Option Ty) (k : Nat) :
    (R.map Ty.norm).map (Ty.shiftV k 0) = (R.map (Ty.shiftV k 0)).map Ty.norm
```

### norm_return_poly

旧: 無し。新:

```lean
private theorem norm_return_poly (R : Option Ty) (k n : Nat) :
    (R.map Ty.norm).map (fun a => (shiftTypes k 0 a).shiftV n 0) =
      (R.map (fun a => (shiftTypes k 0 a).shiftV n 0)).map Ty.norm
```

### norm_local_extend

旧: 無し。新:

```lean
private theorem norm_local_extend (L : LocalCtx) (n : Nat) :
    (localExtend n L).map (Option.map BuilderKind.norm) =
      localExtend n (L.map (Option.map BuilderKind.norm))
```

### norm_local_builder

旧: 無し。新:

```lean
private theorem norm_local_builder (L : LocalCtx) (k : BuilderKind) :
    (LocalCtx.extend (some (renameKind (shiftIndex 1 0) k)) L).map (Option.map BuilderKind.norm) =
      LocalCtx.extend (some (renameKind (shiftIndex 1 0) k.norm)) (L.map (Option.map BuilderKind.norm))
```

### local_kind_norm

旧: 無し。新:

```lean
private theorem local_kind_norm {Ψ L r k} (h : LocalRef.HasKind Ψ L r k) :
    LocalRef.HasKind Ψ (L.map (Option.map BuilderKind.norm)) r k.norm
```

### normal_tel_bind

旧: 無し。新:

```lean
private theorem normal_tel_bind (rest : Tel) (v : Val) :
    Tel.bind (Tel.argumentsEnv (v.mapRangesN RangeIx.rvar)) rest.norm =
      Tel.bind (Tel.argumentsEnv v) rest
```

### NormalMap.extend

旧: 無し。新:

```lean
private theorem NormalMap.extend {Γ Δ} (h : NormalMap Γ Δ) (a b : Ty)
    (he : a.norm = b.norm)
    (hc : ∀ x y e, a = .cont x y e → ∃ x' y' e', b = .cont x' y' e') :
    NormalMap (Γ.extend a) (Δ.extend b)
```

### NormalMap.fixedMany

旧: 無し。新:

```lean
private theorem NormalMap.fixedMany {Γ Δ} (h : NormalMap Γ Δ) (ps : List Ty) :
    NormalMap (Γ.extendMany ps) (Δ.extendMany ps)
```

### NormalMap.clause

旧: 無し。新:

```lean
private theorem NormalMap.clause {Γ Δ} (h : NormalMap Γ Δ) (sg : OpSig) (t : Ty) (e : Eff) :
    NormalMap (sg.context Γ t e) (sg.context Δ t.norm e.norm)
```

### NormalMap.failure

旧: 無し。新:

```lean
private theorem NormalMap.failure {Γ Δ} (h : NormalMap Γ Δ) (E : Ty) :
    NormalMap (failureContext Γ E) (failureContext Δ E.norm)
```

### NormalMap.facts

旧: 無し。新:

```lean
private theorem NormalMap.facts {Γ Δ} (h : NormalMap Γ Δ) {P C Φ} {B : Builtins}
    (hf : FactsWF P C Γ Φ) : FactsWF P C Δ Φ
```

### arguments_normalize

旧: 無し。新:

```lean
private theorem arguments_normalize (t : Tel) (vs : List Val) :
    Tel.arguments t (Val.mapRangesListN RangeIx.rvar vs) = Tel.arguments t vs
```

### normalized_arguments

旧: 無し。新:

```lean
private theorem normalized_arguments {t vs as a e}
    (h : Tel.arguments t vs = some (as,a,e)) :
    Tel.arguments t (Val.mapRangesListN RangeIx.rvar vs) = some (as.map Ty.norm,a.norm,e.norm)
```

### unguarded_normalize

旧: 無し。新:

```lean
private theorem unguarded_normalize (arms : List Arm) :
    unguardedPats (Arm.mapRangesListN RangeIx.rvar arms) = unguardedPats arms
```

### handled_normalize

旧: 無し。新:

```lean
private theorem handled_normalize (P : Program) (B : Builtins) (cs : List Clause) :
    handled P B (Clause.mapRangesListN RangeIx.rvar cs) = handled P B cs
```

### eff_test_norm

旧: 無し。新:

```lean
private theorem eff_test_norm (e : Eff) (a : Atom) : e.norm.test a = e.test a
```

### norm_singleFail

旧: 無し。新:

```lean
private theorem norm_singleFail (a : Ty) : (Eff.singleFail a).norm = Eff.singleFail a.norm
```

### union_mem

旧: 無し。新:

```lean
private theorem union_mem (e f : Eff) (a : Atom) :
    (e.union f).mem a ↔ e.mem a ∨ f.mem a
```

### union_memFail

旧: 無し。新:

```lean
private theorem union_memFail (e f : Eff) (t : Ty) :
    (e.union f).memFail t ↔ e.memFail t ∨ f.memFail t
```

### norm_union

旧: 無し。新:

```lean
private theorem norm_union (e f : Eff) : (e.union f).norm = e.norm.union f.norm
```

### union_norm_left

旧: 無し。新:

```lean
private theorem union_norm_left (e f : Eff) : e.norm.union f = e.union f
```

### union_norm_right

旧: 無し。新:

```lean
private theorem union_norm_right (e f : Eff) : e.union f.norm = e.union f
```

### instTel_norm

旧: 無し。新:

```lean
private theorem instTel_norm (t : Tel) (ts : List Ty) (es : List Eff) :
    instantiatedTel t (ts.map Ty.norm) (es.map Eff.norm) = instantiatedTel t ts es
```

### instTel_norm_nil

旧: 無し。新:

```lean
private theorem instTel_norm_nil (t : Tel) (ts : List Ty) :
    instantiatedTel t (ts.map Ty.norm) [] = instantiatedTel t ts []
```

### kind_contents_norm

旧: 無し。新:

```lean
private theorem kind_contents_norm (k : BuilderKind) : k.norm.contents = k.contents.norm
```

### kind_parameters_norm

旧: 無し。新:

```lean
private theorem kind_parameters_norm (k : BuilderKind) (op : BuilderOp) :
    op.parameters k.norm = (op.parameters k).map Ty.norm
```

### kind_result_norm

旧: 無し。新:

```lean
private theorem kind_result_norm (k : BuilderKind) (op : BuilderOp) :
    op.resultType k.norm = (op.resultType k).norm
```

### value_normal

旧: 無し。新:

```lean
private theorem value_normal {P B Ψ Q C Γ Φ v a}
      (h : HasTypeVQ P B Ψ Q C Γ Φ v a)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {Δ}
      (hm : NormalMap Γ Δ) :
      HasTypeVQ P B Ψ Q C Δ Φ (v.mapRangesN RangeIx.rvar) a.norm
```

### values_normal

旧: 無し。新:

```lean
private theorem values_normal {P B Ψ Q C Γ Φ vs as}
      (h : HasTypeVsQ P B Ψ Q C Γ Φ vs as)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {Δ} (hm : NormalMap Γ Δ) :
      HasTypeVsQ P B Ψ Q C Δ Φ (Val.mapRangesListN RangeIx.rvar vs) (as.map Ty.norm)
```

### each_normal

旧: 無し。新:

```lean
private theorem each_normal {P B Ψ Q C Γ Φ vs a}
      (h : HasTypeEachQ P B Ψ Q C Γ Φ vs a)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {Δ} (hm : NormalMap Γ Δ) :
      HasTypeEachQ P B Ψ Q C Δ Φ (Val.mapRangesListN RangeIx.rvar vs) a.norm
```

### comp_normal

旧: 無し。新:

```lean
private theorem comp_normal {P B Ψ Q C Γ Φ R m a e L}
      (h : HasTypeCQ P B Ψ Q C Γ Φ R m a e L)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {Δ} (hm : NormalMap Γ Δ) :
      HasTypeCQ P B Ψ Q C Δ Φ (R.map Ty.norm) (m.mapRangesN RangeIx.rvar) a.norm e.norm
        (L.map (Option.map BuilderKind.norm))
```

### telArgs_normal

旧: 無し。新:

```lean
private theorem telArgs_normal {P B Ψ Q C Γ Φ vs t a e}
      (h : HasTypeTelArgsQ P B Ψ Q C Γ Φ vs t a e)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {Δ} (hm : NormalMap Γ Δ) :
      HasTypeTelArgsQ P B Ψ Q C Δ Φ (Val.mapRangesListN RangeIx.rvar vs) t.norm a.norm e.norm
```

### telBody_normal

旧: 無し。新:

```lean
private theorem telBody_normal {P B Ψ Q C Γ Φ t body}
      (h : TelBodyTy P B Ψ Q C Γ Φ t body)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {Δ} (hm : NormalMap Γ Δ) :
      TelBodyTy P B Ψ Q C Δ Φ t.norm (body.mapRangesN RangeIx.rvar)
```

### arms_normal

旧: 無し。新:

```lean
private theorem arms_normal {P B Ψ Q C Γ Φ R obs arms a b e L}
      (h : HasTypeArmsQ P B Ψ Q C Γ Φ R obs arms a b e L)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {Δ} (hm : NormalMap Γ Δ) :
      HasTypeArmsQ P B Ψ Q C Δ Φ (R.map Ty.norm) obs (Arm.mapRangesListN RangeIx.rvar arms)
        a.norm b.norm e.norm (L.map (Option.map BuilderKind.norm))
```

### clauses_normal

旧: 無し。新:

```lean
private theorem clauses_normal {P B Ψ Q C Γ Φ R eb cs t e L}
      (h : HasTypeClausesQ P B Ψ Q C Γ Φ R eb cs t e L)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {Δ} (hm : NormalMap Γ Δ) :
      HasTypeClausesQ P B Ψ Q C Δ Φ (R.map Ty.norm) eb.norm (Clause.mapRangesListN RangeIx.rvar cs)
        t.norm e.norm (L.map (Option.map BuilderKind.norm))
```

### failure_normal

旧: 無し。新:

```lean
private theorem failure_normal {P B Ψ Q C Γ Φ E R cs t e L}
      (h : HasFailureClause P B Ψ Q C Γ Φ E R cs t e L)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {Δ} (hm : NormalMap Γ Δ) :
      HasFailureClause P B Ψ Q C Δ Φ E.norm (R.map Ty.norm) (Clause.mapRangesListN RangeIx.rvar cs)
        t.norm e.norm (L.map (Option.map BuilderKind.norm))
```

### atCall_normal

旧: 無し。新:

```lean
private theorem atCall_normal {P B Ψ Q C Γ Φ kind name shape bases pattern input index}
      (h : AtCallAdmissible P B Ψ Q C Γ Φ kind name shape bases pattern input index)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {Δ} (hm : NormalMap Γ Δ) :
      AtCallAdmissible P B Ψ Q C Δ Φ kind name shape (bases.map Val.normAnnotations)
        (pattern.mapRangesN RangeIx.rvar) (input.mapRangesN RangeIx.rvar) index
```

### value_exact

旧: 無し。新:

```lean
private theorem value_exact {P B Ψ Q C Γ Φ v a}
    (h : HasTypeVQ P B Ψ Q C Γ Φ v a)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    HasTypeVQ P B Ψ Q C Γ Φ (v.mapRangesN RangeIx.rvar) a
```

### values_exact

旧: 無し。新:

```lean
private theorem values_exact {P B Ψ Q C Γ Φ vs as}
    (h : HasTypeVsQ P B Ψ Q C Γ Φ vs as)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    HasTypeVsQ P B Ψ Q C Γ Φ (Val.mapRangesListN RangeIx.rvar vs) as
```

### each_exact

旧: 無し。新:

```lean
private theorem each_exact {P B Ψ Q C Γ Φ vs a}
    (h : HasTypeEachQ P B Ψ Q C Γ Φ vs a)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    HasTypeEachQ P B Ψ Q C Γ Φ (Val.mapRangesListN RangeIx.rvar vs) a
```

### values_types_normal

旧: 無し。新:

```lean
private theorem values_types_normal {P B Ψ Q C Γ Φ vs as}
    (h : HasTypeVsQ P B Ψ Q C Γ Φ vs as) :
    HasTypeVsQ P B Ψ Q C Γ Φ vs (as.map Ty.norm)
```

### upSubst_identity

旧: 無し。新:

```lean
private theorem upSubst_identity (n : Nat) : upSubst n Val.var = Val.var
```

### upLocal_identity

旧: 無し。新:

```lean
private theorem upLocal_identity (n : Nat) : upLocalSubst n LocalRef.bound = LocalRef.bound
```

### local_identity

旧: 無し。新:

```lean
private theorem local_identity (Ψ : StoreTy) (L : LocalCtx) :
    LocalSubstOk Ψ L Val.var LocalRef.bound L
```

### local_many

旧: 無し。新:

```lean
private theorem local_many {Ψ L L'} (h : LocalSubstOk Ψ L Val.var LocalRef.bound L')
    (hw : Ψ.WF) (n : Nat) :
    LocalSubstOk Ψ (localExtend n L) Val.var LocalRef.bound (localExtend n L')
```

### local_builder

旧: 無し。新:

```lean
private theorem local_builder {Ψ L L'} (h : LocalSubstOk Ψ L Val.var LocalRef.bound L')
    (hw : Ψ.WF) (k : BuilderKind) :
    LocalSubstOk Ψ (LocalCtx.extend (some (renameKind (shiftIndex 1 0) k)) L)
      Val.var LocalRef.bound (LocalCtx.extend (some (renameKind (shiftIndex 1 0) k.norm)) L')
```

### local_apply

旧: 無し。新:

```lean
private theorem local_apply {Ψ L L' r k} (h : LocalSubstOk Ψ L Val.var LocalRef.bound L')
    (hw : Ψ.WF) (hr : LocalRef.HasKind Ψ L r k) : LocalRef.HasKind Ψ L' r k.norm
```

### failure_body_context

旧: 無し。新:

```lean
private theorem failure_body_context {P B Ψ Q C Γ Φ E R m a e L}
    (ha : Ty.Annotation P C Γ E)
    (h : HasTypeCQ P B Ψ Q (TypeCtx.valueParam::C) (failureContext Γ E) (liftMany 2 Φ) R m a e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    HasTypeCQ P B Ψ Q (TypeCtx.valueParam::C) (failureContext Γ E.norm) (liftMany 2 Φ) R m a e L
```

### builder_result_annotation

旧: 無し。新:

```lean
private theorem builder_result_annotation {P C Γ k} (ha : Ty.Annotation P C Γ k.contents)
    (op : BuilderOp) : Ty.Annotation P C Γ (op.resultType k)
```

### comp_exact

旧: 無し。新:

```lean
private theorem comp_exact {P B Ψ Q C Γ Φ R m a e L}
      (h : HasTypeCQ P B Ψ Q C Γ Φ R m a e L)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {L'}
      (hL : LocalSubstOk Ψ L Val.var LocalRef.bound L') :
      HasTypeCQ P B Ψ Q C Γ Φ R (m.mapRangesN RangeIx.rvar) a e L'
```

### telArgs_exact

旧: 無し。新:

```lean
private theorem telArgs_exact {P B Ψ Q C Γ Φ vs t a e}
      (h : HasTypeTelArgsQ P B Ψ Q C Γ Φ vs t a e)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
      HasTypeTelArgsQ P B Ψ Q C Γ Φ (Val.mapRangesListN RangeIx.rvar vs) t a e
```

### telBody_exact

旧: 無し。新:

```lean
private theorem telBody_exact {P B Ψ Q C Γ Φ t body}
      (h : TelBodyTy P B Ψ Q C Γ Φ t body)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
      TelBodyTy P B Ψ Q C Γ Φ t (body.mapRangesN RangeIx.rvar)
```

### arms_exact

旧: 無し。新:

```lean
private theorem arms_exact {P B Ψ Q C Γ Φ R obs arms a b e L}
      (h : HasTypeArmsQ P B Ψ Q C Γ Φ R obs arms a b e L)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {L'}
      (hL : LocalSubstOk Ψ L Val.var LocalRef.bound L') :
      HasTypeArmsQ P B Ψ Q C Γ Φ R obs (Arm.mapRangesListN RangeIx.rvar arms) a b e L'
```

### clauses_exact

旧: 無し。新:

```lean
private theorem clauses_exact {P B Ψ Q C Γ Φ R eb cs t e L}
      (h : HasTypeClausesQ P B Ψ Q C Γ Φ R eb cs t e L)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {L'}
      (hL : LocalSubstOk Ψ L Val.var LocalRef.bound L') :
      HasTypeClausesQ P B Ψ Q C Γ Φ R eb (Clause.mapRangesListN RangeIx.rvar cs) t e L'
```

### failure_exact

旧: 無し。新:

```lean
private theorem failure_exact {P B Ψ Q C Γ Φ E R cs t e L}
      (h : HasFailureClause P B Ψ Q C Γ Φ E R cs t e L)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) {L'}
      (_hL : LocalSubstOk Ψ L Val.var LocalRef.bound L') :
      HasFailureClause P B Ψ Q C Γ Φ E.norm R (Clause.mapRangesListN RangeIx.rvar cs) t e L'
```

### atCall_exact

旧: 無し。新:

```lean
private theorem atCall_exact {P B Ψ Q C Γ Φ kind name shape bases pattern input index}
      (h : AtCallAdmissible P B Ψ Q C Γ Φ kind name shape bases pattern input index)
      (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
      AtCallAdmissible P B Ψ Q C Γ Φ kind name shape (bases.map Val.normAnnotations)
        (pattern.mapRangesN RangeIx.rvar) (input.mapRangesN RangeIx.rvar) index
```

### HasTypeVQ.normAnnotations

旧: 無し。新:

```lean
theorem HasTypeVQ.normAnnotations {P B Ψ Q C Γ Φ v a}
    (h : HasTypeVQ P B Ψ Q C Γ Φ v a)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    HasTypeVQ P B Ψ Q C Γ Φ v.normAnnotations a
```

### HasTypeVsQ.normAnnotations

旧: 無し。新:

```lean
theorem HasTypeVsQ.normAnnotations {P B Ψ Q C Γ Φ vs as}
    (h : HasTypeVsQ P B Ψ Q C Γ Φ vs as)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    HasTypeVsQ P B Ψ Q C Γ Φ (Val.mapRangesListN RangeIx.rvar vs) as
```

### HasTypeEachQ.normAnnotations

旧: 無し。新:

```lean
theorem HasTypeEachQ.normAnnotations {P B Ψ Q C Γ Φ vs a}
    (h : HasTypeEachQ P B Ψ Q C Γ Φ vs a)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    HasTypeEachQ P B Ψ Q C Γ Φ (Val.mapRangesListN RangeIx.rvar vs) a
```

### HasTypeCQ.normAnnotations

旧: 無し。新:

```lean
theorem HasTypeCQ.normAnnotations {P B Ψ Q C Γ Φ R m a e L}
    (h : HasTypeCQ P B Ψ Q C Γ Φ R m a e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    HasTypeCQ P B Ψ Q C Γ Φ R m.normAnnotations a e L
```

### HasTypeTelArgsQ.normAnnotations

旧: 無し。新:

```lean
theorem HasTypeTelArgsQ.normAnnotations {P B Ψ Q C Γ Φ vs t a e}
    (h : HasTypeTelArgsQ P B Ψ Q C Γ Φ vs t a e)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    HasTypeTelArgsQ P B Ψ Q C Γ Φ (Val.mapRangesListN RangeIx.rvar vs) t a e
```

### TelBodyTy.normAnnotations

旧: 無し。新:

```lean
theorem TelBodyTy.normAnnotations {P B Ψ Q C Γ Φ t body}
    (h : TelBodyTy P B Ψ Q C Γ Φ t body)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    TelBodyTy P B Ψ Q C Γ Φ t body.normAnnotations
```

### TelBodyTy.normAnnotations_norm

旧: 無し。新:

```lean
theorem TelBodyTy.normAnnotations_norm {P B Ψ Q C Γ Φ t body}
    (h : TelBodyTy P B Ψ Q C Γ Φ t body)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    TelBodyTy P B Ψ Q C Γ Φ t.norm body.normAnnotations
```

### HasTypeArmsQ.normAnnotations

旧: 無し。新:

```lean
theorem HasTypeArmsQ.normAnnotations {P B Ψ Q C Γ Φ R obs arms a b e L}
    (h : HasTypeArmsQ P B Ψ Q C Γ Φ R obs arms a b e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    HasTypeArmsQ P B Ψ Q C Γ Φ R obs (Arm.mapRangesListN RangeIx.rvar arms) a b e L
```

### HasTypeClausesQ.normAnnotations

旧: 無し。新:

```lean
theorem HasTypeClausesQ.normAnnotations {P B Ψ Q C Γ Φ R eb cs t e L}
    (h : HasTypeClausesQ P B Ψ Q C Γ Φ R eb cs t e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    HasTypeClausesQ P B Ψ Q C Γ Φ R eb (Clause.mapRangesListN RangeIx.rvar cs) t e L
```

### HasFailureClause.normAnnotations

旧: 無し。新:

```lean
theorem HasFailureClause.normAnnotations {P B Ψ Q C Γ Φ E R cs t e L}
    (h : HasFailureClause P B Ψ Q C Γ Φ E R cs t e L)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    HasFailureClause P B Ψ Q C Γ Φ E.norm R (Clause.mapRangesListN RangeIx.rvar cs) t e L
```

### AtCallAdmissible.normAnnotations

旧: 無し。新:

```lean
theorem AtCallAdmissible.normAnnotations {P B Ψ Q C Γ Φ kind name shape bases pattern input index}
    (h : AtCallAdmissible P B Ψ Q C Γ Φ kind name shape bases pattern input index)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF) :
    AtCallAdmissible P B Ψ Q C Γ Φ kind name shape (bases.map Val.normAnnotations)
      pattern.normAnnotations input.normAnnotations index
```

### HasTypeVQ.instR_closed

旧: 無し。新:

```lean
theorem HasTypeVQ.instR_closed {P B Ψ Q C Γ Φ v a}
    (h : HasTypeVQ P B Ψ Q C Γ Φ v a)
    (hA : Builtins.SubstitutionAssumptions P B) (hw : Ψ.WF)
    (hc : v.RangesScoped 0) (rs : List RangeExpr) :
    HasTypeVQ P B Ψ Q C Γ Φ (v.instR rs) a
```


## AnnotationNormalizeCommute

### type_after

旧: 無し。新:

```lean
private theorem type_after (a : Ty) (ρ : Nat → RangeIx) :
    (a.mapRanges ρ).mapRanges RangeIx.rvar = a.mapRanges ρ
```

### type_before

旧: 無し。新:

```lean
private theorem type_before (a : Ty) (ρ : Nat → RangeIx) :
    (a.mapRanges RangeIx.rvar).mapRanges ρ = a.mapRanges ρ
```

### row_after

旧: 無し。新:

```lean
private theorem row_after (e : Eff) (ρ : Nat → RangeIx) :
    (e.mapRanges ρ).mapRanges RangeIx.rvar = e.mapRanges ρ
```

### row_before

旧: 無し。新:

```lean
private theorem row_before (e : Eff) (ρ : Nat → RangeIx) :
    (e.mapRanges RangeIx.rvar).mapRanges ρ = e.mapRanges ρ
```

### tel_after

旧: 無し。新:

```lean
private theorem tel_after (t : Tel) (ρ : Nat → RangeIx) :
    (t.mapRanges ρ).mapRanges RangeIx.rvar = t.mapRanges ρ
```

### tel_before

旧: 無し。新:

```lean
private theorem tel_before (t : Tel) (ρ : Nat → RangeIx) :
    (t.mapRanges RangeIx.rvar).mapRanges ρ = t.mapRanges ρ
```

### kind_after

旧: 無し。新:

```lean
private theorem kind_after (k : BuilderKind) (ρ : Nat → RangeIx) :
    (k.mapRangesN ρ).mapRangesN RangeIx.rvar = k.mapRangesN ρ
```

### value_after

旧: 無し。新:

```lean
private theorem value_after (v : Val) (ρ : Nat → RangeIx) :
      (v.mapRangesN ρ).mapRangesN RangeIx.rvar = v.mapRangesN ρ
```

### values_after

旧: 無し。新:

```lean
private theorem values_after (vs : List Val) (ρ : Nat → RangeIx) :
      Val.mapRangesListN RangeIx.rvar (Val.mapRangesListN ρ vs) = Val.mapRangesListN ρ vs
```

### comp_after

旧: 無し。新:

```lean
private theorem comp_after (m : Comp) (ρ : Nat → RangeIx) :
      (m.mapRangesN ρ).mapRangesN RangeIx.rvar = m.mapRangesN ρ
```

### arms_after

旧: 無し。新:

```lean
private theorem arms_after (arms : List Arm) (ρ : Nat → RangeIx) :
      Arm.mapRangesListN RangeIx.rvar (Arm.mapRangesListN ρ arms) = Arm.mapRangesListN ρ arms
```

### clauses_after

旧: 無し。新:

```lean
private theorem clauses_after (cs : List Clause) (ρ : Nat → RangeIx) :
      Clause.mapRangesListN RangeIx.rvar (Clause.mapRangesListN ρ cs) = Clause.mapRangesListN ρ cs
```

### kind_before

旧: 無し。新:

```lean
private theorem kind_before (k : BuilderKind) (ρ : Nat → RangeIx) :
    (k.mapRangesN RangeIx.rvar).mapRangesN ρ = k.mapRangesN ρ
```

### value_before

旧: 無し。新:

```lean
private theorem value_before (v : Val) (ρ : Nat → RangeIx) :
      (v.mapRangesN RangeIx.rvar).mapRangesN ρ = v.mapRangesN ρ
```

### values_before

旧: 無し。新:

```lean
private theorem values_before (vs : List Val) (ρ : Nat → RangeIx) :
      Val.mapRangesListN ρ (Val.mapRangesListN RangeIx.rvar vs) = Val.mapRangesListN ρ vs
```

### comp_before

旧: 無し。新:

```lean
private theorem comp_before (m : Comp) (ρ : Nat → RangeIx) :
      (m.mapRangesN RangeIx.rvar).mapRangesN ρ = m.mapRangesN ρ
```

### arms_before

旧: 無し。新:

```lean
private theorem arms_before (arms : List Arm) (ρ : Nat → RangeIx) :
      Arm.mapRangesListN ρ (Arm.mapRangesListN RangeIx.rvar arms) = Arm.mapRangesListN ρ arms
```

### clauses_before

旧: 無し。新:

```lean
private theorem clauses_before (cs : List Clause) (ρ : Nat → RangeIx) :
      Clause.mapRangesListN ρ (Clause.mapRangesListN RangeIx.rvar cs) = Clause.mapRangesListN ρ cs
```

### Val.normAnnotations_instR

旧: 無し。新:

```lean
theorem Val.normAnnotations_instR (v : Val) (rs : List RangeExpr) :
    (v.instR rs).normAnnotations = v.normAnnotations.instR rs
```

### Comp.normAnnotations_instR

旧: 無し。新:

```lean
theorem Comp.normAnnotations_instR (m : Comp) (rs : List RangeExpr) :
    (m.instR rs).normAnnotations = m.normAnnotations.instR rs
```

### Clause.normAnnotations_mapRangesN

旧: 無し。新:

```lean
theorem Clause.normAnnotations_mapRangesN (cs : List Clause) (ρ : Nat → RangeIx) :
    Clause.mapRangesListN RangeIx.rvar (Clause.mapRangesListN ρ cs) =
      Clause.mapRangesListN ρ (Clause.mapRangesListN RangeIx.rvar cs)
```

