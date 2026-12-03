# 段08/09の操作の形成の差

基準は `349a13fc4` である。以下の二つの補題は新規である。既存公開補題の署名は変更していない。

## OpDecl.Scoped

旧:

```lean
def OpDecl.Scoped (P : Program) (od : OpDecl) : Prop :=
  NamesWF od.names od.params ∧
    (∀ p ∈ od.dictParams, p.2 < od.tparams.length) ∧
    od.params.take od.dictParams.length = od.dictParams.map (fun p => .dict p.1 (.tvar p.2)) ∧
    SignatureScoped P (TypeCtx.values od.tparams) 0 od.tel
```

新:

```lean
def OpDecl.Scoped (P : Program) (od : OpDecl) : Prop :=
  NamesWF od.names od.params ∧
    (∀ p ∈ od.dictParams, p.2 < od.tparams.length) ∧
    od.params.take od.dictParams.length = od.dictParams.map (fun p => .dict p.1 (.tvar p.2)) ∧
    SignatureScopedR P od.rkinds (TypeCtx.values od.tparams) 0 od.tel
```

## 空種類の系

旧には同名の補題が無い。新:

```lean
theorem OpDecl.Scoped.no_ranges {P : Program} {od : OpDecl}
    (h : od.Scoped P) (hk : od.rkinds = []) :
    NamesWF od.names od.params ∧
      (∀ p ∈ od.dictParams, p.2 < od.tparams.length) ∧
      od.params.take od.dictParams.length = od.dictParams.map (fun p => .dict p.1 (.tvar p.2)) ∧
      SignatureScoped P (TypeCtx.values od.tparams) 0 od.tel := by
  simpa only [OpDecl.Scoped, hk, SignatureScopedR, SignatureScoped,
    List.length_nil, Ty.annotationR_nil] using h
```

```lean
theorem Program.WellFormed.op_scoped_no_ranges {P : Program} (hP : P.WellFormed)
    {o : OpName} {od : OpDecl} (ho : P.ops o = some od) (hk : od.rkinds = []) :
    NamesWF od.names od.params ∧
      (∀ p ∈ od.dictParams, p.2 < od.tparams.length) ∧
      od.params.take od.dictParams.length = od.dictParams.map (fun p => .dict p.1 (.tvar p.2)) ∧
      SignatureScoped P (TypeCtx.values od.tparams) 0 od.tel :=
  (hP.ops o od ho).no_ranges hk
```

`Program.WellFormed` と `Program.Additions` の構造体・暫定の空条件は不変である。署名の範囲深さだけを `od.rkinds.length` へ改め、辞書引数の形と範囲を持たない操作原子の規則は保つ。`SignatureScopedR.ofExtends/sameTypes` は前段までにあるため、プログラムの拡張と型の宣言の移送は同じ定義のまま成立する。旧埋め込みの操作は `embedOpDecl.rkinds = []` から `Ty.annotationR_nil` を用いて新しい形成へ移す。

## 実行時コードの補助（RuntimeRangeClosure）

旧には以下の14補題が無い。新しい補題は既存の実行時の閉性と由来の条件を写像・具体化の後へ移す。信頼条件を追加しない。

```lean
theorem Val.ClosedAt.mapRangesN_of {n m nt nv : Nat} {v : Val} {ρ : Nat → RangeIx}
      (h : v.ClosedAt nt nv n) (hρ : RangeMapOk n m ρ) :
      (v.mapRangesN ρ).ClosedAt nt nv m
```

```lean
theorem Val.ClosedList.mapRangesListN_of {n m nt nv : Nat} {vs : List Val} {ρ : Nat → RangeIx}
      (h : Val.ClosedList nt nv vs n) (hρ : RangeMapOk n m ρ) :
      Val.ClosedList nt nv (Val.mapRangesListN ρ vs) m
```

```lean
theorem Comp.ClosedAt.mapRangesN_of {n m nt nv : Nat} {c : Comp} {ρ : Nat → RangeIx}
      (h : c.ClosedAt nt nv n) (hρ : RangeMapOk n m ρ) :
      (c.mapRangesN ρ).ClosedAt nt nv m
```

```lean
theorem Arm.ClosedList.mapRangesListN_of {n m nt nv : Nat} {arms : List Arm} {ρ : Nat → RangeIx}
      (h : Arm.ClosedList nt nv arms n) (hρ : RangeMapOk n m ρ) :
      Arm.ClosedList nt nv (Arm.mapRangesListN ρ arms) m
```

```lean
theorem Clause.ClosedList.mapRangesListN_of {n m nt nv : Nat} {cs : List Clause} {ρ : Nat → RangeIx}
      (h : Clause.ClosedList nt nv cs n) (hρ : RangeMapOk n m ρ) :
      Clause.ClosedList nt nv (Clause.mapRangesListN ρ cs) m
```

