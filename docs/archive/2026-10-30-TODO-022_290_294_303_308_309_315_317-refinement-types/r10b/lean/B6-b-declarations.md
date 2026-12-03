# b全体の定義・規則・言明の差

b開始版はe3bf81110aedd8634f6fea71429ee57a35012865である。全差の名前とハッシュは[B6-b-signatures.json](B6-b-signatures.json)、規則の比較は[B6-b-structure.json](B6-b-structure.json)を正とする。B6自体はformalの定義と証明を変更していない。

## 既存の定義本体の全18差

| ファイル | 名前 | 意図 |
|---|---|---|
| StandardModelOperatorRows.lean | `Primitive.operator` | 精密な66別名の登録・署名とprovider・探索木への追加。旧392行を保持 |
| StandardModelSignatures.lean | `Primitive.name` | 精密な66別名の登録・署名とprovider・探索木への追加。旧392行を保持 |
| StandardModelSignatures.lean | `Primitive.provider` | 精密な66別名の登録・署名とprovider・探索木への追加。旧392行を保持 |
| StandardModelSignatures.lean | `Primitive.signature` | 精密な66別名の登録・署名とprovider・探索木への追加。旧392行を保持 |
| StandardModelSignatures.lean | `primitiveTree` | 精密な66別名の登録・署名とprovider・探索木への追加。旧392行を保持 |
| StandardModelSignatures.lean | `Primitive` | 精密な66別名の登録・署名とprovider・探索木への追加。旧392行を保持 |
| StandardOrderResponse.lean | `<command>` | maxHeartbeats 2000000 inの直後がresponse_mathから新しいresponse_valuesへ移ったことの検出。論理の仮定ではない |
| Surface/CheckInfer.lean | `inferBlock` | B4の実型列・値のR・exprAs・結果の移送と、独立検査する旧演算子の互換候補 |
| Surface/CheckInfer.lean | `inferBlockExpected` | B4の実型列・値のR・exprAs・結果の移送と、独立検査する旧演算子の互換候補 |
| Surface/CheckInfer.lean | `inferExpr` | B4の実型列・値のR・exprAs・結果の移送と、独立検査する旧演算子の互換候補 |
| Surface/CheckInfer.lean | `inferExprFuel` | B4の実型列・値のR・exprAs・結果の移送と、独立検査する旧演算子の互換候補 |
| Surface/CheckInferCertificates.lean | `Certificates` | 演算子だけを旧計算へ戻す内部の候補の選択。独立検査と既存証明書を保持 |
| Surface/CheckNoRangeClauses.lean | `checkExprAt` | B3の明示した型列と形成・子・同じ文脈のValsTel・結果と効果を独立検査 |
| Surface/CheckOpen.lean | `checkExprAt` | B3の明示した型列と形成・子・同じ文脈のValsTel・結果と効果を独立検査 |
| Surface/CheckOpenInfer.lean | `inferBlockExpected` | B4の実型列・値のR・exprAs・結果の移送と、独立検査する旧演算子の互換候補 |
| Surface/CheckOpenInfer.lean | `inferExprFuel` | B4の実型列・値のR・exprAs・結果の移送と、独立検査する旧演算子の互換候補 |
| Surface/OpenSurface.lean | `HasTypeQ` | B2の実被演算子の型と束縛の一般化。下記の二構成子以外は同一 |
| Surface/Rules.lean | `HasTypeQ` | B2の実被演算子の型と束縛の一般化。下記の二構成子以外は同一 |

他11,895件は同一、削除0件である。追加185件は全件を監査JSONへ列挙した。各段の詳細は[B1](B1-declarations.md)・[B2](B2-declarations.md)・[B3](B3-declarations.md)・[B4](B4-declarations.md)・[B5](B5-declarations.md)へ対応する。Operator.allowed/typeArgsはコメント以外同一である。

## 四構成子の旧と新

### Rules.lean E_Binary

旧:

```lean
    | E_Binary {Δ C Γ Φ R p o t b s ts lhs rhs r e a ε} :
        (Operator.binary o).allowed t = true →
        opPrim (.binary o) t = some (b, ts) → ts = (Operator.binary o).typeArgs t →
        CallHeadTy D B Q C Γ (.primName b ts [] []) s [] →
        HasTypeQ D B opPrim Q Δ C Γ Φ R .other lhs t ε → HasTypeQ D B opPrim Q Δ C Γ Φ R .other rhs t ε →
        ValsTel D B C Γ 2 (bindParams Γ [t, t]) (liftMany 2 Φ) [.var 1, .var 0] (Tel.shiftV 2 0 s) r e →
        Ty.LeQ D.core (bindParams Γ [t, t]) (liftMany 2 Φ) r (a.shiftV 2 0) →
        Eff.Covers (bindParams Γ [t, t]) (liftMany 2 Φ) (Eff.shiftV 2 0 ε) e →
        Ty.Annotation D.core C Γ a →
        HasTypeQ D B opPrim Q Δ C Γ Φ R p (.binary o t lhs rhs) a ε
```

