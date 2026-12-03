# B4 の定義・言明と検査の対応

基準は `617a0ede1e8aef6dcea96639d8d59eeb6a7b784f` である。RをBenitoite.Release.Refinement、SをR.Surfaceと略す。定義の本体の全差と追加は[B4-signatures.json](B4-signatures.json)、旧腕と候補の同一性は[B4-structure.json](B4-structure.json)、ソースの大きさとSHA-256は[B4-source-fingerprints.json](B4-source-fingerprints.json)に記録する。

## 既存の定義本体の変更の全件

| 定義 | 旧 | 新・意図 |
|---|---|---|
| S.CheckInfer.Certificates | logic・bindingMode・closeValues | operatorRelations : Bool := trueを追加。falseはB3の演算子計算を再現する内部候補。Exchangeの欄や信頼する証拠ではない |
| S.CheckInfer.inferExprFuel | 二項の両子と束縛をt、負号の子と結果をtにそろえ、型列を省略 | 実際の子の型と値のRを[l,u]/[l]へ置き、同じ文脈のvalTelInfo・closeCallResult・exprAsへ渡す。ordinary又はoperatorRelations=falseの腕は旧と同じ |
| S.CheckOpenInfer.inferExprFuel | 同じ旧計算を開いた文脈で行う | 同じ新計算を開いた文脈で行う。新旧両腕のソースは閉じた側と同じ |
| S.CheckInfer.inferExpr | aの三候補から独立検査で選ぶ | その計算をprivate inferExprCandidatesとして保持し、失敗時にoperatorRelations=falseの同じ三候補を独立検査する |
| S.CheckInfer.inferBlock | 同じ三候補 | private inferBlockCandidatesに保持し、同じ演算子だけの互換候補を足す |
| S.CheckInfer.inferBlockExpected | 期待型に向けた三候補 | private inferBlockExpectedCandidatesに保持し、同じ演算子だけの互換候補を足す |
| S.CheckOpenInfer.inferBlockExpected | 開いた文脈で期待型に向けた三候補 | 同じ変更を開いたcheckerの独立検査で行う |
| S.OperatorGuideExamples.fits | 空のΓでValsTelの適合を観測 | 新規fitsAt Γへ委譲し、既存fitsはfitsAt []とする。形成だけの拒否を同じ型の局所の子で切り分けるための例の補助 |

二項の項の列は、両方が値の場合にだけ元の項を渡し、それ以外は[none,none]とする。負号は一つの項を渡す。A3のretainableLayerは元の層と全スロットで判定するため、スロットの処理順に依存しない。条件外の層は除き、closeCallResultが返した有限証明書もcheckerが再検査する。既存のCheckOuterValues、保持の構文、生成する証明書、会計の操作列は変更していない。

## 証明の変更と核の保証

両inferBlockExpected_legacyは前提・結論が同一であり、追加した内部フラグと候補の一段を場合分けする証明へ変更した。SurfaceCheckedMainExamples.body_inferredも言明は同一で、新規のprivateな候補関数を先に展開する証明へ合わせた。

新規の両inferBlockExpected_operatorLegacyは、通常のrelatedモードで、演算子だけを旧計算へ戻した候補が独立検査に成功するなら、新入口も独立検査に成功する候補を返すことを示す。ordinaryは最初から旧腕を使う。aのcloseValues=false/ordinaryの候補をまとめた計算自体を保持するので、aの呼び出しの値の置換やletを無効にするだけの互換ではない。

表層の判断を結論に持つ言明の核の保証は、字面の同一性だけを根拠としない。新しい推論の案内も変更していないcheckerが再検査し、B2の一般化したE_Binary/E_Negの全前提を供給する。desugar_typedとlink_additionsはその導出全体から同じ脱糖・核の型付けを与え、surface_guaranteesとcheckProgramAccepted_guaranteesの整形式・開始の条件・エフェクトの保証も同じである。主な十言明、核・脱糖、宣言的規則、Builtins.*Assumptions、Input.Soundは変更しない。

## 追加した本体と文脈のコマンドの全件

以下は全て旧には無い。前行の属性と独立のコマンドも本体の監査に含める。

