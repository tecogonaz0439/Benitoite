# R40-L.03b2 の実装の結果

2026-11-19。List.isEmpty・prepend・concatenate・reverse（p261・p263・p256・p265）の参照先を R40-L.03b1 の精密な行へ切り替え、行ごとの場合の5ファイルと追随の3ファイルを接続し、実際の表と実入口で確かめた。基準 B_WORK と作業末の HEAD はともに `b0632f38559602feed33403c2b5be6a8e048fa3f` である（git の書き込み操作はしていない）。`<repo>` は依頼された作業木、`<main-repo>` は取りまとめのリポジトリ、`L/` は `<repo>/formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` の略である。

## 1. 四条件の結果

| 条件 | 結果 | 根拠 |
|---|---|---|
| (1) 参照先の切り替え | 済み | `Primitive.provider` の4行を `StandardListLengthRelations.table signatureBase`、`Primitive.signature` を `StandardListLengthRelations.API.signature .isEmpty`・`.prepend`・`.concatenate`・`.reverse` に替えた（`L/StandardModelSignatures.lean`）。公開名の対応（`L/PublicNames.lean`）と本体の行（`L/StandardModelDeclarations.lean`）は、4名が組込みの行なので変えない |
| (2) 実際の表の確認 | 済み | `L/StandardModelResponse.lean` の `listRelation_signature`（`(builtins P).sig api.name = some api.signature`、4名とも `rfl`）、`listRelation_provider_delta`（4行の provider の δ が通常の表の δ と等しい、`rfl`）、4名の依存列を字面で書いた `example … := rfl` 4件。作業末の既定 build で検査 |
| (3) 応答の証明の接続 | 済み | 下層の `StandardListLengthRelations.response` → `PureRow.listRelation`（`L/StandardModelCollectionRows.lean`）→ `collection_rows_of` の4行。入力の充足・形成・有限支持・通常本体・述語の写しのシミュレーションを含め、既定 build が成功（第3節） |
| (4) 実入口の局所確認 | 済み | `S/ListLengthRelationEntryExamples.lean`（新規）の `#guard` 16件が全て真（第2節）。受理9件・拒否7件。逆変の位置の対照（スロットを参照する篩を callback の引数に置く形）を含む |

### R40.30 の期待との照合

units.md の R40.30 の完了条件の行（`List.prepend` の結果を NonEmptyList へ渡す受理、`reverse` の長さの等号の受理、拒否の行）は、全て今の Lean の判定と一致した。食い違いは無い。

作業中に一件、私が足した追加の行（R40.30 の期待の行ではない）が期待と外れた。`xs: List[Integer]{v | 0 < List.length(v)}` に対して `List.isEmpty(xs)` の結果を `Boolean{r | r = false}` と主張する形を受理と書いたが、実入口は断った。原因は核の論理にある。isEmpty の篩は `(r = true ∧ L(xs) = 0) ∨ (¬(r = true) ∧ ¬(L(xs) = 0))` であり、第二の枝から `r = false` を導くには真偽の網羅（`r = true ∨ r = false`）が要る。核の証明書の葉 `booleanApart`（`L/BuiltinSchema.lean` の `candidates`）は「`r = true` と `r = false` の両方は成り立たない」だけを与え、網羅の葉は無い（`L/LogicNormalization.lean` の `normalize` は真偽の比較を別々の原子にする）。期待を弱めず、次のように直した。

- 同じ事実を表層の `not` で書いた `Boolean{r | not (r = true)}` の受理を (d 否定) とした。
- `r = false` と書いた形は今の実入口が断ることを、受理の境界として (d 境界) の拒否の `#guard` に残した。処理系（R40.30）がこの形を受理すると Lean の受理の範囲を越える（第6節の申し送り）。

## 2. 実入口の入力（R40.30 の `refinement_domains` と同じ入力）

各入力は `S/ListLengthRelationEntryExamples.lean` の定義の注釈に同じ表層の形を書いた。全て `main` を持たない関数の定義だけの入力であり、Rust の行では既存の行と同じく `function main() -> Unit` を足してよい（受理・拒否に影響しない）。拒否は型検査の `rejected`（打ち切りの `unknown` ではない）に限って数える。

