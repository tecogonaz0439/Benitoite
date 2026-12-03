# R50 の証明書の鍵

## 1. 割り当ての規則

基準は `a2a590ca133027a332ffe110e06a15e776617f68` の `formal/Benitoite/Release/Refinement/Surface/` である。この索引は、Lean が書き出した鍵から、問い合わせを生んだ規則、文脈、候補を調べるために使う。下表は R50-L.09 で定め、R50-L.09a で推論の定義と補題の対応を確かめた鍵を示す。案 B の応答では Lean が出した path/index を使い、同じ鍵の内容の衝突や予期しない位置を調べるときに表を引く。 [C2/C3](signatures.md#1-証明書)

右欄と全出現の注記の Rust の来歴は、群 A で記録した対応候補である。R50.09a のテスト構成の観測を調べるときに参照する。実際の採用葉と Lean の問い合わせの対応が一対一になるかは入力に依存する。 [R50.09a の対応表](r50.09a/results.md#j50-2-の材料)

`p/k` は `p ++ [k]`、`p/k^i` は末尾に `k` を i 回加える。表の `Le` は `inferLe` の開始位置で、実際の照会の位置は K05〜K09 を再帰的に適用した葉である。「通常の文脈」はその呼出しに渡す `Γ, Φ`。値を k 個束縛する行は通常 `bindParams Γ …, liftMany k Φ` を使う。開いた範囲の型・節では `CheckOpenInfer` の範囲の文脈も保持する。操作の順も含め、使用した前提が並べ替えられていないことを確かめる。

式・本体の子と証明書を引く子は、同じ規則の位置から始まる。表中の `p` はその規則の位置である。下表の位置から型の芯・依存列・型引数を下るときは K05〜K08 の子 0・1 を足す。`inferLe_binary_queries` は推論が作る全ての論理の問い合わせについてこの範囲を示す。

| 義務 | 比較又は値列の開始位置と番号 |
|---|---|
| 規則が自身の結果を期待型に合わせる部分型 | `(p/19,0)`。終了処置の二番目の結果は `(p/25,1)` |
| `coerceExpr` の型だけの比較、値の導入に先立つ芯・seed の比較、`coerceBlock` の部分型 | `(p/20,0)`。値を開く `E_Refine` と record の構築の篩はそれぞれの式の `(p,0)` |
| 条件の合流、操作節の合流 | 条件は `p/3`、操作節は `p/21`。この根で順方向は番号 0、逆方向はさらに子 19 の番号 1 |
| 実引数の列 | 基本は `p`。間接呼出し、record 更新、二項演算、右辺も評価するパイプ、間接の部分適用、終了処置、リスト展開では `p/22`。終了処置とリスト展開の二番目の列は `p/23` |
| 補間の変換と連結 | `p/24` から部品の列を下る。埋め込んだ式の列は `p/0` |
| 左辺にも条件の版がある `and` | 左辺の条件の版を開く事実は `p/27`、そのもとで推論し直す右辺は `p/26`。左辺の通常の型を使う候補は事実を `p`、右辺を `p/1` に置く |

| 規則 | Lean の定義と鍵・子 | 群 A の Rust の来歴と文脈の注記 |
|---|---|---|
| K01 | `CheckAccept.checkProgramAccepted` → `CheckTables.checkProgram/checkPreparedProgram` → `CheckTablesBase.checkNamed`（`CheckProgramSound.program_parts` も同じ根）。定義 `[0,i]`、実装 `[1,i]`。空の項目でも i を進める | 元の定義 ID を準備後の `q.defs/q.impls` の**位置**へ写す。手書きアクセス関数等は実際の準備後の位置を使う |
| K02 | `CheckDeclarations.defResult` は定義根の子1。実装は `implResult/methodsResult` から子1、さらに `q.methods.idxOf m`（メソッド一覧の位置）。範囲パラメータか範囲付きの節を持つ定義は `CheckOpenDeclarations.checkDef` の本体の子1（形成は子0） | `Body.owner` と実装・メソッドの対応。関数・メソッドの依存列の束縛を開いた文脈 |
| K03 | `CheckInfer/CheckOpenInfer.{inferExprFuel,inferBlockFuel,inferBlockExpectedFuel,inferFixedFuel}` の再帰と `coerceBlock`。括弧・ブロック内は子0。残りの子、別本体、return、let/複数文の位置は第2節の呼出しごとに加える。通常の block 部分型は `(p/20,0)` | `Body`／`Expression`。結果の期待がない構文も内部の義務の通り道になる。束縛された値は対応する `bindValue` の選択で開く |
| K04 | `coerceExpr` は `exprAs` があればその規則。値を使った導入は `(p,0)`、その芯と先に試す refined seed の Le は `(p/20,0)`。型だけの代入も `(p/20,0)` | `Expression` の `Value/Type` を区別。値の導入は `Γ.facts ++ Φ` → `pred.open term`。モードと採用候補を記録 |
| K05 | `leFuel` の篩から篩、篩から芯、芯から篩。芯の Le は `(p/0,0)`。篩から篩の照会は `(p,j)`、`p_src :: assumptions Γ Φ x` → `p_dst`。導入は `(p,j)`、`assumptions Γ Φ y` → `p_dst`。忘却は芯の Le だけ | `Type`。外側と芯を別の葉として扱う。 `assumptions` の型の束縛と持ち上げは `Refinement.Le.assumptions` の `a.assume ++ (Γ.facts ++ Φ).map Pred.lift` に従う |
| K06 | `leFuel` の List・Lazy・Map の値は `(p,j)` のまま要素の Le。Map は鍵の同値を前提にとる。等値・換算・scoped の所属/忘却・効果だけの変更からは外部の証明書を引かない | 型の外形の剥き方と不変の鍵を照合。換算と証明書による受理を区別 |
| K07 | `functionFuel/telescopeFuel` は通常/依存関数の全組合せを扱う。依存列の先頭の引数は `(p/0,j)` で逆向き。残りは `(p/1,0)`、`Γ.extend b, Φ.map Pred.lift`。末尾は `(p,j)` で結果の Le | 関数型の `Type` の葉。名前・個数と潜在効果を保ち、同じパラメータ位置でも逆変と結果を区別 |
| K08 | `argumentsFuel` の先頭は `(p/0,j)`（共変は順、逆変は逆）。不変で照会なし。残りは `(p/1,0)`、文脈は同じ | data の `Type` の葉。適用する変性は準備済み data の表から読む |
| K09 | `inferArg` の期待型の芯は `p/0`、値に開く篩は `(p,0)`、`Γ.facts ++ Φ`。List 値内部は `p/0` から `inferElems` の i 番目の値 `p/0/1^i/0`、要素の位置の子2 `p/0/1^i/2` の番号1で Le。辞書の構成と局所参照は独立の照会なし | `Argument/ListElement/RecordField` の値、型の入れ子を分ける。値の項が作れない場合に導入を成功させない |
| K10 | `inferValsTys/inferValsTel` → `argumentValuePath` は `p/2^i/1`、`argumentObligationPath` は `(p/2^i/3,0)`。依存列は実値を残りへ順に代入 | `Argument.index` は C2 の**値の列**で数える。型の比較は K05〜K08。リストの要素番号の規則を流用しない |
| K11 | `inferExprFuel` の call。直接/外部の値の場合は同じ p で K10（先に辞書、次に宣言順の値）。直接の一般式は引数の評価を子0、間接は頭を子0、実引数の評価を子1、K10 を子22。結果の Le は `(p/19,0)`（必要な束縛分だけ期待型を移す） | `Argument` と結果の `Expression`。 `callValues?` と `directCallee` の結果を元の AST で照合し、括弧付きの頭を直接呼出しとして扱わない |
| K12 | `funDicts/opDicts/methName/conValue`、`builderOp`、構築の K10 は p。辞書付き値は文脈に挿入してから証明する。操作の辞書の検査 `inferDict{s}/inferHeadGuide` は形成だけ | `Argument`。第2節の構成子の結果の Le があれば `(p/19,0)`。案内専用の辞書位置から証明書を作らない |
| K13 | `conCall/record` の値の評価は子0、`recordUpdate` の元の式/更新式は子0/1。構築の引数・欄は p、更新の欄は p/22 で K10。全体の篩は `(p,0)`、`env.facts ++ facts` → 構成子に集めた値へ開いた述語。更新は元の束縛/パターンの束縛を含む | `RecordField` と record 全体の `Expression`。評価順と欄の宣言順を分け、置換済みの順を照合 |
| K14 | `inferExprFuel` の `.list` の腕と `E_ListRefined`。値/部分型は K09/K10 を各呼出しの開始位置で適用。構築全体の導入は `(p,0)`、`(bindParams Γ ss.types).facts ++ liftMany k Φ` とリスト値を用いる。別の適用可能な期待は `(p/19,0)` の Le | `ListElement` と全体の `Expression`。リスト値に開いた篩を要素の篩と同じ鍵として扱わない |
| K15 | `branchProofs/branchFacts/factsHints`。条件の Le は `(p,0)`。事実は `(p,factIndex outer width truth i)`、`outer=Φ.length`、真 `1+i`、偽 `1+outer+max(width,1)+i`。 `i` は外側の事実を**含む**採否前の列の位置。旧は幅1、関係付きは全篩/連言の提供幅 | `BranchFact`。前提は `(Γ.extend t).facts ++ boolCond (.var 0) truth :: Φ.map Pred.lift`。結論は一つ持ち上げる。採否によらず元の位置を使い、採用した証明を同じ鍵のまま案内へ渡す。`branchCandidateIndex_spec` が追加候補の位置の上限を、`branchProofs_length`・`branchFacts_length`・`condition_length` が採用後の事実の数の上限を示す |
| K16 | `joinType` は p の Le 番号0 と p/19 の番号1。 `if/elseIf` はこの p を条件の規則の子3、操作節は子21に置く。各腕の文脈で得た型を、合流自身に渡す文脈で比べる | `Join` の向きと `BranchFact` の鍵を分ける。`CheckOpenInfer` の同じ規則も照合 |
| K17 | `and/or/not` は第2節の子の割り当て、短絡右辺は選択した左辺の事実を加える。左辺に条件の版があれば、その事実は p/27、再推論した右辺は p/26。関係付き and の右辺 Le は `(p/3,0)` で `rf'` を使い、偽の証明は `(p/2,0)` で `Γ.facts ++ Φ`。両方とも実際の guide の独立検査を通す | 左右の `Expression` と `BranchFact`。候補選択時の `certs.logic … .isSome` だけを検査の成功として記録しない |
| K18 | `E_Binary/E_Neg` は左/右が子0/1、単項は子0。引数は二項を p/22、単項を p で K10。結果は `(p/19,0)`。`operatorRelations=false` の候補と実際に選んだ文脈も照合 | 演算の `Argument` と `Expression`。名前付き呼び出しへ正規化するときも元の義務と一対一 |
| K19 | `inferArmsFuel` は guard なしが本体/残りで子0/1、ありは guard/本体/残りで子0/1/2。guard 本体は真で開いた述語を先頭へ、場の事実は `fieldFacts ++ liftMany … (matched ++ Φ)`。guard なしの残りは `excluded ++ Φ`。match 本体・枝の型は第2節の呼び出しの位置 | `BranchFact` と guard/本体の `Body`。guard の有無で残りの枝の事実を変える。型付けと網羅性の候補は区別 |
| K20 | `inferClausesFuel/inferClauseResultFuel`、handle/try/return/resume/lazy/lambda。第2節で呼ばれる位置。節の `context` は継続を含み事実を `params.length+1` 持ち上げる。本体はその位置で期待型へ | `Body` と `Expression`。親の文脈と別本体、開いた範囲の節はそれぞれの組で番号付け |
| K21 | `inferPipeFuel/inferPartialFuel/inferPartialConFuel/inferSpreadFuel`。第2節の頭、値、穴・残りを辿る。部分適用の式の列は `argPath = child path (if direct then 0 else 1)`。K10 は上の役割表と第2節で決まる位置、結果の Le は `(p/19,0)`。部分適用は穴の下まで実値を開き、引数列そのものを数える | `Argument`、`Expression`、`Body`。パイプ左辺を値の列の実際の位置へ写し、穴と供給済み値を同じ位置にしない |
| K22 | `inferDieFuel`。メッセージと終了呼出しそれぞれの値の列の開始位置は第2節、表示の結果は `(p/19,0)`、終了の結果は Result で `(p/25,1)`、Option で `(p/19,0)`。値を加える側ごとに `Γ, liftMany k Φ` が異なる | `Argument`、`Expression`。Result の表示は p/22、終了は p/23。Option の終了だけなら p/22 |
| K23 | `inferJoinFuel/inferJoinParts/inferInterpolationFuel/inferInterpPartsFuel/inferExprsExpectedFuel`。第2節の子と K10。補間は p/24 で部品を始め、連結の末尾の Le はその規則の p/19 の番号0 | `Argument` と式の列。各段階で増やした型、持ち上げた事実、後続の開始位置を渡す |
| K24 | `closeCallResult` は `bindingMode=.ordinary` 又は `closeValues=false` で Le `(p/19,0)`。関係付きで閉じられる結果の `CheckOuterValues.certificateQueries` の `p/18` は内部証明の診断だけ | 外部証明書を載せるのは Le の葉。子18には対応する診断を残し、Rust の交換行0。候補の順は `infer*Candidates/preferClosing` の関係付き・閉じない関係付き・普通、演算子版を含め実際に検査を通った組を使う |
| K25 | `CheckOpenArguments` は guide の独立検査。辞書、注釈、List 値と実引数の子を第2節に全件載せる。ここには `certs.logic` の読取が無く `LeCertificate.checkAs` が既成の証明を検査する | 引数の対応の照合先。形成の子を Rust の新しい照会として生成しない。通常側は `CheckArguments` と対応を確認 |
| K26 | `CheckInferCertificates.logicProof` → `certs.logic path index` → `CheckSubtyping` の `ProofContract.checkAccounted`。検索はその一組だけで、結論・ソート・前提はその都度 checker が再構成 | 一対一の比較。内部証明の診断と期待形、棄却された候補も記録するが、採用されなかった候補の証明を本番の交換へ入れない |
| K27 | `CheckValueBinding.bindingAt?/bindingAs?` は値の関係の反射性を `bindingValue?` と `bindingProofActions` で作り、`Γ.facts ++ Φ` の診断を付す。 `bindingAs?` は `coerceExpr` の seed を子20で比べた後使う | 値の項が作れない場合に合成しない。この診断は Rust の交換行0、別の K04 の外部照会があればその行だけを載せる |

どの規則でも、文脈を読み替える箇所は規則の呼出しの `Γ0/k/Γ/Φ`、expected の名前と型、置換の前後を記録する。 `bindValue` の `mode=.ordinary` または `certs.bindingMode=.ordinary` では関係を増やさない。候補が異なる問い合わせで同じ鍵を使う場合は、採用された案内で再構成した前提列と結論、ソート、候補、操作上限を照合する。同じ意味の再照会には同じ行を使う。

`checkProgramAccepted` 後半の `acceptProgram` は `ScopeSound.productionRules` 等で同じ入力の必須判定を行う。鍵の成功だけで受理としない。型付けの案内と必須判定には別のパスがあり、C3 の鍵に使うのは前者だけである。 `Exchange.CheckInput.certificateTable` から渡った表を、`CheckDeclarations.bodyChecker/bodyResult` または `CheckOpenDeclarations.bodyResult` が読む。

### 群 A で鍵を確定する条件

1. R50-L.01 は第2節と同じ抽出条件で件数と出現集合を照合する。実入口の推論に至る入口と呼出しに新しいファイルがある場合はそのファイルを索引に加える。索引の各出現に、規則・区分・子の計算式・index の式・渡す `Γ/Φ`・Rust の来歴を追記する。区分は `生成・読取／子への移動／形成・独立検査／内部証明の診断／補題・重複照合`。K03・K19〜K23 は構成子ごとに枝と呼出し先も付け、例えば `inferArmsFuel` の `guard=some` なら guard/本体/残りを子0/1/2 と書き、本体の Le の開始 index が0であることも明示する。呼び出しで同じ値を渡す場合は `p`／`index を保持` と書く。形成・補題だけの出現で index を用いない場合は `対象外` とその理由を記す。索引から機械的に欠落0を確かめ、R50.09 の担当がソースから鍵を再導出せずに使える形にする。
2. R50-L.09 は K03〜K24 の組合せで、同じ外部鍵に異なる前提・結論・型・候補が割り当たる例を再現する。例えば型の芯の子0と式の子0、List の要素の型の子と値の内側、構築全体の篩と代入、終了式の二つの値列、真偽の入れ子を調べる。衝突する照会は役割ごとに別の接頭辞か別の番号に置き、一意性の補題と旧衝突の負例を置く。候補全体の未処理0を条件とし、再現しない候補は到達不能又は鍵が異なる根拠と検査を付ける。再現できたものを後段へ送らない。変更した鍵と検査入口を、修正後の索引・件数・表・実例でレビューする。

案 B の R50-L.07a/.07b では、明示 return・record・リスト実引数と二つの実引数列について、生の問い合わせを索引の規則から説明できることを確かめる。外部証明書が必須の例では、`checkProgramAccepted` の正例と、鍵の path または index だけを変えた拒否を対にする。候補の照会と実入口で採用された照会を別記する。

## 2. ソース上の出現と照合

各出現の行番号は R50-L.09a の変更後である。位置を表す局所記法の定義と使用は [注記付きの索引](r50-l.01/key-notes.md#注記の照合) で照合する。同一行の同一呼出しが複数回現れる場合も別に数える。出現単位は `ファイル・行・列・式の形`。直接に外部証明書を読む箇所、そこへ至る位置の変更、別の用途の位置計算を合わせて数える。表の関数名は直前の定義又は補題。「K」は第1節の規則番号（T は定理・証明での出現）。同じ式に子と照会がある行は、二つの出現を別の列位置で数える。各列の子と index の完全な式は群 A で表に埋める。K06 は `leFuel` の List・Lazy・Map の値の3出現で、いずれも path と index を保持する。座標と総数は変えず、以前 K05 とした3出現を K06 へ配分した。

対象は証明書を選ぶ推論とその入口、鍵を計算・伝達する定義、前提を確かめる K25 の代表2ファイルである。 `CheckNoRangeClauses`・`CheckOpen`・`CheckInterpolation`・`CheckOpenInterpolation` も独立検査の子の位置を計算するが、外部の `certs.logic` を読まず、ここで書き出す鍵の起点や子を決めないので索引から外す。例・テストと、索引の対象ファイルに含まれない健全性の証明も対象外とする。交換の構文・版・入力の検査と表の配布は `Exchange/{Syntax,Version,CheckInput}.lean` で別に照合する。規則が新しいファイルに移った場合はこの基準で索引のファイル集合を更新する。

19 ファイルの 1,086 出現（うち T は 106 件）に、構成子・呼出し先・区分・位置・index・文脈・Rust の来歴を付した。R50-L.09 で基準の 1,064 出現から 1,150 出現へ増え、R50-L.09a の位置の局所記法と補題の導入で差し引き 64 出現減った。行・列はこの節の抽出表と対応する。同位置の委譲と頭の形成の補足、および K03・K19〜K23 の構成子別の説明は注記を参照する。[全出現の注記](r50-l.01/key-occurrences.tsv) [索引の読み方](r50-l.01/key-notes.md) [件数の内訳](r50.a-fix3/results.md#固定件数と照合記録の根拠)

抽出表は群 A の照合版 `db5e1e8509ccc00a08ae42bfaf8c1ddc11a5b88f` に固定する。検証台本はその版から表を再生成する。群 A の `r50-l.01/verify-index.py` は同じ版の Lean と案 A の C2 に対する検査である。リポジトリの根で `python3 -B <改造>/r50/r50-key-index.py` を実行すると、作業木のソースに対する座標を標準出力へ出す。 [索引の生成台本](r50-key-index.py) [検証台本](verify-r50-review.py)

次の抽出条件で、コメントと文字列・文字のリテラルを空白に置き換え（改行・桁を保持）、各行に正規表現を繰り返し適用する。次表のファイルを全て対象とし、0件のファイルも記録する。実入口から参照する範囲の外へ新しく分岐する変更では、移動先も加える。

```regex
\bchild\s+(?:(?:\w+\s+)?\d+\b|path\s+\(if[^)\n]+\))|\b(?:\w*[Pp])ath\s*\+\+|\b(?:logicProof|certs\.logic|inferLe|leFuel|functionFuel|telescopeFuel|argumentsFuel|argumentObligation(?:Path)?|argumentValuePath|factIndex|certificateQueries|valTelInfo|valTysInfo|inferValsTys|inferValsTel|checkNamed|joinType|coerceBlock|coerceExpr|bindingAs|bindingAt|logicCertificates)\b
```

| ファイル | 出現 |
|---|---:|
| `CheckAccept.lean` | 0 |
| `CheckAcceptBase.lean` | 0 |
| `CheckPreparation.lean` | 0 |
| `CheckProgramSound.lean` | 2 |
| `CheckTables.lean` | 11 |
| `CheckTablesBase.lean` | 10 |
| `CheckDeclarations.lean` | 18 |
| `CheckOpenDeclarations.lean` | 13 |
| `CheckDeclarationBase.lean` | 10 |
| `CheckEntrypoints.lean` | 8 |
| `CheckInput.lean` | 2 |
| `CheckInfer.lean` | 420 |
| `CheckOpenInfer.lean` | 428 |
| `CheckInferCertificates.lean` | 111 |
| `CheckArguments.lean` | 23 |
| `CheckOpenArguments.lean` | 23 |
| `CheckOuterValues.lean` | 4 |
| `CheckValueBinding.lean` | 3 |
| `CheckSubtyping.lean` | 0 |
| 合計 | 1086 |

### CheckProgramSound

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 22:5 | `theorem:program_parts` | T | `checkNamed p.defs (fun path n` |
| 23:5 | `theorem:program_parts` | T | `checkNamed p.impls (fun path n` |

### CheckTables

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 15:3 | `def:checkPreparedProgram` | 01 | `checkNamed p.defs (fun path n` |
| 17:3 | `def:checkPreparedProgram` | 01 | `checkNamed p.impls (fun path n` |
| 33:10 | `theorem:checkNamed_error` | T | `checkNamed table check path na` |
| 40:68 | `theorem:checkNamed_error` | T | `checkNamed, ht] using h)` |
| 43:25 | `theorem:checkNamed_error` | T | `path ++ [index]) n a >>= fu` |
| 44:9 | `theorem:checkNamed_error` | T | `checkNamed table check path ns` |
| 45:23 | `theorem:checkNamed_error` | T | `checkNamed, ht] using h` |
| 47:42 | `theorem:checkNamed_error` | T | `path ++ [index], ht, hc⟩` |
| 57:43 | `def:ProgramStopped` | 01 | `path ++ [1]) id cd (p.metho` |
| 65:71 | `def:ClosedProgramStopped` | 01 | `path ++ [1]) d.toFunDecl.te` |
| 67:43 | `def:ClosedProgramStopped` | 01 | `path ++ [1]) id cd (p.metho` |

### CheckTablesBase

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 42:5 | `def:checkNamed` | 01 | `checkNamed (table : String → O` |
| 48:26 | `def:checkNamed` | 01 | `path ++ [i]) n a` |
| 49:7 | `def:checkNamed` | 01 | `checkNamed table check path ns` |
| 58:10 | `theorem:checkNamed_sound` | T | `checkNamed table check path na` |
| 65:19 | `theorem:checkNamed_sound` | T | `checkNamed table check path re` |
| 66:21 | `theorem:checkNamed_sound` | T | `checkNamed, ht] using h` |
| 72:40 | `theorem:checkNamed_sound` | T | `path ++ [index]) name value` |
| 73:9 | `theorem:checkNamed_sound` | T | `checkNamed table check path re` |
| 74:23 | `theorem:checkNamed_sound` | T | `checkNamed, ht] using h)` |
| 79:16 | `theorem:checkNamed_sound` | T | `path ++ [index], hh.1⟩` |

### CheckDeclarations

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 15:54 | `def:bodyResult` | 02 | `logicCertificates} rows [] C Γ Φ (som` |
| 35:52 | `def:BodyTelStopped` | 02 | `logicCertificates} rows [] C Γ Φ (som` |
| 66:10 | `def:methodsResult` | 02 | `path ++ [q.methods.idxOf m]` |
| 76:8 | `def:MethodsStopped` | 02 | `path ++ [q.methods.idxOf m]` |
| 124:69 | `def:definitionDetails` | 02 | `path ++ [1]) d.toFunDecl.te` |
| 142:37 | `def:implementationDetails` | 02 | `path ++ [1]) id cd views q.` |
| 172:43 | `theorem:checkImpl_ok` | T | `path ++ [1]) id cd views =` |
| 173:39 | `theorem:checkImpl_ok` | T | `path ++ [1]) id cd views :=` |
| 182:16 | `theorem:checkImpl_ok` | T | `path ++ [1] ++ [q.methods.i` |
| 197:52 | `theorem:bodyResult_unknown` | T | `logicCertificates} rows [] C Γ Φ (som` |
| 198:59 | `theorem:bodyResult_unknown` | T | `logicCertificates} rows [] C Γ Φ (som` |
| 248:10 | `theorem:methodsResult_unknown` | T | `path ++ [q.methods.idxOf m]` |
| 264:12 | `theorem:methodsResult_unknown` | T | `path ++ [q.methods.idxOf m]` |
| 278:8 | `theorem:checkDef_closed_unknown` | T | `path ++ [1]) d.toFunDecl.te` |
| 299:8 | `def:DefinitionStopped` | 02 | `path ++ [1]) d.toFunDecl.te` |
| 301:53 | `def:DefinitionStopped` | 02 | `path ++ [1]) d.toFunDecl.te` |
| 325:8 | `theorem:checkDef_no_ranges_unknown` | T | `path ++ [1]) d.toFunDecl.te` |
| 331:62 | `theorem:checkImpl_unknown` | T | `path ++ [1]) id cd views :=` |

### CheckOpenDeclarations

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 30:58 | `def:bodyResult` | 02 | `logicCertificates} rows [] C Γ Φ (som` |
| 48:63 | `theorem:bodyResult_sound` | T | `logicCertificates} rows [] C Γ Φ (som` |
| 77:54 | `def:checkDef` | 02 | `path ++ [0]) (.dependentFn` |
| 78:83 | `def:checkDef` | 02 | `path ++ [1]) d.toFunDecl.te` |
| 90:64 | `theorem:checkDef_sound` | T | `path ++ [0]) (.dependentFn` |
| 92:10 | `theorem:checkDef_sound` | T | `path ++ [1]) d.toFunDecl.te` |
| 121:56 | `def:BodyTelStopped` | 02 | `logicCertificates} rows [] C Γ Φ (som` |
| 127:56 | `theorem:bodyResult_unknown` | T | `logicCertificates} rows [] C Γ Φ (som` |
| 128:63 | `theorem:bodyResult_unknown` | T | `logicCertificates} rows [] C Γ Φ (som` |
| 151:8 | `theorem:checkDef_unknown` | T | `path ++ [1]) d.toFunDecl.te` |
| 169:59 | `theorem:bodyResult_operatorLegacy` | T | `logicCertificates,operatorRelations :` |
| 174:91 | `theorem:bodyResult_operatorLegacy` | T | `logicCertificates}` |
| 183:59 | `theorem:expressionBodyResult_operatorLegacy` | T | `logicCertificates,operatorRelations :` |

### CheckDeclarationBase

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 76:45 | `def:checkDefWith` | 02 | `path ++ [0]) (.dependentFn` |
| 77:82 | `def:checkDefWith` | 02 | `path ++ [1]) d.toFunDecl.te` |
| 162:16 | `def:checkMethods` | 02 | `path ++ [q.methods.idxOf m]` |
| 185:39 | `def:checkSupers` | 02 | `path ++ [q.supers.idxOf s])` |
| 185:159 | `def:checkSupers` | 02 | `path ++ [q.supers.idxOf s])` |
| 193:90 | `def:checkImplWith` | 02 | `path ++ [0]) id.dictTys &&` |
| 194:36 | `def:checkImplWith` | 02 | `path ++ [1]) id cd views &&` |
| 194:79 | `def:checkImplWith` | 02 | `path ++ [2]) id cd)))` |
| 309:58 | `theorem:checkSupers_checked` | T | `path ++ [q.supers.idxOf s])` |
| 311:116 | `theorem:checkSupers_checked` | T | `path ++ [q.supers.idxOf s])` |

### CheckEntrypoints

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 84:41 | `def:checkExpr` | 26 | `logicCertificates} [] [] C Γ Φ R p pa` |
| 89:42 | `def:checkBlock` | 26 | `logicCertificates} [] [] C Γ Φ R p pa` |
| 107:60 | `theorem:checkExpr_unknown` | T | `logicCertificates} [] [] C Γ Φ R p pa` |
| 113:61 | `theorem:checkBlock_unknown` | T | `logicCertificates} [] [] C Γ Φ R p pa` |
| 120:46 | `theorem:checkExpr_operatorLegacy` | T | `logicCertificates,operatorRelations :` |
| 125:78 | `theorem:checkExpr_operatorLegacy` | T | `logicCertificates}` |
| 135:47 | `theorem:checkBlock_operatorLegacy` | T | `logicCertificates,operatorRelations :` |
| 140:79 | `theorem:checkBlock_operatorLegacy` | T | `logicCertificates}` |

### CheckInput

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 17:3 | `—` | 26 | `logicCertificates : List Nat → Nat →` |
| 68:53 | `def:child` | 26 | `path ++ [i]` |

### CheckInfer

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 80:42 | `def:outerEffect` | 24 | `child root 19` |
| 81:44 | `def:outerEffect` | 24 | `child root 20` |
| 82:50 | `def:outerEffect` | 24 | `child root 22` |
| 83:51 | `def:outerEffect` | 24 | `child root 23` |
| 95:3 | `theorem:callArgumentLists_ne` | T | `logicProof certs premises root` |
| 100:43 | `theorem:recordProof_ne_coercion` | T | `inferLe q certs Γ Φ (coerci` |
| 104:28 | `theorem:recordProof_ne_coercion` | T | `child path 20 ++ tail)` |
| 115:14 | `def:closeCallResult` | 24 | `inferLe q certs env facts (` |
| 119:35 | `def:closeCallResult` | 24 | `certificateQueries env facts (path ++` |
| 119:65 | `def:closeCallResult` | 24 | `path ++ [18]) proof)` |
| 124:5 | `def:coerceExpr` | 04 | `coerceExpr (q : Check.Input) (` |
| 136:11 | `def:coerceExpr` | 04 | `bindingAs? q.formation.atoms` |
| 138:84 | `def:coerceExpr` | 04 | `inferLe q certs Γ Φ (coerci` |
| 143:92 | `def:coerceExpr` | 04 | `inferLe q certs Γ Φ (coerci` |
| 144:87 | `def:coerceExpr` | 04 | `logicProof certs (Γ.facts ++ Φ` |
| 145:101 | `def:coerceExpr` | 04 | `inferLe q certs Γ Φ (coerci` |
| 153:14 | `def:bindValue` | 27 | `bindingAt? q.D Γ Φ path e s.t` |
| 158:5 | `def:coerceBlock` | 03 | `coerceBlock (q : Check.Input) (` |
| 168:61 | `def:coerceBlock` | 03 | `inferLe q certs Γ Φ (coerci` |
| 186:3 | `def:fnTel` | 24 | `inferLe q certs env facts (` |
| 190:49 | `theorem:joinCertificates_ne` | T | `inferLe q certs Γ Φ path 0` |
| 204:13 | `def:joinType` | 16 | `joinType (q : Check.Input) (` |
| 206:13 | `def:joinType` | 16 | `inferLe q certs Γ Φ path 0` |
| 221:13 | `def:valTelInfo` | 10 | `valTelInfo (q : Check.Input) (` |
| 224:54 | `def:valTelInfo` | 10 | `inferValsTel q certs C Γ0 k Γ Φ` |
| 226:13 | `def:valTysInfo` | 10 | `valTysInfo (q : Check.Input) (` |
| 229:39 | `def:valTysInfo` | 10 | `inferValsTys q certs C Γ0 k Γ Φ` |
| 234:3 | `abbrev:BranchProofs` | 24 | `factIndex outer width value i` |
| 240:59 | `theorem:branchCandidateIndex_spec` | T | `factIndex outer width value (` |
| 249:56 | `theorem:branchCandidates_true_ne_false` | T | `factIndex outer width false j` |
| 259:5 | `def:branchProofs` | 15 | `logicProof certs premise path` |
| 260:65 | `def:branchProofs` | 15 | `factIndex Φ.length width valu` |
| 266:24 | `def:branchProofs` | 15 | `certs.logic path index).isSome` |
| 274:9 | `theorem:branchProofs_candidate_keys` | T | `logicProof certs premise path` |
| 275:69 | `theorem:branchProofs_candidate_keys` | T | `factIndex Φ.length width valu` |
| 277:30 | `theorem:branchProofs_candidate_keys` | T | `factIndex Φ.length width valu` |
| 281:17 | `theorem:branchProofs_candidate_keys` | T | `certs.logic path (factIndex Φ.l` |
| 281:35 | `theorem:branchProofs_candidate_keys` | T | `factIndex Φ.length width valu` |
| 329:17 | `def:factsHints` | 15 | `inferLe q certs (Γ.extend t` |
| 409:23 | `def:inferJoinFuel` | 23 | `valTelInfo q certs C Γ0 k Γ Φ` |
| 411:96 | `def:inferJoinFuel` | 23 | `inferLe q certs Γ Φ (result` |
| 414:12 | `def:inferJoinFuel` | 23 | `child path 0) fuel rest` |
| 423:16 | `def:inferJoinParts` | 23 | `valTysInfo q certs C Γ0 k Γ Φ` |
| 428:60 | `def:inferJoinParts` | 23 | `child path 0) (xs.length+2) (x::` |
| 496:91 | `def:inferExprFuel` | 03 | `child path 0) body` |
| 497:20 | `def:inferExprFuel` | 03 | `coerceExpr q certs (Γ.map fun` |
| 497:65 | `def:inferExprFuel` | 03 | `child path 0) body s a Eff.empty` |
| 512:31 | `def:inferExprFuel` | 12 | `valTelInfo q certs C (hideCont` |
| 517:101 | `def:inferExprFuel` | 12 | `inferLe q certs env facts (` |
| 525:20 | `def:inferExprFuel` | 12 | `valTysInfo q certs C Γ k (bind` |
| 529:64 | `def:inferExprFuel` | 03 | `child path 0) e` |
| 531:60 | `def:inferExprFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 531:84 | `def:inferExprFuel` | 03 | `child path 0) e s t ef).guide]` |
| 534:65 | `def:inferExprFuel` | 03 | `child path 0) b` |
| 535:112 | `def:inferExprFuel` | 03 | `coerceBlock q certs Γ Φ (child` |
| 535:137 | `def:inferExprFuel` | 03 | `child path 0) s t ef).guide]}` |
| 537:74 | `def:inferExprFuel` | 12 | `child path 0) args` |
| 539:20 | `def:inferExprFuel` | 12 | `valTysInfo q certs C Γ k (bind` |
| 544:73 | `def:inferExprFuel` | 13 | `child path 0) args` |
| 549:20 | `def:inferExprFuel` | 13 | `valTysInfo q certs C Γ k env f` |
| 563:70 | `def:inferExprFuel` | 13 | `child path 0) base` |
| 564:73 | `def:inferExprFuel` | 13 | `child path 1) args` |
| 571:20 | `def:inferExprFuel` | 13 | `valTysInfo q certs C env 0 env` |
| 574:21 | `def:inferExprFuel` | 13 | `coerceExpr q certs Γ Φ (child` |
| 574:45 | `def:inferExprFuel` | 13 | `child path 0) base sb source ef` |
| 588:35 | `def:inferExprFuel` | 11 | `valTelInfo q certs C Γ 0 Γ Φ p` |
| 595:35 | `def:inferExprFuel` | 11 | `inferLe q certs Γ Φ (result` |
| 597:78 | `def:inferExprFuel` | 11 | `child path 0) args.evaluated` |
| 601:34 | `def:inferExprFuel` | 11 | `valTelInfo q certs C Γ k env f` |
| 604:330 | `def:inferExprFuel` | 11 | `inferLe q certs env facts (` |
| 606:74 | `def:inferExprFuel` | 11 | `child path 0) f` |
| 608:77 | `def:inferExprFuel` | 11 | `child path 1) args` |
| 610:33 | `def:inferExprFuel` | 11 | `valTelInfo q certs C Γ k env f` |
| 613:26 | `def:inferExprFuel` | 11 | `coerceExpr q certs Γ Φ (child` |
| 613:50 | `def:inferExprFuel` | 11 | `child path 0) f sf (.dependentFn` |
| 614:347 | `def:inferExprFuel` | 11 | `inferLe q certs env facts (` |
| 614:420 | `def:inferExprFuel` | 11 | `coerceExpr q certs Γ Φ (child` |
| 614:444 | `def:inferExprFuel` | 11 | `child path 0) f sf (.dependentFn` |
| 619:72 | `def:inferExprFuel` | 18 | `child path 0) lhs` |
| 620:72 | `def:inferExprFuel` | 18 | `child path 1) rhs` |
| 622:31 | `def:inferExprFuel` | 18 | `valTelInfo q certs C Γ 2 env f` |
| 624:123 | `def:inferExprFuel` | 18 | `inferLe q certs env facts (` |
| 625:17 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 625:41 | `def:inferExprFuel` | 18 | `child path 0) lhs sl t ef).guide` |
| 625:76 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 625:100 | `def:inferExprFuel` | 18 | `child path 1) rhs sr t ef).guide` |
| 625:276 | `def:inferExprFuel` | 18 | `inferLe q certs env facts (` |
| 625:349 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 625:373 | `def:inferExprFuel` | 18 | `child path 0) lhs sl t allowed).` |
| 625:413 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 625:437 | `def:inferExprFuel` | 18 | `child path 1) rhs sr t allowed).` |
| 629:72 | `def:inferExprFuel` | 18 | `child path 0) lhs` |
| 630:72 | `def:inferExprFuel` | 18 | `child path 1) rhs` |
| 631:63 | `def:inferExprFuel` | 18 | `child path 0) lhs sl` |
| 632:64 | `def:inferExprFuel` | 18 | `child path 1) rhs sr` |
| 635:31 | `def:inferExprFuel` | 18 | `valTelInfo q certs C Γ 2 env f` |
| 639:161 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 639:185 | `def:inferExprFuel` | 18 | `child path 0) lhs sl sl.type ef)` |
| 639:225 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 639:249 | `def:inferExprFuel` | 18 | `child path 1) rhs sr sr.type ef)` |
| 640:183 | `def:inferExprFuel` | 18 | `inferLe q certs env facts (` |
| 640:256 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 640:280 | `def:inferExprFuel` | 18 | `child path 0) lhs sl sl.type all` |
| 640:325 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 640:349 | `def:inferExprFuel` | 18 | `child path 1) rhs sr sr.type all` |
| 646:72 | `def:inferExprFuel` | 18 | `child path 0) e` |
| 648:31 | `def:inferExprFuel` | 18 | `valTelInfo q certs C Γ 1 env f` |
| 650:115 | `def:inferExprFuel` | 18 | `inferLe q certs env facts (` |
| 651:17 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 651:41 | `def:inferExprFuel` | 18 | `child path 0) e se t ef).guide])` |
| 655:72 | `def:inferExprFuel` | 18 | `child path 0) e` |
| 656:62 | `def:inferExprFuel` | 18 | `child path 0) e se` |
| 659:31 | `def:inferExprFuel` | 18 | `valTelInfo q certs C Γ 1 env f` |
| 662:158 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 662:182 | `def:inferExprFuel` | 18 | `child path 0) e se se.type ef).g` |
| 663:180 | `def:inferExprFuel` | 18 | `inferLe q certs env facts (` |
| 663:253 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 663:277 | `def:inferExprFuel` | 18 | `child path 0) e se se.type allow` |
| 665:70 | `def:inferExprFuel` | 17 | `child path 0) e` |
| 668:70 | `def:inferExprFuel` | 17 | `child path 0) lhs` |
| 672:66 | `def:inferExprFuel` | 17 | `child path 1) rhs` |
| 676:15 | `def:inferExprFuel` | 17 | `coerceExpr q certs Γ Φ (child` |
| 676:39 | `def:inferExprFuel` | 17 | `child path 0) lhs sl sl.type ef)` |
| 676:80 | `def:inferExprFuel` | 17 | `coerceExpr q certs Γ rf (child` |
| 676:105 | `def:inferExprFuel` | 17 | `child path 1) rhs sr (.base .boo` |
| 681:55 | `def:inferExprFuel` | 17 | `child path 27) t true facts.lengt` |
| 684:95 | `def:inferExprFuel` | 17 | `child path 26) rhs` |
| 697:24 | `def:inferExprFuel` | 17 | `inferLe q certs Γ rf' (chil` |
| 697:47 | `def:inferExprFuel` | 17 | `child path 3) 0 rt b` |
| 699:16 | `def:inferExprFuel` | 17 | `certs.logic (child path 3) 0).i` |
| 699:29 | `def:inferExprFuel` | 17 | `child path 3) 0).isSome` |
| 702:31 | `def:inferExprFuel` | 17 | `logicProof certs (Γ.facts ++ Φ` |
| 702:64 | `def:inferExprFuel` | 17 | `child path 2) 0 falseGoal` |
| 705:31 | `def:inferExprFuel` | 17 | `certs.logic (child path 2) 0).i` |
| 705:44 | `def:inferExprFuel` | 17 | `child path 2) 0).isSome` |
| 711:17 | `def:inferExprFuel` | 17 | `coerceExpr q certs Γ Φ (child` |
| 711:41 | `def:inferExprFuel` | 17 | `child path 0) lhs {type := lt, e` |
| 718:73 | `def:inferExprFuel` | 14 | `child path 0) es` |
| 720:20 | `def:inferExprFuel` | 14 | `valTysInfo q certs C Γ k (bind` |
| 726:118 | `def:inferExprFuel` | 14 | `logicProof certs ((bindParams` |
| 727:97 | `def:inferExprFuel` | 14 | `inferLe q certs Γ Φ (result` |
| 728:95 | `def:inferExprFuel` | 14 | `inferLe q certs Γ Φ (result` |
| 731:104 | `def:inferExprFuel` | 20 | `child path 0) body` |
| 733:15 | `def:inferExprFuel` | 20 | `coerceBlock q certs env facts (` |
| 733:46 | `def:inferExprFuel` | 20 | `child path 0) s (r.shiftV ps.len` |
| 735:71 | `def:inferExprFuel` | 16 | `child path 0) cond` |
| 737:67 | `def:inferExprFuel` | 16 | `child path 1) yes` |
| 738:67 | `def:inferExprFuel` | 16 | `child path 2) no` |
| 739:31 | `def:inferExprFuel` | 16 | `joinType q certs Γ Φ (child` |
| 739:53 | `def:inferExprFuel` | 16 | `child path 3) sy.type sn.type` |
| 743:15 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ Φ (child` |
| 743:39 | `def:inferExprFuel` | 16 | `child path 0) cond sc sc.type ef` |
| 743:81 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fy (child` |
| 743:107 | `def:inferExprFuel` | 16 | `child path 1) sy a ef).guide, (c` |
| 743:138 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fn (child` |
| 743:164 | `def:inferExprFuel` | 16 | `child path 2) sn a ef).guide] wi` |
| 743:256 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ Φ (child` |
| 743:280 | `def:inferExprFuel` | 16 | `child path 0) cond sc sc.type al` |
| 743:327 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fy (child` |
| 743:353 | `def:inferExprFuel` | 16 | `child path 1) sy target allowed)` |
| 743:394 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fn (child` |
| 743:420 | `def:inferExprFuel` | 16 | `child path 2) sn target allowed)` |
| 745:71 | `def:inferExprFuel` | 16 | `child path 0) cond` |
| 747:67 | `def:inferExprFuel` | 16 | `child path 1) yes` |
| 748:66 | `def:inferExprFuel` | 16 | `child path 2) no` |
| 749:31 | `def:inferExprFuel` | 16 | `joinType q certs Γ Φ (child` |
| 749:53 | `def:inferExprFuel` | 16 | `child path 3) sy.type sn.type` |
| 753:15 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ Φ (child` |
| 753:39 | `def:inferExprFuel` | 16 | `child path 0) cond sc sc.type ef` |
| 753:81 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fy (child` |
| 753:107 | `def:inferExprFuel` | 16 | `child path 1) sy a ef).guide, (c` |
| 753:138 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ fn (child` |
| 753:163 | `def:inferExprFuel` | 16 | `child path 2) no sn a ef).guide]` |
| 753:262 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ Φ (child` |
| 753:286 | `def:inferExprFuel` | 16 | `child path 0) cond sc sc.type al` |
| 753:333 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fy (child` |
| 753:359 | `def:inferExprFuel` | 16 | `child path 1) sy target allowed)` |
| 753:400 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ fn (child` |
| 753:425 | `def:inferExprFuel` | 16 | `child path 2) no sn target allow` |
| 755:71 | `def:inferExprFuel` | 16 | `child path 0) cond` |
| 757:67 | `def:inferExprFuel` | 16 | `child path 1) yes` |
| 760:15 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ Φ (child` |
| 760:39 | `def:inferExprFuel` | 16 | `child path 0) cond sc sc.type ef` |
| 760:81 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fy (child` |
| 760:107 | `def:inferExprFuel` | 16 | `child path 1) sy (.base .unit) e` |
| 762:70 | `def:inferExprFuel` | 19 | `child path 0) source` |
| 765:14 | `def:inferExprFuel` | 19 | `child path 1) arms (se.type.shif` |
| 768:15 | `def:inferExprFuel` | 19 | `coerceExpr q certs Γ Φ (child` |
| 768:39 | `def:inferExprFuel` | 19 | `child path 0) source se se.type` |
| 771:65 | `def:inferExprFuel` | 20 | `child path 0) e` |
| 774:44 | `def:inferExprFuel` | 20 | `coerceExpr q certs Γ Φ (child` |
| 774:68 | `def:inferExprFuel` | 20 | `child path 0) e se r se.effect).` |
| 776:87 | `def:inferExprFuel` | 20 | `child path 0) body` |
| 778:15 | `def:inferExprFuel` | 20 | `coerceBlock q certs (hideConts` |
| 778:52 | `def:inferExprFuel` | 20 | `child path 0) sb sb.type Eff.emp` |
| 783:74 | `def:inferExprFuel` | 20 | `child path 0) e` |
| 784:68 | `def:inferExprFuel` | 20 | `coerceExpr q certs Γ Φ (child` |
| 784:92 | `def:inferExprFuel` | 20 | `child path 0) e se b ec).guide])` |
| 787:70 | `def:inferExprFuel` | 20 | `child path 0) e` |
| 789:115 | `def:inferExprFuel` | 20 | `child path 1) body` |
| 793:45 | `def:inferExprFuel` | 20 | `coerceExpr q certs Γ Φ (child` |
| 793:69 | `def:inferExprFuel` | 20 | `child path 0) e se (.opaque o (.` |
| 793:126 | `def:inferExprFuel` | 20 | `coerceBlock q certs env facts (` |
| 793:157 | `def:inferExprFuel` | 20 | `child path 1) sb (result.shiftV` |
| 795:71 | `def:inferExprFuel` | 20 | `child path 0) body` |
| 799:70 | `def:inferExprFuel` | 20 | `child path 1) clause` |
| 803:15 | `def:inferExprFuel` | 20 | `coerceBlock q certs Γ Φ (child` |
| 803:40 | `def:inferExprFuel` | 20 | `child path 0) sb t sb.effect).gu` |
| 803:78 | `def:inferExprFuel` | 20 | `coerceBlock q certs env facts (` |
| 803:109 | `def:inferExprFuel` | 20 | `child path 1) sc ((shiftTypes 1` |
| 806:71 | `def:inferExprFuel` | 20 | `child path 0) body` |
| 810:95 | `def:inferExprFuel` | 20 | `child path 1) cs sb.type rest` |
| 812:78 | `def:inferExprFuel` | 20 | `child path 1) cs result guess` |
| 814:76 | `def:inferExprFuel` | 20 | `child path 1) cs result ef` |
| 815:29 | `def:inferExprFuel` | 20 | `coerceBlock q certs Γ Φ (child` |
| 815:54 | `def:inferExprFuel` | 20 | `child path 0) sb result sb.effec` |
| 817:27 | `def:inferExprFuel` | 20 | `coerceBlock q certs Γ Φ (child` |
| 817:52 | `def:inferExprFuel` | 20 | `child path 0) sb target sb.effec` |
| 818:90 | `def:inferExprFuel` | 20 | `child path 1) cs target allowed` |
| 825:76 | `def:inferExprFuel` | 21 | `child path 0) source` |
| 828:31 | `def:inferExprFuel` | 21 | `valTelInfo q certs C Γ 0 Γ Φ p` |
| 831:29 | `def:inferExprFuel` | 21 | `inferLe q certs Γ Φ (result` |
| 832:17 | `def:inferExprFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 832:41 | `def:inferExprFuel` | 21 | `child path 0) source original or` |
| 837:31 | `def:inferExprFuel` | 21 | `valTelInfo q certs C Γ 0 Γ Φ p` |
| 840:29 | `def:inferExprFuel` | 21 | `inferLe q certs Γ Φ (result` |
| 844:70 | `def:inferExprFuel` | 20 | `child path 0) source` |
| 846:74 | `def:inferExprFuel` | 20 | `coerceExpr q certs Γ Φ (child` |
| 846:98 | `def:inferExprFuel` | 20 | `child path 0) source se se.type.` |
| 849:70 | `def:inferExprFuel` | 20 | `child path 0) source` |
| 851:74 | `def:inferExprFuel` | 20 | `coerceExpr q certs Γ Φ (child` |
| 851:98 | `def:inferExprFuel` | 20 | `child path 0) source se se.type.` |
| 866:70 | `def:inferExprsFuel` | 03 | `child path 0) e` |
| 867:69 | `def:inferExprsFuel` | 03 | `child path 1) rest` |
| 868:53 | `def:inferExprsFuel` | 03 | `child path 0) e se` |
| 869:121 | `def:inferExprsFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 869:145 | `def:inferExprsFuel` | 03 | `child path 0) e se se.type ef).g` |
| 880:62 | `def:inferFixedFuel` | 03 | `child path 0) rest` |
| 883:71 | `def:inferFixedFuel` | 03 | `child path 0) e` |
| 884:62 | `def:inferFixedFuel` | 03 | `child path 1) rest` |
| 885:124 | `def:inferFixedFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 885:148 | `def:inferFixedFuel` | 03 | `child path 0) e se se.type ef).g` |
| 906:112 | `def:inferArmsFuel` | 19 | `child path 0) body` |
| 907:83 | `def:inferArmsFuel` | 19 | `child path 1) rest a b` |
| 910:18 | `def:inferArmsFuel` | 19 | `coerceBlock q certs env facts (` |
| 910:49 | `def:inferArmsFuel` | 19 | `child path 0) sb (b.shiftV δ.len` |
| 912:102 | `def:inferArmsFuel` | 19 | `child path 0) guard` |
| 918:116 | `def:inferArmsFuel` | 19 | `child path 1) body` |
| 919:69 | `def:inferArmsFuel` | 19 | `child path 2) rest a b` |
| 922:18 | `def:inferArmsFuel` | 19 | `coerceExpr q certs (hideConts` |
| 922:60 | `def:inferArmsFuel` | 19 | `child path 0) guard sg (.refined` |
| 922:135 | `def:inferArmsFuel` | 19 | `coerceBlock q certs env bodyFac` |
| 922:170 | `def:inferArmsFuel` | 19 | `child path 1) sb (b.shiftV δ.len` |
| 939:95 | `def:inferClausesFuel` | 20 | `child path 0) body` |
| 940:77 | `def:inferClausesFuel` | 20 | `child path 1) rest a ef` |
| 945:16 | `def:inferClausesFuel` | 20 | `coerceBlock q certs env facts (` |
| 945:47 | `def:inferClausesFuel` | 20 | `child path 0) se target` |
| 962:95 | `def:inferClauseResultFuel` | 20 | `child path 0) body` |
| 965:36 | `def:inferClauseResultFuel` | 20 | `joinType q certs Γ Φ (child` |
| 965:58 | `def:inferClauseResultFuel` | 20 | `child path 21) a projected` |
| 966:97 | `def:inferClauseResultFuel` | 20 | `child path 1) rest result ef` |
| 978:65 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 979:114 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 979:138 | `def:inferBlockFuel` | 03 | `child path 0) e se t ef).guide]}` |
| 981:70 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 982:63 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 982:87 | `def:inferBlockFuel` | 03 | `child path 0) e se t se.effect).` |
| 984:70 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 989:101 | `def:inferBlockFuel` | 03 | `child path 0) rest` |
| 991:47 | `def:inferBlockFuel` | 03 | `coerceBlock q certs env facts (` |
| 991:78 | `def:inferBlockFuel` | 03 | `child path 0) sr (a.shiftV 1 0)` |
| 991:192 | `def:inferBlockFuel` | 03 | `coerceBlock q certs env facts (` |
| 991:223 | `def:inferBlockFuel` | 03 | `child path 0) sr (t.shiftV 1 0)` |
| 993:70 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 995:110 | `def:inferBlockFuel` | 03 | `child path 1) rest` |
| 997:40 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 997:64 | `def:inferBlockFuel` | 03 | `child path 0) e se t ef).guide,` |
| 997:97 | `def:inferBlockFuel` | 03 | `coerceBlock q certs env facts (` |
| 997:128 | `def:inferBlockFuel` | 03 | `child path 1) sr (a.shiftV 1 0)` |
| 997:246 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 997:270 | `def:inferBlockFuel` | 03 | `child path 0) e se t allowed).gu` |
| 997:308 | `def:inferBlockFuel` | 03 | `coerceBlock q certs env facts (` |
| 997:339 | `def:inferBlockFuel` | 03 | `child path 1) sr (result.shiftV` |
| 999:70 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 1000:66 | `def:inferBlockFuel` | 03 | `child path 1) rest` |
| 1005:14 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1005:38 | `def:inferBlockFuel` | 03 | `child path 0) e se target ef).gu` |
| 1005:76 | `def:inferBlockFuel` | 03 | `coerceBlock q certs Γ Φ (child` |
| 1005:101 | `def:inferBlockFuel` | 03 | `child path 1) sr sr.type ef).gui` |
| 1005:248 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1005:272 | `def:inferBlockFuel` | 03 | `child path 0) e se target allowe` |
| 1005:315 | `def:inferBlockFuel` | 03 | `coerceBlock q certs Γ Φ (child` |
| 1005:340 | `def:inferBlockFuel` | 03 | `child path 1) sr result allowed)` |
| 1007:70 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 1008:62 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1008:86 | `def:inferBlockFuel` | 03 | `child path 0) e se t se.effect).` |
| 1011:70 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 1014:47 | `def:inferBlockFuel` | 03 | `child path 1) rest` |
| 1016:43 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1016:67 | `def:inferBlockFuel` | 03 | `child path 0) e se t ef).guide,` |
| 1016:100 | `def:inferBlockFuel` | 03 | `coerceBlock q certs env facts (` |
| 1016:131 | `def:inferBlockFuel` | 03 | `child path 1) sr (a.shiftV δ.len` |
| 1016:266 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1016:290 | `def:inferBlockFuel` | 03 | `child path 0) e se t allowed).gu` |
| 1016:328 | `def:inferBlockFuel` | 03 | `coerceBlock q certs env facts (` |
| 1016:359 | `def:inferBlockFuel` | 03 | `child path 1) sr (result.shiftV` |
| 1025:66 | `def:inferPipeFuel` | 21 | `child path 0) lhs` |
| 1026:59 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl` |
| 1030:73 | `def:inferPipeFuel` | 21 | `child path 1) args` |
| 1032:20 | `def:inferPipeFuel` | 21 | `valTysInfo q certs C Γ k env f` |
| 1036:15 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1036:39 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type ef)` |
| 1039:20 | `def:inferPipeFuel` | 21 | `valTysInfo q certs C Γ 1 (bind` |
| 1046:77 | `def:inferPipeFuel` | 21 | `child path 1) args` |
| 1050:33 | `def:inferPipeFuel` | 21 | `valTelInfo q certs C Γ k env f` |
| 1053:19 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1053:43 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type ef)` |
| 1053:279 | `def:inferPipeFuel` | 21 | `inferLe q certs env facts (` |
| 1053:352 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1053:376 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type all` |
| 1055:74 | `def:inferPipeFuel` | 21 | `child path 1) f` |
| 1057:77 | `def:inferPipeFuel` | 21 | `child path 2) args` |
| 1060:33 | `def:inferPipeFuel` | 21 | `valTelInfo q certs C Γ k env f` |
| 1063:19 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1063:43 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type ef)` |
| 1063:84 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1063:108 | `def:inferPipeFuel` | 21 | `child path 1) f sf (.dependentFn` |
| 1063:349 | `def:inferPipeFuel` | 21 | `inferLe q certs env facts (` |
| 1063:422 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1063:446 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type all` |
| 1063:492 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1063:516 | `def:inferPipeFuel` | 21 | `child path 1) f sf (.dependentFn` |
| 1069:33 | `def:inferPipeFuel` | 21 | `valTelInfo q certs C Γ 1 env f` |
| 1073:19 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1073:43 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type ef)` |
| 1073:242 | `def:inferPipeFuel` | 21 | `inferLe q certs env facts (` |
| 1073:315 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1073:339 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type all` |
| 1075:74 | `def:inferPipeFuel` | 21 | `child path 1) rhs` |
| 1078:33 | `def:inferPipeFuel` | 21 | `valTelInfo q certs C Γ 2 env f` |
| 1081:19 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1081:43 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type ef)` |
| 1081:84 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1081:108 | `def:inferPipeFuel` | 21 | `child path 1) rhs sr (.dependent` |
| 1081:314 | `def:inferPipeFuel` | 21 | `inferLe q certs env facts (` |
| 1081:387 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1081:411 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type all` |
| 1081:457 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1081:481 | `def:inferPipeFuel` | 21 | `child path 1) rhs sr (.dependent` |
| 1094:22 | `def:inferPartialFuel` | 21 | `child path (if direct then 0 else 1)` |
| 1102:105 | `def:inferPartialFuel` | 21 | `child path 0) f` |
| 1109:24 | `def:inferPartialFuel` | 21 | `valTelInfo q certs C Γ k env f` |
| 1112:158 | `def:inferPartialFuel` | 21 | `inferLe q certs env facts (` |
| 1113:143 | `def:inferPartialFuel` | 21 | `inferLe q certs env facts (` |
| 1117:24 | `def:inferPartialFuel` | 21 | `coerceExpr q certs gh Φ (child` |
| 1117:49 | `def:inferPartialFuel` | 21 | `child path 0) f sf (.dependentFn` |
| 1133:77 | `def:inferPartialConFuel` | 21 | `child path 0) args` |
| 1137:16 | `def:inferPartialConFuel` | 21 | `valTysInfo q certs C Γ k env f` |
| 1140:105 | `def:inferPartialConFuel` | 21 | `inferLe q certs env facts (` |
| 1150:70 | `def:inferDieFuel` | 22 | `child path 0) source` |
| 1160:28 | `def:inferDieFuel` | 22 | `valTelInfo q certs C Γ k gsEnv` |
| 1161:28 | `def:inferDieFuel` | 22 | `valTelInfo q certs C Γ (k+1) g` |
| 1164:33 | `def:inferDieFuel` | 22 | `coerceExpr q certs Γ Φ (child` |
| 1164:57 | `def:inferDieFuel` | 22 | `child path 0) source se st ef).g` |
| 1168:89 | `def:inferDieFuel` | 22 | `child path 1) msg` |
| 1169:41 | `def:inferDieFuel` | 22 | `coerceExpr q certs (hideConts` |
| 1169:77 | `def:inferDieFuel` | 22 | `child path 1) msg sm (.base .str` |
| 1171:108 | `def:inferDieFuel` | 22 | `inferLe q certs gsEnv (lift` |
| 1171:186 | `def:inferDieFuel` | 22 | `inferLe q certs gxEnv (lift` |
| 1171:228 | `def:inferDieFuel` | 22 | `child path 25) 1 rx (t.shiftV (k+` |
| 1173:70 | `def:inferDieFuel` | 22 | `child path 0) source` |
| 1180:28 | `def:inferDieFuel` | 22 | `valTelInfo q certs C Γ k env f` |
| 1182:33 | `def:inferDieFuel` | 22 | `coerceExpr q certs Γ Φ (child` |
| 1182:57 | `def:inferDieFuel` | 22 | `child path 0) source se st ef).g` |
| 1186:89 | `def:inferDieFuel` | 22 | `child path 1) msg` |
| 1187:41 | `def:inferDieFuel` | 22 | `coerceExpr q certs (hideConts` |
| 1187:77 | `def:inferDieFuel` | 22 | `child path 1) msg sm (.base .str` |
| 1189:105 | `def:inferDieFuel` | 22 | `inferLe q certs env facts (` |
| 1200:70 | `def:inferSpreadFuel` | 21 | `child path 0) before` |
| 1201:66 | `def:inferSpreadFuel` | 21 | `child path 1) spread` |
| 1202:70 | `def:inferSpreadFuel` | 21 | `child path 2) after` |
| 1210:22 | `def:inferSpreadFuel` | 21 | `valTysInfo q certs C Γ k env f` |
| 1213:29 | `def:inferSpreadFuel` | 21 | `valTelInfo q certs C Γ k env f` |
| 1216:76 | `def:inferSpreadFuel` | 21 | `inferLe q certs env facts (` |
| 1218:29 | `def:inferSpreadFuel` | 21 | `valTelInfo q certs C Γ k env f` |
| 1221:76 | `def:inferSpreadFuel` | 21 | `inferLe q certs env facts (` |
| 1223:29 | `def:inferSpreadFuel` | 21 | `valTelInfo q certs C Γ k env f` |
| 1226:32 | `def:inferSpreadFuel` | 21 | `valTelInfo q certs C Γ (k+1) e` |
| 1229:87 | `def:inferSpreadFuel` | 21 | `inferLe q certs env' facts'` |
| 1232:23 | `def:inferSpreadFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1232:47 | `def:inferSpreadFuel` | 21 | `child path 1) spread ss ss.type` |
| 1241:70 | `def:inferInterpolationFuel` | 23 | `child path 0) es` |
| 1244:10 | `def:inferInterpolationFuel` | 23 | `child path 24) parts (boundVars k` |
| 1246:69 | `def:inferInterpolationFuel` | 23 | `child path 0) es as ef` |
| 1258:70 | `def:inferExprsExpectedFuel` | 23 | `child path 0) e` |
| 1259:72 | `def:inferExprsExpectedFuel` | 23 | `child path 1) es as ef` |
| 1260:40 | `def:inferExprsExpectedFuel` | 23 | `coerceExpr q certs Γ Φ (child` |
| 1260:64 | `def:inferExprsExpectedFuel` | 23 | `child path 0) e se a ef).guide,g` |
| 1271:64 | `def:inferInterpPartsFuel` | 23 | `child path 0) acc` |
| 1274:75 | `def:inferInterpPartsFuel` | 23 | `child path 0) ps values fs` |
| 1279:75 | `def:inferInterpPartsFuel` | 23 | `child path 0) ps vs fs (acc ++ [` |
| 1286:27 | `def:inferInterpPartsFuel` | 23 | `valTelInfo q certs C Γ0 k Γ Φ` |
| 1288:108 | `def:inferInterpPartsFuel` | 23 | `child path 0)` |
| 1338:63 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e` |
| 1339:48 | `def:inferBlockExpectedFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1339:72 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e se target allowe` |
| 1341:68 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e` |
| 1343:38 | `def:inferBlockExpectedFuel` | 03 | `child path 1) rest (target.shift` |
| 1344:48 | `def:inferBlockExpectedFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1344:72 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e se t allowed).gu` |
| 1346:68 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e` |
| 1347:72 | `def:inferBlockExpectedFuel` | 03 | `child path 1) rest target allowe` |
| 1351:13 | `def:inferBlockExpectedFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1351:37 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e se a allowed).gu` |
| 1354:71 | `def:inferBlockExpectedFuel` | 03 | `child path 0) rest` |
| 1359:68 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e` |
| 1361:45 | `def:inferBlockExpectedFuel` | 03 | `child path 1) rest (target.shift` |
| 1362:51 | `def:inferBlockExpectedFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1362:75 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e se t allowed).gu` |
| 1365:15 | `def:inferBlockExpectedFuel` | 03 | `coerceBlock q certs Γ Φ path s` |

