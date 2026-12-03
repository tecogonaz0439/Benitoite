# R40-L.12b の実装の結果

2026-11-19。基準 B_WORK は `4f129f78f1e3c94e189601824d5337cefda66be9`、作業末の HEAD も同じである（git の書き込み操作をしていない）。`<repo>` は依頼された作業木、`<main-repo>` は取りまとめのリポジトリ、`L/` は `<repo>/formal/Benitoite/Release/Refinement/` の略である。担当は Claude（Opus 5.5 のサブエージェント）。

四条件のうち (1)〜(3) を最初の区切り（取り込み 9be8d53a3）で、(4) を続き（第9節）で済ませた。ただし R40.37 の入力のうちリテラルの列の受理の例は、検査器の規則の側の理由で置いていない（第9節）。最初の区切りは共通の指示13（見込みの上端の2倍）に当たって止めた。開始 14:17、停止 17:05（外側 約2時間48分。うち共有ロックの待ちが合計 約2時間）。

## 1. 変更したファイル

| ファイル | 内容 |
|---|---|
| `L/StandardModelSignatures.lean` | p309 の `Primitive.provider` を `StandardStringOrdinaryResponse.FromCharacters.table signatureBase`、`Primitive.signature` を `FromCharacters.signature` へ切り替えた（`source5` から） |
| `L/StandardModelCollectionRows.lean` | `PureRow.fromCharacters` を加え、p309 を R40-L.12a の全入力の `FromCharacters.response` へ接続した。δ は通常の String の行と共有する |
| `L/StandardModelCollectionInputs.lean` | `PureRow.Satisfiable.fromCharacters`（空の文字の列で精密な依存列の前提を満たす）を加え、p309 を接続した |
| `L/StandardModelScoped.lean` | `scoped_fromCharacters` を加え、p309 を接続した |
| `L/StandardModelResponse.lean` | `fromCharacters_signature`（実表の署名）、`fromCharacters_provider_delta`（δ が通常の String の表と同じ）、依存列の `example … := rfl` を加えた |
| `L/SurfaceStandardSupport.lean` | p309 の有限支持を、通常の署名の `support016` の流用から、精密な署名に対する直接の証明へ変えた（前例 p262 と同じ形） |
| `L/Surface/PredicateSimulationFixedProviders.lean`（触るファイルの外の追随） | p309 の枝が通常の署名の `string_provider_delta` を要したため、私的な補題 `fromCharacters_inputs_equal`・`fromCharacters_provider_delta`・`fromCharacters_noMint` を加えて接続し直した。`fixed_pure_response` の前提・結論は変えていない |
| `L/StringFromCharactersEntryExamples.lean`（新規、未追跡、build の対象外） | (4) の例。下の第3節の理由で `#guard` が時間切れになるため、根の `Benitoite.lean` からの import を外し、既定 build に含めていない。取り込むかは取りまとめが決める |
| [axioms.lean](axioms.lean) | A-L の25件 |

`Surface/` の規則（検査器の規則の定義）と NonEmptyList の宣言は触っていない。`PredicateSimulationFixedProviders.lean` は `Surface/` の下にあるが、述語の写しのシミュレーションの証明であり規則ではないと判断し、取りまとめの補足（結論を変えない追随は触るファイルの外も直してよい）に従って直した。前例 R40-L.03a も同じファイルの p262 の枝を直している。`Surface/PredicateStandardSupport4.lean` の `support_p309` は変更なしで build が通った。`Benitoite.lean` は一度 import を足したが外したので、基準からの差は無い。

## 2. 四条件

| 条件 | 結果 | 根拠 |
|---|---|---|
| (1) 参照先の切り替え | 済み | `Primitive.provider .p309`・`Primitive.signature .p309` を新しい行へ。行ごとの場合の5ファイル（Signatures・CollectionRows・CollectionInputs・Scoped・SurfaceStandardSupport）を全て接続。build-02 |
| (2) 実際の表の依存列 | 済み | `StandardModelResponse.lean` の `fromCharacters_signature := rfl` と次の `example … := rfl`。build-02 |
| (3) 応答の証明の接続と既定 build | 済み | `FromCharacters.response` → `PureRow.fromCharacters` → p309 → `response_assumptions`。build-02 成功、A-L で `response_assumptions`・`program_typed`・`fixed_pure_response` を含めて確認 |
| (4) 実入口の局所確認 | 済み（リテラルの列の受理を除く） | 第9節。最初の区切りでは未完だった（第3節） |