| 名前（`#guard` の表示） | 入力 | 判定 | Lean の定義 |
|---|---|---|---|
| (a) | `function use(rest: List[Integer], h: Integer) -> Integer` / `return NonEmptyList.head(value: List.prepend(xs: rest, x: h))` | 受理 | `prependSignature`（p263）・`StandardSafe.publicHeadTel`（b031） |
| (a 束縛) | 同じ引数で `bind ys: List[Integer]{v \| List.length(v) = List.length(rest) + 1} <- List.prepend(xs: rest, x: h)` / `return NonEmptyList.head(value: ys)` | 受理 | 同上 |
| (a 対照) | (a 束縛) の束縛の後に `return NonEmptyList.head(value: rest)` | 拒否 | 同上 |
| (b) | `function same(xs: List[Integer]) -> List[Integer]{v \| List.length(v) = List.length(xs)}` / `return List.reverse(xs: xs)` | 受理 | `reverseSignature`（p265） |
| (b 対照) | (b) の戻り値の篩を `List.length(v) = List.length(xs) + 1` にした形 | 拒否 | 同上 |
| (c) | `function joined(xs: List[Integer], ys: List[Integer]) -> List[Integer]{v \| List.length(v) = List.length(xs) + List.length(ys)}` / `return List.concatenate(xs: xs, ys: ys)` | 受理 | `concatenateSignature`（p256） |
| (c 対照) | (c) の戻り値の篩を `List.length(v) = List.length(xs) + List.length(ys) + 1` にした形 | 拒否 | 同上 |
| (d) | `function empty(xs: List[Integer]{v \| List.length(v) = 0}) -> Boolean{r \| r = true}` / `return List.isEmpty(xs: xs)` | 受理 | `isEmptySignature`（p261） |
| (d 否定) | `function empty(xs: List[Integer]{v \| 0 < List.length(v)}) -> Boolean{r \| not (r = true)}` / 同じ本体 | 受理 | 同上 |
| (d 境界) | (d 否定) の戻り値の篩を `r = false` にした形 | 拒否（第1節） | 同上 |
| (d 対照) | (d 否定) の戻り値の篩を `r = true` にした形 | 拒否 | 同上 |
| (d 対照2) | (d) の戻り値の篩を `r = false` にした形 | 拒否 | 同上 |
| (e) | `function consume(xs: List[Integer], f: function(value: List[Integer]{v \| List.length(v) = List.length(xs)}) -> Integer) -> Integer` / `return f(value: List.reverse(xs: xs))` | 受理 | `reverseSignature`（逆変の位置） |
| (e 対照) | (e) の callback の引数の篩を `List.length(v) = List.length(xs) + 1` にした形 | 拒否 | 同上 |
| (f) | `function consume(xs: List[Integer], h: Integer, f: function(value: List[Integer]{v \| 0 < List.length(v)}) -> Integer) -> Integer` / `return f(value: List.prepend(xs: xs, x: h))` | 受理 | `prependSignature`（逆変の位置） |
| (f 対照) | (f) の本体を `return f(value: xs)` にした形 | 拒否 | 同上 |

実入口の設定は `NonEmptyListEntryExamples`（R40-L.02b2）と同じである。宣言は合成プログラム（`StandardModel.program []`）の構成子と公開名の表（`PublicNames.publicKey`）から引き、組込みの表は `.standard (StandardModel.program [])` である。`admitsDec` は4名で型引数がちょうど一つのときだけ真（各署名の許容 `ts.length = 1` と同じ）とした。論理の証明書は、問い合わせごとに探索した候補のうち核の `Certificate.check` を通ったものだけを渡し、通らなければ none（検査器の既定）にする。探索は R40-L.02b2 と同じ（二つ・三つの事実の線形結合、List の長さの非負の葉 `measureNonnegative`）であり、受理を広げる葉を足していない。R40-L.12b の `apiOfName` の時間切れは、4名が型引数を持つ呼び出しなので起きず、補題の登録は要らなかった。

## 3. 直したファイルと理由

