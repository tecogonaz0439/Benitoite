# R40-L.04x2 の実装の結果

2026-11-19。基準 B_WORK は `d62c5e4d13ed5ac5ab96d9dfbafdbf468a566484`、作業末の HEAD も同じである（git の書き込み操作をしていない）。`<repo>` は依頼された作業木、`<main-repo>` は取りまとめのリポジトリ、`L/` は `<repo>/formal/Benitoite/Release/Refinement/` の略である。担当は Claude（Opus 5.5 のサブエージェント）。外側の所要は約1時間22分（17:36〜18:58）で、うち共有ロックの待ちが合計 3,265 秒（約54分）である。待ちを除く能動の時間は約28分で、見込み（45〜75分）の内である。

R40-L.04x1 の申し送りに従い、`String.byteLength`・`String.characterCount`・`Bytes.length`・`Bytes.fromList`・`Bytes.toList`（p295・p298・p129・p125・p135）の合成表の行を、04x1 の `StandardBytesPreciseResponse` の精密な署名へ切り替え、行ごとの場合の5ファイルへ接続し、実表と実入口で確かめた。四条件の (1)〜(4) は全てそろった。

## 1. 変更したファイル

| ファイル | 内容 |
|---|---|
| `L/StandardModelSignatures.lean` | `StandardBytesPreciseResponse` を import。`source7` を `StandardBytesPreciseResponse.table signatureBase` へ替え（`Primitive.provider` の5行は `source7` のまま精密な表を指す）、`Primitive.signature` の5行を `StandardBytesPreciseResponse.signature .<api>` へ切り替えた。`source7` を使う行はこの5つだけである |
| `L/StandardModelCollectionRows.lean` | `PureRow.bytesPrecise` を加え、5行を `StandardBytesPreciseResponse.response`（04x1 の全入力の応答）へ接続した。δ は通常の行と共有する（`bytes_delta`） |
| `L/StandardModelCollectionInputs.lean` | `PureRow.Satisfiable.bytesPrecise`（空の文字列・空の Bytes・空の byte の列で精密な依存列の前提を満たす）を加え、5行を接続した |
| `L/StandardModelScoped.lean` | `scoped_bytesPrecise` を加え、5行を接続した |
| `L/SurfaceStandardSupport.lean` | 5行の有限支持を、通常の署名の `support016` の流用から、精密な署名に対する直接の証明へ変えた（前例 p309・p262 と同じ形） |
| `L/StandardModelResponse.lean` | (2) の `bytesPrecise_signature`（実表の署名）、`bytesPrecise_provider_delta`（5行の δ が通常の表と同じ）、依存列の `example … := rfl` を5件加えた |
| `L/Surface/PredicateSimulationFixedProviders.lean`（触るファイルの外の追随） | 5行の枝が通常の署名の `bytes_inputs_equal`・`bytes_reply_noMint` を要したため、私的な補題 `bytesPrecise_inputs_equal`（精密な署名の引数も定数なので両入力が等しい）・`bytes_map_noMint`・`bytesPrecise_noMint`（δ が禁止名を作らないことを δ の展開から示す）を加えて接続し直した。`fixed_pure_response` の前提・結論は変えていない |
| `L/BytesLengthEntryExamples.lean`（新規、287行） | (4) の実入口の例。16件の `#guard`。第3節 |
| `<repo>/formal/Benitoite.lean` | `StandardBytesPreciseResponse` の import を外し（`StandardModelSignatures.lean` が import するので重複を残さない）、例のモジュールの import を加えた |
| [axioms.lean](axioms.lean)（新規） | A-L の29件 |
| 本書 | 実装・検査・監査と申し送りの記録 |

`Surface/` の規則のファイルは触っていない。`PredicateSimulationFixedProviders.lean` は `Surface/` の下にあるが述語の写しのシミュレーションの証明であり、前例 R40-L.12b・R40-L.03a と同じく取りまとめの補足（結論を変えない追随は触るファイルの外も直してよい）に従って直した。`Surface/PredicateStandardSupport2.lean`・`PredicateStandardSupport4.lean` の `support_p125`・`p129`・`p135`・`p295`・`p298`（通常の署名の `support_bytes` の流用）と `RangeStandardPureRows.lean` の `Primitive.provider_delta_rangesClosed` は、変更なしで build が通った（精密な署名・表との定義上の一致で閉じる）。既存の通常の行の照合（`StandardCollectionModel`）と、使われなくなった `PureRow.bytes`・`PureRow.Satisfiable.bytes`・`scoped_bytes` は消していない。

削除した37行は、置き換えた `source7` の定義1、署名の5行、行ごとの場合20（CollectionRows・CollectionInputs・Scoped・SurfaceStandardSupport の各5）、シミュレーションの枝10、根の import 1 であり、既存の定理の宣言を消していない（`git diff <B_WORK> -- formal | grep '^-'` で確かめた）。

## 2. 四条件

| 条件 | 結果 | 根拠 |
|---|---|---|
| (1) 参照先の切り替え | 済み | `Primitive.provider`（`source7` を精密な表へ）・`Primitive.signature` の5行。行ごとの場合の5ファイル（Signatures・CollectionRows・CollectionInputs・Scoped・SurfaceStandardSupport）を全て接続。build-03 |
| (2) 実際の表の依存列 | 済み | `StandardModelResponse.lean` の `bytesPrecise_signature`（`cases api <;> rfl`）と次の5件の `example … := rfl`。build-03 |
| (3) 応答の証明の接続と既定 build | 済み | `StandardBytesPreciseResponse.response` → `PureRow.bytesPrecise` → 5行 → `collection_rows_of` → `response_assumptions`。build-03 成功、A-L で `response_assumptions`・`program_typed`・`fixed_pure_response` を含めて確認 |
| (4) 実入口の局所確認 | 済み | 第3節。16件の `#guard` が全て通った |

(2) の `example`（合成表 `builtins P` の上。04x1 の第1.1節の表と同じ述語）:

```lean
((builtins P).sig "String.byteLength").map PrimSig.tel = some
  (.param "s" (.base .string)
    (.done (.refined (.base .integer) (.eq (.var 0) (.measure .stringBytes (.var 1)))) Eff.empty))
((builtins P).sig "String.characterCount").map PrimSig.tel = some
  (.param "s" (.base .string)
    (.done (.refined (.base .integer) (.eq (.var 0) (.measure .stringCharacters (.var 1)))) Eff.empty))
((builtins P).sig "Bytes.length").map PrimSig.tel = some
  (.param "b" .bytes
    (.done (.refined (.base .integer) (.eq (.var 0) (.measure .bytesLength (.var 1)))) Eff.empty))
((builtins P).sig "Bytes.fromList").map PrimSig.tel = some
  (.param "bs" (.list (.base .byte))
    (.done (.refined .bytes (.eq (.measure .bytesLength (.var 0)) (.measure .listLength (.var 1)))) Eff.empty))
((builtins P).sig "Bytes.toList").map PrimSig.tel = some
  (.param "b" .bytes
    (.done (.refined (.list (.base .byte))
      (.eq (.measure .listLength (.var 0)) (.measure .bytesLength (.var 1)))) Eff.empty))
```

## 3. (4) の入力と結果

`L/BytesLengthEntryExamples.lean` は前例 `StringFromCharactersEntryExamples.lean` と同じ仕組みを使う。`StandardModel.builtins` を `cbv_opaque` にし、5名の署名の参照（`(StandardModel.builtins P).sig "<名前>" = some (StandardBytesPreciseResponse.signature .<api>)`）と、5名それぞれの `PredicateCalls.apiOfName "<名前>" = none`（`rfl` で示す真の等式。5名はどれも公開の判定の名前でない）を `cbv_eval` に登録した。受理の例の含意（呼出しの結果の等号と引数の篩の事実から目標を導く）は、検査器が求めた問い合わせごとに反駁を探し、検査器の `certificate.check` を通る証明書だけを渡す `certified` で与えた（前例の写し。証明書の検査は検査器が行うので受理を広げない）。拒否は型検査の `.error (.typing error)` で `error.kind == .rejected` のときだけ真とし、予算不足の `unknown` を成功と数えない。

取りまとめの補足どおり、受理の例は引数の篩の形にし、リテラルの列とリテラルの文字列は拒否の例にだけ使った。R40.31 の `refinement_domains` の行は次の表の入力と同じにする（R40.31 はまだ書かれていないので、この表を正として写す）。