### CheckOpenInfer

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 87:42 | `def:outerEffect` | 24 | `child root 19` |
| 88:44 | `def:outerEffect` | 24 | `child root 20` |
| 89:50 | `def:outerEffect` | 24 | `child root 22` |
| 90:51 | `def:outerEffect` | 24 | `child root 23` |
| 102:3 | `theorem:callArgumentLists_ne` | T | `logicProof certs premises root` |
| 107:43 | `theorem:recordProof_ne_coercion` | T | `inferLe q certs Γ Φ (coerci` |
| 111:28 | `theorem:recordProof_ne_coercion` | T | `child path 20 ++ tail)` |
| 122:14 | `def:closeCallResult` | 24 | `inferLe q certs env facts (` |
| 126:35 | `def:closeCallResult` | 24 | `certificateQueries env facts (path ++` |
| 126:65 | `def:closeCallResult` | 24 | `path ++ [18]) proof)` |
| 131:5 | `def:coerceExpr` | 04 | `coerceExpr (q : Check.Input) (` |
| 143:11 | `def:coerceExpr` | 04 | `bindingAs? q.formation.atoms` |
| 145:84 | `def:coerceExpr` | 04 | `inferLe q certs Γ Φ (coerci` |
| 150:92 | `def:coerceExpr` | 04 | `inferLe q certs Γ Φ (coerci` |
| 151:87 | `def:coerceExpr` | 04 | `logicProof certs (Γ.facts ++ Φ` |
| 152:101 | `def:coerceExpr` | 04 | `inferLe q certs Γ Φ (coerci` |
| 160:14 | `def:bindValue` | 27 | `bindingAt? q.D Γ Φ path e s.t` |
| 165:5 | `def:coerceBlock` | 03 | `coerceBlock (q : Check.Input) (` |
| 175:61 | `def:coerceBlock` | 03 | `inferLe q certs Γ Φ (coerci` |
| 193:3 | `def:fnTel` | 24 | `inferLe q certs env facts (` |
| 197:49 | `theorem:joinCertificates_ne` | T | `inferLe q certs Γ Φ path 0` |
| 211:13 | `def:joinType` | 16 | `joinType (q : Check.Input) (` |
| 213:13 | `def:joinType` | 16 | `inferLe q certs Γ Φ path 0` |
| 228:13 | `def:valTelInfo` | 10 | `valTelInfo (q : Check.Input) (` |
| 231:54 | `def:valTelInfo` | 10 | `inferValsTel q certs C Γ0 k Γ Φ` |
| 233:13 | `def:valTysInfo` | 10 | `valTysInfo (q : Check.Input) (` |
| 236:39 | `def:valTysInfo` | 10 | `inferValsTys q certs C Γ0 k Γ Φ` |
| 241:3 | `abbrev:BranchProofs` | 24 | `factIndex outer width value i` |
| 247:59 | `theorem:branchCandidateIndex_spec` | T | `factIndex outer width value (` |
| 256:56 | `theorem:branchCandidates_true_ne_false` | T | `factIndex outer width false j` |
| 266:5 | `def:branchProofs` | 15 | `logicProof certs premise path` |
| 267:65 | `def:branchProofs` | 15 | `factIndex Φ.length width valu` |
| 273:24 | `def:branchProofs` | 15 | `certs.logic path index).isSome` |
| 281:9 | `theorem:branchProofs_candidate_keys` | T | `logicProof certs premise path` |
| 282:69 | `theorem:branchProofs_candidate_keys` | T | `factIndex Φ.length width valu` |
| 284:30 | `theorem:branchProofs_candidate_keys` | T | `factIndex Φ.length width valu` |
| 288:17 | `theorem:branchProofs_candidate_keys` | T | `certs.logic path (factIndex Φ.l` |
| 288:35 | `theorem:branchProofs_candidate_keys` | T | `factIndex Φ.length width valu` |
| 336:17 | `def:factsHints` | 15 | `inferLe q certs (Γ.extend t` |
| 416:23 | `def:inferJoinFuel` | 23 | `valTelInfo q certs C Γ0 k Γ Φ` |
| 418:96 | `def:inferJoinFuel` | 23 | `inferLe q certs Γ Φ (result` |
| 421:12 | `def:inferJoinFuel` | 23 | `child path 0) fuel rest` |
| 430:16 | `def:inferJoinParts` | 23 | `valTysInfo q certs C Γ0 k Γ Φ` |
| 435:60 | `def:inferJoinParts` | 23 | `child path 0) (xs.length+2) (x::` |
| 503:91 | `def:inferExprFuel` | 03 | `child path 0) body` |
| 504:20 | `def:inferExprFuel` | 03 | `coerceExpr q certs (Γ.map fun` |
| 504:65 | `def:inferExprFuel` | 03 | `child path 0) body s a Eff.empty` |
| 519:31 | `def:inferExprFuel` | 12 | `valTelInfo q certs C (hideCont` |
| 524:101 | `def:inferExprFuel` | 12 | `inferLe q certs env facts (` |
| 532:20 | `def:inferExprFuel` | 12 | `valTysInfo q certs C Γ k (bind` |
| 536:64 | `def:inferExprFuel` | 03 | `child path 0) e` |
| 538:60 | `def:inferExprFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 538:84 | `def:inferExprFuel` | 03 | `child path 0) e s t ef).guide]` |
| 541:65 | `def:inferExprFuel` | 03 | `child path 0) b` |
| 542:112 | `def:inferExprFuel` | 03 | `coerceBlock q certs Γ Φ (child` |
| 542:137 | `def:inferExprFuel` | 03 | `child path 0) s t ef).guide]}` |
| 544:74 | `def:inferExprFuel` | 12 | `child path 0) args` |
| 546:20 | `def:inferExprFuel` | 12 | `valTysInfo q certs C Γ k (bind` |
| 551:73 | `def:inferExprFuel` | 13 | `child path 0) args` |
| 556:20 | `def:inferExprFuel` | 13 | `valTysInfo q certs C Γ k env f` |
| 570:70 | `def:inferExprFuel` | 13 | `child path 0) base` |
| 571:73 | `def:inferExprFuel` | 13 | `child path 1) args` |
| 578:20 | `def:inferExprFuel` | 13 | `valTysInfo q certs C env 0 env` |
| 581:21 | `def:inferExprFuel` | 13 | `coerceExpr q certs Γ Φ (child` |
| 581:45 | `def:inferExprFuel` | 13 | `child path 0) base sb source ef` |
| 595:35 | `def:inferExprFuel` | 11 | `valTelInfo q certs C Γ 0 Γ Φ p` |
| 602:35 | `def:inferExprFuel` | 11 | `inferLe q certs Γ Φ (result` |
| 604:78 | `def:inferExprFuel` | 11 | `child path 0) args.evaluated` |
| 608:34 | `def:inferExprFuel` | 11 | `valTelInfo q certs C Γ k env f` |
| 611:330 | `def:inferExprFuel` | 11 | `inferLe q certs env facts (` |
| 613:74 | `def:inferExprFuel` | 11 | `child path 0) f` |
| 615:77 | `def:inferExprFuel` | 11 | `child path 1) args` |
| 617:33 | `def:inferExprFuel` | 11 | `valTelInfo q certs C Γ k env f` |
| 620:26 | `def:inferExprFuel` | 11 | `coerceExpr q certs Γ Φ (child` |
| 620:50 | `def:inferExprFuel` | 11 | `child path 0) f sf (.dependentFn` |
| 621:347 | `def:inferExprFuel` | 11 | `inferLe q certs env facts (` |
| 621:420 | `def:inferExprFuel` | 11 | `coerceExpr q certs Γ Φ (child` |
| 621:444 | `def:inferExprFuel` | 11 | `child path 0) f sf (.dependentFn` |
| 626:72 | `def:inferExprFuel` | 18 | `child path 0) lhs` |
| 627:72 | `def:inferExprFuel` | 18 | `child path 1) rhs` |
| 629:31 | `def:inferExprFuel` | 18 | `valTelInfo q certs C Γ 2 env f` |
| 631:123 | `def:inferExprFuel` | 18 | `inferLe q certs env facts (` |
| 632:17 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 632:41 | `def:inferExprFuel` | 18 | `child path 0) lhs sl t ef).guide` |
| 632:76 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 632:100 | `def:inferExprFuel` | 18 | `child path 1) rhs sr t ef).guide` |
| 632:276 | `def:inferExprFuel` | 18 | `inferLe q certs env facts (` |
| 632:349 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 632:373 | `def:inferExprFuel` | 18 | `child path 0) lhs sl t allowed).` |
| 632:413 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 632:437 | `def:inferExprFuel` | 18 | `child path 1) rhs sr t allowed).` |
| 636:72 | `def:inferExprFuel` | 18 | `child path 0) lhs` |
| 637:72 | `def:inferExprFuel` | 18 | `child path 1) rhs` |
| 638:63 | `def:inferExprFuel` | 18 | `child path 0) lhs sl` |
| 639:64 | `def:inferExprFuel` | 18 | `child path 1) rhs sr` |
| 642:31 | `def:inferExprFuel` | 18 | `valTelInfo q certs C Γ 2 env f` |
| 646:161 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 646:185 | `def:inferExprFuel` | 18 | `child path 0) lhs sl sl.type ef)` |
| 646:225 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 646:249 | `def:inferExprFuel` | 18 | `child path 1) rhs sr sr.type ef)` |
| 647:183 | `def:inferExprFuel` | 18 | `inferLe q certs env facts (` |
| 647:256 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 647:280 | `def:inferExprFuel` | 18 | `child path 0) lhs sl sl.type all` |
| 647:325 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 647:349 | `def:inferExprFuel` | 18 | `child path 1) rhs sr sr.type all` |
| 653:72 | `def:inferExprFuel` | 18 | `child path 0) e` |
| 655:31 | `def:inferExprFuel` | 18 | `valTelInfo q certs C Γ 1 env f` |
| 657:115 | `def:inferExprFuel` | 18 | `inferLe q certs env facts (` |
| 658:17 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 658:41 | `def:inferExprFuel` | 18 | `child path 0) e se t ef).guide])` |
| 662:72 | `def:inferExprFuel` | 18 | `child path 0) e` |
| 663:62 | `def:inferExprFuel` | 18 | `child path 0) e se` |
| 666:31 | `def:inferExprFuel` | 18 | `valTelInfo q certs C Γ 1 env f` |
| 669:158 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 669:182 | `def:inferExprFuel` | 18 | `child path 0) e se se.type ef).g` |
| 670:180 | `def:inferExprFuel` | 18 | `inferLe q certs env facts (` |
| 670:253 | `def:inferExprFuel` | 18 | `coerceExpr q certs Γ Φ (child` |
| 670:277 | `def:inferExprFuel` | 18 | `child path 0) e se se.type allow` |
| 672:70 | `def:inferExprFuel` | 17 | `child path 0) e` |
| 675:70 | `def:inferExprFuel` | 17 | `child path 0) lhs` |
| 679:66 | `def:inferExprFuel` | 17 | `child path 1) rhs` |
| 683:15 | `def:inferExprFuel` | 17 | `coerceExpr q certs Γ Φ (child` |
| 683:39 | `def:inferExprFuel` | 17 | `child path 0) lhs sl sl.type ef)` |
| 683:80 | `def:inferExprFuel` | 17 | `coerceExpr q certs Γ rf (child` |
| 683:105 | `def:inferExprFuel` | 17 | `child path 1) rhs sr (.base .boo` |
| 688:55 | `def:inferExprFuel` | 17 | `child path 27) t true facts.lengt` |
| 691:95 | `def:inferExprFuel` | 17 | `child path 26) rhs` |
| 704:24 | `def:inferExprFuel` | 17 | `inferLe q certs Γ rf' (chil` |
| 704:47 | `def:inferExprFuel` | 17 | `child path 3) 0 rt b` |
| 706:16 | `def:inferExprFuel` | 17 | `certs.logic (child path 3) 0).i` |
| 706:29 | `def:inferExprFuel` | 17 | `child path 3) 0).isSome` |
| 709:31 | `def:inferExprFuel` | 17 | `logicProof certs (Γ.facts ++ Φ` |
| 709:64 | `def:inferExprFuel` | 17 | `child path 2) 0 falseGoal` |
| 712:31 | `def:inferExprFuel` | 17 | `certs.logic (child path 2) 0).i` |
| 712:44 | `def:inferExprFuel` | 17 | `child path 2) 0).isSome` |
| 718:17 | `def:inferExprFuel` | 17 | `coerceExpr q certs Γ Φ (child` |
| 718:41 | `def:inferExprFuel` | 17 | `child path 0) lhs {type := lt, e` |
| 725:73 | `def:inferExprFuel` | 14 | `child path 0) es` |
| 727:20 | `def:inferExprFuel` | 14 | `valTysInfo q certs C Γ k (bind` |
| 733:118 | `def:inferExprFuel` | 14 | `logicProof certs ((bindParams` |
| 734:97 | `def:inferExprFuel` | 14 | `inferLe q certs Γ Φ (result` |
| 735:95 | `def:inferExprFuel` | 14 | `inferLe q certs Γ Φ (result` |
| 738:104 | `def:inferExprFuel` | 20 | `child path 0) body` |
| 740:15 | `def:inferExprFuel` | 20 | `coerceBlock q certs env facts (` |
| 740:46 | `def:inferExprFuel` | 20 | `child path 0) s (r.shiftV ps.len` |
| 742:71 | `def:inferExprFuel` | 16 | `child path 0) cond` |
| 744:67 | `def:inferExprFuel` | 16 | `child path 1) yes` |
| 745:67 | `def:inferExprFuel` | 16 | `child path 2) no` |
| 746:31 | `def:inferExprFuel` | 16 | `joinType q certs Γ Φ (child` |
| 746:53 | `def:inferExprFuel` | 16 | `child path 3) sy.type sn.type` |
| 750:15 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ Φ (child` |
| 750:39 | `def:inferExprFuel` | 16 | `child path 0) cond sc sc.type ef` |
| 750:81 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fy (child` |
| 750:107 | `def:inferExprFuel` | 16 | `child path 1) sy a ef).guide, (c` |
| 750:138 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fn (child` |
| 750:164 | `def:inferExprFuel` | 16 | `child path 2) sn a ef).guide] wi` |
| 750:256 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ Φ (child` |
| 750:280 | `def:inferExprFuel` | 16 | `child path 0) cond sc sc.type al` |
| 750:327 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fy (child` |
| 750:353 | `def:inferExprFuel` | 16 | `child path 1) sy target allowed)` |
| 750:394 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fn (child` |
| 750:420 | `def:inferExprFuel` | 16 | `child path 2) sn target allowed)` |
| 752:71 | `def:inferExprFuel` | 16 | `child path 0) cond` |
| 754:67 | `def:inferExprFuel` | 16 | `child path 1) yes` |
| 755:66 | `def:inferExprFuel` | 16 | `child path 2) no` |
| 756:31 | `def:inferExprFuel` | 16 | `joinType q certs Γ Φ (child` |
| 756:53 | `def:inferExprFuel` | 16 | `child path 3) sy.type sn.type` |
| 760:15 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ Φ (child` |
| 760:39 | `def:inferExprFuel` | 16 | `child path 0) cond sc sc.type ef` |
| 760:81 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fy (child` |
| 760:107 | `def:inferExprFuel` | 16 | `child path 1) sy a ef).guide, (c` |
| 760:138 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ fn (child` |
| 760:163 | `def:inferExprFuel` | 16 | `child path 2) no sn a ef).guide]` |
| 760:262 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ Φ (child` |
| 760:286 | `def:inferExprFuel` | 16 | `child path 0) cond sc sc.type al` |
| 760:333 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fy (child` |
| 760:359 | `def:inferExprFuel` | 16 | `child path 1) sy target allowed)` |
| 760:400 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ fn (child` |
| 760:425 | `def:inferExprFuel` | 16 | `child path 2) no sn target allow` |
| 762:71 | `def:inferExprFuel` | 16 | `child path 0) cond` |
| 764:67 | `def:inferExprFuel` | 16 | `child path 1) yes` |
| 767:15 | `def:inferExprFuel` | 16 | `coerceExpr q certs Γ Φ (child` |
| 767:39 | `def:inferExprFuel` | 16 | `child path 0) cond sc sc.type ef` |
| 767:81 | `def:inferExprFuel` | 16 | `coerceBlock q certs Γ fy (child` |
| 767:107 | `def:inferExprFuel` | 16 | `child path 1) sy (.base .unit) e` |
| 769:70 | `def:inferExprFuel` | 19 | `child path 0) source` |
| 772:14 | `def:inferExprFuel` | 19 | `child path 1) arms (se.type.shif` |
| 775:15 | `def:inferExprFuel` | 19 | `coerceExpr q certs Γ Φ (child` |
| 775:39 | `def:inferExprFuel` | 19 | `child path 0) source se se.type` |
| 778:65 | `def:inferExprFuel` | 20 | `child path 0) e` |
| 781:44 | `def:inferExprFuel` | 20 | `coerceExpr q certs Γ Φ (child` |
| 781:68 | `def:inferExprFuel` | 20 | `child path 0) e se r se.effect).` |
| 783:87 | `def:inferExprFuel` | 20 | `child path 0) body` |
| 785:15 | `def:inferExprFuel` | 20 | `coerceBlock q certs (hideConts` |
| 785:52 | `def:inferExprFuel` | 20 | `child path 0) sb sb.type Eff.emp` |
| 790:74 | `def:inferExprFuel` | 20 | `child path 0) e` |
| 791:68 | `def:inferExprFuel` | 20 | `coerceExpr q certs Γ Φ (child` |
| 791:92 | `def:inferExprFuel` | 20 | `child path 0) e se b ec).guide])` |
| 794:70 | `def:inferExprFuel` | 20 | `child path 0) e` |
| 796:115 | `def:inferExprFuel` | 20 | `child path 1) body` |
| 800:45 | `def:inferExprFuel` | 20 | `coerceExpr q certs Γ Φ (child` |
| 800:69 | `def:inferExprFuel` | 20 | `child path 0) e se (.opaque o (.` |
| 800:126 | `def:inferExprFuel` | 20 | `coerceBlock q certs env facts (` |
| 800:157 | `def:inferExprFuel` | 20 | `child path 1) sb (result.shiftV` |
| 802:71 | `def:inferExprFuel` | 20 | `child path 0) body` |
| 806:70 | `def:inferExprFuel` | 20 | `child path 1) clause` |
| 810:15 | `def:inferExprFuel` | 20 | `coerceBlock q certs Γ Φ (child` |
| 810:40 | `def:inferExprFuel` | 20 | `child path 0) sb t sb.effect).gu` |
| 810:78 | `def:inferExprFuel` | 20 | `coerceBlock q certs env facts (` |
| 810:109 | `def:inferExprFuel` | 20 | `child path 1) sc ((shiftTypes 1` |
| 813:71 | `def:inferExprFuel` | 20 | `child path 0) body` |
| 817:95 | `def:inferExprFuel` | 20 | `child path 1) cs sb.type rest` |
| 819:78 | `def:inferExprFuel` | 20 | `child path 1) cs result guess` |
| 821:76 | `def:inferExprFuel` | 20 | `child path 1) cs result ef` |
| 822:29 | `def:inferExprFuel` | 20 | `coerceBlock q certs Γ Φ (child` |
| 822:54 | `def:inferExprFuel` | 20 | `child path 0) sb result sb.effec` |
| 824:27 | `def:inferExprFuel` | 20 | `coerceBlock q certs Γ Φ (child` |
| 824:52 | `def:inferExprFuel` | 20 | `child path 0) sb target sb.effec` |
| 825:90 | `def:inferExprFuel` | 20 | `child path 1) cs target allowed` |
| 832:76 | `def:inferExprFuel` | 21 | `child path 0) source` |
| 835:31 | `def:inferExprFuel` | 21 | `valTelInfo q certs C Γ 0 Γ Φ p` |
| 838:29 | `def:inferExprFuel` | 21 | `inferLe q certs Γ Φ (result` |
| 839:17 | `def:inferExprFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 839:41 | `def:inferExprFuel` | 21 | `child path 0) source original or` |
| 844:31 | `def:inferExprFuel` | 21 | `valTelInfo q certs C Γ 0 Γ Φ p` |
| 847:29 | `def:inferExprFuel` | 21 | `inferLe q certs Γ Φ (result` |
| 851:70 | `def:inferExprFuel` | 20 | `child path 0) source` |
| 853:74 | `def:inferExprFuel` | 20 | `coerceExpr q certs Γ Φ (child` |
| 853:98 | `def:inferExprFuel` | 20 | `child path 0) source se se.type.` |
| 856:70 | `def:inferExprFuel` | 20 | `child path 0) source` |
| 858:74 | `def:inferExprFuel` | 20 | `coerceExpr q certs Γ Φ (child` |
| 858:98 | `def:inferExprFuel` | 20 | `child path 0) source se se.type.` |
| 873:70 | `def:inferExprsFuel` | 03 | `child path 0) e` |
| 874:69 | `def:inferExprsFuel` | 03 | `child path 1) rest` |
| 875:53 | `def:inferExprsFuel` | 03 | `child path 0) e se` |
| 876:121 | `def:inferExprsFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 876:145 | `def:inferExprsFuel` | 03 | `child path 0) e se se.type ef).g` |
| 887:62 | `def:inferFixedFuel` | 03 | `child path 0) rest` |
| 890:71 | `def:inferFixedFuel` | 03 | `child path 0) e` |
| 891:62 | `def:inferFixedFuel` | 03 | `child path 1) rest` |
| 892:124 | `def:inferFixedFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 892:148 | `def:inferFixedFuel` | 03 | `child path 0) e se se.type ef).g` |
| 913:112 | `def:inferArmsFuel` | 19 | `child path 0) body` |
| 914:83 | `def:inferArmsFuel` | 19 | `child path 1) rest a b` |
| 917:18 | `def:inferArmsFuel` | 19 | `coerceBlock q certs env facts (` |
| 917:49 | `def:inferArmsFuel` | 19 | `child path 0) sb (b.shiftV δ.len` |
| 919:102 | `def:inferArmsFuel` | 19 | `child path 0) guard` |
| 925:116 | `def:inferArmsFuel` | 19 | `child path 1) body` |
| 926:69 | `def:inferArmsFuel` | 19 | `child path 2) rest a b` |
| 929:18 | `def:inferArmsFuel` | 19 | `coerceExpr q certs (hideConts` |
| 929:60 | `def:inferArmsFuel` | 19 | `child path 0) guard sg (.refined` |
| 929:135 | `def:inferArmsFuel` | 19 | `coerceBlock q certs env bodyFac` |
| 929:170 | `def:inferArmsFuel` | 19 | `child path 1) sb (b.shiftV δ.len` |
| 951:99 | `def:inferClausesFuel` | 20 | `child path 0) body` |
| 952:77 | `def:inferClausesFuel` | 20 | `child path 1) rest a ef` |
| 961:14 | `def:inferClausesFuel` | 20 | `coerceBlock inner certs env fac` |
| 961:49 | `def:inferClausesFuel` | 20 | `child path 0) se target` |
| 972:95 | `def:inferClausesFuel` | 20 | `child path 0) body` |
| 973:77 | `def:inferClausesFuel` | 20 | `child path 1) rest a ef` |
| 978:16 | `def:inferClausesFuel` | 20 | `coerceBlock q certs env facts (` |
| 978:47 | `def:inferClausesFuel` | 20 | `child path 0) se target` |
| 1000:99 | `def:inferClauseResultFuel` | 20 | `child path 0) body` |
| 1006:36 | `def:inferClauseResultFuel` | 20 | `joinType q certs Γ Φ (child` |
| 1006:58 | `def:inferClauseResultFuel` | 20 | `child path 21) a projected` |
| 1007:97 | `def:inferClauseResultFuel` | 20 | `child path 1) rest result ef` |
| 1016:95 | `def:inferClauseResultFuel` | 20 | `child path 0) body` |
| 1019:36 | `def:inferClauseResultFuel` | 20 | `joinType q certs Γ Φ (child` |
| 1019:58 | `def:inferClauseResultFuel` | 20 | `child path 21) a projected` |
| 1020:97 | `def:inferClauseResultFuel` | 20 | `child path 1) rest result ef` |
| 1032:65 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 1033:114 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1033:138 | `def:inferBlockFuel` | 03 | `child path 0) e se t ef).guide]}` |
| 1035:70 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 1036:63 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1036:87 | `def:inferBlockFuel` | 03 | `child path 0) e se t se.effect).` |
| 1038:70 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 1043:101 | `def:inferBlockFuel` | 03 | `child path 0) rest` |
| 1045:47 | `def:inferBlockFuel` | 03 | `coerceBlock q certs env facts (` |
| 1045:78 | `def:inferBlockFuel` | 03 | `child path 0) sr (a.shiftV 1 0)` |
| 1045:192 | `def:inferBlockFuel` | 03 | `coerceBlock q certs env facts (` |
| 1045:223 | `def:inferBlockFuel` | 03 | `child path 0) sr (t.shiftV 1 0)` |
| 1047:70 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 1049:110 | `def:inferBlockFuel` | 03 | `child path 1) rest` |
| 1051:40 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1051:64 | `def:inferBlockFuel` | 03 | `child path 0) e se t ef).guide,` |
| 1051:97 | `def:inferBlockFuel` | 03 | `coerceBlock q certs env facts (` |
| 1051:128 | `def:inferBlockFuel` | 03 | `child path 1) sr (a.shiftV 1 0)` |
| 1051:246 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1051:270 | `def:inferBlockFuel` | 03 | `child path 0) e se t allowed).gu` |
| 1051:308 | `def:inferBlockFuel` | 03 | `coerceBlock q certs env facts (` |
| 1051:339 | `def:inferBlockFuel` | 03 | `child path 1) sr (result.shiftV` |
| 1053:70 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 1054:66 | `def:inferBlockFuel` | 03 | `child path 1) rest` |
| 1059:14 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1059:38 | `def:inferBlockFuel` | 03 | `child path 0) e se target ef).gu` |
| 1059:76 | `def:inferBlockFuel` | 03 | `coerceBlock q certs Γ Φ (child` |
| 1059:101 | `def:inferBlockFuel` | 03 | `child path 1) sr sr.type ef).gui` |
| 1059:248 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1059:272 | `def:inferBlockFuel` | 03 | `child path 0) e se target allowe` |
| 1059:315 | `def:inferBlockFuel` | 03 | `coerceBlock q certs Γ Φ (child` |
| 1059:340 | `def:inferBlockFuel` | 03 | `child path 1) sr result allowed)` |
| 1061:70 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 1062:62 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1062:86 | `def:inferBlockFuel` | 03 | `child path 0) e se t se.effect).` |
| 1065:70 | `def:inferBlockFuel` | 03 | `child path 0) e` |
| 1068:47 | `def:inferBlockFuel` | 03 | `child path 1) rest` |
| 1070:43 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1070:67 | `def:inferBlockFuel` | 03 | `child path 0) e se t ef).guide,` |
| 1070:100 | `def:inferBlockFuel` | 03 | `coerceBlock q certs env facts (` |
| 1070:131 | `def:inferBlockFuel` | 03 | `child path 1) sr (a.shiftV δ.len` |
| 1070:266 | `def:inferBlockFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1070:290 | `def:inferBlockFuel` | 03 | `child path 0) e se t allowed).gu` |
| 1070:328 | `def:inferBlockFuel` | 03 | `coerceBlock q certs env facts (` |
| 1070:359 | `def:inferBlockFuel` | 03 | `child path 1) sr (result.shiftV` |
| 1079:66 | `def:inferPipeFuel` | 21 | `child path 0) lhs` |
| 1080:59 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl` |
| 1084:73 | `def:inferPipeFuel` | 21 | `child path 1) args` |
| 1086:20 | `def:inferPipeFuel` | 21 | `valTysInfo q certs C Γ k env f` |
| 1090:15 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1090:39 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type ef)` |
| 1093:20 | `def:inferPipeFuel` | 21 | `valTysInfo q certs C Γ 1 (bind` |
| 1100:77 | `def:inferPipeFuel` | 21 | `child path 1) args` |
| 1104:33 | `def:inferPipeFuel` | 21 | `valTelInfo q certs C Γ k env f` |
| 1107:19 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1107:43 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type ef)` |
| 1107:279 | `def:inferPipeFuel` | 21 | `inferLe q certs env facts (` |
| 1107:352 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1107:376 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type all` |
| 1109:74 | `def:inferPipeFuel` | 21 | `child path 1) f` |
| 1111:77 | `def:inferPipeFuel` | 21 | `child path 2) args` |
| 1114:33 | `def:inferPipeFuel` | 21 | `valTelInfo q certs C Γ k env f` |
| 1117:19 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1117:43 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type ef)` |
| 1117:84 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1117:108 | `def:inferPipeFuel` | 21 | `child path 1) f sf (.dependentFn` |
| 1117:349 | `def:inferPipeFuel` | 21 | `inferLe q certs env facts (` |
| 1117:422 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1117:446 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type all` |
| 1117:492 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1117:516 | `def:inferPipeFuel` | 21 | `child path 1) f sf (.dependentFn` |
| 1123:33 | `def:inferPipeFuel` | 21 | `valTelInfo q certs C Γ 1 env f` |
| 1127:19 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1127:43 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type ef)` |
| 1127:242 | `def:inferPipeFuel` | 21 | `inferLe q certs env facts (` |
| 1127:315 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1127:339 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type all` |
| 1129:74 | `def:inferPipeFuel` | 21 | `child path 1) rhs` |
| 1132:33 | `def:inferPipeFuel` | 21 | `valTelInfo q certs C Γ 2 env f` |
| 1135:19 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1135:43 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type ef)` |
| 1135:84 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1135:108 | `def:inferPipeFuel` | 21 | `child path 1) rhs sr (.dependent` |
| 1135:314 | `def:inferPipeFuel` | 21 | `inferLe q certs env facts (` |
| 1135:387 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1135:411 | `def:inferPipeFuel` | 21 | `child path 0) lhs sl sl.type all` |
| 1135:457 | `def:inferPipeFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1135:481 | `def:inferPipeFuel` | 21 | `child path 1) rhs sr (.dependent` |
| 1148:22 | `def:inferPartialFuel` | 21 | `child path (if direct then 0 else 1)` |
| 1156:105 | `def:inferPartialFuel` | 21 | `child path 0) f` |
| 1163:24 | `def:inferPartialFuel` | 21 | `valTelInfo q certs C Γ k env f` |
| 1166:158 | `def:inferPartialFuel` | 21 | `inferLe q certs env facts (` |
| 1167:143 | `def:inferPartialFuel` | 21 | `inferLe q certs env facts (` |
| 1171:24 | `def:inferPartialFuel` | 21 | `coerceExpr q certs gh Φ (child` |
| 1171:49 | `def:inferPartialFuel` | 21 | `child path 0) f sf (.dependentFn` |
| 1187:77 | `def:inferPartialConFuel` | 21 | `child path 0) args` |
| 1191:16 | `def:inferPartialConFuel` | 21 | `valTysInfo q certs C Γ k env f` |
| 1194:105 | `def:inferPartialConFuel` | 21 | `inferLe q certs env facts (` |
| 1204:70 | `def:inferDieFuel` | 22 | `child path 0) source` |
| 1214:28 | `def:inferDieFuel` | 22 | `valTelInfo q certs C Γ k gsEnv` |
| 1215:28 | `def:inferDieFuel` | 22 | `valTelInfo q certs C Γ (k+1) g` |
| 1218:33 | `def:inferDieFuel` | 22 | `coerceExpr q certs Γ Φ (child` |
| 1218:57 | `def:inferDieFuel` | 22 | `child path 0) source se st ef).g` |
| 1222:89 | `def:inferDieFuel` | 22 | `child path 1) msg` |
| 1223:41 | `def:inferDieFuel` | 22 | `coerceExpr q certs (hideConts` |
| 1223:77 | `def:inferDieFuel` | 22 | `child path 1) msg sm (.base .str` |
| 1225:108 | `def:inferDieFuel` | 22 | `inferLe q certs gsEnv (lift` |
| 1225:186 | `def:inferDieFuel` | 22 | `inferLe q certs gxEnv (lift` |
| 1225:228 | `def:inferDieFuel` | 22 | `child path 25) 1 rx (t.shiftV (k+` |
| 1227:70 | `def:inferDieFuel` | 22 | `child path 0) source` |
| 1234:28 | `def:inferDieFuel` | 22 | `valTelInfo q certs C Γ k env f` |
| 1236:33 | `def:inferDieFuel` | 22 | `coerceExpr q certs Γ Φ (child` |
| 1236:57 | `def:inferDieFuel` | 22 | `child path 0) source se st ef).g` |
| 1240:89 | `def:inferDieFuel` | 22 | `child path 1) msg` |
| 1241:41 | `def:inferDieFuel` | 22 | `coerceExpr q certs (hideConts` |
| 1241:77 | `def:inferDieFuel` | 22 | `child path 1) msg sm (.base .str` |
| 1243:105 | `def:inferDieFuel` | 22 | `inferLe q certs env facts (` |
| 1254:70 | `def:inferSpreadFuel` | 21 | `child path 0) before` |
| 1255:66 | `def:inferSpreadFuel` | 21 | `child path 1) spread` |
| 1256:70 | `def:inferSpreadFuel` | 21 | `child path 2) after` |
| 1264:22 | `def:inferSpreadFuel` | 21 | `valTysInfo q certs C Γ k env f` |
| 1267:29 | `def:inferSpreadFuel` | 21 | `valTelInfo q certs C Γ k env f` |
| 1270:76 | `def:inferSpreadFuel` | 21 | `inferLe q certs env facts (` |
| 1272:29 | `def:inferSpreadFuel` | 21 | `valTelInfo q certs C Γ k env f` |
| 1275:76 | `def:inferSpreadFuel` | 21 | `inferLe q certs env facts (` |
| 1277:29 | `def:inferSpreadFuel` | 21 | `valTelInfo q certs C Γ k env f` |
| 1280:32 | `def:inferSpreadFuel` | 21 | `valTelInfo q certs C Γ (k+1) e` |
| 1283:87 | `def:inferSpreadFuel` | 21 | `inferLe q certs env' facts'` |
| 1286:23 | `def:inferSpreadFuel` | 21 | `coerceExpr q certs Γ Φ (child` |
| 1286:47 | `def:inferSpreadFuel` | 21 | `child path 1) spread ss ss.type` |
| 1295:70 | `def:inferInterpolationFuel` | 23 | `child path 0) es` |
| 1298:10 | `def:inferInterpolationFuel` | 23 | `child path 24) parts (boundVars k` |
| 1300:69 | `def:inferInterpolationFuel` | 23 | `child path 0) es as ef` |
| 1312:70 | `def:inferExprsExpectedFuel` | 23 | `child path 0) e` |
| 1313:72 | `def:inferExprsExpectedFuel` | 23 | `child path 1) es as ef` |
| 1314:40 | `def:inferExprsExpectedFuel` | 23 | `coerceExpr q certs Γ Φ (child` |
| 1314:64 | `def:inferExprsExpectedFuel` | 23 | `child path 0) e se a ef).guide,g` |
| 1325:64 | `def:inferInterpPartsFuel` | 23 | `child path 0) acc` |
| 1328:75 | `def:inferInterpPartsFuel` | 23 | `child path 0) ps values fs` |
| 1333:75 | `def:inferInterpPartsFuel` | 23 | `child path 0) ps vs fs (acc ++ [` |
| 1340:27 | `def:inferInterpPartsFuel` | 23 | `valTelInfo q certs C Γ0 k Γ Φ` |
| 1342:108 | `def:inferInterpPartsFuel` | 23 | `child path 0)` |
| 1356:63 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e` |
| 1357:48 | `def:inferBlockExpectedFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1357:72 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e se target allowe` |
| 1359:68 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e` |
| 1361:38 | `def:inferBlockExpectedFuel` | 03 | `child path 1) rest (target.shift` |
| 1362:48 | `def:inferBlockExpectedFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1362:72 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e se t allowed).gu` |
| 1364:68 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e` |
| 1365:72 | `def:inferBlockExpectedFuel` | 03 | `child path 1) rest target allowe` |
| 1369:13 | `def:inferBlockExpectedFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1369:37 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e se a allowed).gu` |
| 1372:71 | `def:inferBlockExpectedFuel` | 03 | `child path 0) rest` |
| 1377:68 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e` |
| 1379:45 | `def:inferBlockExpectedFuel` | 03 | `child path 1) rest (target.shift` |
| 1380:51 | `def:inferBlockExpectedFuel` | 03 | `coerceExpr q certs Γ Φ (child` |
| 1380:75 | `def:inferBlockExpectedFuel` | 03 | `child path 0) e se t allowed).gu` |
| 1383:15 | `def:inferBlockExpectedFuel` | 03 | `coerceBlock q certs Γ Φ path s` |