| ファイル | 内容と理由 |
|---|---|
| `L/StandardModelSignatures.lean` | 条件 (1)。4行の provider と signature を切り替え、`StandardListLengthRelations` を import |
| `L/StandardModelCollectionRows.lean` | 条件 (3)。`PureRow.listRelation`（δ は通常の行の `list_delta`、応答は下層の全入力の `response`）を足し、`collection_rows_of` の4行を接続 |
| `L/StandardModelCollectionInputs.lean` | `PureRow.Satisfiable.listRelation`（型引数 Integer と空の列、prepend は整数1も）を足し、`collection_inputs` の4行を接続 |
| `L/StandardModelScoped.lean` | `scoped_listRelation`（形成・kind・sort・範囲）を足し、`sig_scoped` の4行を接続。isEmpty の真偽の比較のため `Comparison.Allowed` を展開に加えた |
| `L/SurfaceStandardSupport.lean` | `group6` の4行の有限支持を、R40-L.03a の p262 と同じ証明に替えた（通常の署名の行の証明 `support001`・`support016` は精密な署名に合わない） |
| `L/StandardModelResponse.lean` | 条件 (2)。実際の表の署名・依存列・provider の δ の確認 |
| `S/ListLengthRelationEntryExamples.lean`（新規、319行。SHA-256 `06370f09d3b52e8972ee1111447776fdf6cb8362af40bb143d60de9d77504bc1`） | 条件 (4)。実入口の `#guard` 16件 |
| `<repo>/formal/Benitoite.lean`（1行追加） | 新しい例のファイルを既定 build へ入れる import |
| `L/StandardModelCoreBodies.lean`（触るファイルの外の追随） | `NonEmptyList.toList` の通常本体が `List.prepend` を通常の署名で呼ぶ。R40-L.03a の `length_typed` と同じ形の `prepend_typed` を足し、精密な参照から既存の部分型規則（`.forget`）で結果の篩だけを忘れて通常の関数型にした。通常本体と `core_bodies_typed_of` の結論は変えない |
| `S/PredicateSimulationFixedProviders.lean`（触るファイルの外の追随） | `fixed_pure_response` の4枝は通常の署名の `ordinary_list_response` を使っていた。精密な署名の入力から引数の形だけを取り出し、同じ δ の応答の対応と禁止名不在を得る `refined_list_relation_response` に替えた。`fixed_pure_response` の前提と結論は変えない |
| [axioms.lean](axioms.lean)（新規） | A-L の監査 |
| 本書 | 記録 |

`L/PublicNames.lean`・`L/StandardModelDeclarations.lean`・`L/StandardModelProgram.lean`・`L/StandardModelWellFormed.lean` は、4名が本体の行でなく組込みの行なので変えていない。`S/PredicateStandardSupport3.lean` の `support_p256` などは通常の署名の補題のまま既定 build を通った（R40-L.03a の p262 も同じ）。このファイルは `PredicateStandardSupport` の名前空間の別の支持の表であり、既定 build に含まれて検査されている。`Surface/` の規則のファイル、`StandardOrdinaryCoreProgram.lean`（通常本体の局所の表）、既存の通常の行（`StandardListResponse`・`StandardCollectionModel`）は変えていない。

## 4. 検査

以下の `<locked-lake>` は、依頼で指定された共有ロックの包みである。全て `<repo>/formal/` で実行した。単独の検査は後続の単独検査のため `-o`・`-i` で生成物を出力した（ソースと git の index は変えない）。

```sh
LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/lake-locked.sh claude <引数>
```

| 検査 | 引数 | 結果（lake-locked の記録） |
|---|---|---|
| 開始時の既定 build | `build` | `Build completed successfully (2552 jobs).`、`wait=45 run=1 rc=0`（前の単位の生成物による増分） |
| Signatures | `env lean -M 12288 … StandardModelSignatures.lean` | `wait=6 run=25 rc=0` |
| CollectionRows | `env lean -M 12288 … StandardModelCollectionRows.lean` | 1回目は補題の書き忘れで `rc=1`、2回目 `wait=0 run=6 rc=0` |
| CollectionInputs | `env lean -M 12288 … StandardModelCollectionInputs.lean` | 1回目は同じ理由で `rc=1`、2回目 `wait=0 run=30 rc=0` |
| Scoped | `env lean -M 12288 … StandardModelScoped.lean` | 1回目 `Comparison.Allowed «Sort».boolean Comparison.eq` が残り `rc=1`、2回目 `wait=0 run=24 rc=0` |
| Response | `env lean -M 12288 … StandardModelResponse.lean` | `wait=0 run=3 rc=0` |
| CoreBodies | `env lean -M 12288 … StandardModelCoreBodies.lean` | `wait=0 run=42 rc=0` |
| SurfaceStandardSupport | `env lean -M 12288 … SurfaceStandardSupport.lean` | `wait=0 run=28 rc=0` |
| FixedProviders | `env lean -M 12288 … S/PredicateSimulationFixedProviders.lean` | 1回目は場合分けの前に型引数の数を読んで `rc=1`、2回目は `API.signature` の展開不足で `rc=1`、3回目 `wait=0 run=12 rc=0` |
| 途中の既定 build | `build`（`/usr/bin/time -l`） | `Build completed successfully (2553 jobs).`、`wait=0 run=1200 rc=0`、外側 1200.18 秒、最大常駐量 7,184,334,848 バイト。例のファイルを根へ入れる前で、追随の失敗は無かった |
| 実入口の例 1回目 | `env lean -M 12288 … S/ListLengthRelationEntryExamples.lean` | `wait=2075 run=37 rc=1`。(d 非空) の `#guard` だけが偽（第1節） |
| 実入口の例 2回目 | 同上 | `wait=292 run=30 rc=0`。16件とも真。外側 322.21 秒（うちロック待ち 292 秒）、最大常駐量 2,936,389,632 バイト |

