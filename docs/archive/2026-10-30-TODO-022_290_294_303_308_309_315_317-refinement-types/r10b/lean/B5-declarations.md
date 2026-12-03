# 段B5の定義・言明の差

基準は `78bde0759ac6cf91c18c09c356fdd07d5613b390`。完全なソースの差・各本体は [B5-signatures.json](B5-signatures.json)、構造の保持は [B5-structure.json](B5-structure.json)を正とする。既存の言明は全件同一である。

## 既存の定義の旧と新

### opened

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。開いた推論の例の有限化を本番の原子の表へそろえる。

```diff
--- base/formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean
+++ target/formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean
@@ -3,4 +3,4 @@
       [] [] [] [] [] none .tail [] (.last body) result Eff.empty with
   | .error _ => false
   | .ok s => CheckOpen.checkBlockAt input [] [] [] [] [] none .tail [] (.last body)
-      result Eff.empty (CheckFinite.guide [] s.guide)+      result Eff.empty (CheckFinite.guide input.formation.atoms s.guide)
```

## 追加した定義・コマンド

全59件は試料の準備と計算用の補助であり、推論・checker・交換の計算の変更ではない。旧の定義はない。20件のlocal attributeは完成表をcbvで全展開せず、証明済みのlookup/δの等式を使うために追加する。

| kind | 名前（出現番号） | 用途 |
|---|---|---|
| attribute | `<command>` (2) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (3) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (4) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (5) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (6) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (7) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (8) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (9) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (10) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (11) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (12) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (13) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (14) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (15) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (16) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (17) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (18) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (19) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (20) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| attribute | `<command>` (21) | 証明済みのlookup/δをcbvへ登録し、完成表の全展開を避ける局所属性 |
| def | `arithmeticInput` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `boolCertificates` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `boolInput` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `branchFalseProof` (0) | 固定した有限の外部証明書。独立検査で検査し、推論へ一般の解法や信頼条件を追加しない |
| def | `branchTrueProof` (0) | 固定した有限の外部証明書。独立検査で検査し、推論へ一般の解法や信頼条件を追加しない |
| def | `budgetObservation` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `budgetTypeIs` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `decrementProof` (0) | 固定した有限の外部証明書。独立検査で検査し、推論へ一般の解法や信頼条件を追加しない |
| def | `expectedReplies` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `f32Replies` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `f64Replies` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `falseArm` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `floatAccepted` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `floatMaterial` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `gt` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `headReady` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `incrementProof` (0) | 固定した有限の外部証明書。独立検査で検査し、推論へ一般の解法や信頼条件を追加しない |
| def | `legacySelected` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `maxInteger` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `mismatchReason` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `negative` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `nonpositive` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `nonpositiveArm` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `nonpositiveInput` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `nonpositiveLocalProof` (0) | 固定した有限の外部証明書。独立検査で検査し、推論へ一般の解法や信頼条件を追加しない |
| def | `operatorInput` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `operatorSelect` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `overflowResult` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `positive` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `positiveInput` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `positiveLocalProof` (0) | 固定した有限の外部証明書。独立検査で検査し、推論へ一般の解法や信頼条件を追加しない |
| def | `primaryChecked` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `programAccepted` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `programMaterial` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `stepDown` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `stepUp` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `trueArm` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `wrongSortIsolated` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |
| def | `zero` (0) | 実入口・実応答・型不一致・予算の対照用の有限試料。具体的な本体は監査JSONを参照 |

## 追加した補題の言明

以下は監査台本がソースから抽出した前提・結論である。6件は旧受理の保持、25件は実lookup/δ、1件は実入力のSound、10件は実入口と実応答の対照である。旧の言明はない。公理・Builtins.*Assumptionsを追加していない。

### checkExpr_operatorLegacy

ファイル: `formal/Benitoite/Release/Refinement/Surface/CheckEntrypoints.lean`。

```lean
theorem checkExpr_operatorLegacy (q : Input) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (R : Option Ty) (p : Position) (path : List Nat) (e : Expr) (legacy : CheckInfer.Synth) (hl : CheckInfer.inferExpr q {logic := q.logicCertificates,operatorRelations := false} [] [] C Γ Φ R p path e = .ok legacy) (hc : checkExprAt q [] [] C Γ Φ R p path e (finiteSynth q legacy).type (finiteSynth q legacy).effect (finiteSynth q legacy).guide = true) : ∃ a ε, checkExpr q C Γ Φ R p path e = .ok (a,ε)
```

### checkBlock_operatorLegacy

ファイル: `formal/Benitoite/Release/Refinement/Surface/CheckEntrypoints.lean`。