新:

```lean
    | E_Binary {Δ C Γ Φ R p o t l u b s ts lhs rhs r e a ε} :
        (Operator.binary o).allowed t = true →
        opPrim (.binary o) t = some (b, ts) → ts = (Operator.binary o).typeArgs t →
        CallHeadTy D B Q C Γ (.primName b ts [] []) s [] →
        HasTypeQ D B opPrim Q Δ C Γ Φ R .other lhs l ε → HasTypeQ D B opPrim Q Δ C Γ Φ R .other rhs u ε →
        ValsTel D B C Γ 2 (bindParams Γ [l, u]) (liftMany 2 Φ) [.var 1, .var 0] (Tel.shiftV 2 0 s) r e →
        Ty.LeQ D.core (bindParams Γ [l, u]) (liftMany 2 Φ) r (a.shiftV 2 0) →
        Eff.Covers (bindParams Γ [l, u]) (liftMany 2 Φ) (Eff.shiftV 2 0 ε) e →
        Ty.Annotation D.core C Γ a →
        HasTypeQ D B opPrim Q Δ C Γ Φ R p (.binary o t lhs rhs) a ε
```

### Rules.lean E_Neg

旧:

```lean
    | E_Neg {Δ C Γ Φ R p t b s ts e0 r e ε} :
        Operator.neg.allowed t = true → opPrim .neg t = some (b, ts) → ts = [] →
        CallHeadTy D B Q C Γ (.primName b ts [] []) s [] →
        HasTypeQ D B opPrim Q Δ C Γ Φ R .other e0 t ε →
        ValsTel D B C Γ 1 (bindParams Γ [t]) (liftMany 1 Φ) [.var 0] (Tel.shiftV 1 0 s) r e →
        Ty.LeQ D.core (bindParams Γ [t]) (liftMany 1 Φ) r (t.shiftV 1 0) →
        Eff.Covers (bindParams Γ [t]) (liftMany 1 Φ) (Eff.shiftV 1 0 ε) e →
        Ty.Annotation D.core C Γ t →
        HasTypeQ D B opPrim Q Δ C Γ Φ R p (.neg t e0) t ε
```

新:

```lean
    | E_Neg {Δ C Γ Φ R p t l b s ts e0 r e a ε} :
        Operator.neg.allowed t = true → opPrim .neg t = some (b, ts) → ts = [] →
        CallHeadTy D B Q C Γ (.primName b ts [] []) s [] →
        HasTypeQ D B opPrim Q Δ C Γ Φ R .other e0 l ε →
        ValsTel D B C Γ 1 (bindParams Γ [l]) (liftMany 1 Φ) [.var 0] (Tel.shiftV 1 0 s) r e →
        Ty.LeQ D.core (bindParams Γ [l]) (liftMany 1 Φ) r (a.shiftV 1 0) →
        Eff.Covers (bindParams Γ [l]) (liftMany 1 Φ) (Eff.shiftV 1 0 ε) e →
        Ty.Annotation D.core C Γ t → Ty.Annotation D.core C Γ a →
        HasTypeQ D B opPrim Q Δ C Γ Φ R p (.neg t e0) a ε
```

### OpenSurface.lean E_Binary

旧:

```lean
    | E_Binary {ks opPrim Q Δ C Γ Φ R p o t b s ts lhs rhs r e a ε} :
        (Operator.binary o).allowed t = true →
        opPrim (.binary o) t = some (b, ts) → ts = (Operator.binary o).typeArgs t →
        CallHeadTy D B ks Q C Γ (.primName b ts [] []) s [] →
        HasTypeQ D B ks opPrim Q Δ C Γ Φ R .other lhs t ε → HasTypeQ D B ks opPrim Q Δ C Γ Φ R .other rhs t ε →
        ValsTel D B ks C Γ 2 (bindParams Γ [t, t]) (liftMany 2 Φ) [.var 1, .var 0] (Tel.shiftV 2 0 s) r e →
        Ty.LeQ D.core (bindParams Γ [t, t]) (liftMany 2 Φ) r (a.shiftV 2 0) →
        Eff.Covers (bindParams Γ [t, t]) (liftMany 2 Φ) (Eff.shiftV 2 0 ε) e →
        Ty.AnnotationR D.core ks C Γ a →
        HasTypeQ D B ks opPrim Q Δ C Γ Φ R p (.binary o t lhs rhs) a ε
```