```lean
theorem Val.ClosedAt.instR {nr nt nv : Nat} {v : Val} {rs : List RangeExpr}
    (h : v.ClosedAt nt nv nr) (hn : rs.length = nr)
    (hr : ∀ r ∈ rs, r.WF ∧ r.Canonical) : (v.instR rs).ClosedAt nt nv 0
```

```lean
theorem Comp.ClosedAt.instR {nr nt nv : Nat} {c : Comp} {rs : List RangeExpr}
    (h : c.ClosedAt nt nv nr) (hn : rs.length = nr)
    (hr : ∀ r ∈ rs, r.WF ∧ r.Canonical) : (c.instR rs).ClosedAt nt nv 0
```

```lean
theorem Val.Adequate.mapRangesN {σ : PathEnv} {v : Val} (h : v.Adequate σ) (ρ : Nat → RangeIx) :
      (v.mapRangesN ρ).Adequate σ
```

```lean
theorem adequateVals_mapRangesListN {σ : PathEnv} {vs : List Val} (h : adequateVals σ vs)
      (ρ : Nat → RangeIx) : adequateVals σ (Val.mapRangesListN ρ vs)
```

```lean
theorem Comp.Adequate.mapRangesN {σ : PathEnv} {c : Comp} (h : c.Adequate σ) (ρ : Nat → RangeIx) :
      (c.mapRangesN ρ).Adequate σ
```

```lean
theorem adequateArms_mapRangesListN {σ : PathEnv} {arms : List Arm} (h : adequateArms σ arms)
      (ρ : Nat → RangeIx) : adequateArms σ (Arm.mapRangesListN ρ arms)
```

```lean
theorem adequateClauses_mapRangesListN {σ : PathEnv} {cs : List Clause} (h : adequateClauses σ cs)
      (ρ : Nat → RangeIx) : adequateClauses σ (Clause.mapRangesListN ρ cs)
```

```lean
theorem Val.Adequate.instR {σ : PathEnv} {v : Val} (h : v.Adequate σ) (rs : List RangeExpr) :
    (v.instR rs).Adequate σ
```

```lean
theorem Comp.Adequate.instR {σ : PathEnv} {c : Comp} (h : c.Adequate σ) (rs : List RangeExpr) :
    (c.instR rs).Adequate σ
```

### 私用の構文補助

旧には同名の補題が無い。型・行・固定範囲の引数・構築器の内容の型と依存列の引数個数を移す。

```lean
private theorem runtime_types_closed {n m nt nv : Nat} {as : List Ty} {ρ : Nat → RangeIx}
    (h : ∀ a ∈ as, a.WF n nt nv) (hρ : RangeMapOk n m ρ) :
    ∀ a ∈ as.map (Ty.mapRanges ρ), a.WF m nt nv
```

```lean
private theorem runtime_rows_closed {n m nt nv : Nat} {es : List Eff} {ρ : Nat → RangeIx}
    (h : ∀ e ∈ es, Eff.WF n nt nv e ∧ e.Canonical) (hρ : RangeMapOk n m ρ) :
    ∀ e ∈ es.map (Eff.mapRanges ρ), Eff.WF m nt nv e ∧ e.Canonical
```

```lean
private theorem runtime_arguments_closed {n m : Nat} {args : List RangeIx} {ρ : Nat → RangeIx}
    (h : ∀ ix ∈ args, ix.WF n ∧ ∀ r, ix = .fixed r → r.WF)
    (hρ : RangeMapOk n m ρ) :
    ∀ ix ∈ args.map (mapIx ρ), ix.WF m ∧ ∀ r, ix = .fixed r → r.WF
```

```lean
private theorem runtime_builder_closed {n m nt nv : Nat} {k : BuilderKind} {ρ : Nat → RangeIx}
    (h : match k with | .list a => a.WF n nt nv | _ => True) (hρ : RangeMapOk n m ρ) :
    match k.mapRangesN ρ with | .list a => a.WF m nt nv | _ => True
```

```lean
private theorem runtime_tel_binders (t : Tel) (ρ : Nat → RangeIx) :
    telBinders (Tel.mapRanges ρ t) = telBinders t
```

## 独立した範囲上限の保存の追加

`ClosedAt` は行の原子の範囲添字を検査しないため、その条件から `RangesScoped` を導かない。独立した `RangesScoped` を入力に受け、型・行と構文の相互帰納で移す。具体化の系は範囲列の長さだけを要求し、固定範囲のWFや正規形を要求しない。旧には以下の補題は無い。

```lean
private theorem runtime_range_ix {n m : Nat} {ρ : Nat → RangeIx}
    (hρ : ∀ i, i < n → (ρ i).WF m) {ix : RangeIx} (h : ix.WF n) :
    (mapIx ρ ix).WF m
```

