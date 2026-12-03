# R40-L.05x2 の実装の結果

2026-11-19。Map.size・set・remove・keys・values（p276・p275・p274・p273・p278）の参照先を R40-L.05x1 の精密な行（`L/StandardMapSizeRelations.lean`）へ切り替え、行ごとの場合の5ファイルを接続し、実際の表と実入口で確かめた。基準 B_WORK と作業末の HEAD はともに `1c8f38e4f72f52c1517ec706e6281cd33029e014` である（git の書き込み操作はしていない）。`<repo>` は依頼された作業木、`<main-repo>` は取りまとめのリポジトリ、`L/` は `<repo>/formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` の略である。lake は全て推論サーバの包み（`<main-repo>/private/tools/lean/remote-lake.sh claude …`、以下 `<remote-lake>`）で走らせた。

## 1. 四条件の結果

| 条件 | 結果 | 根拠 |
|---|---|---|
| (1) 参照先の切り替え | 済み | `L/StandardModelSignatures.lean` の `Primitive.provider` の5行を `StandardMapSizeRelations.withSignatures collectionProvider signatureBase.sat`（δ は `collectionProvider` のまま）、`Primitive.signature` の5行を `StandardMapSizeRelations.API.signature signatureBase.sat .size`・`.set`・`.remove`・`.keys`・`.values` に替えた。制約の判定で署名を作る `L/StandardModelGeneral.lean` の `Primitive.signatureWith` の5行も同じ精密な署名（`API.signature sat …`）に替えた（`signatureWith_base` は `rfl` のまま通る）。公開名の対応（`L/PublicNames.lean`）と本体の行（`L/StandardModelDeclarations.lean`）は、5名が組込みの行なので変えない |
| (2) 実際の表の確認 | 済み | `L/StandardModelResponse.lean` の `mapRelation_signature`（`(builtins P).sig api.name = some (API.signature signatureBase.sat api)`、5名とも `rfl`）、`mapRelation_provider_delta`（5行の provider の δ が `collectionProvider.delta` と等しい、`rfl`）、5名の依存列を字面で書いた `example … := rfl` 5件。既定 build で検査 |
| (3) 応答の証明の接続 | 済み | 下層の `StandardMapSizeRelations.response` → `PureRow.mapRelation`（`L/StandardModelCollectionRows.lean`）→ `collection_rows_of` の5行。入力の充足（`PureRow.Satisfiable.mapRelation`）・形成（`scoped_mapRelation`）・有限支持（`group6` の5行）を含め、既定 build が成功（第4節） |
| (4) 実入口の局所確認 | 済み | `S/MapSizeRelationEntryExamples.lean`（新規）の `#guard` 19件が全て真（第2節）。受理10件・拒否9件。「`Map.set` の結果は常に n+1」の主張の拒否と、逆変の位置の対照（スロットを参照する篩を callback の引数に置く形）を含む |

### R40.32 の期待との照合

units.md の R40.32 の行（「同じ形（5行）。`set` は n か n+1 の二枝、`remove` は n か n−1」）と群 F の「起こりやすい弱め方: `Map.set` を常に n+1 にする等」は、今の Lean の判定と一致した。set の結果について、二枝の主張と `n ≤ M(r) ≤ n+1` の主張は受理され、常に n+1・常に n の主張は拒否された。remove の結果について、`M(r) ≤ n` と `n−1 ≤ M(r)` は受理され、常に n−1 の主張は拒否された。**食い違いは無い。** 作業中に期待と外れた行も無かった（19件とも初回の検査で真）。

## 2. 実入口の入力（R40.32 の `refinement_domains` と同じ入力）

各入力は `S/MapSizeRelationEntryExamples.lean` の定義の注釈に同じ表層の形を書いた。全て `main` を持たない関数の定義だけの入力であり、Rust の行では既存の行と同じく `function main() -> Unit` を足してよい（受理・拒否に影響しない）。実引数は全て局所の名前で、括弧を付けていない（R40-L.05x1 の第4節の差に影響されない）。拒否は型検査の `rejected`（打ち切りの `unknown` ではない）に限って数える。`Map.size(m) - 1` は処理系の篩の写しと同じく `M(m) + (-1)`（`.add … (.integer (-1))`）で書いた。

| 名前（`#guard` の表示） | 入力 | 判定 | Lean の定義 |
|---|---|---|---|
| (a) | `function count(m: Map[Integer, Integer]) -> Integer{r \| r = Map.size(m)}` / `return Map.size(m: m)` | 受理 | `sizeSignature`（p276） |
| (a 対照) | (a) の戻り値の篩を `r = Map.size(m) + 1` にした形 | 拒否 | 同上 |
| (b) | `function ks(m: Map[Integer, Integer]) -> List[Integer]{v \| List.length(v) = Map.size(m)}` / `return Map.keys(m: m)` | 受理 | `keysSignature`（p273） |
| (b 対照) | (b) の戻り値の篩を `List.length(v) = Map.size(m) + 1` にした形 | 拒否 | 同上 |
| (c) | `function vs(m: Map[Integer, Integer]) -> List[Integer]{v \| List.length(v) = Map.size(m)}` / `return Map.values(m: m)` | 受理 | `valuesSignature`（p278） |
| (c 対照) | (c) の戻り値の篩を `List.length(v) = Map.size(m) + 1` にした形 | 拒否 | 同上 |
| (d) | `function put(m: Map[Integer, Integer], k: Integer, x: Integer) -> Map[Integer, Integer]{r \| Map.size(r) = Map.size(m) or Map.size(r) = Map.size(m) + 1}` / `return Map.set(m: m, k: k, value: x)` | 受理 | `setSignature`（p275） |
| (d 範囲) | (d) の戻り値の篩を `Map.size(m) <= Map.size(r) and Map.size(r) <= Map.size(m) + 1` にした形 | 受理 | 同上 |
| (d 対照) | (d) の戻り値の篩を `Map.size(r) = Map.size(m) + 1` にした形（「`Map.set` の結果は常に n+1」） | 拒否 | 同上 |
| (d 対照2) | (d) の戻り値の篩を `Map.size(r) = Map.size(m)` にした形 | 拒否 | 同上 |
| (e) | `function drop(m: Map[Integer, Integer], k: Integer) -> Map[Integer, Integer]{r \| Map.size(r) <= Map.size(m)}` / `return Map.remove(m: m, k: k)` | 受理 | `removeSignature`（p274） |
| (e 下限) | (e) の戻り値の篩を `Map.size(m) - 1 <= Map.size(r)` にした形 | 受理 | 同上 |
| (e 対照) | (e) の戻り値の篩を `Map.size(r) = Map.size(m) - 1` にした形 | 拒否 | 同上 |
| (f) | `function first(m: Map[Integer, Integer]{v \| 0 < Map.size(v)}) -> Integer` / `return NonEmptyList.head(value: Map.keys(m: m))` | 受理 | `keysSignature`（p273）・`StandardSafe.publicHeadTel`（b031） |
| (f 対照) | (f) の引数の篩を外した形（`m: Map[Integer, Integer]`） | 拒否 | 同上 |
| (g) | `function consume(m: Map[Integer, Integer], f: function(value: List[Integer]{v \| List.length(v) = Map.size(m)}) -> Integer) -> Integer` / `return f(value: Map.values(m: m))` | 受理 | `valuesSignature`（逆変の位置） |
| (g 対照) | (g) の callback の引数の篩を `List.length(v) = Map.size(m) + 1` にした形 | 拒否 | 同上 |
| (h) | `function grow(m: Map[Integer, Integer], k: Integer, x: Integer, f: function(value: Map[Integer, Integer]{v \| Map.size(v) <= Map.size(m) + 1}) -> Integer) -> Integer` / `return f(value: Map.set(m: m, k: k, value: x))` | 受理 | `setSignature`（逆変の位置） |
| (h 対照) | (h) の callback の引数の篩を `Map.size(v) = Map.size(m) + 1` にした形 | 拒否 | 同上 |

実入口の設定は `ListLengthRelationEntryExamples`（R40-L.03b2）と同じであり、宣言は合成プログラム（`StandardModel.program []`）の構成子と公開名の表（`PublicNames.publicKey`）から引き、組込みの表は `.standard (StandardModel.program [])` である。違いは許容の判定 `admitsDec` だけで、5名で型引数がちょうど二つ、かつ一つ目（鍵）が Integer のときだけ真とした（各署名の許容は `ts.length = 2` と鍵の制約。Integer は鍵の制約を満たす（`integer_sat`）ので、この判定は許容の健全性 `AdmitsSound` の向きに収まる）。Map の組込みは型引数 `[Integer, Integer]` で呼ぶ。論理の証明書は、問い合わせごとに探索した候補のうち核の `Certificate.check` を通ったものだけを渡し、通らなければ none（検査器の既定）にする。探索は R40-L.03b2 と同じ（二つ・三つの事実の線形結合、論理和の枝ごとの場合分け、List の長さの非負の葉 `measureNonnegative`）であり、受理を広げる葉を足していない。等号は正規化で二つの不等式に分かれる（`L/LogicNormalization.lean` の `normalize`）ので、set・remove の二枝の前提は `proofSearch` の `.or` の場合で枝ごとに閉じる。

既定 build の出力（`#guard` の評価の表示。途中の既定 build、第4節）:

```text
ℹ [2491/2558] Built Benitoite.Release.Refinement.Surface.MapSizeRelationEntryExamples (123s)
(a) size の結果が M(m) に等しい受理: true
(a 対照) size の結果が M(m) より1多いという主張の拒否: true
(b) keys の長さが M(m) に等しい受理: true
(b 対照) keys の長さが M(m) より1多いという主張の拒否: true
(c) values の長さが M(m) に等しい受理: true
(c 対照) values の長さが M(m) より1多いという主張の拒否: true
(d) set の結果の大きさの二枝の受理: true
(d 範囲) set の結果の大きさが n 以上 n+1 以下である受理: true
(d 対照) set の結果は常に n+1 という主張の拒否: true
(d 対照2) set の結果は常に n という主張の拒否: true
(e) remove の結果の大きさが n 以下である受理: true
(e 下限) remove の結果の大きさが n-1 以上である受理: true
(e 対照) remove の結果は常に n-1 という主張の拒否: true
(f) 非空の Map の keys を NonEmptyList.head へ渡す受理: true
(f 対照) 篩の無い Map の keys を head へ渡す拒否: true
(g) values の結果を同じ長さを要求する callback へ渡す受理: true
(g 対照) 1多い長さを要求する callback への拒否: true
(h) set の結果を n+1 以下を要求する callback へ渡す受理: true
(h 対照) set の結果を常に n+1 を要求する callback へ渡す拒否: true
```

（各行の頭の `info: Benitoite/Release/Refinement/Surface/MapSizeRelationEntryExamples.lean:<行>:7: ` を省いた。）

## 3. 直したファイルと理由

| ファイル | 内容と理由 |
|---|---|
| `L/StandardModelSignatures.lean` | 条件 (1)。5行の provider と signature を切り替え、`StandardMapSizeRelations` を import |
| `L/StandardModelGeneral.lean`（依頼の5ファイルの外、追随） | `Primitive.signatureWith`（制約の判定 sat で行の署名を作る関数。`RowLookup.sig` と `signatureWith_base` が読む）の5行を精密な署名へ替えた。替えないと `signatureWith_base`（`row.signatureWith signatureBase.sat = row.signature`、`rfl`）が成り立たない。前例の List の4行は sat を読まない行なので、この追随が要らなかった。主な言明・既存の定理の結論は変えない |
| `L/StandardModelCollectionRows.lean` | 条件 (3)。`PureRow.mapRelation`（δ は通常の行と同じ `collectionDelta`、応答は下層の全入力の `StandardMapSizeRelations.response`。`MapSetDeclarations` を要らない）を足し、`collection_rows_of` の5行を接続 |
| `L/StandardModelCollectionInputs.lean` | 引数三つの依存列の補題 `three_arguments`・`PureRow.Satisfiable.of_three`（`two_arguments`・`of_two` と同じ形。Map.set のため）と、`PureRow.Satisfiable.mapRelation`（型引数 Integer・Integer と空の写像、set・remove は整数1も）を足し、`collection_inputs` の5行を接続 |
| `L/StandardModelScoped.lean` | `scoped_mapRelation`（形成・kind・sort・範囲）を足し、`sig_scoped` の5行を接続 |
| `L/SurfaceStandardSupport.lean` | `group6` の5行の有限支持を、R40-L.03b2 の p256 などと同じ証明に替えた。使われなくなった非公開の `support273`・`support275` を消した（`support076` は p076・p272 が使うので残した） |
| `L/StandardModelResponse.lean` | 条件 (2)。実際の表の署名・依存列・provider の δ の確認 |
| `S/MapSizeRelationEntryExamples.lean`（新規、342行。SHA-256 `44632b89e7abcaceda4a3c9ace30d7e106dee750b516100bb25d2a707f9c8bc8`） | 条件 (4)。実入口の `#guard` 19件 |
| `<repo>/formal/Benitoite.lean`（1行追加） | 新しい例のファイルを既定 build へ入れる import |
| [axioms.lean](axioms.lean)（新規） | A-L の監査 |
| 本書 | 記録 |

`L/PublicNames.lean`・`L/StandardModelDeclarations.lean`・`L/StandardModelProgram.lean`・`L/StandardModelWellFormed.lean` は、5名が本体の行でなく組込みの行なので変えていない。R40-L.05x1 の申し送りで挙げた追随の候補のうち、`StandardModelPrimitiveLookup.lean`（名前の lookup の `rfl` だけ）・`StandardSignatureExamples.lean`（通常の `MapAPI.signature` 自体の例）・`S/PredicateSimulationMapProviders.lean`（δ の対応だけ）・`S/PredicateStandardSupport3.lean`（`Primitive.p27x.signature` の支持を同じ戦術で示す）・`StandardCollectionExamples.lean`・`HandlerStoreExamples.lean` は、変えずに既定 build を通った。前例で要った `StandardModelCoreBodies.lean`・`S/PredicateSimulationFixedProviders.lean` の追随も、この5名では要らなかった（両方とも既定 build で再検査され成功）。`S/` の規則のファイル、既存の通常の行（`StandardCollectionModel`・`StandardCollectionResponse`・`StandardMapSet`）、p277（Map.toList）は変えていない。

## 4. 検査

全て `<repo>/formal/` で実行した。

```sh
LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/remote-lake.sh claude <引数>
```

| 検査 | 引数 | 結果（包みの記録） |
|---|---|---|
| 開始時の既定 build | `build`（`/usr/bin/time -l`） | `Build completed successfully (2556 jobs).`、`sync=0s run=1s rc=0`。包みはサーバの既存の build から増分で始めるので、全体の作り直しにはならなかった |
| Signatures | `env lean -M 12288 Benitoite/Release/Refinement/StandardModelSignatures.lean` | `sync=0s run=20s rc=0` |
| CollectionRows まで | `build Benitoite.Release.Refinement.StandardModelCollectionRows` | `Build completed successfully (791 jobs).`、`sync=1s run=196s rc=0` |
| 途中の既定 build | `build`（`/usr/bin/time -l`） | `Build completed successfully (2558 jobs).`、`sync=1s run=1001s rc=0`、外側 1002.30 秒。5ファイル・追随・例のファイルを含め、失敗は一件も無かった。変えたファイルの警告も無い |
| 作業末の既定 build | `build`（`/usr/bin/time -l`） | 次の小節 |
| A-L | `env lean -M 12288 <repo>/docs/…/r40/r40-l.05x2/axioms.lean`（絶対パスで渡した） | 第5節 |