新:

```lean
    | E_Binary {ks opPrim Q Δ C Γ Φ R p o t l u b s ts lhs rhs r e a ε} :
        (Operator.binary o).allowed t = true →
        opPrim (.binary o) t = some (b, ts) → ts = (Operator.binary o).typeArgs t →
        CallHeadTy D B ks Q C Γ (.primName b ts [] []) s [] →
        HasTypeQ D B ks opPrim Q Δ C Γ Φ R .other lhs l ε → HasTypeQ D B ks opPrim Q Δ C Γ Φ R .other rhs u ε →
        ValsTel D B ks C Γ 2 (bindParams Γ [l, u]) (liftMany 2 Φ) [.var 1, .var 0] (Tel.shiftV 2 0 s) r e →
        Ty.LeQ D.core (bindParams Γ [l, u]) (liftMany 2 Φ) r (a.shiftV 2 0) →
        Eff.Covers (bindParams Γ [l, u]) (liftMany 2 Φ) (Eff.shiftV 2 0 ε) e →
        Ty.AnnotationR D.core ks C Γ a →
        HasTypeQ D B ks opPrim Q Δ C Γ Φ R p (.binary o t lhs rhs) a ε
```

### OpenSurface.lean E_Neg

旧:

```lean
    | E_Neg {ks opPrim Q Δ C Γ Φ R p t b s ts e0 r e ε} :
        Operator.neg.allowed t = true → opPrim .neg t = some (b, ts) → ts = [] →
        CallHeadTy D B ks Q C Γ (.primName b ts [] []) s [] →
        HasTypeQ D B ks opPrim Q Δ C Γ Φ R .other e0 t ε →
        ValsTel D B ks C Γ 1 (bindParams Γ [t]) (liftMany 1 Φ) [.var 0] (Tel.shiftV 1 0 s) r e →
        Ty.LeQ D.core (bindParams Γ [t]) (liftMany 1 Φ) r (t.shiftV 1 0) →
        Eff.Covers (bindParams Γ [t]) (liftMany 1 Φ) (Eff.shiftV 1 0 ε) e →
        Ty.AnnotationR D.core ks C Γ t →
        HasTypeQ D B ks opPrim Q Δ C Γ Φ R p (.neg t e0) t ε
```

新:

```lean
    | E_Neg {ks opPrim Q Δ C Γ Φ R p t l b s ts e0 r e a ε} :
        Operator.neg.allowed t = true → opPrim .neg t = some (b, ts) → ts = [] →
        CallHeadTy D B ks Q C Γ (.primName b ts [] []) s [] →
        HasTypeQ D B ks opPrim Q Δ C Γ Φ R .other e0 l ε →
        ValsTel D B ks C Γ 1 (bindParams Γ [l]) (liftMany 1 Φ) [.var 0] (Tel.shiftV 1 0 s) r e →
        Ty.LeQ D.core (bindParams Γ [l]) (liftMany 1 Φ) r (a.shiftV 1 0) →
        Eff.Covers (bindParams Γ [l]) (liftMany 1 Φ) (Eff.shiftV 1 0 ε) e →
        Ty.AnnotationR D.core ks C Γ t → Ty.AnnotationR D.core ks C Γ a →
        HasTypeQ D B ks opPrim Q Δ C Γ Φ R p (.neg t e0) a ε
```

## 既存の補助言明の二差

主な十言明は同一である。下記は性質1の開いた導出の補助で、実際の子の型を受け取る一般化である。

### binary_core

旧:

```lean
theorem binary_core {P B ks op Q Δ C Γ Φ R p o t b s ts lhs rhs r e a ε} {D : Declarations} (hop : op (.binary o) t = some (b, ts)) (hh : CallHeadTy D B ks Q C Γ (.primName b ts [] []) s []) (hv : ValsTel D B ks C Γ 2 (bindParams Γ [t, t]) (liftMany 2 Φ) [.var 1, .var 0] (Tel.shiftV 2 0 s) r e) (hle : Ty.LeQ D.core (bindParams Γ [t, t]) (liftMany 2 Φ) r (a.shiftV 2 0)) (hc : Eff.Covers (bindParams Γ [t, t]) (liftMany 2 Φ) (Eff.shiftV 2 0 ε) e) (ha : Ty.AnnotationR D.core ks C Γ a) (hR : D.Realizes P) (hA : Builtins.ValueAssumptions P B) (σ : Instance ks) (hl : ExprCore P B op Q Δ C Γ Φ R .other lhs t ε σ.val) (hr : ExprCore P B op Q Δ C Γ Φ R .other rhs t ε σ.val) : ExprCore P B op Q Δ C Γ Φ R p (.binary o t lhs rhs) a ε σ.val
```

新:

```lean
theorem binary_core {P B ks op Q Δ C Γ Φ R p o t l u b s ts lhs rhs r e a ε} {D : Declarations} (hop : op (.binary o) t = some (b, ts)) (hh : CallHeadTy D B ks Q C Γ (.primName b ts [] []) s []) (hv : ValsTel D B ks C Γ 2 (bindParams Γ [l, u]) (liftMany 2 Φ) [.var 1, .var 0] (Tel.shiftV 2 0 s) r e) (hle : Ty.LeQ D.core (bindParams Γ [l, u]) (liftMany 2 Φ) r (a.shiftV 2 0)) (hc : Eff.Covers (bindParams Γ [l, u]) (liftMany 2 Φ) (Eff.shiftV 2 0 ε) e) (ha : Ty.AnnotationR D.core ks C Γ a) (hR : D.Realizes P) (hA : Builtins.ValueAssumptions P B) (σ : Instance ks) (hl : ExprCore P B op Q Δ C Γ Φ R .other lhs l ε σ.val) (hr : ExprCore P B op Q Δ C Γ Φ R .other rhs u ε σ.val) : ExprCore P B op Q Δ C Γ Φ R p (.binary o t lhs rhs) a ε σ.val
```

### neg_core

旧:

```lean
theorem neg_core {P B ks op Q Δ C Γ Φ R p t b s ts e0 r e ε} {D : Declarations} (hop : op .neg t = some (b, ts)) (hh : CallHeadTy D B ks Q C Γ (.primName b ts [] []) s []) (hv : ValsTel D B ks C Γ 1 (bindParams Γ [t]) (liftMany 1 Φ) [.var 0] (Tel.shiftV 1 0 s) r e) (hle : Ty.LeQ D.core (bindParams Γ [t]) (liftMany 1 Φ) r (t.shiftV 1 0)) (hc : Eff.Covers (bindParams Γ [t]) (liftMany 1 Φ) (Eff.shiftV 1 0 ε) e) (ha : Ty.AnnotationR D.core ks C Γ t) (hR : D.Realizes P) (hA : Builtins.ValueAssumptions P B) (σ : Instance ks) (he : ExprCore P B op Q Δ C Γ Φ R .other e0 t ε σ.val) : ExprCore P B op Q Δ C Γ Φ R p (.neg t e0) t ε σ.val
```

新:

```lean
theorem neg_core {P B ks op Q Δ C Γ Φ R p t l b s ts e0 r e a ε} {D : Declarations} (hop : op .neg t = some (b, ts)) (hh : CallHeadTy D B ks Q C Γ (.primName b ts [] []) s []) (hv : ValsTel D B ks C Γ 1 (bindParams Γ [l]) (liftMany 1 Φ) [.var 0] (Tel.shiftV 1 0 s) r e) (hle : Ty.LeQ D.core (bindParams Γ [l]) (liftMany 1 Φ) r (a.shiftV 1 0)) (hc : Eff.Covers (bindParams Γ [l]) (liftMany 1 Φ) (Eff.shiftV 1 0 ε) e) (ha : Ty.AnnotationR D.core ks C Γ a) (hR : D.Realizes P) (hA : Builtins.ValueAssumptions P B) (σ : Instance ks) (he : ExprCore P B op Q Δ C Γ Φ R .other e0 l ε σ.val) : ExprCore P B op Q Δ C Γ Φ R p (.neg t e0) a ε σ.val
```

## 追加言明と信頼条件

新規188言明は監査JSONへ全名を列挙した。入力・実署名・応答・範囲閉性・一般化した導出・checkerの接続・旧受理・実入口の例の証明である。公理やBuiltinsのAssumptionsの欄は追加していない。主言明とその展開先の18ファイルは、計画基準B_PLAN、b開始版、B6開始版のそれぞれからファイル全体で一致する。