### CheckInferCertificates

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 27:5 | `def:logicProof` | 26 | `logicProof (certs : Certificat` |
| 29:42 | `def:logicProof` | 26 | `certs.logic path index with` |
| 108:15 | `def:leFuel` | 05 | `leFuel (q : Check.Input) (` |
| 117:20 | `def:leFuel` | 05 | `leFuel q certs Γ Φ (path +` |
| 117:40 | `def:leFuel` | 05 | `path ++ [0]) 0 n x y (by` |
| 119:14 | `def:leFuel` | 05 | `logicProof certs (p :: assumpt` |
| 121:33 | `def:leFuel` | 05 | `leFuel q certs Γ Φ (path +` |
| 121:53 | `def:leFuel` | 05 | `path ++ [0]) 0 n x b (by` |
| 124:19 | `def:leFuel` | 05 | `leFuel q certs Γ Φ (path +` |
| 124:39 | `def:leFuel` | 05 | `path ++ [0]) 0 n a y (by` |
| 126:30 | `def:leFuel` | 05 | `logicProof certs (assumptions` |
| 127:36 | `def:leFuel` | 06 | `leFuel q certs Γ Φ path in` |
| 129:36 | `def:leFuel` | 06 | `leFuel q certs Γ Φ path in` |
| 133:34 | `def:leFuel` | 06 | `leFuel q certs Γ Φ path in` |
| 144:22 | `def:leFuel` | 05 | `argumentsFuel q certs Γ Φ path in` |
| 150:16 | `def:leFuel` | 05 | `functionFuel q certs Γ Φ path in` |
| 154:43 | `def:leFuel` | 05 | `functionFuel q certs Γ Φ path in` |
| 156:42 | `def:leFuel` | 05 | `functionFuel q certs Γ Φ path in` |
| 159:42 | `def:leFuel` | 05 | `functionFuel q certs Γ Φ path in` |
| 165:15 | `def:functionFuel` | 07 | `functionFuel (q : Check.Input) (` |
| 170:13 | `def:functionFuel` | 07 | `telescopeFuel q certs Γ Φ path in` |
| 177:15 | `def:telescopeFuel` | 07 | `telescopeFuel (q : Check.Input) (` |
| 181:52 | `def:telescopeFuel` | 07 | `leFuel q certs Γ Φ path in` |
| 185:20 | `def:telescopeFuel` | 07 | `telescopeFuel q certs (Γ.extend b` |
| 185:74 | `def:telescopeFuel` | 07 | `path ++ [1]) 0 n rest tail` |
| 187:30 | `def:telescopeFuel` | 07 | `leFuel q certs Γ Φ (path +` |
| 187:50 | `def:telescopeFuel` | 07 | `path ++ [0]) index n b a (b` |
| 193:15 | `def:argumentsFuel` | 08 | `argumentsFuel (q : Check.Input) (` |
| 199:21 | `def:argumentsFuel` | 08 | `leFuel q certs Γ Φ (path +` |
| 199:41 | `def:argumentsFuel` | 08 | `path ++ [0]) index n a b (b` |
| 201:12 | `def:argumentsFuel` | 08 | `argumentsFuel q certs Γ Φ (path +` |
| 201:39 | `def:argumentsFuel` | 08 | `path ++ [1]) 0 n ks as bs (` |
| 204:25 | `def:argumentsFuel` | 08 | `leFuel q certs Γ Φ (path +` |
| 204:45 | `def:argumentsFuel` | 08 | `path ++ [0]) index n b a (b` |
| 206:12 | `def:argumentsFuel` | 08 | `argumentsFuel q certs Γ Φ (path +` |
| 206:39 | `def:argumentsFuel` | 08 | `path ++ [1]) 0 n ks as bs (` |
| 209:25 | `def:argumentsFuel` | 08 | `argumentsFuel q certs Γ Φ (path +` |
| 209:52 | `def:argumentsFuel` | 08 | `path ++ [1]) 0 n ks as bs (` |
| 217:5 | `def:inferLe` | 05 | `inferLe (q : Check.Input) (` |
| 219:3 | `def:inferLe` | 05 | `leFuel q certs Γ Φ path in` |
| 246:46 | `theorem:binaryQueries_child` | T | `path ++ [i]) cs) : BinaryQu` |
| 256:55 | `theorem:binaryQueries_proof` | T | `logicProof certs Φ root index` |
| 260:32 | `theorem:binaryQueries_proof` | T | `logicProof]⟩` |
| 264:51 | `theorem:fuel_binary_queries` | T | `leFuel q certs Γ Φ p j fue` |
| 266:19 | `theorem:fuel_binary_queries` | T | `functionFuel q certs Γ Φ p j fue` |
| 267:25 | `theorem:fuel_binary_queries` | T | `telescopeFuel q certs Γ Φ p j fue` |
| 270:30 | `theorem:fuel_binary_queries` | T | `argumentsFuel q certs Γ Φ p j fue` |
| 282:11 | `theorem:fuel_binary_queries` | T | `leFuel.eq_def]` |
| 312:11 | `theorem:fuel_binary_queries` | T | `functionFuel.eq_2]` |
| 320:28 | `theorem:fuel_binary_queries` | T | `telescopeFuel] at hc` |
| 336:46 | `theorem:fuel_binary_queries` | T | `argumentsFuel, typeArgumentsQueri` |
| 339:22 | `theorem:fuel_binary_queries` | T | `argumentsFuel, typeArgumentsQueri` |
| 341:30 | `theorem:fuel_binary_queries` | T | `argumentsFuel, typeArgumentsQueri` |
| 350:39 | `theorem:inferLe_binary_queries` | T | `inferLe q certs Γ Φ root in` |
| 367:36 | `def:inferDict` | 12 | `path ++ [0]) ds` |
| 370:51 | `def:inferDict` | 12 | `path ++ [0]) d &#124; none` |
| 379:39 | `def:inferDicts` | 12 | `path ++ [0]) d` |
| 380:36 | `def:inferDicts` | 12 | `path ++ [1]) ds` |
| 425:60 | `def:inferArg` | 09 | `path ++ [0]) v base` |
| 429:12 | `def:inferArg` | 09 | `logicProof certs (Γ.facts ++ Φ` |
| 440:51 | `def:inferArg` | 09 | `path ++ [0]) vs a` |
| 454:49 | `def:inferElems` | 09 | `path ++ [1]) vs a` |
| 455:24 | `def:inferElems` | 09 | `inferLe q certs Γ Φ (elemen` |
| 465:5 | `def:argumentObligation` | 10 | `argumentObligation (path : List Nat) :` |
| 465:56 | `def:argumentObligation` | 10 | `path ++ [3]` |
| 468:5 | `def:inferValsTys` | 10 | `inferValsTys (q : Check.Input) (` |
| 472:49 | `def:inferValsTys` | 10 | `path ++ [1]) v a` |
| 473:16 | `def:inferValsTys` | 10 | `inferValsTys q certs C Γ0 k Γ Φ` |
| 473:49 | `def:inferValsTys` | 10 | `path ++ [2]) vs as` |
| 474:22 | `def:inferValsTys` | 10 | `inferLe q certs Γ Φ (argume` |
| 474:43 | `def:inferValsTys` | 10 | `argumentObligation path) 0 b a) :: gs)` |
| 478:5 | `def:inferValsTel` | 10 | `inferValsTel (q : Check.Input) (` |
| 482:49 | `def:inferValsTel` | 10 | `path ++ [1]) v a` |
| 483:24 | `def:inferValsTel` | 10 | `inferValsTel q certs C Γ0 k Γ Φ` |
| 483:57 | `def:inferValsTel` | 10 | `path ++ [2]) vs` |
| 485:28 | `def:inferValsTel` | 10 | `inferLe q certs Γ Φ (argume` |
| 485:49 | `def:inferValsTel` | 10 | `argumentObligation path) 0 b a) :: gs)` |
| 489:5 | `def:argumentValuePath` | 10 | `argumentValuePath (path : List Nat) (` |
| 489:65 | `def:argumentValuePath` | 10 | `path ++ List.replicate i 2` |
| 492:5 | `def:argumentObligationPath` | 10 | `argumentObligationPath (path : List Nat) (` |
| 493:3 | `def:argumentObligationPath` | 10 | `argumentObligation (path ++ List.repli` |
| 493:23 | `def:argumentObligationPath` | 10 | `path ++ List.replicate i 2)` |
| 517:5 | `theorem:argumentObligation_tail` | T | `argumentObligationPath path i ++ s = path` |
| 517:42 | `theorem:argumentObligation_tail` | T | `path ++ (List.replicate i 2` |
| 518:14 | `theorem:argumentObligation_tail` | T | `argumentObligationPath, argumentObligation` |
| 518:38 | `theorem:argumentObligation_tail` | T | `argumentObligation, List.append_assoc,` |
| 522:5 | `theorem:argumentObligation_ne_value` | T | `argumentObligationPath path i ++ s ≠ argum` |
| 522:42 | `theorem:argumentObligation_ne_value` | T | `argumentValuePath path j ++ t :=` |
| 525:14 | `theorem:argumentObligation_ne_value` | T | `argumentValuePath, List.append_assoc,` |
| 530:5 | `theorem:argumentObligation_injective` | T | `argumentObligationPath path i ++ s ≠ argum` |
| 530:42 | `theorem:argumentObligation_injective` | T | `argumentObligationPath path j ++ t :=` |
| 538:33 | `theorem:argumentObligation_ne_child` | T | `argumentObligationPath path i ++ s ≠ path` |
| 538:70 | `theorem:argumentObligation_ne_child` | T | `path ++ d :: t :=` |
| 554:37 | `theorem:argumentObligation_ne_binary` | T | `argumentObligationPath path i ++ s ≠ path` |
| 554:74 | `theorem:argumentObligation_ne_binary` | T | `path ++ t :=` |
| 570:12 | `theorem:recordCertificate_ne_coercion` | T | `path ++ 20 :: rest :=` |
| 583:5 | `theorem:argumentLists_ne` | T | `path ++ 22 :: first ≠ path` |
| 583:27 | `theorem:argumentLists_ne` | T | `path ++ 23 :: second :=` |
| 590:5 | `theorem:reverseJoin_ne_forward` | T | `path ++ 19 :: reverse ≠ pat` |
| 590:29 | `theorem:reverseJoin_ne_forward` | T | `path ++ forward :=` |
| 602:5 | `def:factIndex` | 15 | `factIndex (outer width : Nat)` |
| 607:5 | `theorem:factIndex_ne_zero` | T | `factIndex outer width value i` |
| 608:14 | `theorem:factIndex_ne_zero` | T | `factIndex]; omega` |
| 612:10 | `theorem:factIndex_injective` | T | `factIndex outer width value i` |
| 612:42 | `theorem:factIndex_injective` | T | `factIndex outer width value j` |
| 613:14 | `theorem:factIndex_injective` | T | `factIndex] at h; omega` |
| 618:5 | `theorem:factIndex_true_ne_false` | T | `factIndex outer width true i` |
| 618:36 | `theorem:factIndex_true_ne_false` | T | `factIndex outer width false j` |
| 619:14 | `theorem:factIndex_true_ne_false` | T | `factIndex, if_true, Bool.fals` |
| 623:5 | `theorem:factIndex_candidate_true_ne_false` | T | `factIndex outer width true (o` |
| 623:46 | `theorem:factIndex_candidate_true_ne_false` | T | `factIndex outer width false j` |