```lean
private theorem runtime_range_lift {n m : Nat} {ρ : Nat → RangeIx}
    (hρ : ∀ i, i < n → (ρ i).WF m) (k : Nat) :
    ∀ i, i < n + k → (liftRanges k ρ i).WF (m + k)
```

```lean
private theorem runtime_raw_type_ranges {n m : Nat} {ρ : Nat → RangeIx} (a : Ty)
      (h : a.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
      (a.rawMapRanges ρ).RangesScoped m
```

```lean
private theorem runtime_raw_types_ranges {n m : Nat} {ρ : Nat → RangeIx} (as : List Ty)
      (h : rangesScopedTypes n as) (hρ : ∀ i, i < n → (ρ i).WF m) :
      rangesScopedTypes m (mapRangesTys ρ as)
```

```lean
private theorem runtime_raw_row_ranges {n m : Nat} {ρ : Nat → RangeIx} (e : Eff)
      (h : e.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
      (e.rawMapRanges ρ).RangesScoped m
```

```lean
private theorem runtime_raw_tel_ranges {n m : Nat} {ρ : Nat → RangeIx} (t : Tel)
      (h : t.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
      (t.rawMapRanges ρ).RangesScoped m
```

```lean
private theorem runtime_type_ranges {n m : Nat} {ρ : Nat → RangeIx} {a : Ty}
    (h : a.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
    (a.mapRanges ρ).RangesScoped m
```

```lean
private theorem runtime_types_ranges {n m : Nat} {ρ : Nat → RangeIx} {as : List Ty}
    (h : ∀ a ∈ as, a.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
    ∀ a ∈ as.map (Ty.mapRanges ρ), a.RangesScoped m
```

```lean
private theorem runtime_rows_ranges {n m : Nat} {ρ : Nat → RangeIx} {es : List Eff}
    (h : ∀ e ∈ es, e.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
    ∀ e ∈ es.map (Eff.mapRanges ρ), e.RangesScoped m
```

```lean
private theorem runtime_arguments_ranges {n m : Nat} {ρ : Nat → RangeIx} {rs : List RangeIx}
    (h : ∀ ix ∈ rs, ix.WF n) (hρ : ∀ i, i < n → (ρ i).WF m) :
    ∀ ix ∈ rs.map (mapIx ρ), ix.WF m
```

```lean
private theorem runtime_builder_ranges {n m : Nat} {ρ : Nat → RangeIx} {k : BuilderKind}
    (h : k.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
    (k.mapRangesN ρ).RangesScoped m
```

```lean
theorem Val.RangesScoped.mapRangesN_of {n m : Nat} {v : Val} {ρ : Nat → RangeIx}
      (h : v.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
      (v.mapRangesN ρ).RangesScoped m
```

```lean
theorem Val.RangesScopedList.mapRangesListN_of {n m : Nat} {vs : List Val} {ρ : Nat → RangeIx}
      (h : Val.RangesScopedList n vs) (hρ : ∀ i, i < n → (ρ i).WF m) :
      Val.RangesScopedList m (Val.mapRangesListN ρ vs)
```

```lean
theorem Comp.RangesScoped.mapRangesN_of {n m : Nat} {c : Comp} {ρ : Nat → RangeIx}
      (h : c.RangesScoped n) (hρ : ∀ i, i < n → (ρ i).WF m) :
      (c.mapRangesN ρ).RangesScoped m
```

```lean
theorem Arm.RangesScopedList.mapRangesListN_of {n m : Nat} {arms : List Arm} {ρ : Nat → RangeIx}
      (h : Arm.RangesScopedList n arms) (hρ : ∀ i, i < n → (ρ i).WF m) :
      Arm.RangesScopedList m (Arm.mapRangesListN ρ arms)
```

```lean
theorem Clause.RangesScopedList.mapRangesListN_of {n m : Nat} {cs : List Clause} {ρ : Nat → RangeIx}
      (h : Clause.RangesScopedList n cs) (hρ : ∀ i, i < n → (ρ i).WF m) :
      Clause.RangesScopedList m (Clause.mapRangesListN ρ cs)
```

```lean
private theorem runtime_rangeAt_wf (rs : List RangeExpr) :
    ∀ i, i < rs.length → (rangeAt 0 rs i).WF 0
```

```lean
theorem Val.RangesScoped.instR {nr : Nat} {v : Val} {rs : List RangeExpr}
    (h : v.RangesScoped nr) (hn : rs.length = nr) : (v.instR rs).RangesScoped 0
```

```lean
theorem Comp.RangesScoped.instR {nr : Nat} {c : Comp} {rs : List RangeExpr}
    (h : c.RangesScoped nr) (hn : rs.length = nr) : (c.instR rs).RangesScoped 0
```
