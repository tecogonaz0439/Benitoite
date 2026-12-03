# 段05の定義・規則の差

`OpDecl.sigR` は新規である。

```lean
noncomputable def OpDecl.sigR (od : OpDecl) (us : List RangeExpr) : OpSig :=
  ⟨TypeCtx.values od.tparams, od.names,
    od.params.map (fun a => match us with | [] => a | _ => a.instR us),
    (match us with | [] => od.ret | _ => od.ret.instR us), od.eff⟩
```

`HasTypeClausesQ` の旧:

```lean
  inductive HasTypeClausesQ (P : Program) (B : Builtins) :
      StoreTy → NoFailCtx → TypeCtx → Ctx → List Pred → Option Ty → Eff →
      List Clause → Ty → Eff → (Δ : LocalCtx := []) → Prop where
    | nil {Ψ Q C Γ Φ Δ R eb t ε} : HasTypeClausesQ P B Ψ Q C Γ Φ R eb [] t ε Δ
    | cons {Ψ Q C Γ Φ Δ R eb o n k body cs t ε sg} : ClauseSig P B eb o sg →
        NamesWF sg.names sg.params → n=sg.params.length → k=sg.tparams.length → sg.WF →
        HasTypeCQ P B (hideBuilders Ψ) Q (sg.tparams++C) (sg.context Γ t ε)
          (liftMany (sg.params.length+1) Φ)
          (R.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0))
          body ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
          ((shiftRowsTypes sg.tparams.length 0 ε).shiftV (sg.params.length+1) 0) [] →
        HasTypeClausesQ P B Ψ Q C Γ Φ R eb cs t ε Δ →
        HasTypeClausesQ P B Ψ Q C Γ Φ R eb (.mk o n k body::cs) t ε Δ
```

新:

```lean
  inductive HasTypeClausesQ (P : Program) (B : Builtins) :
      StoreTy → NoFailCtx → TypeCtx → Ctx → List Pred → Option Ty → Eff →
      List Clause → Ty → Eff → (Δ : LocalCtx := []) → Prop where
    | nil {Ψ Q C Γ Φ Δ R eb t ε} : HasTypeClausesQ P B Ψ Q C Γ Φ R eb [] t ε Δ
    | cons {Ψ Q C Γ Φ Δ R eb o n k body cs t ε sg} : ClauseSig P B eb o sg →
        NamesWF sg.names sg.params → n=sg.params.length → k=sg.tparams.length → sg.WF →
        HasTypeCQ P B (hideBuilders Ψ) Q (sg.tparams++C) (sg.context Γ t ε)
          (liftMany (sg.params.length+1) Φ)
          (R.map (fun r => (shiftTypes sg.tparams.length 0 r).shiftV (sg.params.length+1) 0))
          body ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length+1) 0)
          ((shiftRowsTypes sg.tparams.length 0 ε).shiftV (sg.params.length+1) 0) [] →
        HasTypeClausesQ P B Ψ Q C Γ Φ R eb cs t ε Δ →
        HasTypeClausesQ P B Ψ Q C Γ Φ R eb (.mk o n k body::cs) t ε Δ
    | consRanges {Ψ Q C Γ Φ Δ R eb o od nr n k body cs t ε} :
        P.ops o = some od → od.rkinds.length = nr + 1 →
        NamesWF od.names od.params → n = od.params.length → k = od.tparams.length →
        (∀ us, RangesFit us od.rkinds → (od.sigR us).WF) →
        (∀ us, RangesFit us od.rkinds →
          HasTypeCQ P B (hideBuilders Ψ) Q ((od.sigR us).tparams++C) ((od.sigR us).context Γ t ε)
            (liftMany ((od.sigR us).params.length+1) Φ)
            (R.map (fun r => (shiftTypes (od.sigR us).tparams.length 0 r).shiftV ((od.sigR us).params.length+1) 0))
            (body.instR us) ((shiftTypes (od.sigR us).tparams.length 0 t).shiftV ((od.sigR us).params.length+1) 0)
            ((shiftRowsTypes (od.sigR us).tparams.length 0 ε).shiftV ((od.sigR us).params.length+1) 0) []) →
        HasTypeClausesQ P B Ψ Q C Γ Φ R eb cs t ε Δ →
        HasTypeClausesQ P B Ψ Q C Γ Φ R eb (.mk (.user o) n k body (nr+1)::cs) t ε Δ
```

## 代入が読む位置の構文補助

旧には同名の定義は無い。以下の条件は型付けの導出から証明し、公開の型付けや主な言明の新しい前提にはしない。