実入口の例の2回目の出力（`#guard` の評価の表示）:

```text
(a) prepend の結果を NonEmptyList.head へ渡す受理: true
(a 束縛) prepend の結果の束縛を head へ渡す受理: true
(a 対照) prepend の入力 rest の拒否: true
(b) reverse の長さの等号の受理: true
(b 対照) reverse の長さが1多いという主張の拒否: true
(c) concatenate の長さの和の受理: true
(c 対照) concatenate の長さが和より1多いという主張の拒否: true
(d) 長さ0の列の isEmpty が真である受理: true
(d 否定) 非空の列の isEmpty が真でない受理: true
(d 境界) 非空の列の isEmpty を r = false と書いた形の拒否: true
(d 対照) 非空の列の isEmpty が真という主張の拒否: true
(d 対照2) 長さ0の列の isEmpty が偽という主張の拒否: true
(e) reverse の結果を同じ長さを要求する callback へ渡す受理: true
(e 対照) 1多い長さを要求する callback への拒否: true
(f) prepend の結果を非空を要求する callback へ渡す受理: true
(f 対照) 篩の無い xs を非空を要求する callback へ渡す拒否: true
[lake-locked] wait=292s run=30s rc=0
```

### 作業末の既定 build と A-L

作業末の既定 build は一度実行し、既定の全対象が成功した（例のファイルを根へ入れた後の増分）。

```sh
/usr/bin/time -l env LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/lake-locked.sh claude build
```

```text
ℹ [2552/2554] Built Benitoite.Release.Refinement.Surface.ListLengthRelationEntryExamples (28s)
Build completed successfully (2554 jobs).
[lake-locked] wait=10s run=33s rc=0
       42.63 real        42.81 user         2.42 sys
          2962243584  maximum resident set size
```

外側の所要は42.63秒（うちロック待ち10秒）、最大常駐量は2,962,243,584バイト（2.759 GiB）、`/usr/bin/time` の終了は0である。同じ build の出力で、例の16件の `#guard` の表示は全て `true` だった。最大常駐量は子プロセスの最大値であり、同時に動いた全プロセスの合計ではない。作り直しの大きい部分は途中の既定 build（1200.18秒、7,184,334,848バイト = 6.691 GiB）で済んでいる。

A-L は作業末の build の後に一度実行した。

```text
<locked-lake> env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.03b2/axioms.lean
[lake-locked] wait=15s run=1s rc=0
       15.89 real         0.41 user         0.43 sys
          1929887744  maximum resident set size
```

外側の所要は15.89秒（うちロック待ち15秒）、最大常駐量は1,929,887,744バイト（1.797 GiB）、終了0である。

## 5. 公理と言明の監査

新しい公理・信頼条件は無い。主な言明（`Typing.lean`・`MainStatements.lean`・`MainTheorems.lean`・`MainEffects.lean`・`Adequate.lean`・`Admissible.lean`）と既存の定理の結論は変えていない（これらのファイルの差分は無い）。触るファイルの外の追随2件は、証明の付け替えと補助の補題の追加だけである。

```text
git diff --check: 出力なし
差分と新しいファイルの sorry・axiom・admit・native_decide・implemented_by・extern: 0件（grep の終了1）
共通指示10の Rust の追加行: 0件（Rust の差分は無い）
```

[axioms.lean](axioms.lean) の28件（下層の `response`・`table_response`、`Primitive.provider`・`Primitive.signature`、新しい `PureRow.listRelation`・`PureRow.Satisfiable.listRelation`・`scoped_listRelation`・`listRelation_signature`・`listRelation_provider_delta`、合成表の `collection_rows_of`・`collection_inputs`・`sig_scoped`・`response_assumptions`・`core_bodies_typed_of`・`program_typed`、`StandardSupport.primitive`・`PredicateSimulation.fixed_pure_response`、主な定理11件と `checkProgramAccepted_sound`）を、作業末の build の後に実行した。非公開の補助（`prepend_typed`・`refined_list_relation_response`）は、それを使う `core_bodies_typed_of`・`fixed_pure_response` の依存に含まれる。監査ファイルの名前の列と出力の名前の列、出力中の公理名の集合を Python で照合した。