| # | 入力（表層の字面） | 期待 | 結果 |
|---:|---|---|---|
| 1 | `function count(s: String{v \| String.characterCount(v) = 3}) -> Integer{r \| r = 3}`、本体 `String.characterCount(s: s)` | 受理 | 通った |
| 2 | 1 と同じ型で、本体 `String.byteLength(s: s)` | 拒否（文字数からバイト数を導かない） | 通った |
| 3 | `function count(s: String{v \| String.byteLength(v) = 4}) -> Integer{r \| r = 4}`、本体 `String.byteLength(s: s)` | 受理 | 通った |
| 4 | 3 と同じ型で、本体 `String.characterCount(s: s)` | 拒否（バイト数から文字数を導かない） | 通った |
| 5 | `function count() -> Integer{r \| r = 3}`、本体 `String.byteLength(s: "aéc")` | 拒否（実際のバイト数は4） | 通った |
| 6 | `function consume(s: String, f: function(value: Integer{r \| r = String.characterCount(s)}) -> Integer) -> Integer`、本体 `f(value: String.characterCount(s: s))` | 受理（逆変の位置） | 通った |
| 7 | 6 と同じ型で、本体 `f(value: String.byteLength(s: s))` | 拒否（逆変の位置） | 通った |
| 8 | `function size(b: Bytes{v \| Bytes.length(v) = 2}) -> Integer{r \| r = 2}`、本体 `Bytes.length(b: b)` | 受理 | 通った |
| 9 | 8 の結果型を `Integer{r \| r = 3}` にした形 | 拒否 | 通った |
| 10 | `function make(bs: List[Byte]{v \| List.length(v) = 3}) -> Bytes{r \| Bytes.length(r) = 3}`、本体 `Bytes.fromList(bs: bs)` | 受理 | 通った |
| 11 | 10 の結果型を `Bytes{r \| Bytes.length(r) = 4}` にした形 | 拒否 | 通った |
| 12 | `function make() -> Bytes{r \| Bytes.length(r) = 2}`、本体 `Bytes.fromList(bs: [1, 2, 3])` | 拒否（実際の長さは3） | 通った |
| 13 | `function consume(bs: List[Byte], cs: List[Byte], f: function(value: Bytes{r \| Bytes.length(r) = List.length(bs)}) -> Integer) -> Integer`、本体 `f(value: Bytes.fromList(bs: bs))` | 受理（逆変の位置。callback の引数の篩が先行する bs のスロットを参照する） | 通った |
| 14 | 13 の callback の篩を `Bytes.length(r) = List.length(cs)` にした形（本体は同じく bs から作る） | 拒否（逆変の位置。別のスロット） | 通った |
| 15 | `function bytes(b: Bytes{v \| Bytes.length(v) = 2}) -> List[Byte]{r \| List.length(r) = 2}`、本体 `Bytes.toList(b: b)` | 受理 | 通った |
| 16 | 15 の結果型を `List[Byte]{r \| List.length(r) = 3}` にした形 | 拒否 | 通った |

- 6 と 7 の二件は、実入口の式を簡約する `cbv` の段数が既定の上限（`cbv.maxSteps` の既定 100,000。Lean 4.34.1 の `Lean/Meta/Tactic/Cbv/Main.lean` の `register_builtin_option cbv.maxSteps`）を超えて `simp failed: maximum number of steps exceeded` になったので、この二件にだけ `set_option cbv.maxSteps 2000000 in` を付けた。これは `#guard` の式を評価する手段の段数であり、検査器の入力（`proofSteps := 1000` などの予算）・判定・期待は変えていない。付けた後は受理・拒否とも期待どおりだった。段数が増える原因（String の引数と Integer の篩の callback の組で何が簡約を長くするか）は確かめていない。
- `#guard` が実際に判定していることを、scratchpad の写しに逆の期待を二件（9 の入力を受理と期待、10 の入力を拒否と期待）足して確かめ、二件とも `Expression false did not evaluate to true` で失敗した（`[lake-locked] wait=0s run=6s rc=1`）。
- リテラルの列・文字列の受理（例えば 12 の結果型を `Bytes.length(r) = 3` にした形）は置いていない。前例 R40-L.12b 第9.3節と同じく、呼出しの結果を閉じるときにリテラルの列の長さを渡すかは検査器の規則の側の事柄であり、別の単位 R40-L.07b が扱う。

## 4. 検査

`<locked-lake>` は `LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks <main-repo>/private/tools/lean/lake-locked.sh claude` の略である。全て `<repo>/formal/` で実行した。