```lean
def Ctx.Defined (Γ : Ctx) (i : Nat) : Prop := ∃ a, Γ[i]? = some (some a)
def LocalCtx.Defined (L : LocalCtx) (i : Nat) : Prop := ∃ b, L[i]? = some (some b)
def upSupport (n : Nat) (p : Nat → Prop) (i : Nat) : Prop := i < n ∨ p (i-n)

def Ty.ValueSupport (p : Nat → Prop) (a : Ty) : Prop :=
  ∃ Γ : Ctx, a.References Γ ∧ ∀ i, Γ.Defined i → p i
def Eff.ValueSupport (p : Nat → Prop) (e : Eff) : Prop :=
  ∃ Γ : Ctx, e.References Γ ∧ ∀ i, Γ.Defined i → p i
def Tel.ValueSupport (p : Nat → Prop) (t : Tel) : Prop :=
  ∃ Γ : Ctx, t.References Γ ∧ ∀ i, Γ.Defined i → p i
def BuilderKind.ValueSupport (p : Nat → Prop) : BuilderKind → Prop
  | .list a => a.ValueSupport p
  | _ => True
def localRefValueSupport (p : Nat → Prop) : LocalRef → Prop
  | .bound i => p i
  | .loc _ => True

mutual
  def Val.SubstSupport (p q : Nat → Prop) : Val → Prop
    | .var i => p i
    | .fnRef _ ts es _ | .prim _ ts es _ =>
        (∀ a ∈ ts, a.ValueSupport p) ∧ (∀ e ∈ es, e.ValueSupport p)
    | .lam _ ps body => (∀ a ∈ ps, a.ValueSupport p) ∧
        body.SubstSupport (upSupport ps.length p) (fun _ => False)
    | .dependentLam t body => t.ValueSupport p ∧
        body.SubstSupport (upSupport (telBinders t) p) (fun _ => False)
    | .con _ ts vs | .dict _ ts vs => (∀ a ∈ ts, a.ValueSupport p) ∧ Val.SubstSupportList p q vs
    | .list vs | .setV vs => Val.SubstSupportList p q vs
    | .op _ ts _ | .externalRef _ ts | .externalHandle _ ts => ∀ a ∈ ts, a.ValueSupport p
    | .raise a e => a.ValueSupport p ∧ e.ValueSupport p
    | .mapV ks vs => Val.SubstSupportList p q ks ∧ Val.SubstSupportList p q vs
    | .super v _ => v.SubstSupport p q
    | .const _ | .loc _ | .bytesV _ | .pathBases _ | .scopePattern _ | .atError _ | .checked _ |
        .checkedAt .. | .checkedRequest .. | .closure .. => True
  def Val.SubstSupportList (p q : Nat → Prop) : List Val → Prop
    | [] => True
    | v::vs => v.SubstSupport p q ∧ Val.SubstSupportList p q vs
  def Comp.SubstSupport (p q : Nat → Prop) : Comp → Prop
    | .builderLet k body => k.ValueSupport p ∧ body.SubstSupport (upSupport 1 p) (upSupport 1 q)
    | .builderOp k _ r vs => k.ValueSupport p ∧ localRefValueSupport q r ∧ Val.SubstSupportList p q vs
    | .ret v | .escape v => v.SubstSupport p q
    | .letIn m n => m.SubstSupport p q ∧ n.SubstSupport (upSupport 1 p) (upSupport 1 q)
    | .app v vs => v.SubstSupport p q ∧ Val.SubstSupportList p q vs
    | .ite v m n => v.SubstSupport p q ∧ m.SubstSupport p q ∧ n.SubstSupport p q
    | .match v arms => v.SubstSupport p q ∧ Arm.SubstSupportList p q arms
    | .lazyC m => m.SubstSupport p (fun _ => False)
    | .use v m => v.SubstSupport p q ∧ m.SubstSupport p q
    | .handle m cs => m.SubstSupport p q ∧ Clause.SubstSupportList p q cs
    | .resume k v => k.SubstSupport p q ∧ v.SubstSupport p q
    | .externalCall _ ts vs => (∀ a ∈ ts, a.ValueSupport p) ∧ Val.SubstSupportList p q vs
    | .issuePathBases _ => True
    | .checkAt _ _ sh bs pattern input _ => sh.errorType.ValueSupport p ∧
        (match bs with | none => True | some v => v.SubstSupport p q) ∧
        pattern.SubstSupport p q ∧ input.SubstSupport p q
    | .meth v _ ts es vs _ => v.SubstSupport p q ∧ (∀ a ∈ ts, a.ValueSupport p) ∧
        (∀ e ∈ es, e.ValueSupport p) ∧ Val.SubstSupportList p q vs
  def Arm.SubstSupportList (p q : Nat → Prop) : List Arm → Prop
    | [] => True
    | .mk alts guard body::arms =>
        (match guard with
          | none => True
          | some g => g.SubstSupport (upSupport (Benitoite.Release.Arm.bindersOf alts) p) (upSupport (Benitoite.Release.Arm.bindersOf alts) q)) ∧
        body.SubstSupport (upSupport (Benitoite.Release.Arm.bindersOf alts) p) (upSupport (Benitoite.Release.Arm.bindersOf alts) q) ∧
        Arm.SubstSupportList p q arms
  def Clause.SubstSupportList (p q : Nat → Prop) : List Clause → Prop
    | [] => True
    | .mk _ n _ body _::cs => body.SubstSupport (upSupport (n+1) p) (fun _ => False) ∧ Clause.SubstSupportList p q cs
    | .fail e body::cs => e.ValueSupport p ∧ body.SubstSupport (upSupport 2 p) (fun _ => False) ∧ Clause.SubstSupportList p q cs
end
```