| ファイル | kind・名前 | 用途 |
|---|---|---|
| CheckInfer | `def inferBlockCandidates` #0 | aの既存の三候補の計算を、そのままprivateな補助へ分離 |
| CheckInfer | `def inferBlockExpectedCandidates` #0 | aの既存の三候補の計算を、そのままprivateな補助へ分離 |
| CheckInfer | `def inferExprCandidates` #0 | aの既存の三候補の計算を、そのままprivateな補助へ分離 |
| CheckOpenInfer | `def inferBlockExpectedCandidates` #0 | aの既存の三候補の計算を、そのままprivateな補助へ分離 |
| OperatorGuideExamples | `def badCtx` #0 | 同じill-sortedな型の局所と形成の拒否を観測する例の準備 |
| OperatorGuideExamples | `def fitsAt` #0 | 同じill-sortedな型の局所と形成の拒否を観測する例の準備 |
| OperatorGuideExamples | `def formationGuide` #0 | 同じill-sortedな型の局所と形成の拒否を観測する例の準備 |
| OperatorInferenceExamples | `attribute <command>` #0 | 例の名前・計算予算・証明済みのlookupを使う局所の設定。信頼条件ではない |
| OperatorInferenceExamples | `attribute <command>` #1 | 例の名前・計算予算・証明済みのlookupを使う局所の設定。信頼条件ではない |
| OperatorInferenceExamples | `def accepted` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def add` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def addResult` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def completed` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def corruptTypes` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def declarations` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def explicitTypes` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def explicitTypesList` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def generated` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def inferredAs` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def input` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def int` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def material` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def neg` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def negResult` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def one` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def openGenerated` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def opened` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def required` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def select` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def sub` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def subResult` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def two` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `def yes` #0 | 実完成表の加減算・負号、推論出力の型列、非値を実入口で対照する例の準備 |
| OperatorInferenceExamples | `open <command>` #0 | 例の名前・計算予算・証明済みのlookupを使う局所の設定。信頼条件ではない |
| OperatorInferenceExamples | `set_option <command>` #0 | 例の名前・計算予算・証明済みのlookupを使う局所の設定。信頼条件ではない |
| OperatorInferenceExamples | `set_option <command>` #1 | 例の名前・計算予算・証明済みのlookupを使う局所の設定。信頼条件ではない |

## 変更した例の言明の旧と新

三件ともB3レビュー所見1の処置であり、主な言明の変更ではない。

### sort_rejections

旧:

```lean
theorem sort_rejections : closed [] (add one one) int (retag [bool,int] binaryGood) = false ∧ opened [] (add one one) int (retag [bool,int] binaryGood) = false ∧ closed [] (neg one) int (retag [bool] negGood) = false ∧ opened [] (neg one) int (retag [bool] negGood) = false
```

新:

```lean
theorem sort_rejections : closed [] (add yes one) int binaryGood = false ∧ opened [] (add yes one) int binaryGood = false ∧ closed [] (neg yes) int negGood = false ∧ opened [] (neg yes) int negGood = false
```

### sort_boundary

旧:

```lean
theorem sort_boundary : headReady false (retag [bool,int] binaryGood) = true ∧ closed [] one bool literal = false ∧ opened [] one bool literal = false
```

新:

```lean
theorem sort_boundary : headReady false binaryGood = true ∧ headReady true negGood = true ∧ fits false [int,int] binaryGood false = true ∧ fits false [int,int] binaryGood true = true ∧ fits true [int] negGood false = true ∧ fits true [int] negGood true = true ∧ closed [] yes int literal = false ∧ opened [] yes int literal = false
```

### formation_boundary

旧:

```lean
theorem formation_boundary : headReady false (retag [illSorted,int] binaryGood) = true ∧ Check.annotation (input []) [] [] [] illSorted = false ∧ CheckOpen.annotation (input [.path]) [] [] [] illSorted = false ∧ rejects [] (add one one) int (retag [illSorted,int] binaryGood) = true
```

新:

```lean
theorem formation_boundary : headReady false formationGuide = true ∧ both badCtx (.local 0) illSorted localGuide = true ∧ fitsAt badCtx false [illSorted,int] formationGuide false = true ∧ fitsAt badCtx false [illSorted,int] formationGuide true = true ∧ Check.annotation (input []) [] badCtx [] illSorted = false ∧ CheckOpen.annotation (input [.path]) [] badCtx [] illSorted = false ∧ rejects badCtx (add (.local 0) one) int formationGuide = true
```

## 追加した言明

以下は全て旧には無い。前提と結論の全文を示す。

### CheckInfer.inferBlockExpected_operatorLegacy