```lean
theorem checkBlock_operatorLegacy (q : Input) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (R : Option Ty) (p : Position) (path : List Nat) (body : Block) (legacy : CheckInfer.Synth) (hl : CheckInfer.inferBlock q {logic := q.logicCertificates,operatorRelations := false} [] [] C Γ Φ R p path body = .ok legacy) (hc : checkBlockAt q [] [] C Γ Φ R p path body (finiteSynth q legacy).type (finiteSynth q legacy).effect (finiteSynth q legacy).guide = true) : ∃ a ε, checkBlock q C Γ Φ R p path body = .ok (a,ε)
```

### inferExpr_operatorLegacy

ファイル: `formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean`。

```lean
theorem inferExpr_operatorLegacy (q : Check.Input) (certs : Certificates) (rows : List Bool) (Δ : BuilderCtx) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (R : Option Ty) (p : Position) (path : List Nat) (e : Expr) (legacy : Synth) (hm : certs.bindingMode = .related) (hl : inferExpr q {certs with operatorRelations := false} rows Δ C Γ Φ R p path e = .ok legacy) (hc : Check.checkExprAt q rows Δ C Γ Φ R p path e (CheckFinite.ty q.formation.atoms legacy.type) (CheckFinite.eff q.formation.atoms legacy.effect) (CheckFinite.guide q.formation.atoms legacy.guide) = true) : ∃ s, inferExpr q certs rows Δ C Γ Φ R p path e = .ok s ∧ Check.checkExprAt q rows Δ C Γ Φ R p path e (CheckFinite.ty q.formation.atoms s.type) (CheckFinite.eff q.formation.atoms s.effect) (CheckFinite.guide q.formation.atoms s.guide) = true
```

### inferBlock_operatorLegacy

ファイル: `formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean`。

```lean
theorem inferBlock_operatorLegacy (q : Check.Input) (certs : Certificates) (rows : List Bool) (Δ : BuilderCtx) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (R : Option Ty) (p : Position) (path : List Nat) (body : Block) (legacy : Synth) (hm : certs.bindingMode = .related) (hl : inferBlock q {certs with operatorRelations := false} rows Δ C Γ Φ R p path body = .ok legacy) (hc : Check.checkBlockAt q rows Δ C Γ Φ R p path body (CheckFinite.ty q.formation.atoms legacy.type) (CheckFinite.eff q.formation.atoms legacy.effect) (CheckFinite.guide q.formation.atoms legacy.guide) = true) : ∃ s, inferBlock q certs rows Δ C Γ Φ R p path body = .ok s ∧ Check.checkBlockAt q rows Δ C Γ Φ R p path body (CheckFinite.ty q.formation.atoms s.type) (CheckFinite.eff q.formation.atoms s.effect) (CheckFinite.guide q.formation.atoms s.guide) = true
```

### bodyResult_operatorLegacy

ファイル: `formal/Benitoite/Release/Refinement/Surface/CheckOpenDeclarations.lean`。

```lean
theorem bodyResult_operatorLegacy (q : Check.Input) (rows : List Bool) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (path : List Nat) (body : Block) (a : Ty) (e : Eff) (legacy : CheckOpenInfer.Synth) (hl : CheckOpenInfer.inferBlockExpected q {logic := q.logicCertificates,operatorRelations := false} rows [] C Γ Φ (some a) .tail path body a e = .ok legacy) (hc : CheckOpen.checkBlockAt q rows [] C Γ Φ (some a) .tail path body a e (CheckFinite.guide q.formation.atoms legacy.guide) = true) : bodyResult q rows C Γ Φ path body a e = .ok ()
```

### expressionBodyResult_operatorLegacy

ファイル: `formal/Benitoite/Release/Refinement/Surface/CheckOpenDeclarations.lean`。

```lean
theorem expressionBodyResult_operatorLegacy (q : Check.Input) (rows : List Bool) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (path : List Nat) (body : Expr) (a : Ty) (e : Eff) (legacy : CheckOpenInfer.Synth) (hl : CheckOpenInfer.inferBlockExpected q {logic := q.logicCertificates,operatorRelations := false} rows [] C Γ Φ (some a) .tail path (.last body) a e = .ok legacy) (hc : CheckOpen.checkBlockAt q rows [] C Γ Φ (some a) .tail path (.last body) a e (CheckFinite.guide q.formation.atoms legacy.guide) = true) : bodyResult q rows C Γ Φ path (.last body) a e = .ok ()
```

### Integer_greater_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Integer_greater_old : completed.sig "%Integer.greater" = some (StandardOrderResponse.signature .integer64)
```

### Integer_greater_precise

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Integer_greater_precise : completed.sig "%Integer.greater.refined" = some (Entry.order .integer64 .gt).signature
```

