# 証明書の鍵の索引の注記

[変更後の索引の全出現の注記](key-occurrences.tsv)は、[抽出表](../certificate-keys.md#2-ソース上の出現と照合)とファイル・行・列で対応する。抽出の正規表現が拾わない同位置の委譲と頭の形成は[補足の呼出し表](key-delegations.tsv)に置いた。位置の `p` はその行の定義が受け取った位置、`p/0/1` は `p ++ [0,1]`、`p/2^i` は子 2 を i 回たどる位置である。index 欄の式の `p` は位置欄で示した委譲先を起点とする。呼び出しに index 引数がない場合は、委譲先の葉で決まる開始番号を示す。

「生成・読取」には、型や証明書の案内を組み立てる呼び出し、表を渡す箇所、`certs.logic` の値を読む箇所がある。一つの案内を作る式の中で関数名と子の計算がともに抽出されると、索引に二つの出現がある。採用された外部証明書の件数は、案内の再検査に至った葉の鍵で数える。`branchProofs` の事実の候補選択と `factsHints` が渡す証明書の独立検査、`fixedEffects` の反復、結果を期待型へ合わせる案内の再構成は、同じ前提・結論・ソート・候補・操作上限で同じ葉を読み直しうる。枝の事実は採否を決める前の列の i で番号を決め、採用した証明をそのまま案内へ渡す。K24 の子 18 と K27 の反射性の証明には診断を付ける。交換から読む葉は、案内の再検査に使った候補のうち外部表を参照するものに限る。

Rust の来歴欄は [C2](../signatures.md#c2-観測される成功した問い合わせ) で対応させる元の位置を記す。実引数の番号は Lean に渡った値の列で数える。頭の所有辞書、アノテーション、`LeCertificate.checkAs` による既成の案内の検査には交換行がない。Rust 側で観測した ID と実際の各行の対応は R50.03／R50.09 で確かめる。

## K03、K19〜K23 の委譲

以下は閉じた範囲と開いた範囲に共通する。範囲を開く節の差は K20 に示す。式の型・効果の伸張は、委譲先で `coerceExpr` の値の導入又は型の比較を行うと index 0 である。型だけの比較と値の導入に先立つ芯・seed の比較はいずれも子 20 に置く。ブロックの `B_Sub` もブロックの子 20 で index 0、`blockAs` は該当する下表の位置で検査する。

### K03 の式・文・引数列

| 構成子 | 委譲先、位置、文脈 |
|---|---|
| `.constE` | 本体の `inferExprFuel` と `coerceExpr` は p/0。Γ の各値を隠し、Φ は空 |
| `.paren` | `inferExprFuel/coerceExpr` は p/0、Γ/Φ を保持。条件の案内も内側の式から渡す |
| `.block` | `inferBlockFuel/coerceBlock` は p/0、Γ/Φ を保持 |
| `.funName/.primName/.opName/.externalName` | `headInfo` は p で頭の署名を形成。頭を読む段階の index は対象外 |
| `.local/.literal/.unit/.negInt/.negFloat/.negDecimal/.negInteger8/.negInteger16/.negInteger32/.negFloat32/.raise/.nullCon` | 子への委譲なし。構成子内で外部表を引く index は対象外。利用箇所の型伸張は別の規則 |
| `Block.empty` | 子なし、外部表の index は対象外 |
| `Block.last/lastBind/lastPat` | 式の推論と必要な `coerceExpr` は p/0、Γ/Φ を保持。 `last` は期待のある入口でも同じ位置 |
| `Block.lastDiscard` | 式の推論は p/0、Γ/Φ を保持。結果に追加の照会はない |
| `Block.builderBind` | 後続の `inferBlockFuel/inferBlockExpectedFuel/coerceBlock` は p/0、`Γ.extendNone, Φ.map Pred.lift` |
| `Block.bind` | 束縛式の推論・型伸張は p/0。後続の推論・型伸張は p/1、`Γ.extend t, Φ.map Pred.lift` |
| `Block.bindPat` | 束縛式の推論・型伸張は p/0。後続は p/1、`bindParams Γ δ, liftMany δ.length Φ` |
| `Block.discard/seq` | 式の推論・型伸張は p/0、後続の推論・型伸張は p/1。双方で Γ/Φ を保持 |
| `inferBlockExpectedFuel` の残りの `Block` | `inferBlockFuel` と `coerceBlock` へ p をそのまま渡す |
| `Exprs.nil/cons` | nil は子なし。cons の式の推論・束縛・型伸張は p/0、残りは p/1。Γ/Φ を保持。束縛の診断は K27 |
| `HoleArgs.nil/hole/expr` | nil は子なし。hole の残りは p/0。expr の式の推論・型伸張は p/0、残りは p/1。Γ/Φ を保持 |

### K19 の match

| 構成子 | 委譲先、位置、文脈 |
|---|---|
| `.matchE` | scrutinee の `inferExprFuel/coerceExpr` は p/0、Γ/Φ。腕の `inferArmsFuel` は p/1、`Γ.extend se.type, Φ.map Pred.lift` |
| `Arms.nil` | 子なし、index は対象外 |
| `Arms.cons`、guard なし | 本体の `inferBlockFuel/coerceBlock` は p/0、`bindParams Γ δ, fieldFacts δ.length obs links ++ liftMany δ.length (matched ++ Φ)`。本体の `B_Sub` の開始 index は 0。残りの `inferArmsFuel` は p/1、`Γ, excluded ++ Φ` |
| `Arms.cons`、guard あり | guard の `inferExprFuel/coerceExpr` は p/0、継続を隠したパターン文脈、Φ は上行の本体の事実。guard の型伸張は K04。本体の `inferBlockFuel/coerceBlock` は p/1、同じパターン文脈に `pred.open (.boolean true)` を事実の先頭に足す。本体の `B_Sub` の開始 index は 0。残りは p/2、Γ/Φ を保持 |
| パターンの形成・場の抽出 | δ と `links` を作り、腕の文脈を定める。形成そのものの index は対象外 |

### K20 の別本体、操作節、早期 return

| 構成子 | 委譲先、位置、文脈 |
|---|---|
| `.lam` | `inferBlockFuel/coerceBlock` は p/0、`bindParams (hideConts Γ) ps, liftMany ps.length Φ`。ラムダの本体の `Body.owner` |
| `.returnE` | 返す式の `inferExprFuel/coerceExpr` は p/0、Γ/Φ を保持。期待型は現在の本体の返却型 R。末尾か途中かで式全体の型を選ぶ |
| `.lazyE` | 遅延本体の `inferBlockFuel/coerceBlock` は p/0、`hideConts Γ, Φ`。独立した本体で R なし |
| `.resume` | 継続の引数の `inferExprFuel/coerceExpr` は p/0、Γ/Φ。期待型は継続の引数型。継続が見つからない場合は照会の前に拒否 |
| `.withE` | 資源式の `inferExprFuel/coerceExpr` は p/0、Γ/Φ。本体の `inferBlockFuel/coerceBlock` は p/1、`Γ.extend (.opaque o (.fixed .top)), Φ.map Pred.lift` |
| `.handleFail` | 対象本体の `inferBlockFuel/coerceBlock` は p/0、Γ/Φ。失敗節は p/1、`failureContext Γ error, liftMany 2 Φ`。節の型と R は失敗の型と値の束縛の下で検査 |
| `.handleE` | 対象本体は p/0、Γ/Φ。結果型の `inferClauseResultFuel`、効果の反復と最後の `inferClausesFuel` は p/1、Γ/Φ。効果の反復は番号を追加しない |
| `.tryResult/.tryOption` | 対象式の `inferExprFuel/coerceExpr` は p/0、Γ/Φ。構成子の型を検査し、失敗する型から結果を作らない |
| `Clauses.nil` | 子なし、index は対象外 |
| `Clauses.cons`、範囲束縛なし | `inferClausesFuel` の本体の `inferBlockFuel/coerceBlock` は p/0、`sg.context Γ a ef, liftMany (sg.params.length+1) Φ`。 `inferClauseResultFuel` も同じ位置と文脈で推論し、射影した結果と累積型の `joinType` は p/21 の 0 と p/21/19 の 1、Γ/Φ。残りの節は両方とも p/1、Γ/Φ |
| `Clauses.cons`、利用者操作で範囲束縛あり | 開いた側では p/0 に `inner` の入力と、範囲を移した Γ・型・効果を `sg.context` へ渡す。Φ は `liftMany (od.params.length+1) Φ`。閉じた側はこの腕を拒否。開いた側の合流と残りの節は範囲を開く前の Γ/Φ。合流は p/21 の 0 と p/21/19 の 1、残りは p/1 |
| `Clauses.cons`、利用者操作以外が範囲を束縛 | 開いた側も拒否。照会はない |

### K21 のパイプ・部分適用・リスト展開

| 構成子 | 委譲先、位置、文脈 |
|---|---|
| `.pipe` | `inferPipeFuel` を p で開始。左辺は p/0 で推論・値の案内・型伸張。右辺の分岐は下の各行 |
| パイプの `.conCall` | 右辺の式の列は p/1。K10 は p/22、左辺と列の値の順。 `bindParams Γ (sl.type :: ss.types), liftMany (ss.types.length+1) Φ` |
| パイプの `.conValue` | K10 は p で左値 1 個、`bindParams Γ [sl.type], liftMany 1 Φ` |
| パイプの直接 `.call` | 頭の形成は p。右辺の式の列は p/1、Γ/Φ。K10 は p/22、辞書に続き左辺を含む宣言順の列。Γ/Φ は左辺と式の列の長さ分を開く。結果を合わせる Le は p/19 の 0、又は K24 の内部生成 |
| パイプの間接 `.call` | 頭の式は p/1、実引数の式の列は p/2、Γ/Φ。K10 は p/22、結果は p/19。頭の型も加えた `bindParams Γ (sl.type :: .dependentFn t :: ss.types), liftMany (ss.types.length+2) Φ` |
| パイプの右辺が呼出し式以外 | 直接なら頭の形成と K10 は p、辞書と左値を使い、`bindParams Γ [sl.type], liftMany 1 Φ`。間接なら頭の式は p/1、K10 は p/22 で左値、`bindParams Γ [sl.type,.dependentFn t], liftMany 2 Φ`。結果は p/19 |
| `.partialCall` の述語射影・述語呼出し | 受け手の射影元は p/0、Γ/Φ。両方とも頭の形成は p。K10 は p で受け手又は対象の 1 値。結果の Le は p/19 の 0 |
| その他の `.partialCall` | `inferPartialFuel` は p。 `inferFixedFuel` は直接なら p/0、間接なら p/1。間接の頭は p/0。ここでは `hideConts Γ, Φ`。K10 は直接なら p、間接なら p/22。結果は p/19。`Γ` の継続を隠し、穴 m 個と供給済みの値・間接の頭 n 個を加えた文脈で `liftMany n (liftMany m Φ)`。全値列の番号は穴を含む。依存の有無で期待する結果の持ち上げ幅を選ぶ |
| `.partialCon` | `inferPartialConFuel` は p。 `inferFixedFuel` は p/0、`hideConts Γ, Φ`。K10 は p、結果の Le は p/19 の 0、穴と供給値の下で検査 |
| `.listSpread` 共通 | `inferSpreadFuel` は p。前置・展開・後置の式はそれぞれ p/0、p/1、p/2、Γ/Φ。K10 の一番目の列は p/22 から始める。文脈は評価した前置・展開・後置を束縛し、Φ を同じ数だけ持ち上げる |
| 展開だけ／前置なし／後置なし | 展開だけは K10 の単独値。前置なしか後置なしは対応する2値と辞書で K10、結果の Le は p/19 の 0 |
| 前置・後置ともにあり | 前置と展開、仮結果と後置のそれぞれ p/22 と p/23 から K10。二回目の `env.extend r, facts.map Pred.lift` で結果の Le は p/19 の 0 |

### K22 の終了処置

| 構成子 | 委譲先、位置、文脈 |
|---|---|
| `.tryResultDie`、メッセージの有無 | `inferDieFuel` は p。対象は p/0、Γ/Φ。メッセージがあれば p/1、`hideConts Γ, Φ`、R なし。表示の K10 は p/22、終了の K10 は p/23。表示はエラー値 `.var extra`、終了は定数 1。 `extra` はメッセージなしで0、ありで1。表示は `gsEnv, liftMany k Φ`、終了は `gxEnv, liftMany (k+1) Φ`。結果の Le は p/19 の 0（表示）と 1（終了）。K10 の開始位置の重なりは R50-L.09 で調べる |
| `.tryOptionDie`、メッセージの有無 | 対象とメッセージの位置・文脈は同上。終了だけの K10 は p/22 で値 1、`bindParams Γ ([st,.base .string] ++ メッセージがあれば [.base .string])`、`liftMany k Φ`。結果の Le は p/19 の 0 |
| その他 | `inferDieFuel` は終了処置の構成子以外を拒否。index は対象外 |

### K23 の文字列補間と連結

| 構成子 | 委譲先、位置、文脈 |
|---|---|
| `.interpolation` | `inferInterpolationFuel` は p。元の式の列の推論、期待型付きの再検査は p/0、Γ/Φ。 `inferInterpPartsFuel` は p/24、`bindParams Γ as, liftMany as.length Φ` |
| `inferExprsExpectedFuel` の nil／cons／不一致 | nil と空型列なら照会なし。cons と期待型の先頭があれば式の推論・K04 は p/0、残りは p/1、Γ/Φ。個数不一致は拒否 |
| 補間部品の空列 | `inferJoinParts` は p/0、Γ/Φ を保持。各部品が蓄積した値を渡す |
| `.text/.stringExpr` | `inferInterpPartsFuel` を p/0 で後続へ委譲。Γ/Φ を保持。空の文字列では蓄積を変えず、`.stringExpr` は値を一つ消費 |
| `.converted/.formatted` | 変換の頭は元の Γ0 で p、K10 は現在の Γ/Φ で p。辞書に続けて値と書式引数を渡す。後続は p/0、`Γ.extend r, Φ.map Pred.lift` |
| `inferJoinParts` の空／1値／複数 | 空なら index は対象外、1値なら K10 を p、複数なら `inferJoinFuel` を p/0。Γ/Φ を保持 |
| `inferJoinFuel` の途中／末尾 | K10 は p、現在の左値と番号を移した右値。後続は p/0、`Γ.extend r, Φ.map Pred.lift`。末尾は p/19 の 0 で文字列への Le。値なしと燃料切れは拒否 |

## 注記の照合

`verify-index.py` は抽出表と索引の位置を全件突き合わせる。直接の照会では呼出し名、位置、番号、文脈の引数をソースから読む。位置の局所記法の定義と使用は、それぞれの位置の注記へ照合する。分岐・束縛・持ち上げ・Rust の来歴を自然言語で説明する欄は、下表の照合記録で対応するソースと注記の両方の変更を検出する。Rust の構成子の欄と経路の名前は C2 の宣言と突き合わせる。Rust の来歴の根拠は [C2](../signatures.md#c2-観測される成功した問い合わせ) の対応契約であり、実際に採用された Rust の問い合わせは R50.09a と R50.09 で照合する。

ソース欄の SHA-256 の入力は、コメントとリテラルを空白に置き換えた Lean の本文と C2 の本文である。注記欄の入力は、ファイルごとの両 TSV の全 12 欄をタブで連結した行である。照合記録を更新するときは、変更した行の位置と引数をソースで確認し、分岐と Rust の来歴を該当する鍵の規則および C2 と照合する。

| ファイル | ソースの SHA-256 | 注記の SHA-256 |
|---|---|---|
| CheckAccept | 086fbc10ae3f39302024958e8cbe3dae16aeedf3e90d65631774df3a08729477 | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |
| CheckAcceptBase | a4f9f143244b05e64c78caf130ecd89396bf3ec62c9ca838ea5a4ec5ea074741 | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |
| CheckPreparation | ad5910b94176b03812e805e734fe005ce71fc5486f4e333721a90a889086d904 | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |
| CheckProgramSound | bd4764b7b9803bc55d5b6e159c01859ced417b23994c64305f5f69e4dd9b50bd | 4dbde50d414a52d7813e2afad8fc4ede34d408c4bdbd523d9b99f2767fefbfeb |
| CheckTables | 942b63918f83360957089fcbb337ae313e1a69a79d81f10ede2c540e0af12ffd | 5c52fc2a2397151f11dc50c50d674503b8da070b4a92465162b5114b4414e1b6 |
| CheckTablesBase | 4eefa92d0bf2dee30764b0f7940b00ae4e19a1616ef4b186bb97a604759a4a5c | fe337eae3934103389269aeb9866b07715440384f6de2c7fba6eab9f1d096a4a |
| CheckDeclarations | d79444d6cc10edc0c4cc262d88f8154bd4bb3eba36270df9f43babef256bf0c2 | c8bdb2d03612ea145b96e403bb463922e0e84a223a080146991037e1128d1d5b |
| CheckOpenDeclarations | cfddf643fbedc23e89515b060346d72130f52fe5eef83729b6f1057c04d576b8 | 08def2e6fffc6bef167f23c71148a0b3d90f727a23aea47534b07ee3017656d9 |
| CheckDeclarationBase | a5c3121ed0cb0962fe0cbc296c3466bb356ed573b5ff0fd971e30aa2113c009f | 0ff8d68309c1e374935aac63f02ea1640979d126ce32c41a302071c64fc054ed |
| CheckEntrypoints | bd671ce6ca7bb10fd4196130264a8bf82d8557e5b64d9092ef9a27f8ab231ae2 | 42e5f8ab8989f8199d7a51654a1da3f3d0896c6d93d334eca1d7c702e9ec6471 |
| CheckInput | a496f9dcc0f898d84f06f84bd610a71569da92b3d76868d45e4b65c6c36b1ac1 | cc3900c5cdf404b76e822897c835a55ea4f3c798c2295f5fde20e725df6f2412 |
| CheckInfer | 4bf630bd967542fb049d3036c617a94751cef8d630c7fa72abd9b821cbf18567 | 37b4f4364352b413ea88616f6aeec57640e87162e6bbefbcf109985cc96ef96d |
| CheckOpenInfer | 8bd663448ac40559c82903e818c39dffdd0d23227cf2c6aefddd1f5499184bfe | 2667dc05fd114ead5e6561cc9214192c9ecf52c0487980ea6aefb3bd899fff88 |
| CheckInferCertificates | 3158ed2d690584b4e6f2e6eb36ba0be5a7f152e9b0bb557057f9e99d7546f804 | 0c5e597af2ad3526fc6ca5b4e9b38771952fb6ae148e26b1d29a9ef02b344f02 |
| CheckArguments | 0e7445674e039ef0a83dd787bb49bfee8e7db3e03099e07144440fc50754119f | 088848c6b87c9877e20a86e59fc373cabdd24f5b1d8a28b80b7f25383a41939a |
| CheckOpenArguments | c3af49aa7cf3be15bbaa3bd83cd4b9d6dba421c396b5de3f20855b71eca2ba95 | 4c2723384426d6dc4d30ccdd5258798e915bd2fe3188999f764940fb04641362 |
| CheckOuterValues | a55c43fcb394727ef240d0a49b763c61a593da17b59dd74e65ca207f1f265130 | e3b64620e84b4737fa0690782c44c3c2416dd5ce52fef4bdc9f56f8639dbf94f |
| CheckValueBinding | a9ed0131178f2c75904954e695b8bd0500db8047888d42d0cf8b0241d18fb0b5 | b556611cb52e8bc5772fff785f348b1280995e3fa6da549d8d2caa4834833463 |
| CheckSubtyping | 5316c3fd539f2c0fb6f86d336e6fa0c7851080be59bd71f38abf11f7e8f80c08 | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |
