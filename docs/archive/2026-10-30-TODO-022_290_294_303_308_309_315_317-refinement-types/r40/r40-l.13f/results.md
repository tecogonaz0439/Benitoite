# R40-L.13f 同じ位置の複数の論理の問い合わせに別の鍵を振る（Lean）

2026-11-20。Claude（Opus 5.5 のサブエージェント）が行った。基準 B_WORK は `f61406d6d5caa83868345604668ccb201bd74952`、作業枝は `m014/r40-lean-merge` である。git の書き込み操作はしていない。公理・信頼条件・主な言明は変えていない。

## 結論

- 呼び出し・演算子・構成子などの規則は、実引数の型から期待型への部分型の義務（以下「実引数の義務」）を、規則の位置 `p` の番号 0 に置いていた（`inferValsTel`・`inferValsTys` の `inferLe … path 0 b a`）。同じ規則は、結果を期待型へ渡す部分型の義務（以下「結果の義務」）も `p` の番号 0 に置くので、二つが同じ鍵になっていた。
- 実引数の義務を、実引数の列の位置の子 3（`CheckInfer.argumentObligation path = path ++ [3]`）の番号 0 へ移した。i 番目の実引数（辞書を含む宣言順、0 から）の値の位置は `p` に 2 を i 個と 1 を足した位置、実引数の義務の位置は `p` に 2 を i 個と 3 を足した位置になる。
- R40-L.08a の形 D（minimum・indexValue）と形 E（checkedLength・indexValue・lengthValues）、R40-L.13e の f2 は、証明書なしでは従来どおり拒否し、核の検査（`Certificate.check`）を通る証明書を載せると実入口が受理する。
- 既存の例で鍵が動いたのは、交換の JSON に鍵を字で書いた `Exchange/CheckedDataEntryExamples` の2入力だけである。入力の鍵だけを `[0,0,1,0]` から `[0,0,1,0,3]` に直し、`#guard` の期待は変えていない。

## 1. 重なっていた箇所

外部の鍵（`Check.Input.logicCertificates` の位置と番号）を読むのは `CheckInfer.logicProof` と、`branchFacts` の `certs.logic path index` の参照だけである。`CheckValueBinding.bindingAt?` と `CheckOuterValues.certificateQueries` は問い合わせの位置を書くだけで、外部の表を読まない。`logicProof` への位置と番号の渡し方は次のとおりである（閉じた側 `CheckInfer` と開いた側 `CheckOpenInfer` は同じ形。実引数の推論は両方が `CheckInferCertificates` の同じ関数を使う）。

| 呼ぶ箇所 | 位置 | 番号 |
|---|---|---|
| `inferLe`（`leFuel`）の根 | 渡された位置 `P` | 渡された番号 i（篩の導入・精密化の含意） |
| `leFuel` の内側の層・型引数・関数型 | `P` に子 0・1 を足した位置 | 0（型引数の先頭と引数の定義域は i を引き継ぐ） |
| `coerceExpr`（値の篩の導入・部分型） | 式の位置 | 0。内側の部分型は子 0 の 0 |
| 各規則の `exprAs`・`closeCallResult` の旧経路（結果の義務） | 規則の位置 | 0 |
| `inferArg` の篩の導入 | 実引数の値の位置（列の位置の子 1） | 0 |
| `inferElems` の要素の部分型 | 要素の位置 | 1 |
| **変更前の `inferValsTel`・`inferValsTys` の実引数の義務** | **実引数の列の位置（先頭の実引数では規則の位置）** | **0** |
| `joinType` | 規則の位置 | 0 と 1 |
| `branchFacts`・`boolHints` | 規則の位置 | 1 以上（真偽と事実の番号で決まる） |
| レコードの篩・`E_ListRefined` | 規則の位置 | 0 |

先頭の実引数の義務と結果の義務は、どちらも規則の位置の番号 0 だった。実際に重なった形は次の二つである。

- R40-L.08a の形 D・形 E（`return Range.NAME(c)`）: 位置 `[0,0,1,0]`（`return` の子の呼び出し）。`exprAs` の結果の義務（契約の結果の型から利用者の結果の型へ）と、`c` の実引数の義務（`c` の型 `checkedIntegerType` などから宣言の引数の型へ）。
- R40-L.13e の f2: 位置 `[0,0,1,0,1,0,1,0]`（注釈付きの束縛の右辺の `Range.value(c)`）。結果の義務（注釈の型 `Integer{q | low <= q}` へ）と `c` の実引数の義務。変更後の調査の表示では、この位置の問い合わせは一つになり、`c` の義務は `[0,0,1,0,1,0,1,0,3]` に出る（[build-01.log](build-01.log) の「(f2) 問い合わせの位置と証明書の有無」）。

演算子（`E_Binary`・`E_Neg`）、述語の射影（`E_PredicateProject`・`E_PredicateCall`）、構成子の適用も、同じ規則の位置に結果の義務と先頭の実引数の義務を置いていたので、同じ変更で鍵が分かれる。