(2) の `example`:

```lean
((builtins P).sig "String.fromCharacters").map PrimSig.tel = some
  (.param "cs" (.list (.base .character))
    (.done (.refined (.base .string)
      (.eq (.measure .stringCharacters (.var 0)) (.measure .listLength (.var 1)))) Eff.empty))
```

## 3. (4) が未完の理由と調べた事実

`L/StringFromCharactersEntryExamples.lean` に、R40.37 と同じ入力の組を三つ（六つの `#guard`）書いた。前例 R40-L.03a の `list_length_entry%` と同じ仕組み（`StandardModel.builtins` を `cbv_opaque`、署名の参照を `cbv_eval` にして `cbvEntry` で簡約）を使う。

```text
function make() -> String{s | String.characterCount(s) = 3}
  return String.fromCharacters(cs: ['a', 'é', 'c'])
end function
```

これを受理し、結果型を `String{s | String.byteLength(s) = 3}` にした形を型検査の `rejected` として拒否する（`é` を含むので実際のバイト数は4）。ほかに、引数 `cs: List[Character]{v | List.length(v) = 3}` から作る組と、callback の引数 `value: String{r | String.characterCount(r) = List.length(cs)}`（逆変の位置。拒否は `String.byteLength(r) = List.length(cs)`）の組を置いた。

六つとも `(deterministic) timeout at whnf`（heartbeat 4,000,000）で失敗した（build-01、単独検査 `run=674s rc=1`）。scratchpad の探りで次を確かめた。いずれも heartbeat 1,000,000 で同じ仕組みを使う。

| 探り | 内容 | 結果 |
|---|---|---|
| A | 前例の `List.length` の受理（写し） | `step true`（成功） |
| B | 篩の無い `function make(cs: List[Character]) -> String`（本体は fromCharacters の呼び出しだけ） | 時間切れ |
| C | B で `admitsDec` を常に真 | 時間切れ |
| E | `List[Character]` への `List.length`（型引数 Character） | `step true`（成功） |
| F | B で、表の参照の書き換え先を `FromCharacters.signature` の名前でなく展開した字面にする | 時間切れ |
| 診断 | B に `set_option diagnostics true`（heartbeat 300,000） | `cbvEntry` の中の時間切れ。展開の上位は `Array.toList` 1,135,152・`List.rec` 568,002（whnf）、カーネルでは `List.concat`・`List.append`・`List.toByteArray`・`ByteArray.push`・`List.flatten` |

文字の型、`admitsDec`、署名の定義の展開は原因でない。カーネルの展開は文字列（バイト列）を組み立てる計算なので、B が実入口で受理されずに誤りの経路で文字列の報告を作り、それを `whnf` が評価して重くなったと推定する。ただし B が断られる理由は確かめていない。fromCharacters の呼び出しに固有の違い（型引数が無い、String の文字数の測度を結果に持つ、組込みの名前）のどれが効くかは未確定である。(4) はこの推定のままでは閉じられないので、篩を弱めたり拒否の例を外したりせずに止めた。

## 4. 検査

`<locked-lake>` は `LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks <main-repo>/private/tools/lean/lake-locked.sh claude` の略である。全て `<repo>/formal/` で実行した。

| 検査 | `<locked-lake>` の引数 | 結果 |
|---|---|---|
| 最初の build | `build` | 終了0、`Build completed successfully (2551 jobs).`、`wait=0s run=1s rc=0`（生成物が既にあった） |
| 単独 C1 | `env lean -M 12288 -o .lake/build/lib/lean/…/StandardModelSignatures.olean …/StandardModelSignatures.lean` | 終了0、`wait=1582s run=16s rc=0` |
| build-01 | `build`（`/usr/bin/time -l` で包む） | lake 終了1、`run=1546s`。`PredicateSimulationFixedProviders.lean:925` の型の不一致（禁止名不在の補題が新しい表の δ に届かない）と例の6件の時間切れ。他の対象は成功 |
| 単独 C2 | `env lean -M 12288 …/Surface/PredicateSimulationFixedProviders.lean` | 終了1、`wait=45s run=11s rc=1`（`exact` が `with` の構造の更新を開けない）。`change` で通常の String の表の δ へ書き換えて直した |
| 単独 C3 | `env lean -M 12288 …/StringFromCharactersEntryExamples.lean` | 終了1、`wait=0s run=674s rc=1`（6件の時間切れ） |
| build-02（作業末） | `build`（`/usr/bin/time -l` で包む） | 済み。lake 終了0、`Build completed successfully (2551 jobs).`、`✔ [2542/2551] Built Benitoite.Release.Refinement.Surface.PredicateSimulationFixedProviders (12s)`、`[lake-locked] wait=0s run=43s rc=0` |
| A-L | `env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.12b/axioms.lean` | 済み。終了0、`[lake-locked] wait=10s run=2s rc=0` |

build-02 は build-01 で成功した生成物を使う増分の build であり、例のモジュールを含まない。時間と最大常駐量は外側の Python の `time.perf_counter()` と `getrusage(RUSAGE_CHILDREN).ru_maxrss`（バイト）で測った。

| build | lake の終了 | 外側の所要 | ロックの待ち | 最大常駐量 |
|---|---:|---:|---:|---:|
| build-01 | 1 | 1,545.516秒 | 0秒 | 7,090,454,528 バイト（6.604 GiB） |
| build-02 | 0 | 42.167秒 | 0秒 | 3,781,984,256 バイト（3.522 GiB） |

build-02 の `time` の出力は `42.16 real 54.13 user 5.65 sys` である。

## 5. 公理と言明の監査

- A-L の25件（新しい行の定義・定理、合成表、`response_assumptions`・`program_typed`・`StandardSupport.primitive`・`fixed_pure_response`、主な定理11件と `checkProgramAccepted_sound`）について、監査ファイルの `#print axioms` の名前の列と出力の名前の列が一致し（25/25）、出力中の公理は `propext`・`Classical.choice`・`Quot.sound` だけだった。`FromCharacters.signature` は公理に依らない。
- `Typing.lean`・`MainStatements.lean`・`MainTheorems.lean`・`MainEffects.lean`・`Adequate.lean`・`Admissible.lean` は B_WORK と差が無い（`git diff --quiet`）。
- 削除した7行は全て p309 の場合の行（参照先2、行ごとの場合4、シミュレーションの枝1）であり、既存の定理の宣言を消していない。追加した行と新規ファイルに `sorry`・`axiom`・`unsafe` は無い。`git diff --check` は終了0。
- 新しい公理・信頼条件、主な言明の前提・結論の変更、結論の弱化は無い。

## 6. 試験の作成時の関門

(4) の例は build に含めていないので、試験は加えていない。置いた例のファイルについて、test-audit の四つの問いに答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 合成表の `String.fromCharacters` が、実入口で結果の文字数と入力の列の長さとの等号を渡し、バイト数の等号は渡さない契約。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** p309 が通常の署名に戻れば受理の例が、文字数とバイト数を取り違えれば拒否の例が失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 応答の証明は実入口が読む合成表の参照先を確かめない。三組は入力の準備（`input`・`required`・`call`・`claim`）を共有し、篩だけを変える。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。標準の `BuiltinSource` と `checkProgramAccepted` を使う。

## 7. 控えと記録

控えは `<main-repo>/work/m014/r40-lean/checkpoints/R40-L.12b-01.patch`〜`-03.patch`。第2版以降は新規ファイルを `git diff --no-index` で追記した。最終の第3版は21,279バイト、SHA-256 `ec74d136d2b2c1e7eaac1116d7e60a7c0e2b6f1943862a322b85c5ff1c02b56f`。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| build-01 | 311,890 | `4d5e8864bf04e4b626d09be68263e3c45f3fd682a3291daed0991ad43f5500e1` |
| build-02 | 281,893 | `e626a85d3a15f35f88a4d88d24695ac8706b84bda4fceae50946cd56ded9f6ff` |
| A-L | 3,091 | `d17b2c795fbfd7eafad66025af2a39313eba79a92d30b59c22d0340992bf78cd` |