### CheckArguments

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 100:55 | `def:dict` | 25 | `path ++ [0]) ts &&` |
| 104:41 | `def:dict` | 25 | `path ++ [1]) ds (d.dictTys.` |
| 105:61 | `def:dict` | 25 | `path ++ [2]) expected)))))` |
| 109:32 | `def:dict` | 25 | `path ++ [0]) d (.dict owner` |
| 110:81 | `def:dict` | 25 | `path ++ [1]) t))` |
| 116:56 | `def:dicts` | 25 | `path ++ [0]) d a g &&` |
| 117:30 | `def:dicts` | 25 | `path ++ [1]) ds as gs` |
| 395:43 | `def:arg` | 25 | `path ++ [0]) vs a gs` |
| 399:44 | `def:arg` | 25 | `path ++ [0]) v b g &&` |
| 404:62 | `def:arg` | 25 | `path ++ [1]) b &&` |
| 405:74 | `def:arg` | 25 | `path ++ [2]) p))))))` |
| 411:70 | `def:elems` | 25 | `path ++ [0]) v b g &&` |
| 412:100 | `def:elems` | 25 | `path ++ [1]) vs a gs)` |
| 506:82 | `def:valsTys` | 25 | `path ++ [0]) a &&` |
| 507:40 | `def:valsTys` | 25 | `path ++ [1]) v b g &&` |
| 509:47 | `def:valsTys` | 25 | `path ++ [2]) vs as gs))` |
| 542:47 | `def:valsTel` | 25 | `path ++ [0]) a &&` |
| 543:42 | `def:valsTel` | 25 | `path ++ [1]) v b g &&` |
| 545:49 | `def:valsTel` | 25 | `path ++ [2]) vs` |
| 777:124 | `def:head` | 25 | `path ++ [0]) d (.dict owner` |
| 780:61 | `def:head` | 25 | `path ++ [1]) t` |
| 790:58 | `def:head` | 25 | `path ++ [0]) ts &&` |
| 791:64 | `def:head` | 25 | `path ++ [1]) d.parameters d` |