```text
names match: True 28 28
axioms used: ['Classical.choice', 'Quot.sound', 'propext'] subset: True
```

実入口の例のファイルの末尾の `#print axioms`（`isEmpty_lookup`・`certifiedInput`・`accepted`・`rejected`）も、既定 build の出力で同じ三公理の範囲だった。

## 6. 試験の作成時の関門

共通指示8に従い、test-audit の四つの問いを文のまま写し、今回の適用を記す。Rust の試験は追加・変更していない。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 実入口 `checkProgramAccepted` が合成表の p261・p263・p256・p265 の精密な署名を読み、長さの関係を使うプログラムを受理し、関係を越える主張を `rejected` で断ること。実際の表の `example … := rfl` は、合成表が返す依存列が4名の精密な形であることを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 参照先が通常の署名に戻る（受理の行が落ちる）、篩の変数の番号や項を取り違える（`example` と受理・拒否の対が落ちる）、検査器が結果の篩を事実に入れない・入れ過ぎる（受理または拒否が落ちる）、callback の引数の位置で篩を逆向きに扱う（(e)・(f) の対が落ちる）、真偽の網羅を根拠なく仮定する（(d 境界) が落ちる）。
3. **既存のテストがその失敗を捕まえないのはなぜか。…** 既存の実入口の例（`ListLengthEntryExamples`・`NonEmptyListEntryExamples`）は p262 と精密な append（p255）だけを使い、この4行を読まない。下層の応答の定理（R40-L.03b1）は実入口の表の参照を確かめない。受理の各行に同じ定義から作る拒否の対照を置き、準備（宣言表・証明書の探索）は一つのファイルの中で共有した。NonEmptyList の例と準備の処理が重なるが、前例の準備は非公開の定義なので、公開範囲を広げずに写した（申し送り）。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。実入口の関数をそのまま呼び、追加の定理は合成表の行の証明そのものである。

## 7. 計画との対応と申し送り

- 依頼文の写しと `units-lean.md` の R40-L.03b〜.06 の節は一致した。依頼文は「5ファイルの行ごとの場合の接続」とし、表の組込みの行の列は `StandardModelSignatures`・`StandardModelCollectionRows`・`StandardModelCollectionInputs`・`StandardModelScoped`・`SurfaceStandardSupport` の5つを挙げる。応答の実表の確認は `StandardModelResponse` に置いた（R40-L.03a と同じ）。
- 触るファイルの外の追随は `StandardModelCoreBodies.lean` と `S/PredicateSimulationFixedProviders.lean` の2件で、取りまとめの補足の範囲（主な言明・公理・信頼条件・既存の定理の結論を変えない追随）に収まる。R40-L.03a で要った `S/RangeLeafExamples.lean` の追随は、4名を参照しないので要らなかった。
- 実入口の例は前例の `SurfaceStandardSupport.lean` でなく新しいファイルに置いた（R40-L.02b2 と同じ置き方）。`SurfaceStandardSupport.lean` の単独検査の時間を増やさないためである。
- **R40.30（Rust）への申し送り**:
  - `refinement_domains` の行は第2節の16入力と同じにする。完了条件の3種（prepend の結果を NonEmptyList へ渡す受理、reverse の長さの等号の受理、拒否の行）は (a)・(b)・各対照である。
  - **受理の境界（P1）**: (d 境界) の `Boolean{r | r = false}` は Lean の実入口が断る。Rust の検査器が真偽の網羅を使ってこの形を受理するなら、Lean の受理の範囲を越える。Rust でもこの形を拒否の行に置き、受理するなら止めて報告する。
  - 署名の表の試験は、Lean の定義名 `StandardListLengthRelations.isEmptySignature`・`prependSignature`・`concatenateSignature`・`reverseSignature` と、第1節・`L/StandardModelResponse.lean` の依存列の字面（isEmpty は `predicateIff (r = true) (L(xs) = 0)` を `or`/`and`/`not` に展開した形、他の3名は左辺が結果の長さ）で書く。
- 所要: 開始時の build（17:30）から作業末の A-L まで、ロック待ち（約40分）を含めて約1時間15分（17:30〜18:45頃。lake の実行記録で、ロック待ちは例の検査の2075秒と292秒が主）。見込み（45〜75分）の上端を、主にロック待ちで少し超えた（上端の2倍には届かない）。
- 控えは `R40-L.03b〜.06-03.patch`（追随まで）・`-04.patch`（例を含む）・`-05.patch`（最終）を指定の置き場に置いた。改造の記録は控えに依存しない。