## 反例用の比較規則の追随

利用者の非空の範囲節には本番と同じ規則を加え、旧の比較規則と反例の条件を保つ。

旧:

```lean
inductive WrongClausesTyped (P : Refinement.Program) (B : Builtins) : StoreTy → Eff → List Clause → Ty → Eff → Prop where
  | nil {Ψ eb t ε} : WrongClausesTyped P B Ψ eb [] t ε
  | cons {Ψ eb o n k body cs t ε sg} (S : RangeExpr) : opSigAt P B S o = some sg →
      (∀ (b : PrimName) (s : PrimSig), o = .prim b → B.sig b = some s → s.tel.RowsIn (· < s.neffs)) →
      NamesWF sg.names sg.params → n = sg.params.length → k = sg.tparams.length → sg.WF →
      HasTypeCQ P B (hideBuilders Ψ) Qempty (sg.tparams ++ []) (sg.context [] t ε)
        (liftMany (sg.params.length + 1) []) none body
        ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length + 1) 0)
        ((shiftRowsTypes sg.tparams.length 0 ε).shiftV (sg.params.length + 1) 0) [] →
      WrongClausesTyped P B Ψ eb cs t ε → WrongClausesTyped P B Ψ eb (.mk o n k body :: cs) t ε
```

新:

```lean
inductive WrongClausesTyped (P : Refinement.Program) (B : Builtins) : StoreTy → Eff → List Clause → Ty → Eff → Prop where
  | nil {Ψ eb t ε} : WrongClausesTyped P B Ψ eb [] t ε
  | cons {Ψ eb o n k body cs t ε sg} (S : RangeExpr) : opSigAt P B S o = some sg →
      (∀ (b : PrimName) (s : PrimSig), o = .prim b → B.sig b = some s → s.tel.RowsIn (· < s.neffs)) →
      NamesWF sg.names sg.params → n = sg.params.length → k = sg.tparams.length → sg.WF →
      HasTypeCQ P B (hideBuilders Ψ) Qempty (sg.tparams ++ []) (sg.context [] t ε)
        (liftMany (sg.params.length + 1) []) none body
        ((shiftTypes sg.tparams.length 0 t).shiftV (sg.params.length + 1) 0)
        ((shiftRowsTypes sg.tparams.length 0 ε).shiftV (sg.params.length + 1) 0) [] →
      WrongClausesTyped P B Ψ eb cs t ε → WrongClausesTyped P B Ψ eb (.mk o n k body :: cs) t ε
  /-- 非空の利用者の節は、本番と同じ全具体化の規則を保つ。 -/
  | consRanges {Ψ eb o od nr n k body cs t ε} : P.ops o = some od →
      od.rkinds.length = nr+1 → NamesWF od.names od.params → n = od.params.length → k = od.tparams.length →
      (∀ us, RangesFit us od.rkinds → (od.sigR us).WF) →
      (∀ us, RangesFit us od.rkinds →
        HasTypeCQ P B (hideBuilders Ψ) Qempty ((od.sigR us).tparams++[]) ((od.sigR us).context [] t ε)
          (liftMany ((od.sigR us).params.length+1) []) none (body.instR us)
          ((shiftTypes (od.sigR us).tparams.length 0 t).shiftV ((od.sigR us).params.length+1) 0)
          ((shiftRowsTypes (od.sigR us).tparams.length 0 ε).shiftV ((od.sigR us).params.length+1) 0) []) →
      WrongClausesTyped P B Ψ eb cs t ε →
      WrongClausesTyped P B Ψ eb (.mk (.user o) n k body (nr+1)::cs) t ε
```