## 8. 計画からのずれと申し送り

- (4) は未完である。この単位の取り込みだけでは四条件がそろわないので、R40.37 を起動する前提にしない（共通の指示14）。
- 残り: 探り B が断られる理由を確かめる（例えば `checkProgramAccepted` の `.error` の中身を、文字列を組み立てない形で取り出す。`EntryError` の種類と `path` だけを比べる `#guard` にする）。原因が検査器の側（Surface の規則）なら、この単位では直さずに報告する。再見込み: 原因の特定に探り2〜3回（各1分前後の実行。共有ロックの待ちは別に0〜60分）、直した後の例の検査と増分 build・A-L に30〜45分。
- 例のファイル `L/StringFromCharactersEntryExamples.lean` は未追跡のまま残した。既定 build には含まれない。続きの単位が使うか、取り込みの前に除く。
- 開始時の空きは 21GiB（30GB の目安を下回っていた）。停止時は 44GiB。

## 9. 続き: (4) の完了（2026-11-19 17:05〜17:20）

取りまとめの指示（共通の指示13の停止の確認の後、ロックの待ちを除き90分まで）で続けた。外側の所要は約15分である。

### 9.1 時間切れの理由

探りは全て scratchpad の一時のファイルで、heartbeat 1,000,000 で走らせた。結果は次のとおり（0 は成功）。

| 探り | 結果 |
|---|---|
| `List.length(xs: ['a','b'])` の型検査の段（`CheckTables.checkProgram`）と全体 | 0 と 0 |
| 篩の無い `String.fromCharacters` の呼び出しの型検査の段 | 時間切れ |
| 表を `.custom`（署名は同じ `FromCharacters.signature`、他の名前は `none` 又は `opaque` の関数）に替えた同じ呼び出し | 0（結果を `String`・`Integer{r \| r = List.length(cs)}`・`String{r \| characterCount(r) = 0}`・精密な署名の4通りとも） |
| `(StandardModel.builtins P).sig "String.fromCharacters"` の簡約 | `true`（`cbv_eval` は働く） |

表の欄や署名は原因でなく、`.standard` の出典の場合だけ働く準備の段が原因である。`CheckPreparation.prepare` は `.standard` の表で判定の内部行を集め、その `PredicateRowCollection.candidate` は型引数の無い組込みの呼び出し（`.primName name [] [] []`）について `PredicateCalls.apiOfName name`（公開の判定の名前の字面との照合）を評価する。`List.length` は型引数を持つのでこの照合に入らず、`String.fromCharacters` は入る。`cbv` はこの照合を文字列の比較で辿り、`whnf` の時間切れになる（最初の区切りの診断の `List.toByteArray`・`Array.toList` の展開に当たる）。検査器が断ったのではない。

### 9.2 直したもの

`L/StringFromCharactersEntryExamples.lean` だけを直した。規則・標準の表の行・許容は変えていない。

- `fromCharacters_not_predicate : PredicateCalls.apiOfName "String.fromCharacters" = none`（`rfl` で示す真の等式）を置き、`cbv_eval` に登録した。前例の `length_lookup` と同じ種類の局所の簡約の補題である。
- 受理の例は、呼び出しの結果の等号と引数の長さの事実から目標の文字数を導く含意を要する。前例 `Surface/CheckedRangeEntryExamples.lean` の `certifiedInput` と同じ形で、検査器が求めた問い合わせごとに反駁を探し、`certificate.check` を通る証明書だけを `logicCertificates` に渡す `certified` を置いた。前例の探索は事実を二つまで組み合わせるが、この含意は三つ（例: `L - C ≤ 0`・`-L ≤ -3`・`C ≤ 2` の和が `0 ≤ -1`）を要するので、三つまで試すようにした。全ての `#guard`（拒否の例を含む）を証明書の付いた入力で評価する。
- 根の `Benitoite.lean` に例のモジュールの import を戻した。A-L の監査ファイルも例のモジュールを import する形に戻した。

### 9.3 (4) の入力と結果

引数の篩の組（R40.37 と同じ受理と拒否の対）:

```text
function make(cs: List[Character]{v | List.length(v) = 3}) -> String{s | String.characterCount(s) = 3}
  return String.fromCharacters(cs: cs)
end function
```

これを受理し、結果型を `String{s | String.byteLength(s) = 3}` にした形を型検査の `rejected` として拒否する。

リテラルの列の拒否（`é` を含むので実際のバイト数は4）:

```text
function make() -> String{s | String.byteLength(s) = 3}
  return String.fromCharacters(cs: ['a', 'é', 'c'])
end function
```

逆変の位置の組（callback の引数の篩が先行する cs のスロットを参照する）:

```text
function consume(cs: List[Character], f: function(value: String{r | String.characterCount(r) = List.length(cs)}) -> Integer) -> Integer
  return f(value: String.fromCharacters(cs: cs))
end function
```

これを受理し、引数の篩を `String.byteLength(r) = List.length(cs)` にした形を `rejected` として拒否する。

五つの `#guard` は全て通った。単独の検査の出力は `[lake-locked] wait=0s run=7s rc=0` で、build-03 でも検査した。

リテラルの列の受理（`function make() -> String{s | String.characterCount(s) = 3}`、本体は `String.fromCharacters(cs: ['a', 'é', 'c'])`）は置いていない。実際の問い合わせの前提は `characterCount(v0) = List.length(v1)` だけで、リテラルの列の長さ3の事実が入らない。呼び出しの結果を閉じるときにリテラルの列の長さを渡すかは検査器の規則の側の事柄であり、取りまとめの指示に従い、この単位では直さずに報告する。受理を拒否の期待へ書き換えることもしていない。Rust の R40.37 は受理の入力に引数の篩の形を使い、リテラルの列の形は拒否の入力にだけ使うと、Lean と同じ入力になる。

### 9.4 検査

| 検査 | `<locked-lake>` の引数 | 結果 |
|---|---|---|
| 単独 | `env lean -M 12288 Benitoite/Release/Refinement/StringFromCharactersEntryExamples.lean` | 済み。終了0、`[lake-locked] wait=0s run=7s rc=0` |
| build-03（作業末） | `build`（`/usr/bin/time -l` で包む） | 済み。lake 終了0、`✔ [2550/2552] Built Benitoite.Release.Refinement.StringFromCharactersEntryExamples (7.9s)`、`Build completed successfully (2552 jobs).`、`11.10 real 10.28 user 1.74 sys`。外側11.104秒、ロックの待ち0秒、最大常駐量 2,559,672,320 バイト（2.384 GiB） |
| A-L | `env lean -M 12288 ../docs/…/r40/r40-l.12b/axioms.lean` | 済み。終了0、`[lake-locked] wait=0s run=0s rc=0`。25件の名前の列が一致し、公理は `propext`・`Classical.choice`・`Quot.sound` だけ |

build-03 は build-02 の生成物を使う増分の build である。`git diff --check` は終了0、例のモジュールに `sorry`・`axiom`・`unsafe` は無い。主な言明のファイルは変えていない。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| build-03 | 281,231 | `f9bf27a8f9c186ba84cdb3b82b3d515ac0dc9c1624f7ac4eacdbb55b4ec7025d` |
| A-L（続き） | 3,090 | `499bf86be329304dd6c56bddb0a98dfd64f145244881afbcb19eed9b81dd1d3c` |
| 控え `R40-L.12b-04.patch`（9be8d53a3 からの差と新規ファイル） | 11,246 | `007b9e30c1c9574b2b9119e5e0eb980cc6d08af3339eeda85ab0983660c38e00` |

### 9.5 申し送り

- リテラルの列の受理（呼び出しの結果を閉じるときのリテラルの列の長さ）は、検査器の規則の側の課題として取りまとめが扱いを決める。
- 第8節の (4) の未完の申し送りと、例のファイルを未追跡のまま残した点は、この節で置き換える。例のモジュールは既定 build に含まれる。
