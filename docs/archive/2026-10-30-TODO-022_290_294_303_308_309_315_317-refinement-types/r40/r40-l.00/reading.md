# R40-L.00 Checked* の検査本体の読み

2026-11-19。基準 B_WORK は `58d6d5afd839c4daaf27a363748af1bb0456718a`。本書の `L/` は `<repo>/formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` を指す。Lean のソースを読み、ビルド・実入口の評価・証明の追加は行っていない。コマンドと検査の未実施の範囲は [results.md](results.md) に記録する。

## 1. 三本の方式と確定の範囲

`checkLength` は [detail.md 第7節 A1b](../detail.md#7-最初の群-方式の確認) の案 (i) を採る。`List.length` の正常な結果に `r = L(xs)` の精密な行を足し、長さを一度束縛して比較する現在の処理順を保つ。`checkInteger` は既存の精密な整数比較を使う方式とする。`checkIndex` は現在の `List.get` の `Some` の枝だけでは篩付きの結果を構築する根拠が不足するため、本体方式の確定を取りまとめへ戻す。

| 本体 | 方式 | 要る組込みの精密な行 | 状態 |
|---|---|---|---|
| `Range.checkInteger` | 端点の逆転を先に拒否し、値が下限未満・上限超過の枝を拒否して、残る枝で `checkedIntegerType` を構築する | 既存の `%Integer.less.refined`（p405）・`%Integer.greater.refined`（p407） | 方式を選択。`Row.BodyTyped` と実入口の受理は未実施 |
| `Range.checkLength` | 案 (i)。不正な端点を先に拒否し、`List.length(values)` の結果を束縛して両端と比較し、成功枝で `checkedLengthType` を構築する | 新しい精密な `List.length`（p262、結果 `Integer{r | r = L(xs)}`）と上の既存の整数比較 | 案 (i) を選択。R40-L.03a を R40-L.01a1 より先に置く |
| `Range.checkIndex` | 現行の `List.get` → `None` / `Some` の分岐だけでは不足する。第4節の代案を比較してから本体を確定する | 現行の p259 は通常の行。`List.get` の精密な行を足すなら新しい依存となるが、現計画は足さないと定める | 未確定。成功枝へ長さの計算と比較を足す案には停止応答の変更があるため、黙って採らない |

三本とも、公開の引数の名前・順序・Result の外形は [signatures.md 第2.3節](../signatures.md) のままである。Checked* の内部の篩の形は同第1.1節と `InternalContracts.checkedIntegerType`・`checkedLengthType`・`checkedIndexType` に従い、新しい条件を加えない。特に `CheckedIndex.element` がその位置の要素であるという条件は足さない。

## 2. `checkInteger` の比較の枝

### 現在の本体と型

`L/StandardOrdinaryCoreProgram.lean:13` の `ci` は篩の無い record 型であり、`API.result`（75行）と `API.body` の `.checkInteger`（96行）はその型を返す。合成表の b016 もこの通常の定義を参照する（`L/StandardModelDeclarations.lean:425`）。精密な CheckedInteger 型が既に定義されていることと、公開の検査関数がその型を返すことは別である。

現在の `less`・`greater` は通常名 `%Integer.less`・`%Integer.greater` を呼ぶ（`L/StandardOrdinaryCoreProgram.lean:30`）。これらの呼び出しをそのままにして、比較したという理由だけで数値の事実を仮定することはできない。精密な本体では、既に合成表へ接続された p405・p407 の署名を使う。

### 成功枝で必要な導出

`StandardOperatorPrecision.Entry.predicate`（`L/StandardOperatorPrecision.lean:54`）は、比較の Boolean 結果が true であることと整数の比較が成り立つことの同値を返す。`HasTypeCQ.C_Let` は結果の篩を文脈へ追加し、`C_If` は Boolean の true / false の事実を各枝へ追加する（`L/Typing.lean:292`・304行）。したがって `value < minimum` が false の枝から `minimum ≤ value`、`value > maximum` が false の枝から `value ≤ maximum` を導く方式にできる。

構成子で作った値に `HasTypeVQ.V_Refine` を適用するには、record の欄へ述語を開いた結果を、その二つの不等式から示す。`V_Con` だけでは結果は基の data 型であり、篩は付かない（同240行・258行）。欄の番号は `checkedIntegerType` の 0・2・1、連言は `(f0 ≤ f2) ∧ (f2 ≤ f1)` のままとする。

本体の比較は、逆転した端点を拒否した後、下限未満、上限超過の順に直接分岐する形でよい。これは現在の `or` の短絡順を保つ。現在の `integerOutside` のように比較の結果を途中で Boolean にまとめるなら、そのまとめた結果にも元の比較との関係を付けて証明する必要がある。通常の Boolean にまとめてから false を読むだけでは不等式を得られない。いずれの書き方も、本単位では証明済みとはしない。

## 3. `checkLength` の案 (i) と案 (ii)

### 現在不足する事実

`L/StandardOrdinaryCoreProgram.lean:102` の本体は、不正な端点を拒否した後、`listLength` の結果を一度束縛し、範囲外なら `OutOfRange`、それ以外なら record を返す。成功時の四欄は `minimum`・`maximum`・`length`・`values` である。

`InternalContracts.checkedLengthType`（`L/StandardSafeContracts.lean:35`）の条件は `(f2 = L(f3)) ∧ ((f0 ≤ f2) ∧ (f2 ≤ f1))` である。二つの不等式は精密な整数比較で示す。一つ目の等号は比較だけでは得られない。現在の `StandardListResponse.API.result .length` は `.base .integer` であり（`L/StandardListResponse.lean:22`）、p262 の参照先もこの通常の行である（`L/StandardModelSignatures.lean:1333`・1796行）。

### 二案の比較

| 案 | 等号を得る場所 | 本体と停止応答への影響 | 判断 |
|---|---|---|---|
| (i) `List.length` の精密化 | 組込みの戻り値の型を `Integer{r | r = L(xs)}` とし、長さの束縛から得る | 現在の `List.length` 一回の計算と処理順を保てる。δ と表現外の停止応答を保って署名・応答の証明を精密化する | 採る |
| (ii) `Refinement.check` で List を検査 | 束縛した `length` を使い、`values` を `List[T]{xs | length = L(xs)}` へ検査して `Ok` の List を使う | 再検査の Result と Error の枝が増える。旧本体に対応する失敗の理由が無い枝の処置が要る。失敗を成功へ変えたり、検査を消したりはしない | 採らない |

案 (i) の応答の根拠は既にある。`StandardListResponse.Relation .length` は正常な Integer 応答に `n.toInt = xs.length` を要求し、`relation`・`related_response` が δ の同じ入力・出力についてこれを示す（同230行以降）。`StandardCollections.list_length_reply` は正常応答と `.measure .listLength` の観測の一致も示す（`L/StandardCollections.lean:233` 付近）。これを精密な署名に対する応答の型付けへ接続するのが R40-L.03a の仕事である。現状の通常の応答の定理だけを根拠に、既に精密な行が使われているとは扱わない。

長さが Integer に収まらない場合は、`StandardCollections.countReply` が `.err "length does not fit Integer"` を返す。`countReply_stop`（同32行）は条件を `max64 < (n : Int)` としている。精密な行でもこの停止を保ち、正常な Integer 応答にだけ等号を要求する。長さが収まることを新しい入力条件にしたり、表現外を既定の整数で成功させたりしない。

案 (i) の「本体はそのまま」は、長さの計算回数・順序・エラーの分岐を保つという意味である。比較の呼び出しを既存の精密な行へ写すことと、CheckedLength を篩付きの型で構築する証明は別途必要である。

## 4. `checkIndex` の不足と代案

### `Some` から得られる範囲

現行の本体は `List.get(values, index)` を照合する。`None` の枝だけで `List.length(values)` を計算して `OutOfBounds` を返し、`Some(element)` の枝は直ちに CheckedIndex を作る（`L/StandardOrdinaryCoreProgram.lean:109`）。

合成表の p259 は `StandardListRemainingResponse.API.signature _ .get` を参照し、結果は篩の無い `Option[T]` である（`L/StandardListRemainingResponse.lean:124`・128行・139行、`L/StandardModelSignatures.lean:1330`・1793行）。`StandardOrdinaryListBodies.getSignature`（62行）も同じ通常の形である。`L/StandardModelResponse.lean:43` の `get_signature` は合成表が通常の `StandardBodies.listGetSig` と一致することを証明している。

したがって Some のパターンからは要素の型と構成子の事実を得られるが、呼び出し元の `index`・`values` を結ぶ事実は得られない。`checkedIndexType` が求める `(0 ≤ f1) ∧ (f1 < L(f0))` の根拠が不足する。これは署名と型付けの規則の読みであり、実入口を実行して拒否を再現したという報告ではない。

δ は別にこの関係を持つ。`StandardListRemainingResponse.at?`（149行）は `0 ≤ index ∧ index ≤ 4294967295` を確かめ、List の添字を引く。しかし、δ の実装が境界を確かめることを、通常の `Option[T]` の署名に無い事実として本体の型付けへ持ち込むことはできない。呼び出し側に契約を渡すには署名又は本体の明示的な検査が要る。

### 比較した代案

| 代案 | 得られる根拠 | 残る問題と判断 |
|---|---|---|
| `List.get` の結果に `Some ⇒ 0 ≤ index < L(values)` を付ける | 現在の成功枝から篩を構築できる契約を渡せる | 新しい精密な組込みの行と接続・応答証明が要る。[signatures.md 第2.1節](../signatures.md) と detail.md A11 の「List.get に精密な署名を足さない」に反するため、勝手に進めない |
| Some の枝にも `List.length` と境界の比較を足す | p262 の精密な行と既存の p405・p407 等で境界を検査できる | 長さが `max64` を超え、index が `at?` の許容範囲内で要素が存在するとき、旧本体は Some から成功するが、追加の長さ計算は停止する。小さい List の正常例だけで同じ挙動とは判断しない |
| Some で作る CheckedIndex 全体を `Refinement.check` へ渡す | 既存の p392 の `Ok` の値は `checkedIndexType` を持つ。外側の局所変数を参照する型引数を新設せず、自己の欄だけを読む述語で検査できる | 成功枝へ `List.length` の Integer 変換を足さずに済む候補。ただし追加の Error の枝の意味、検査の成功の証明、宣言・本体への接続が必要であり、本単位では方式を確定しない |

最後の候補を次の読みの対象として推す。`RefinementCheck.accepts`・`run`・`response` は、評価不能と偽を Error にし、成功した値を要求した篩付きの型で返す（`L/RefinementCheck.lean:17`・77行付近、`L/RefinementCheckResponse.lean:40` 付近）。`Val.toTerm?` は record と List のスロットの欠けを保持し、List の長さはスロット数から観測する（`L/Syntax.lean:552`・553行、`L/Observation.lean:101`）。このため、要素の値を整数の既定値へ写す方式は要らない。ただし任意の型引数・要素について必要な欄の観測が成功し、実際の `List.get` の Some 応答から検査の成功を示せることは、補題として閉じる必要がある。

この候補を採る場合も、検査の Error を Ok として返したり、Error の腕を落としたりしない。`RefinementCheck` の Result は `Result.Ok`・`Result.Error`、現在の Range の Result は `Benitoite.Result.Result.Ok`・`Benitoite.Result.Result.Error` であり、名前の違いも本体で明示して処理する必要がある。型引数の許容は `PublicNames.checkAdmits`、参照先は p392 まで確認する。追加の Error をどの失敗として扱うかは本体の仕様の判断であり、証明の都合だけで旧エラーへ置き換えない。

以上から、`checkIndex` については「今の Some の枝で足りる」として R40-L.01a2 を始める前提を満たさない。取りまとめは、明示的な検査の方式と失敗の意味を決めるか、`List.get` を精密化しない判断を見直すかを先に扱う必要がある。公理や主な言明を変える必要があると確定したわけではない。

## 5. 作業順と P1 の接続

案 (i) に従い、順は `R40-L.00 → R40-L.03a → R40-L.01a1 → R40-L.01a2 → R40-L.01b → R40-L.01c` とする。これは units-lean.md の依存と detail.md の群 A の順に既に書かれているため、本単位では計画ファイルを変えない。R40-L.03a の準備は `checkIndex` の方式の未確定とは独立である。R40-L.01a2 の三本を確定する前に、第4節の判断を解消する。

| 接続 | 現在の参照先 | 後続で必要な確認 |
|---|---|---|
| `List.length` | p262 の provider は `source9`、signature は `source9.sig "List.length"`。`source9 = StandardListResponse.table signatureBase` | 新しい精密な署名と同じ δ を返す provider に接続し、実際の `builtins.sig` の依存列を確認する。行ごとの応答・入力・scope・表層の支持の証明も接続する |
| 三本の検査関数 | b016・b020・b025 は `StandardOrdinaryCoreProgram` の通常の定義 | `Body.definition`・合成プログラムの証明・公開名の対応を、新しい篩付き Result の依存列と型付け済み本体へ切り替える |
| 既存の Range の射影 | `PublicNames.safeEntries` の `Range.minimum` 等は既に `%Range.minimum.refined` 等を指す | 射影が精密でも、その入力を作る検査関数の結果が精密とは限らない。検査関数三本の切り替えを別に確認する |
| 受理の入口 | `S/CheckAccept.lean:16` の `checkProgramAccepted` は `checkProgram` と `acceptProgram` の両方を使う | R40-L.03a の t9 相当と過剰な等号の拒否、R40-L.01c の Checked* の受理・拒否を、合成表と公開名を使う `#guard` で確認する |

本単位は参照先を変えず、四条件を満たした実装の取り込みには数えない。Lean の核の型付けの構成が見込めることを、実入口の受理確認の代わりにしない。

## 6. 依頼文との照合

共通の指示と units-lean.md の当該節、A1b の二案の内容に食い違いは見つからなかった。units-lean.md の「触るファイル」は reading.md だけだが、今回の補足は reading.md と results.md の二つを明示しているため、その二つだけを作成した。

補足の「formal/.lake はまだ無い」と実際の作業木には差があった。確認時には通常のディレクトリとして存在し、その直下には `build` があった。中の生成物の有効性・作成者・ビルドの完了は調べていない。この差によってビルドを実行する指示へ読み替えず、`lake` は一度も実行していない。
