# B3 の定義・言明と検査の対応

基準は `f585a1088095432e17e97dce13e9fe0632d8ceea`、対象はB3の作業木である。RをBenitoite.Release.Refinement、SをR.Surfaceと略す。完全な定義の本体の差・新規の本体・全追加言明は[B3-signatures.json](B3-signatures.json)、ソースのSHA-256は[B3-source-fingerprints.json](B3-source-fingerprints.json)を正とする。

## 既存の定義本体の変更の全件

| 定義 | 旧 | 新・意図 |
|---|---|---|
| S.Check.checkExprAt（CheckNoRangeClauses.lean） | E_Binaryは両子と束縛をtにそろえる。E_Negは子・束縛・結果をtにそろえ、期待型aとのrawTyEqを要求する | 演算子二腕だけを変更。Hints.operatorTypesから[l,u]/[l]を読み、長さと明示した型のAnnotation、同じ型での子の検査・束縛・ValsTel・結果の部分型・効果を検査する。負号のrawTyEqを除き、結果の部分型をaへ向け、t/aのAnnotationを別々に検査する |
| S.CheckOpen.checkExprAt | 同じ旧検査を開いた範囲で行う | 同じ新検査を開いた範囲で行う。二つの演算子の腕のソースは閉じた側と同じであり、annotation/head/valsTelは開いた側の検査を使う |

他の既存の定義本体と、宣言的規則・AST・脱糖・両推論器の計算は同一である。B2で一般化した規則の前提を全て供給し、新しい型付け規則や核の規則・遷移を足さない。

## 型列の新しい関数と支持

`Hints.operatorTypes h fallback` は `h.typeLists.isEmpty` のときだけfallbackを返し、それ以外は `h.tys 0` を返す。旧案内の省略には[t,t]/[t]を渡す。明示した `[[]]` はfallbackにならず、checkerの長さの照合で拒否される。新規則の位置0のtypesはrであり、typeListsの位置0は外側のΓにおける子の型の列である。

`Hints.Support.operatorTypes` は、従来のHints.Supportとfallbackの有限支持から、得た型列の有限支持を証明する。既存のHints.Supportに欄を足していない。binary_stepではこの支持をl/uへ分け、同じ[l,u]のCtxSupportを作る。neg_stepも[l]の支持を使う。旧案内に新しいl/uの形成検査を足さず、型列を明示した案内には形成検査を行う。

## 言明・証明の変更

| 言明 | 旧 | 新 |
|---|---|---|
| Check.binary_step / CheckOpen.binary_step | tの支持を両子へ渡し、[t,t]でE_Binaryを構成 | 言明は同一。案内から読んだl/uの支持と子の帰納仮定、同じ文脈のValsTelと部分型・被覆・aのAnnotationを渡す |
| Check.neg_step / CheckOpen.neg_step | rawTyEqからa=tを得て、neg_legacyで旧規則を返す | 言明は同一。子l・結果aを持つE_Negへ直接接続し、rからaのずらした型への部分型とt/aの独立のAnnotationを渡す |
| 主な十言明・surface_guarantees・checkProgramAccepted_guarantees | B2の一般化した判断から核の保証を得る | 言明と信頼条件の字面は同一。checkerの成功する案内の範囲が拡大した分も、上記の証明から同じ表層判断を得て、既存の性質1とlink_additionsを通じて同じ核の保証へ接続する |

表層の判断を結論に持つ言明では、字面だけを保持の根拠にしない。B3はHasTypeQ自体を変えず、checkerの新しい成功を実際のl/u/aの導出へ接続した。核の型付け・整形式・開始の条件・エフェクトの保証の結論を弱めていない。BuiltinsのAssumptionsとInput.Soundも同一である。

## 新規の定義本体と独立したコマンドの全件

| kind・名前 | 旧 | 新の用途 |
|---|---|---|
| `def Hints.operatorTypes` | なし | 上記の旧省略形の互換を持つ、本番checkerの型列の読出し |
| `attribute <command> #0` | なし | 例の完成表をcbvで展開せず、証明済みの実lookupの等式を使う局所の計算設定。kernelの検査を保つ |
| `attribute <command> #1` | なし | 例の完成表をcbvで展開せず、証明済みの実lookupの等式を使う局所の計算設定。kernelの検査を保つ |
| `def add` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def binaryGood` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def bool` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def both` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def closed` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def completed` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def declarations` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def fits` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def guide` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def headReady` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def hints` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def illSorted` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def input` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def int` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def legacy` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def literal` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def localGuide` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def neg` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def negGood` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def one` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def opened` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def rejects` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def retag` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def select` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def shape` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def wrongLeft` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def wrongNeg` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def wrongRight` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |
| `def yes` | なし | OperatorGuideExamplesの実標準表・入力・案内・境界例の準備又は検査。計算と独立の再検査を置き換える差し込み口は本番へ足さない |

新規モジュールの公開言明はinput_sound、guides_supported、positives、arity_rejections、compatibility_rejections、sort_rejections、compatibility_boundary、result_is_distinct、sort_boundary、formation_boundaryである。input_soundは任意の範囲文脈ksを扱い、実際の開いた検査はks=[path]で行う。guides_supportedは有限化した全案内に同じ有限支持を与える。否定例は閉じた側と開いた側の両方が拒否することをそれぞれ要求する。

compatibility_boundaryは案内の規則と子の数、両側の実headの成功、型の形成と子の成功、ValsTelの両側の失敗を同時に確認する。sort_boundaryは同じ実headを保った子のsortの不一致、formation_boundaryは同じ実headを保った篩の自己値のsortの形成の不一致を確認する。名前・支持の欠けやunknownの案内で拒否を代用しない。主な持ち主は独立checkerの公開入口であり、境界の補助の観測は拒否の理由を特定するために残す。
