# B1 の定義・言明と前提の供給源

基準は `e3bf81110aedd8634f6fea71429ee57a35012865`、対象は B1 の作業木である。`R = Benitoite.Release.Refinement`、`S = R.Surface`、`SP = R.StandardOperatorPrecision` と略す。変更した23のLeanファイルは [ハッシュ一覧](B1-source-fingerprints.json)、追加した118言明の省略しないソース上の署名は [言明監査の addedStatements](B1-signatures.json)、66行の対応は [台帳の aliases](B1-structure.json) に記録する。既存の言明18,208件は、privateを含めて前提・結論の変更がない。

## 定義と規則の旧と新

| 定義・対象 | 旧 | 新 |
|---|---|---|
| `SP.Order`・`Signed`・`Entry` | なし | 四大小比較、符号付き四幅、比較12型・加減算七幅・符号反転四幅の有限な列挙 |
| `Entry.original`・`name` | なし | 旧名を選び、精密名に `.refined` を付ける。旧名を置換しない |
| `integerBase`・`Entry.input/output/unary` | なし | 既存のscalarと整数幅に対応する引数・結果の基の型と単項の判定 |
| `Entry.predicate/result` | なし | 比較はselfのBoolの真偽と比較述語の同値、add/subtract/negateはselfと整数項の等号。結果は `Ty.refined` |
| `Entry.signature` | なし | 既存の `StandardOperatorArguments.signature` のretを精密化する。二引数の結果ではself=0、left=2、right=1。単項ではvalue=1。引数型は基の型、型・行・範囲のパラメータは空 |
| `Entry.delta` | なし | 引数を変えず `Entry.original` の既存の実δへ渡す。比較のkindごとのδと `integerDelta` を再利用する |
| `entries/dispatch/lookup/table` | なし | 66名だけを扱うprovider。ioResponseはFalse。有限の名前の選択を署名と実δで共用する |
| `StandardModel.Primitive` | p001〜p392 | 旧行を保ってp393〜p458を追加。`name`・`signature`・`provider` とbalancedな名前の読者へ登録する |
| `Primitive.operator` と各行の読者 | 演算子109行 | 精密66行を加えた175行。純粋な行は376から442、完成表の全行は392から458。分類の既存の言明は同じ |
| `SP.Entry.row` | なし | Entryと追加66行の対応。比較p393〜440、加減算p441〜454、符号反転p455〜458 |
| `SP.inputSort/arithmeticPredicate` | なし | 独立の列の型付けからscalarの観測と算術の述語を取り出す証明用の定義。multiplyの分岐は証明の共通化にだけ使い、別名を登録しない |
| 宣言的規則・checker・両推論器 | aの受け入れ版 | ファイル全体で同一。演算子の `opPrim` も変更しない |

署名・実δ・基の型の対応はEntryの有限な構成子から決める。範囲を広げる引数や、外部から未証明の応答を受け取る欄は追加していない。

## 新しい補題と、証明だけを変えた既存言明