途中の既定 build の主なファイルの所要（同じ出力の行）: `StandardModelGeneral` 12秒、`StandardModelCollectionRows` 6.3秒、`StandardModelScoped` 25秒、`StandardModelCollectionInputs` 20秒、`SurfaceStandardSupport` 123秒、`S/MapSizeRelationEntryExamples` 123秒、`S/PredicateStandardSupport3` 8.0秒、`S/PredicateSimulationFixedProviders` 17秒。

### 作業末の既定 build と A-L

作業末の既定 build は一度実行し、既定の全対象が成功した（途中の build の後にソースを変えていないので、作り直しは無い）。

```sh
/usr/bin/time -l env LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/remote-lake.sh claude build
```

```text
Build completed successfully (2558 jobs).
[remote-lake] host-wait=0s
[remote-lake] sync=1s run=0s rc=0 host=mpgz690edgew
        1.26 real         0.05 user         0.10 sys
```

外側の所要は1.26秒、終了は0である。作り直しを含む途中の既定 build は外側1002.30秒・終了0だった。build はサーバで実行したので、Lean の最大常駐量は分からない（手元の `/usr/bin/time -l` の値 10,387,456 バイト・途中の build の 11,583,488 バイトは ssh の包みのもので、Lean の値ではない）。

A-L は作業末の build の後に一度実行した。外側の所要は1.60秒（`sync=1s run=1s rc=0`）、終了は0である。

## 5. 公理と言明の監査

新しい公理・信頼条件は無い。主な言明（`Typing.lean`・`MainStatements.lean`・`MainTheorems.lean`・`MainEffects.lean`・`Adequate.lean`・`Admissible.lean`）と既存の定理の結論は変えていない（これらのファイルの差分は無い）。触るファイルの外の追随は `L/StandardModelGeneral.lean` の `Primitive.signatureWith` の5行だけで、定義の参照先の切り替えであり、定理の言明は変えていない。

```text
git diff --check: 出力なし（終了0）
差分と新しいファイルの sorry・admit・axiom・unsafe・native_decide・implemented_by・extern: 0件（grep の終了1）
共通指示10の Rust の追加行: 0件（Rust の差分は無い）
```

[axioms.lean](axioms.lean) の33件（下層の `response`・`withSignatures_sig`・`withSignatures_delta`、`Primitive.provider`・`Primitive.signature`・`Primitive.signatureWith`・`signatureWith_base`、新しい `PureRow.mapRelation`・`three_arguments`・`PureRow.Satisfiable.of_three`・`PureRow.Satisfiable.mapRelation`・`scoped_mapRelation`・`mapRelation_signature`・`mapRelation_provider_delta`、合成表の `collection_rows_of`・`collection_inputs`・`sig_scoped`・`response_assumptions`・`core_bodies_typed_of`・`program_typed`、`StandardSupport.primitive`・`PredicateSimulation.fixed_pure_response`、主な定理11件と `checkProgramAccepted_sound`）を、作業末の build の後に実行した。監査ファイルの名前の列と出力の名前の列、出力中の公理名の集合を Python で照合した。

```text
names match: True 33 33
axioms used: ['Classical.choice', 'Quot.sound', 'propext'] subset: True
errors: 0
```

実入口の例のファイルの末尾の `#print axioms`（`size_lookup`・`certifiedInput`・`accepted`・`rejected`）も、既定 build の出力で同じ三公理の範囲だった。

## 6. 試験の作成時の関門