### Float_greater_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float_greater_old : completed.sig "%Float.greater" = some (StandardOrderResponse.signature .float64)
```

### Float_greater_precise

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float_greater_precise : completed.sig "%Float.greater.refined" = some (Entry.order .float64 .gt).signature
```

### Float_lessOrEqual_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float_lessOrEqual_old : completed.sig "%Float.lessOrEqual" = some (StandardOrderResponse.signature .float64)
```

### Float_lessOrEqual_precise

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float_lessOrEqual_precise : completed.sig "%Float.lessOrEqual.refined" = some (Entry.order .float64 .le).signature
```

### Float32_greater_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float32_greater_old : completed.sig "%Float32.greater" = some (StandardOrderResponse.signature .float32)
```

### Float32_greater_precise

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float32_greater_precise : completed.sig "%Float32.greater.refined" = some (Entry.order .float32 .gt).signature
```

### Float32_lessOrEqual_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float32_lessOrEqual_old : completed.sig "%Float32.lessOrEqual" = some (StandardOrderResponse.signature .float32)
```

### Float32_lessOrEqual_precise

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float32_lessOrEqual_precise : completed.sig "%Float32.lessOrEqual.refined" = some (Entry.order .float32 .le).signature
```

### Integer_add_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Integer_add_old : completed.sig "%Integer.add" = some (StandardArithmeticResponse.API.signature .integer64 .add)
```

### Integer_subtract_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Integer_subtract_old : completed.sig "%Integer.subtract" = some (StandardArithmeticResponse.API.signature .integer64 .subtract)
```

### Integer_negate_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Integer_negate_old : completed.sig "%Integer.negate" = some (StandardArithmeticResponse.API.signature .integer64 .negate)
```

### operatorInput_sound

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
theorem operatorInput_sound (precise : Bool) (limit : Nat) : (operatorInput precise limit).Sound
```

### float_false_branches

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
theorem float_false_branches : floatAccepted true true false false = true ∧ floatAccepted false true false false = false ∧ floatAccepted true true true false = false ∧ floatAccepted true false false false = true ∧ floatAccepted false false false false = false ∧ floatAccepted true false true false = false ∧ floatAccepted true true false true = true ∧ floatAccepted true false false true = true ∧ floatAccepted true true true true = false ∧ floatAccepted true false true true = false
```

### integer_true_branch

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
theorem integer_true_branch : programAccepted (positiveInput true) [("x",int)] trueArm positive = true ∧ programAccepted (positiveInput false) [("x",int)] trueArm positive = false ∧ programAccepted (positiveInput true) [("x",int)] trueArm positive true = true ∧ programAccepted (boolInput true) [("x",int)] falseArm positive = false
```

### integer_false_branch

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
theorem integer_false_branch : programAccepted (nonpositiveInput true) [("x",int)] nonpositiveArm nonpositive = true ∧ programAccepted (nonpositiveInput false) [("x",int)] nonpositiveArm nonpositive = false ∧ programAccepted (nonpositiveInput true) [("x",int)] nonpositiveArm nonpositive true = true
```

### integer_arithmetic

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
theorem integer_arithmetic : programAccepted (arithmeticInput true false) [("x",int)] (add (.local 0) one) stepUp = true ∧ programAccepted (arithmeticInput false false) [("x",int)] (add (.local 0) one) stepUp = false ∧ programAccepted (arithmeticInput true true) [("x",int)] (sub (.local 0) one) stepDown = true ∧ programAccepted (arithmeticInput false true) [("x",int)] (sub (.local 0) one) stepDown = false ∧ programAccepted (operatorInput true) [("x",int)] (neg (.local 0)) negative = true ∧ programAccepted (operatorInput false) [("x",int)] (neg (.local 0)) negative = false ∧ programAccepted (arithmeticInput true false) [("x",int)] (add (.local 0) zero) stepUp = false ∧ programAccepted (arithmeticInput true false) [("x",int)] (add (.local 0) one) stepUp true = true
```

### budget_boundaries

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
theorem budget_boundaries : budgetObservation 0 = (true,false,true,false) ∧ budgetObservation 2 = (true,false,true,false) ∧ budgetObservation 3 = (true,false,true,false) ∧ budgetObservation 4 = (false,true,true,true) ∧ programAccepted (operatorInput true 2) [] (add one two) int true = true ∧ programAccepted (operatorInput true 2) [] (add one two) addResult true = false ∧ programAccepted (operatorInput true 4) [] (add one two) addResult true = true
```

### budget_compatibility

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
theorem budget_compatibility : primaryChecked 2 = false ∧ primaryChecked 4 = true ∧ legacySelected 2 = true ∧ legacySelected 4 = false
```