| 言明の族 | 旧 | 新の言明・前提の供給源 |
|---|---|---|
| `Order.ordered`、`entries_count/unique`、`dispatch_name` | なし | 四比較がOrderedであり、66名の個数・相異・読取の成功を有限なkernel検査で証明する |
| `StandardArithmeticResponse.response_values` | なし | 七幅の基の型に属する実値列から、旧算術δの応答・型・AdequateResult・非exit・整数の値の関係・overflowの必要十分条件を得る。既存の `checked_response/checked_math` を同じモジュール内で使う |
| 同 `response_math` | 旧署名へのBuiltinArgsから上記の実応答を得る | **言明は同一**。従来の `binary_arguments/unary_arguments` で型付き実値を取り出し、新しいresponse_valuesを呼ぶ証明へ分ける |
| `StandardOrderResponse.response_values` | なし | 十二型の基の型に属する二実値とOrderedから、旧比較δのBool・型・AdequateResult・非exit・観測述語との関係を得る。Floatは元のIEEE比較をそのまま使う |
| 同 `response_math` | 旧署名へのBuiltinArgsから実応答とRelationを得る | **言明は同一**。既存のargumentsからresponse_valuesへ渡す |
| `SP.instantiated/result_bind`、閉じた項・基の型・空効果のbindの補助 | なし | 独立のtelの具体化と結果の同時置換を計算する。閉じた実値の観測項を使い、依存する結果を誤って通常のfnの結果へ読み替えない |
| `input_hasSort/arguments` | なし | 精密署名へのBuiltinArgsから、空の型・行・範囲引数、基の型に属する実値列、閉じた観測項、具体化した正確な結果型を取り出す |
| `comparison_fact/order_response` | なし | 既存response_values、観測のrepresented/readiness、predicateIffの解釈から、比較結果の精密型を証明する。NaNを含む両幅を網羅する |
| `integer_fact/base_integerBase/integer_refined/integer_response` | なし | 既存算術response_valuesの正常結果の整数等式から精密型を証明する。失敗は同じIntegerOverflowを返し、正常結果の篩を失敗に課さない |
| `SP.response/table_response` | なし | 下記の全実応答。任意のBuiltinArgsを受け、存在しない入力だけで契約を成立させない |
| `signature_scoped/instantiated_nil/signature_instance` | なし | 任意のProgramで精密署名のScopedと独立のSignatureInstanceを示す。型・行・範囲引数が空であることと、述語のsort・束縛番号を全66行で検査する |
| `Entry.delta_rangesClosed/table_delta_rangesClosed` | なし | 旧scalarδ・integerDeltaの範囲の閉性から導く。新しいNormalRangeAssumptionsを要求しない |
| `row_name/signature/signatureWith/provider/readsKeys` | なし | 新66行とEntryの名前・署名・provider・非鍵依存の同一性 |
| `model_lookup/model_delta/complete_lookup/complete_delta` | なし | 合成表・完成表の実読取と同じδの等式。完成表では既存のNameLists.WFとcomposedAllが精密行を仮定側から上書きしないことを保証する |
| `SP.complete_core` | なし | 任意のexternalsの実完成表が既存のBuiltins.CoreAssumptionsを満たす。既存のcompletion_coreとnoAssumptions_completionから導く |
| `StandardModel.PureRow.operatorPrecision` | なし | RowLookupを持つ任意の表で新providerの全実応答をPureRowへ接続する |
| `PureRow.Satisfiable.operatorPrecision` とprivate `precision_values` | なし | sampleの基の型の定数と、独立のtelの注釈からBuiltinArgsを実際に構成する。演算子全行の入力存在証明へ追加する |
| Scoped・range・response・代入の既存の行別証明 | 旧392行 | 新66分岐を追加。既存の言明は同一で、StandardModel.core/completion_coreの同じ条件を充足する |
| `S.OperatorPrecisionSupport.signature` | なし | 任意の有限なatomsに対する精密署名のSignatureSupport。効果は空であり、新しい効果の原子を要求しない |
| 二つのstandard supportの読者 | 旧392行の有限支持 | 上の共通補題で66分岐を追加。既存の言明は同一 |
| `S.PredicateSimulation.precision_inputs_equal/precision_reply_noMint` | なし | 基の型の実引数は同じ定数であり、正常結果のcoreもscalarなので新しい鍵を作らない。既存のconstant_values_equalとcanonical_scalarを使う |
| シミュレーションの固定providerの分岐 | 旧行 | 同じδへの実引数の一致と新鍵を作らない証明を66分岐へ接続。既存の言明は同一 |
| `response_classes/composed_fresh/primitive_no_prefix` | 旧有限行数の証明 | **言明は同一**。458行のkernel計算のため三箇所だけheartbeat上限を200,000から2,000,000へ上げる |
| `lookup_p393`〜`lookup_p458` | なし | 各精密名が同じPrimitiveを読むprivate言明。実際の署名は言明監査の一覧を正とする |
| `S.OperatorPrecisionExamples` の各言明 | なし | 実完成表を読むInput.Sound、両推論の案内の独立検査、全Programの受理・wrong sortの拒否、実δの正常値・overflow・NaN、NaNの境界を検査する |
| `S.CheckInferExamples.explicit_certificate_nonvalue_true` | なし | 元の式のvalueOf?がnoneで、目標は真でも、不正な明示証明書ではerror.kind=rejectedとなる。正しい明示証明書で同じ式は受理される |

新しい全実応答の中心の言明は次のとおりである。ここで `a` は独立のtelから具体化した精密な結果型であり、別途基の型だけの応答へ弱めていない。

```lean
theorem response {P B Ψ ts es rs ws a e} (entry : Entry)
    (args : BuiltinArgs P B Ψ entry.name entry.signature ts es rs ws a e) :
    ∃ out, entry.delta entry.name ts es rs ws = some out ∧
      Outcome.Typed P B Ψ out a ∧ AdequateResult ws out ∧ (∀ i, out ≠ .exit i)
```

CoreAssumptions、ResponseAssumptions、NormalRangeAssumptions、Input.Soundと主な十言明は変更していない。既存の完成表・代入・表層の証明を実際に再構築した結果であり、追加の公理や証明書の葉へ委ねていない。