鍵の値への依存: 案内の再検査（`CheckDiagnostics.guideDecision`）は案内に保持した問い合わせの前提とゴールで再検査し、鍵を読まない。健全性の証明（`CheckDeclarationsSound` など）は `logic := q.logicCertificates` を任意の関数として扱い、鍵の振り方に依存しない。展開して計算する証明（`SurfaceCheckedMainExamples.arguments_inferred`、`OperatorGuideExamples`）は実引数の義務が `.refl` で鍵を読まないので、変更の影響を受けない。

## 2. 新しい振り方と補題

`formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean`:

- `argumentObligation (path) := path ++ [3]` を置き、`inferValsTys`・`inferValsTel` の実引数の義務を `inferLe q certs Γ Φ (argumentObligation path) 0 b a` にした。
- 位置の補題（i 番目の実引数の値の位置 `argumentValuePath`、義務の位置 `argumentObligationPath` について）:
  - `argumentObligation_ne_value`: 義務の位置とその下の位置は、どの実引数の値の位置とその下の位置とも一致しない。
  - `argumentObligation_injective`: 別の実引数の義務の位置は、その下の位置まで含めて一致しない。
  - `argumentObligation_ne_child`: 規則の位置から子 2・3 以外（式の子 0・1、外側の値の閉じ方の子 18）へ下りた位置とその下の位置と一致しない。
  - `argumentObligation_ne_binary`: 規則の位置そのものと、そこから子 0・1 だけで下りる位置（同じ位置に根を持つ結果の義務などの `inferLe` の全ての位置。`leFuel`・`functionFuel`・`telescopeFuel`・`argumentsFuel` が下りる子は 0 と 1 だけ）と一致しない。

子 3 を選んだ理由: 推論の関数が子へ付ける番号は 0・1・2 と、内部の候補だけが使う 18 であり、3 はどの規則も使っていない。実引数の義務を同じ位置の別の番号（例えば値の位置の番号 1）に置くと、その義務の内側の層が `leFuel` の子 0 の位置で `inferArg` の再帰（値の位置の子 0）と重なりうる。子 3 にすると義務の部分木全体が他の生成者と重ならない（上の補題）。式の子の列（`inferExprsFuel`）は子 0 と子 1 だけで下りるので、パイプの呼び出しのように規則の子 2 に式の列を持つ規則でも、2 番目以降の実引数の義務（`p` に 2 と 3 を足した位置など）と重ならない。

この補題は実引数の義務の位置についての性質であり、推論の全ての生成者の鍵が互いに異なることは示していない。変更していない残りの重なりの可能性は「5. 残る重なり」に挙げる。

## 3. 直した例と各形の判断

| 形（例のモジュールの定義） | 証明書なし | 証明書付き | 変更前の証明書付き |
|---|---|---|---|
| 形 D minimum（`rowDirectDef minimumRow`） | 拒否（位置 `[0,0,1]`） | 受理 | 拒否 |
| 形 D indexValue（`rowDirectDef indexValueRow`） | 拒否（位置 `[0,0,1]`） | 受理 | 拒否 |
| 形 E checkedLength（`rowEqDef checkedLengthRow false`） | 拒否（位置 `[0,0,1]`） | 受理 | 拒否 |
| 形 E indexValue（`rowEqDef indexValueRow false`） | 拒否（位置 `[0,0,1]`） | 受理 | 拒否 |
| 形 E lengthValues（`rowEqDef lengthValuesRow false`） | 拒否（位置 `[0,0,1]`） | 受理 | 拒否 |
| f2（`CheckedRangeEntryExamples.integerLocalDirectDef`） | 拒否（位置 `[0,0,1]`） | 受理 | 拒否 |

- `RangeProjectionEntryExamples`: 全ての `#guard` が証明書付きの入力（`certifiedInput`。同じ位置の全ての問い合わせで核の検査を通る証明書だけを渡す）を使っていたので、証明書なしの実入口 `plainEntry`・`plainRejectedAt` を加えた。上の5行の「証明書付きの拒否」の `#guard` を「証明書なしの拒否」と「証明書付きの受理」の二つに置き換え、形 D と形 E の説明の文を直した。ほかの `#guard`（9行の形 B・strict の拒否、`within`・`counted`、逆変の位置、`Range.get`）と表示は変えておらず、全て通った。
- `CheckedRangeEntryExamples`: f2 の「証明書付きの拒否」を「証明書付きの受理」（`localAccepted true`）にし、注釈の文を直した。「証明書なしの拒否」は残した。f1・f3・g1・g2・h・i の判断は変わらない。
- `Exchange/CheckedDataEntryExamples`: `standardHeaderJson`（`Range.minimum` 相当の精密な本体 `fn:92` の直接の呼び出し）と `typeArgumentJson`（`Option.Some` の型引数の篩）の `logicCertificates` の鍵 `{"path": [0,0,1,0], "index": 0}` は、実引数の義務の証明書だった。入力の鍵だけを `[0,0,1,0,3]` に直し、鍵の意味の注釈を加えた。`#guard` の期待は変えていない。1回目の build はこの2件の `#guard` だけが失敗し、鍵を直した2回目は通った。
- ほかに鍵を書いた例（`StandardRefinedEntryExamples` の `[0,0,1,0,1,0,0]`、`LetBinding*`・`ValueBinding*`・`OuterValueExamples`・`OperatorInferenceExamples` の位置の関数）は実引数の義務を指しておらず、変更なしで全て通った。