### wrong_sort_boundary

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
theorem wrong_sort_boundary : headReady false (.binary .add) int = true ∧ headReady true (.binary .add) int = true ∧ headReady false (.binary .add) int true = true ∧ headReady true (.binary .add) int true = true ∧ mismatchReason false = true ∧ mismatchReason true = true ∧ wrongSortIsolated false = true ∧ wrongSortIsolated true = true ∧ programAccepted (operatorInput false) [] (add yes one) int = false ∧ programAccepted (operatorInput true) [] (add yes one) int = false ∧ programAccepted (operatorInput false) [] (add yes one) int true = false ∧ programAccepted (operatorInput true) [] (add yes one) int true = false
```

### Float32_greater_delta_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float32_greater_delta_old : completed.delta "%Float32.greater" = (StandardOrderResponse.table StandardModel.signatureBase).delta "%Float32.greater"
```

### Float32_greater_delta_precise

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float32_greater_delta_precise : completed.delta "%Float32.greater.refined" = (Entry.order .float32 .gt).delta "%Float32.greater.refined"
```

### Float32_lessOrEqual_delta_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float32_lessOrEqual_delta_old : completed.delta "%Float32.lessOrEqual" = (StandardOrderResponse.table StandardModel.signatureBase).delta "%Float32.lessOrEqual"
```

### Float32_lessOrEqual_delta_precise

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float32_lessOrEqual_delta_precise : completed.delta "%Float32.lessOrEqual.refined" = (Entry.order .float32 .le).delta "%Float32.lessOrEqual.refined"
```

### Float_greater_delta_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float_greater_delta_old : completed.delta "%Float.greater" = (StandardOrderResponse.table StandardModel.signatureBase).delta "%Float.greater"
```

### Float_greater_delta_precise

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float_greater_delta_precise : completed.delta "%Float.greater.refined" = (Entry.order .float64 .gt).delta "%Float.greater.refined"
```

### Float_lessOrEqual_delta_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float_lessOrEqual_delta_old : completed.delta "%Float.lessOrEqual" = (StandardOrderResponse.table StandardModel.signatureBase).delta "%Float.lessOrEqual"
```

### Float_lessOrEqual_delta_precise

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Float_lessOrEqual_delta_precise : completed.delta "%Float.lessOrEqual.refined" = (Entry.order .float64 .le).delta "%Float.lessOrEqual.refined"
```

### Integer_add_delta_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Integer_add_delta_old : completed.delta "%Integer.add" = StandardScalar.integerDelta "%Integer.add"
```

### Integer_add_delta_precise

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Integer_add_delta_precise : completed.delta "%Integer.add.refined" = (Entry.add .integer64).delta "%Integer.add.refined"
```

### Integer_negate_delta_old

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Integer_negate_delta_old : completed.delta "%Integer.negate" = StandardScalar.integerDelta "%Integer.negate"
```

### Integer_negate_delta_precise

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
private theorem Integer_negate_delta_precise : completed.delta "%Integer.negate.refined" = (Entry.negate .integer64).delta "%Integer.negate.refined"
```

### float_actual_replies

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
theorem float_actual_replies : f32Replies false = expectedReplies ∧ f32Replies true = expectedReplies ∧ f64Replies false = expectedReplies ∧ f64Replies true = expectedReplies
```

### integer_actual_stop

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
theorem integer_actual_stop : completed.delta "%Integer.add" [] [] [] [.const (.integer ⟨9223372036854775807,by decide⟩),.const (.integer ⟨1,by decide⟩)] = some (.err "IntegerOverflow") ∧ completed.delta "%Integer.add.refined" [] [] [] [.const (.integer ⟨9223372036854775807,by decide⟩),.const (.integer ⟨1,by decide⟩)] = some (.err "IntegerOverflow") ∧ completed.delta "%Integer.negate" [] [] [] [.const (.integer ⟨-9223372036854775808,by decide⟩)] = some (.err "IntegerOverflow") ∧ completed.delta "%Integer.negate.refined" [] [] [] [.const (.integer ⟨-9223372036854775808,by decide⟩)] = some (.err "IntegerOverflow")
```

### old_and_precise_programs

ファイル: `formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean`。

```lean
theorem old_and_precise_programs : programAccepted (operatorInput false) [("x",int)] (add (.local 0) one) int = true ∧ programAccepted (operatorInput true) [("x",int)] (add (.local 0) one) int = true ∧ programAccepted (operatorInput false) [] (add one two) addResult = false ∧ programAccepted (operatorInput true) [] (add one two) addResult = true ∧ programAccepted (operatorInput false) [] (add maxInteger one) int = true ∧ programAccepted (operatorInput false) [] (add maxInteger one) overflowResult = false ∧ programAccepted (operatorInput true) [] (add maxInteger one) overflowResult = true ∧ programAccepted (operatorInput true) [] (add maxInteger one) overflowResult true = true
```