```lean
theorem inferBlockExpected_operatorLegacy (q : Check.Input) (certs : Certificates) (rows : List Bool) (Δ : BuilderCtx) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (R : Option Ty) (p : Position) (path : List Nat) (body : Block) (target : Ty) (allowed : Eff) (legacy : Synth) (hm : certs.bindingMode = .related) (hl : inferBlockExpected q {certs with operatorRelations := false} rows Δ C Γ Φ R p path body target allowed = .ok legacy) (hc : Check.checkBlockAt q rows Δ C Γ Φ R p path body target allowed (CheckFinite.guide q.formation.atoms legacy.guide) = true) : ∃ s, inferBlockExpected q certs rows Δ C Γ Φ R p path body target allowed = .ok s ∧ Check.checkBlockAt q rows Δ C Γ Φ R p path body target allowed (CheckFinite.guide q.formation.atoms s.guide) = true
```

### CheckOpenInfer.inferBlockExpected_operatorLegacy

```lean
theorem inferBlockExpected_operatorLegacy (q : Check.Input) (certs : Certificates) (rows : List Bool) (Δ : BuilderCtx) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred) (R : Option Ty) (p : Position) (path : List Nat) (body : Block) (target : Ty) (allowed : Eff) (legacy : Synth) (hm : certs.bindingMode = .related) (hl : inferBlockExpected q {certs with operatorRelations := false} rows Δ C Γ Φ R p path body target allowed = .ok legacy) (hc : CheckOpen.checkBlockAt q rows Δ C Γ Φ R p path body target allowed (CheckFinite.guide q.formation.atoms legacy.guide) = true) : ∃ s, inferBlockExpected q certs rows Δ C Γ Φ R p path body target allowed = .ok s ∧ CheckOpen.checkBlockAt q rows Δ C Γ Φ R p path body target allowed (CheckFinite.guide q.formation.atoms s.guide) = true
```

### OperatorInferenceExamples.add_lookup

```lean
private theorem add_lookup : completed.sig "%Integer.add.refined" = some (Entry.add .integer64).signature
```

### OperatorInferenceExamples.sub_lookup

```lean
private theorem sub_lookup : completed.sig "%Integer.subtract.refined" = some (Entry.subtract .integer64).signature
```

### OperatorInferenceExamples.neg_lookup

```lean
private theorem neg_lookup : completed.sig "%Integer.negate.refined" = some (Entry.negate .integer64).signature
```

### OperatorInferenceExamples.input_sound

```lean
theorem input_sound : input.Sound
```

### OperatorInferenceExamples.inferred_types

```lean
theorem inferred_types : inferredAs (add one two) addResult = true ∧ inferredAs (sub two one) subResult = true ∧ inferredAs (neg one) negResult = true ∧ (Check.checkExpr input [] [] [] none .other [] (add yes one)).toBool = false ∧ (Check.checkExpr input [] [] [] none .other [] (sub one yes)).toBool = false ∧ (Check.checkExpr input [] [] [] none .other [] (neg yes)).toBool = false
```

### OperatorInferenceExamples.open_operators

```lean
theorem open_operators : opened (add one two) addResult = true ∧ opened (sub two one) subResult = true ∧ opened (neg one) negResult = true ∧ opened (add yes one) int = false ∧ opened (sub one yes) int = false ∧ opened (neg yes) int = false
```

### OperatorInferenceExamples.programs

```lean
theorem programs : accepted (add one two) addResult = true ∧ accepted (sub two one) subResult = true ∧ accepted (neg one) negResult = true ∧ accepted (add yes one) int = false ∧ accepted (sub one yes) int = false ∧ accepted (neg yes) int = false
```

### OperatorInferenceExamples.generated_boundary

```lean
theorem generated_boundary : generated (add one two) false = true ∧ generated (add one two) true = false ∧ generated (sub two one) false = true ∧ generated (sub two one) true = false ∧ generated (neg one) false = true ∧ generated (neg one) true = false ∧ openGenerated (add one two) addResult false = true ∧ openGenerated (add one two) addResult true = false ∧ openGenerated (sub two one) subResult false = true ∧ openGenerated (sub two one) subResult true = false ∧ openGenerated (neg one) negResult false = true ∧ openGenerated (neg one) negResult true = false
```

### OperatorInferenceExamples.nonvalues

```lean
theorem nonvalues : inferredAs (add (neg one) two) int = true ∧ inferredAs (sub two (neg one)) int = true ∧ inferredAs (neg (add one two)) int = true ∧ opened (add (neg one) two) int = true ∧ opened (neg (sub two one)) int = true ∧ accepted (add (neg one) two) int = true ∧ accepted (neg (sub two one)) int = true
```