### CheckOpenArguments

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 36:72 | `def:dict` | 25 | `path ++ [0]) ts &&` |
| 40:53 | `def:dict` | 25 | `path ++ [1]) ds (d.dictTys.` |
| 41:78 | `def:dict` | 25 | `path ++ [2]) expected))))))` |
| 46:44 | `def:dict` | 25 | `path ++ [0]) d (.dict owner` |
| 47:98 | `def:dict` | 25 | `path ++ [1]) t))` |
| 53:68 | `def:dicts` | 25 | `path ++ [0]) d a g &&` |
| 54:42 | `def:dicts` | 25 | `path ++ [1]) ds as gs` |
| 208:55 | `def:arg` | 25 | `path ++ [0]) vs a gs` |
| 212:56 | `def:arg` | 25 | `path ++ [0]) v b g &&` |
| 217:79 | `def:arg` | 25 | `path ++ [1]) b &&` |
| 218:74 | `def:arg` | 25 | `path ++ [2]) p))))))` |
| 224:82 | `def:elems` | 25 | `path ++ [0]) v b g &&` |
| 225:112 | `def:elems` | 25 | `path ++ [1]) vs a gs)` |
| 319:99 | `def:valsTys` | 25 | `path ++ [0]) a &&` |
| 320:52 | `def:valsTys` | 25 | `path ++ [1]) v b g &&` |
| 322:59 | `def:valsTys` | 25 | `path ++ [2]) vs as gs))` |
| 355:64 | `def:valsTel` | 25 | `path ++ [0]) a &&` |
| 356:54 | `def:valsTel` | 25 | `path ++ [1]) v b g &&` |
| 358:61 | `def:valsTel` | 25 | `path ++ [2]) vs` |
| 460:119 | `def:head` | 25 | `path ++ [0]) d (.dict owner` |
| 463:78 | `def:head` | 25 | `path ++ [1]) t` |
| 473:56 | `def:head` | 25 | `path ++ [0]) ts &&` |
| 474:79 | `def:head` | 25 | `path ++ [1]) d.parameters d` |

### CheckOuterValues

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 132:5 | `def:certificateQueries` | 24 | `certificateQueries (Γ : Ctx) (Φ : List` |
| 133:27 | `def:certificateQueries` | 24 | `certificateQueries Γ Φ path a) (certif` |
| 133:59 | `def:certificateQueries` | 24 | `certificateQueries Γ Φ path b)` |
| 135:16 | `def:certificateQueries` | 24 | `certificateQueries Γ Φ path c) p q` |

### CheckValueBinding

| 行・列 | 定義・補題 | K | 出現からの抜粋 |
|---|---|---|---|
| 128:5 | `def:bindingAt` | 27 | `bindingAt? (D : Declarations)` |
| 162:5 | `def:bindingAs` | 27 | `bindingAs? (atoms : List Atom` |
| 167:19 | `def:bindingAs` | 27 | `bindingAt? D Γ Φ path e seed` |