共通指示8に従い、test-audit の四つの問いを文のまま写し、今回の適用を記す。Rust の試験は追加・変更していない。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 実入口 `checkProgramAccepted` が合成表の p276・p275・p274・p273・p278 の精密な署名を読み、大きさの関係を使うプログラムを受理し、関係を越える主張を `rejected` で断ること。実際の表の `example … := rfl` は、合成表が返す依存列が5名の精密な形（set・remove の二枝の順と `M(m) + (-1)` の形を含む）であることを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 参照先が通常の署名に戻る（受理の行が落ちる）、篩の変数の番号を取り違えて別の引数を参照する（`example` と受理・拒否の対が落ちる）、set・remove の述語を一方の等号に強める（(d 対照)・(e 対照) は通るが (d)・(d 範囲)・(e)・(e 下限) の片方が落ちるか、逆に弱めると対照が落ちる）、検査器が結果の篩を事実に入れない・入れ過ぎる（受理または拒否が落ちる）、callback の引数の位置で篩を逆向きに扱う（(g)・(h) の対が落ちる）。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の実入口の例に Map の組込みを呼ぶものは無い（`S/` の `*EntryExamples` を Map の名前で探して0件）。下層の応答の定理（R40-L.05x1）は実入口の表の参照を確かめない。受理の各行に同じ定義から作る拒否の対照を置き、準備（宣言表・証明書の探索）は一つのファイルの中で共有した。List の例と準備の処理が重なるが、前例の準備は非公開の定義なので、公開範囲を広げずに写した（R40-L.03b2 と同じ判断）。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。実入口の関数をそのまま呼び、追加の定理は合成表の行の証明そのものである。`three_arguments`・`of_three` は合成表の入力の充足の証明に要る補題である。

## 7. 計画との対応と申し送り

- 依頼文の写しと `units-lean.md` の R40-L.03b〜.06 の節、units.md の群 F の R40.32 の行は一致した。依頼文の「5ファイルの行ごとの場合の接続」は `StandardModelSignatures`・`StandardModelCollectionRows`・`StandardModelCollectionInputs`・`StandardModelScoped`・`SurfaceStandardSupport` であり、実表の確認は `StandardModelResponse` に置いた（R40-L.03b2 と同じ）。
- 触るファイルの外の追随は `StandardModelGeneral.lean` の `Primitive.signatureWith` の1件で、取りまとめの補足の範囲（主な言明・公理・信頼条件・既存の定理の結論を変えない追随）に収まる。Map の5行は署名の許容が制約の判定（鍵）を読む28行に入るため、この関数にも行がある。
- 作業末の検査は取りまとめの補足に従い、既定の `lake build` と A-L とした。共通指示の `check.sh --level work`、Rust の試験、全比較は実行していない。標準のソースを変えていないので `gen_skill` は対象外である。
- 控えを `R40-L.05x2-01.patch`（5ファイル・応答・例を書いた時点）と `-02.patch`（最終）として指定の checkpoint に置いた。新しいファイルは未追跡なので、控えは `git diff <B_WORK> -- formal` に `git diff --no-index /dev/null <新しいファイル>` を足して作った。改造の記録は控えに依存しない。
- 所要: 包みの記録で、開始時の build（20:36）から A-L（21:02）まで約26分だった。見込み（45〜75分）の範囲に収まった。最も長いのは途中の既定 build（1001秒）である。
- **R40.32（Rust）への申し送り**:
  - `refinement_domains` の行は第2節の19入力と同じにする。署名の表の試験は Lean の定義名 `StandardMapSizeRelations.sizeSignature`・`setSignature`・`removeSignature`・`keysSignature`・`valuesSignature` と、`L/StandardModelResponse.lean` の依存列の字面（set は `or` の左が `M(r) = M(m)`、右が `M(r) = M(m) + 1`、remove の右辺は `M(m) + (-1)`）で書く。
  - Rust の篩の写しが set・remove の宣言を `Pred::Or`（左結合）で同じ二枝の順に出すこと、`Map.size(m) - 1` を `Add(M(m), Integer(-1))` に写すことを、署名の表の試験で確かめる（Lean の側は本単位で字面を固定した。Rust の側は本単位では実行していない）。
  - 受理の境界（P1）: (d 対照)（常に n+1）・(d 対照2)（常に n）・(e 対照)（常に n−1）は Lean の実入口が断る。Rust の宣言が一方の等号に強めるとこれらを受理して Lean の受理の範囲を越えるので、Rust でもこれらを拒否の行に置き、受理するなら止めて報告する。
  - 括弧の扱い（R40-L.05x1 の第4節）は本単位では扱っていない。入力は全て括弧の無い実引数である。