期待が変わったのは、本作業の対象の6形の「証明書付きの拒否」だけである。対象外の例で期待が変わったものはない。

## 4. 設計書

`docs/design/01-spec/01-12-core-calculus.md` の「有限の案内と独立検査」の `logicCertificates` の段落に、実引数の値の位置と義務の位置の規則、理由、四つの補題を加えた。07-04 には鍵の振り方の記述がないので変えていない。

## 5. 残る重なり（変更していない。実際に断る例は見つけていない）

- `inferLe` の内側の位置（根の位置に子 0・1 を足した位置）は、同じ規則の式の子（子 0・1）や `inferArg` の値の位置（子 1）の部分木と同じ位置を使いうる。例えば結果の義務の型が二重の篩や型引数・関数型を持ち、同じ規則の子の式や値の篩の導入が同じ深さの位置で番号 0 の問い合わせを作る場合である。
- 篩付きのレコードの構成（`E_RecordRefined`・`E_RecordUpdateRefined`）は、レコードの篩の義務を規則の位置の番号 0 に置き、そのレコードを篩付きの期待型へ渡す `coerceExpr` の部分型の義務も同じ位置の番号 0 に置く。
- `inferElems` の要素の部分型（要素の位置の番号 1）の内側の層は、要素の値の篩の導入の再帰（要素の位置の子 0）と同じ位置を使いうる。

いずれも鍵の決め方の不備であり、証明書は前提とゴールについて再検査するので健全性には影響しない（断りすぎの側の問題）。取りまとめで docs/todo の項目にするかを決める必要がある。

## 6. 実行したコマンドと結果

lake は全て推論サーバの包み `remote-lake.sh claude …` で走らせた。

| コマンド | 結果 |
|---|---|
| `env lean -M 12288 …/CheckInferCertificates.lean` | 終了0（外側 3 秒） |
| `/usr/bin/time -l … build`（1回目） | 終了1。`Exchange/CheckedDataEntryExamples` の `#guard` 2件だけが失敗（鍵の移動）。ほかのモジュールは成功。外側 932.96 秒（サーバの実行 932 秒）。[build-01.log](build-01.log) |
| `/usr/bin/time -l … build`（2回目、既定の build） | 終了0、`Build completed successfully (2572 jobs)`、error 0 件・`sorry` 0 件。増分のため外側 3.30 秒。`/usr/bin/time` の最大常駐量 11583488 バイトは手元の ssh の包みのもので、サーバの Lean の常駐量ではない。[build-02.log](build-02.log) |
| `env lean -M 12288 …/r40-l.13f/axioms.lean`（A-L） | 終了0、`A-L PASS: 4 modules, 5176 declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]`。主な定理11件と、足した補題4件・変えた定義の `#print axioms` も同じ集合（`argumentObligation` は公理なし）。[axioms.log](axioms.log) |
| `python3 …/r40-l.13f/statements.py`（BASE `f61406d6d…`） | 終了0、`PASS`。[statements.log](statements.log) |

全比較は走らせていない。

## 7. 処理系の R50（証明書の書き出し）への申し送り

1. 鍵の新しい規則: 呼び出し（直接・間接・外部）、演算子、述語の射影、構成子の適用・レコード、辞書付きの関数値などの規則で、実引数の列を規則の位置 `p` から下りるとき、i 番目の実引数（辞書を含む宣言順、0 から）について
   - 値の篩の導入の義務: `p ++ [2]×i ++ [1]`、番号 0
   - 実引数の型から期待型への部分型の義務: `p ++ [2]×i ++ [3]`、番号 0（内側の層・型引数は、その位置から `inferLe` と同じ子 0・1 で下りる）
   - 結果を期待型へ渡す部分型の義務は従来どおり `p`、番号 0
2. 処理系が `[0,0,1,0]` のような規則の位置の番号 0 に実引数の義務の証明書を書き出すと、Lean は結果の義務の証明書として読み、実引数の義務には既定の候補を使う。R50 の書き出しは上の位置に合わせる必要がある。
3. R40.13 の第4節の5入力（形 D の minimum・indexValue、形 E の checkedLength・indexValue・lengthValues）と R40-L.13e の f2 は、Lean が「証明書なしでは拒否し、証明書付きで受理する」形になった。処理系が証明書の書き出しなしに受理する扱いは、R40.01b・R40.12a の「証明書付きで Lean が受理する形」と同じ扱いにでき、証明書なしの書き出しで Lean より広く受理する食い違いは R50 の証明書の書き出しで閉じる。
