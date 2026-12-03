# B2 の規則・言明・証明の対応

基準は `2d7043c087402533c622626703748c0225f2fde7`、対象はB2の作業木である。`R = Benitoite.Release.Refinement`、`S = R.Surface` と略す。規則の旧と新の省略しない差は [言明・定義の監査](B2-signatures.json) のdefinitions.changed、既存の補助言明二件の旧と新は同じ一覧のchangedStatementsへ記録する。以下の四つの旧規則の系の前提・結論は、開始版の構成子の前提・結論と同じであることを [構造監査](B2-structure.json) で照合する。

## 定義本体の変更の全件

| 定義 | 旧 | 新 | 意図 |
|---|---|---|---|
| `S.HasTypeQ`（Rules.lean） | E_Binaryの子は両方t、束縛は[t,t]。E_Negは子・束縛・結果がtで、tのAnnotationを持つ | E_Binaryの子はl/u、束縛は[l,u]。E_Negは子l・束縛[l]・結果aで、tとaのAnnotationを持つ | 選択のtを保ち、実際の子の篩を束縛後の文脈で読めるようにする。負号の結果も独立に検査する |
| `S.OpenSurface.HasTypeQ`（OpenSurface.lean） | 同じ旧規則を範囲文脈ksで読む | 同じ新規則をksで読み、注釈はAnnotationR | 範囲を具体化しても、子の型・束縛・結果の対応を保つ |

両定義で変える構成子はE_BinaryとE_Negだけである。他の構成子、`Operator.allowed/typeArgs`、AST、脱糖、核の型付け、両checker・推論器の計算の本体は同一である。Basic.leanのallowedのコメントは、選択のtと実被演算子の型を区別する説明へ変えた。RangeStandardIORows.leanの「全392行」は「全458行」へ直した。これらのコメントは定義本体の変更へ数えない。

新しい二項演算子の規則は、閉じた側では次の形である。開いた側ではHasTypeQ・CallHeadTy・ValsTelへksを渡し、AnnotationをAnnotationRへ変える。

```lean
| E_Binary {Δ C Γ Φ R p o t l u b s ts lhs rhs r e a ε} :
    (Operator.binary o).allowed t = true →
    opPrim (.binary o) t = some (b, ts) → ts = (Operator.binary o).typeArgs t →
    CallHeadTy D B Q C Γ (.primName b ts [] []) s [] →
    HasTypeQ D B opPrim Q Δ C Γ Φ R .other lhs l ε →
    HasTypeQ D B opPrim Q Δ C Γ Φ R .other rhs u ε →
    ValsTel D B C Γ 2 (bindParams Γ [l,u]) (liftMany 2 Φ)
      [.var 1,.var 0] (Tel.shiftV 2 0 s) r e →
    Ty.LeQ D.core (bindParams Γ [l,u]) (liftMany 2 Φ) r (a.shiftV 2 0) →
    Eff.Covers (bindParams Γ [l,u]) (liftMany 2 Φ) (Eff.shiftV 2 0 ε) e →
    Ty.Annotation D.core C Γ a →
    HasTypeQ D B opPrim Q Δ C Γ Φ R p (.binary o t lhs rhs) a ε
```

新しい負号の規則は次の形である。tのAnnotationを結果aのAnnotationで置き換えず、両方を要求する。

```lean
| E_Neg {Δ C Γ Φ R p t l b s ts e0 r e a ε} :
    Operator.neg.allowed t = true → opPrim .neg t = some (b,ts) → ts = [] →
    CallHeadTy D B Q C Γ (.primName b ts [] []) s [] →
    HasTypeQ D B opPrim Q Δ C Γ Φ R .other e0 l ε →
    ValsTel D B C Γ 1 (bindParams Γ [l]) (liftMany 1 Φ)
      [.var 0] (Tel.shiftV 1 0 s) r e →
    Ty.LeQ D.core (bindParams Γ [l]) (liftMany 1 Φ) r (a.shiftV 1 0) →
    Eff.Covers (bindParams Γ [l]) (liftMany 1 Φ) (Eff.shiftV 1 0 ε) e →
    Ty.Annotation D.core C Γ t → Ty.Annotation D.core C Γ a →
    HasTypeQ D B opPrim Q Δ C Γ Φ R p (.neg t e0) a ε
```

## 言明と証明の変更

| 言明・読者 | 旧 | 新・前提の供給源 |
|---|---|---|
| 両 `HasTypeQ.binary_legacy` | なし | E_Binaryの旧前提・旧結論をそのまま持ち、l=u=tとして新構成子を使う |
| 両 `HasTypeQ.neg_legacy` | なし | E_Negの旧前提・旧結論をそのまま持ち、l=a=tとし、同じ旧Annotationをtとaの二箇所へ渡す |
| `S.HasTypeQ.desugar`（Property1） | 子をtで脱糖し、FullShiftMap.outerの型の列も[t,t]/[t] | **言明は同一**。子をl/uで脱糖し、同じ[l,u]/[l]のFullShiftMapと結果aのAnnotationでhh.glueとsequence_typed/C_Letへ接続 |
| `OpenSurface.binary_core` | 子の型とCompsTy・direct_sequence_coreの列が[t,t] | 子l/uと同じ[l,u]を使う形へ補助言明を一般化。opPrimはt、結果の部分型・効果・aのAnnotationは同じ |
| `OpenSurface.neg_core` | 子・束縛・結果がtで、結果としてのtのAnnotationを受ける | 子l・束縛[l]・結果a・aのAnnotationへ一般化。tは同じopPrimとASTの選択に使う。宣言的なE_NegのtのAnnotationは別に保持される |
| `OpenSurface.HasTypeQ.desugar` | 旧構成子から旧補助へ接続 | **言明は同一**。新構成子から一般化したbinary_core/neg_coreへ接続 |
| `S.HasTypeQ.scoped_ranges`・`OpenSurface.HasTypeQ.scoped` | 旧構成子の明示した引数列を読む | **言明は同一**。子の導出を同じスコープの帰納仮定へ渡す。開いた側の明示したrecursorの型変数もl/u/aへ合わせる |
| `OpenSurface.HasTypeQ.rebuild` | 旧構成子を再構成する | **言明は同一**。負号のtとaの注釈の両前提を保持して再構成 |
| `Check.neg_step`・`CheckOpen.neg_step` | 旧E_Negを直接返す | **言明は同一**。旧計算が検査した同じ前提からneg_legacyを返す。計算や予算は変えない |
| 両 `binary_step`、パイプ安全性・取り出しの元の式の証明など | 旧規則を読む | 言明もソースも同一。tでそろえた導出や `..` で全前提を読む場合分けはそのまま成立し、既定buildで再検査する |

脱糖の項の同一性は、Desugar.lean全体を開始版と比較して確認する。性質1の証明は実際の子の型で同じlet列とprimitiveの応用を構成し、式の項・評価順・型引数・範囲引数を変更しない。主な十言明とその信頼条件の本体は開始版と同一であり、核の新しい規則・遷移・公理を加えない。

## 段の境界

B2で一般化するのは宣言的判断と証明である。両checkerと推論器は従来の型tをそろえた案内を使い、その健全性は旧規則の系で閉じる。新しい子の型列を出す計算と案内の独立検査はB3/B4の対象であり、B2の完了へ含めない。B_PLAN・a・B1の実入口の受理・拒否は既定buildと基準試料の再実行で保つ。