| 検査 | `<locked-lake>` の引数 | 結果 |
|---|---|---|
| 開始時の build | `build` | 終了0、`Build completed successfully (2553 jobs).`、`wait=6s run=0s rc=0`（生成物が既にあった） |
| 探り（scratchpad） | `env lean -M 12288 <scratchpad>/SimProbe.lean`（シミュレーションの二補題の先行の検査） | 終了0、`wait=1178s run=3s rc=0` |
| build-01 | `build`（`/usr/bin/time -l` で包む） | lake 終了1、`wait=1312s run=772s rc=1`。`StandardModelCollectionInputs.lean:644:12: Type mismatch` と `645:4: unexpected token '⟨'`。`all_goals refine` の続きの行が `refine` の列より左にあり、項が途中で切れていた。字下げを直した |
| build-02a | `build Benitoite.Release.Refinement.StandardModelCollectionInputs` | 終了0、`Build completed successfully (821 jobs).`、`wait=25s run=27s rc=0` |
| build-02 | `build`（`/usr/bin/time -l` で包む） | lake 終了1、`wait=5s run=302s rc=1`。例のモジュールだけが失敗（`BytesLengthEntryExamples.lean:24:94: unexpected identifier; expected '}'`。構造の欄の字下げ。後続の `#guard` の誤りはその連鎖）。他の全てのモジュール（Signatures・行ごとの場合の5ファイル・シミュレーション・Response）は成功 |
| 単独（例） | `env lean -M 12288 Benitoite/Release/Refinement/BytesLengthEntryExamples.lean` | 1回目: 終了1、`wait=15s run=17s rc=1`（6・7 の二件が `cbv` の段数の上限）。2回目（上限を二件に付けた後）: 終了0、`wait=0s run=17s rc=0` |
| 探り（scratchpad） | `env lean -M 12288 <scratchpad>/ConsumerProbe.lean` | 1回目は設定名の誤り（`Unknown option simp.maxSteps`、`wait=60s run=7s rc=1`）。2回目 `cbv.maxSteps 2000000` で終了0、`wait=664s run=10s rc=0` |
| 探り（scratchpad） | `env lean -M 12288 <scratchpad>/WrongProbe.lean`（逆の期待の二件） | 期待どおり終了1、`wait=0s run=6s rc=1` |
| build-03（作業末） | `build`（`/usr/bin/time -l` で包む） | 済み。lake 終了0。下記 |
| A-L | `env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.04x2/axioms.lean` | 済み。終了0、`[lake-locked] wait=0s run=1s rc=0`。第5節 |

作業末の build の出力（抜粋）:

```text
✔ [2553/2555] Built Benitoite.Release.Refinement.BytesLengthEntryExamples (19s)
Build completed successfully (2555 jobs).
[lake-locked] wait=0s run=23s rc=0
       23.46 real        22.92 user         1.91 sys
          2568224768  maximum resident set size
```

| build | lake の終了 | 外側の所要（`time` の real） | ロックの待ち | 最大常駐量（`maximum resident set size`） |
|---|---:|---:|---:|---:|
| build-01 | 1 | 2,083.62秒 | 1,312秒 | 7,178,125,312 バイト（6.685 GiB） |
| build-02 | 1 | 307.00秒 | 5秒 | 6,188,253,184 バイト（5.763 GiB） |
| build-03（作業末） | 0 | 23.46秒 | 0秒 | 2,568,224,768 バイト（2.392 GiB） |

build-03 は build-02 で成功した生成物を使う増分の build であり、例のモジュールと根を作り直した。build-03 のログに `: error` の診断は0件（`grep -c` で確認）。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| build-01 | 265,117 | `4c4630537804a900cb5bdeea1e28c7e5ec814715c2291d411f29bc0549569226` |
| build-02 | 290,391 | `632e2dd5c81add69f56a87daf1803ba59a48229a6f97927fd45fd2aa937edb9c` |
| build-03 | 280,357 | `7be54d277e36eb8a17e90bb251c37b06d8d0787a086b7c28173ab22379d0db02` |
| A-L | 3,536 | `fe638a4e3296d0b9a68cb1a2b7441db5005b9404a069446a2be136005c0fe43b` |

## 5. 公理と言明の監査

- A-L の29件（04x1 の署名・応答・表、合成表の `Primitive.provider`・`Primitive.signature`、新しい行の補題 `PureRow.bytesPrecise`・`PureRow.Satisfiable.bytesPrecise`・`scoped_bytesPrecise`・`bytesPrecise_signature`・`bytesPrecise_provider_delta`、それらを使う `collection_rows_of`・`collection_inputs`・`sig_scoped`・`Primitive.provider_delta_rangesClosed`・`response_assumptions`・`program_typed`・`StandardSupport.primitive`・`fixed_pure_response`、主な定理11件と `checkProgramAccepted_sound`）について、監査ファイルの `#print axioms` の名前の列と出力の名前の列を Python で照合し、29/29 で一致した。出力中の公理は `propext`・`Classical.choice`・`Quot.sound` だけである。
- `Typing.lean`・`MainStatements.lean`・`MainTheorems.lean`・`MainEffects.lean`・`Adequate.lean`・`Admissible.lean` は B_WORK と差が無い（`git diff --quiet` が終了0）。
- 追加した行と新規ファイルに `sorry`・`axiom`・`unsafe`・`open private` は無い（`grep` が一致なし）。`git diff --check` は終了0。
- 新しい公理・信頼条件、主な言明の前提・結論の変更、結論の弱化は無い。`fixed_pure_response` など既存の定理の結論を変えていない。
- 黙って弱める形（共通の指示3）は無い。シミュレーションの枝は、通常の署名の型付けから得ていた禁止名不在を、δ の展開（Integer に収まらない長さの停止を含む全ての出力）から示す形に変えた。`bytes_map_noMint` は `none` を `trivial` で閉じるが、`OptionalOutcomeAvoid` は `none` について真と定義されている（応答が無い場合に禁止名は現れない）ので、失敗を成功として返す形ではない。
- 共通の指示10の対象である Rust のソースと examples は差分が無く、写す行は0件である。

## 6. 試験の作成時の関門

共通の指示8に従い、test-audit の四つの問いを文のまま写す。Rust の試験は加えていない。Lean の `example … := rfl` を5件（第2節）と、`#guard` を16件（第3節）加えた。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 合成表の5名が、実入口で結果と入力との長さの関係（三つの長さは入力の測度に等しい、`fromList` の byte 数は元の列の長さ、`toList` の長さは元の byte 数）を渡し、関係を越える主張（測度の取り違え、違う値、違うスロット）を渡さない契約。`example` は実表がその依存列を返すことを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 5行のどれかが通常の署名に戻れば受理の例（1・3・6・8・10・13・15）が、バイト数と文字数の測度を取り違えれば 2・4・7 が、`Bytes.length` と `List.length` の向きやスロットを取り違えれば 11・14・16 が失敗する。逆の期待で `#guard` が実際に失敗することは第3節で確かめた。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 04x1 の応答の証明と下層の表の `example` は、実入口が読む合成表の参照先を確かめない。16件は入力の準備（`single`・`prim`・`input`・`certified`・`accepts`・`rejects`）を共有し、材料の関数の引数で篩だけを変える。証明書の探索（`linearConflict`〜`certified`）は前例 `StringFromCharactersEntryExamples.lean`・`Surface/CheckedRangeEntryExamples.lean` の私的な定義の写しであり、共有のモジュールへまとめるのは他の単位のファイルを変えるので、この単位ではしていない（第7節の申し送り）。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。標準の `BuiltinSource`（`.standard`）と `checkProgramAccepted` を使う。

## 7. 計画との対応と申し送り

- 依頼文の写しと `units-lean.md` の当該の節（R40-L.03b〜.06 の表の R40-L.04x1・.04x2 の行と群 L の共通の段落）は一致した。
- R40.31 への申し送り: Rust の宣言の述語は 04x1 の第1.1節の表（本書第2節の依存列と同じ）を読んで書く。`refinement_domains` の行は第3節の16行と同じ入力にし、両方の results.md に同じ表を書く。受理は引数の篩の形だけで、リテラルの列・文字列は拒否の行にだけ使う。
- 6・7 の `cbv.maxSteps` の上限の引き上げは例の評価の手段の段数であり、検査器の予算ではない。段数が増える原因は確かめていない。取りまとめが不要と判断すれば、原因を調べる探りを別に起こせる。
- 証明書の探索の写しが三つの例のモジュールにある（`Surface/CheckedRangeEntryExamples.lean`・`StringFromCharactersEntryExamples.lean`・本単位）。共有のモジュールへまとめるかは取りまとめが決める。
- 使われなくなった `PureRow.bytes`・`PureRow.Satisfiable.bytes`・`scoped_bytes`（通常の署名の行の補題）は消していない。消すかは取りまとめが決める。
- 控え: `<main-repo>/work/m014/r40-lean/checkpoints/R40-L.04x2-01.patch`・`-02.patch`（新規ファイルを `git diff --no-index` で追記）。最終の第2版は47,388バイト、SHA-256 `ee6ce0d64ea01fcff37f45a46ae6aa94124318a566b3a523089fb7770b4ce115`。改造の記録は控えに依存しない。
- 作業末の検査は取りまとめの補足に従い、既定の `lake build` と A-L だけとした。共通の指示の `check.sh --level work`、Rust の試験、全比較（`scripts/check-formal.sh`）は実行していない。標準のソースを変えていないので `gen_skill` は対象外である。
- 開始時のディスクの空きは 43GiB、作業末は 33GiB。
