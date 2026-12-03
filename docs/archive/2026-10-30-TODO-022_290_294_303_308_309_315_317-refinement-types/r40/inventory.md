# R40 の再棚卸し（標準本体・道具の読者）

2026-11-18。[detail.md](detail.md) の第2節の表を、大きさのためにこのファイルへ分けた。再開1で、精密な署名の参照先・`List.length` の扱い・R40.03 の済み・在庫の読者の失敗の原因を直した。基準 `922bfdd7b74d2c272055c44b7dbdd1f0f2c4b6d0` のソースを読んで数えた。`src/` は `crates/benitoite/src/`、`std/` は `src/prelude/stdlib/`、`L/` は `formal/Benitoite/Release/Refinement/` を指す。

## 1. 件数

`std/` の各ファイルを `grep -cE '^public function'`（公開）・`'^function'`（非公開）・`'^(public )?(data|record)'`（型）・`'^implement'`（実装）で数え、`@builtin` の直後の公開の関数を組込みとした。

| モジュール（ファイル） | 公開の関数 | うち組込み | うち本体 | 非公開の関数 | 型 | 実装 |
|---|---:|---:|---:|---:|---:|---:|
| Range（`Range.bnt`） | 13 | 0 | 13 | 0 | 6 | 3 |
| NonEmptyList（`NonEmptyList.bnt`） | 5 | 0 | 5 | 0 | 2 | 1 |
| List（`List.bnt`） | 21 | 14 | 7 | 7 | 0 | 0 |
| Bytes（`Bytes.bnt`） | 16 | 16 | 0 | 0 | 0 | 0 |
| String（`String.bnt`） | 28 | 28 | 0 | 0 | 0 | 0 |
| Map（`Map.bnt`） | 14 | 10 | 4 | 0 | 0 | 0 |
| Set（`Set.bnt`） | 14 | 10 | 4 | 0 | 0 | 0 |
| Codec（`Json/Codec.bnt`） | 21 | 0 | 21 | 7 | 2 | 1 |
| Property（`Test/Property.bnt`） | 21 | 0 | 21 | 28 | 6 | 0 |
| 計 | **153** | **78** | **75** | **42** | **16** | **5** |

R40 が足す関数は第3節に分けた（Float・Float32 の分類9、`String.charactersIn`、`Scope.pathMatches`・`hostMatches`、`List.at`、`Range.getFrom`、非公開の `Map.replaceValues`）。

表の欄の意味:

- **契約**: L40 の [標準契約の有限表](../l40/detail.md#関係を追加する契約の有限表)の S 行。「通常」は S 行の関係を持たず、宣言の型だけの契約。
- **Lean の行**: `L/StandardModelSignatures.lean` の `Primitive.name` の番号（p…）か、`L/StandardModelDeclarations.lean` の本体の番号（b…）。精密な署名は `precisionProvider`（同ファイル）の8名、安全な入口は `L/PublicNames.lean` の `safeEntries` の19行。「—」は合成表に行が無い（通常の言語の本体として Lean の検査器が読む）。
- **今の受理**: 基準の処理系が書ける形。「通常」は宣言の型どおり。
- **R40**: 「保つ」は署名・本体を変えない。「精密」は Lean の精密な行へ署名を揃える。「本体」は本体を書き換える。「J2」は分岐する判断 J-R40-2 の対象（Lean の合成表に精密な行が無い長さ・大きさの関係）。

## 2. 九モジュールの関数

### 2.1 Range（`std/Range.bnt`）

全て通常の言語の本体である。旧の失敗の意味（`RangeError`・`LengthError`・`IndexError` の構成子と保存する整数、DET-L21）は R40 で変えない。

| 関数・型 | 契約 | Lean の行 | 今の受理 | R40 |
|---|---|---|---|---|
| `record CheckedInteger`（opaque、3欄） | S26 | `InternalContracts.checkedIntegerType`（`L/StandardSafeContracts.lean`） | 欄の篩なし | 篩付きにする。形は第7節 A1 で確かめる |
| `data RangeError`（2構成子） | S26 | 合成表の data | 通常 | 保つ |
| `checkInteger` | S26 | b016（通常の本体） | 通常 | 結果の Ok の型を A1 で決めた篩付きの型へ（本体の比較の枝の事実で構築できることは試行 t2 で確認） |
| `minimum`・`maximum`・`value` | S26、安全19行の6〜8行目 | b017〜b019、精密側 `%Range.minimum.refined` 等（`PublicNames.safeEntries`） | 通常の `Integer` | 精密（`Integer{r \| r = <欄>}`）。衝突18名のうち3名 |
| `record CheckedLength[T]`（opaque、4欄） | S27 | `checkedLengthType` | 欄の篩なし | 篩付きにする（A1） |
| `data LengthError`（2構成子） | S27 | 合成表の data | 通常 | 保つ |
| `checkLength` | S27 | b020 | 通常 | 結果を篩付きの型へ |
| `lengthMinimum`・`lengthMaximum`・`checkedLength`・`lengthValues` | S27、安全19行の9〜12行目 | b021〜b024、精密側 | 通常 | 精密。衝突18名のうち4名 |
| `record CheckedIndex[T]`（opaque、3欄） | S28 | `checkedIndexType` | 欄の篩なし | 篩付きにする（A1） |
| `data IndexError`（1構成子） | S28 | 合成表の data | 通常 | 保つ |
| `checkIndex` | S28 | b025 | 通常 | 結果を篩付きの型へ |
| `indexValue`・`indexValues` | S28、安全19行の13・14行目 | b026・b027、精密側 | 通常 | 精密。衝突18名のうち2名 |
| `get` | S28、安全19行の4行目（`CheckedIndex.get`） | b028、`Internal.CheckedIndex.get` | 通常 | 精密 |
| `implement Show`（3件） | — | — | 通常 | 保つ |
| （新）`getFrom[T, U]` | S29、安全19行の5行目（`sameLengthGet`、公開名 `Range.getFrom`） | `Internal.sameLengthGet` | 無い | 新規（第3節） |

読者: 区間解析の function summary（設計書 03-06「Range」の【決定】、`src/typeck/interval/` が `checkInteger`・`value` の解決済みの宣言を認定する）。署名を篩付きにしても、認定は名前と引数の対応で行うので変わらない。R40.11 で区間解析の既存の試験を名指しして確かめる。

### 2.2 NonEmptyList（`std/NonEmptyList.bnt`）

D33 で、名目の opaque record から篩付きの List の別名（`L/` の `nonemptyType`）へ移す。

| 関数・型 | 契約 | Lean の行 | 今の受理 | R40 |
|---|---|---|---|---|
| `record NonEmptyList[T]`（opaque、first・rest） | S30 | `nonemptyType T`（別名） | 名目の record | 作り直す: `type NonEmptyList[T] = List[T]{xs \| 0 < List.length(xs)}`。名目性・表示・等値・鍵の順の差は第3.7節の対応表 |
| `data EmptyListError` | S30 | 合成表の data | 通常 | 保つ |
| `fromList` | S30、安全19行の15行目 | b029、`Internal.NonEmptyList.fromList` | 通常 | 本体（`match values with [] -> Error / [_, .._] -> Ok(values)`） |
| `toList` | S30、安全19行の16行目 | b030、`Internal.NonEmptyList.toList` | 通常 | 本体（`return value`）と精密（`List[T]{r \| 0 < L(r) and L(r) = L(value)}`） |
| `head` | S30、安全19行の1・17行目（`safeHead` を統合） | b031、`Internal.NonEmptyList.head` | 通常 | 本体（List のパターン）と精密（非空の List を受け T を返す） |
| `tail` | S30、安全19行の3・18行目（`safeTail` を統合） | b032（精密側の本体なし） | 通常 | 本体と精密（`List[T]{r \| L(r) = L(value) - 1}`） |
| `map` | S30、精密 tel の14行目、安全19行の19行目 | b033・b105、`%NonEmptyList.map.refined` | 通常 | 本体（`List.map` を呼ぶ一行）と精密。衝突18名のうち1名 |
| `implement Show[EmptyListError]` | — | — | 通常 | 保つ |

### 2.3 List（`std/List.bnt`）

| 関数 | 契約 | Lean の行 | 今の受理 | R40 |
|---|---|---|---|---|
| `length` | S10 | p262（通常。参照先 `source9`） | 通常（結果と measure の等号は事実にならない。試行 t9） | 精密（`Integer{r \| r = List.length(xs)}`）。`checkLength` の本体の前提（A1b の推す案 (i)）なので J-R40-2 に依らず行う。R40-L.03a の後 |
| `isEmpty` | S10 | p261（通常） | 通常 | 保つ。J2 |
| `head` | S16、精密 tel の1行目 | p260、参照先 `source0 = StandardHeadTail.builtins` | 通常 | 精密。`Option[T]{isNone(self) ⇒ L(xs)=0}` は表層で書けないので組込みの表で与える（J-R40-14、R40.02） |
| `tail` | S16、精密 tel の2行目 | p267、参照先 `source0` | 通常 | 精密（組込みの表。同上） |
| `get` | S16（旧 Option） | p259（通常） | 通常 | 保つ（K09: 精密な署名を足さない） |
| `prepend` | S11 | p263（通常） | 通常（試行 t8） | 保つ。J2 |
| `append` | S11、精密 tel の3行目 | p255、参照先 `source0` | 通常 | 精密（`List[T]{L(self)=L(xs)+1}`。`.bnt` の宣言に書く） |
| `concatenate` | S12 | p256（通常） | 通常 | 保つ。J2 |
| `reverse` | S13 | p265（通常） | 通常 | 保つ。J2 |
| `take`・`drop` | 通常 | p268・p258 | 通常 | 保つ |
| `range` | 通常（L40 `range_response`） | p264 | 通常 | 保つ |
| `contains`・`sort` | 通常 | p257・p266 | 通常 | 保つ |
| `map` | S14、精密 tel の4行目 | b001・b103、`%List.map.refined` | 通常（本体は `get` と添字） | 本体（`head`・`tail` と `rest`）と精密。衝突18名 |
| `mapFrom`（非公開） | 精密 tel の15行目 | b101・b129、`%List.mapFrom.refined` | 通常 | 本体と精密。衝突18名 |
| `filter` | S15、精密 tel の5行目 | b002・b104 | 通常 | 本体と精密。衝突18名 |
| `filterFrom`（非公開） | 精密 tel の16行目 | b102・b130 | 通常 | 本体と精密。衝突18名 |
| `fold`・`forEach`・`any`・`all`・`find` | 通常 | b003〜b007 | 通常 | 保つ |
| `foldFrom`・`forEachFrom`・`anyFrom`・`allFrom`・`findFrom`（非公開） | 通常 | b112〜b116 | 通常 | 保つ（添字 `i` と `get` の本体のまま。Lean の行も同じ本体） |
| （新）`at[T]` | S16、安全19行の2行目（`safeGet`、公開名 `List.at`） | `Internal.safeGet` | 無い | 新規 |

### 2.4 Bytes（`std/Bytes.bnt`）

16 関数すべてが組込みで、Lean の p120〜p135 に一行ずつある。S09 の関係（fromList/toList/length の同長）は Lean の応答の補題にあり、合成表の署名は通常である。

| 関数 | 契約 | Lean の行 | 今の受理 | R40 |
|---|---|---|---|---|
| `empty` | S09 | p121（通常） | 通常 | 保つ |
| `fromList`・`toList`・`length` | S09 | p125・p135・p129（通常） | 通常 | 保つ。J2 |
| `fromIntegers`・`fromHex`・`fromBinary`・`toHex`・`toBinary`・`get`・`slice`・`concatenate`・`readUnsigned`・`readSigned`・`fromUnsigned`・`fromSigned` | 通常 | p124・p123・p122・p134・p133・p128・p132・p120・p131・p130・p127・p126 | 通常 | 保つ |

### 2.5 String（`std/String.bnt`）

28 関数すべてが組込みで、Lean の p294〜p321 に一行ずつある。篩の中の `byteLength`・`characterCount` は measure（`Measure::StringBytes`・`StringCharacters`）へ写る（`src/typeck/refine_lower.rs` の `measure_name`）。

| 関数 | 契約 | Lean の行 | 今の受理 | R40 |
|---|---|---|---|---|
| `byteLength`・`characterCount` | S08 | p295・p298（通常） | 篩の中は measure。関数の結果は通常 | 保つ。J2（結果と measure の等号） |
| ほか26関数（`byteSlice`〜`displayWidthPadEndCJK`） | 通常 | p294〜p321 の残り | 通常 | 保つ |
| （新）`charactersIn` | S05、L70 第2.9節 | p380 | 篩の中の名前の写しだけある（`refine_lower.rs` の `predicate_call`）。宣言が無いので名前解決で断る | 新規（第3節） |

### 2.6 Map（`std/Map.bnt`）

| 関数 | 契約 | Lean の行 | 今の受理 | R40 |
|---|---|---|---|---|
| `empty`・`get`・`contains`・`size` | S17・S19 | p270・p272・p269・p276（通常） | 通常 | 保つ。`size` は J2 |
| `fromList` | S17、精密 tel の7行目 | p271、`precisionProvider` | 通常 | 精密（`Map[K,V]{M(self) ≤ L(pairs)}`） |
| `toList` | S17、精密 tel の6行目 | p277、`precisionProvider` | 通常 | 精密（`List[Pair[K,V]]{L(self)=M(m)}`） |
| `set`・`remove` | S19 | p275・p274（通常） | 通常 | 保つ。J2 |
| `keys`・`values` | S18 | p273・p278（通常） | 通常 | 保つ。J2 |
| `map` | S20、精密 tel の10行目 | b008・b108 | 通常（本体は `fromList(List.map(..))`） | 本体（`replaceValues` を使う）と精密。衝突18名 |
| `filter` | S20、精密 tel の11行目 | b009・b109 | 通常 | 本体（bind の列）と精密。衝突18名 |
| `fold`・`forEach` | 通常 | b010・b011 | 通常 | 保つ |
| （新・非公開）`replaceValues` | 精密 tel の17行目 | p076 `%Map.replaceValues`、`StandardMapReplaceValues` | R40.03 で置いた（別の作業木。取り込みは R40.06b と同時） | 新規の組込み `Map.replaceValues`（非公開の `@builtin` 宣言に篩付きの署名） |

### 2.7 Set（`std/Set.bnt`）

| 関数 | 契約 | Lean の行 | 今の受理 | R40 |
|---|---|---|---|---|
| `empty`・`contains`・`size` | S21 | p287・p285・p291（通常） | 通常 | 保つ。`size` は J2 |
| `fromList` | S21、精密 tel の9行目 | p288、`precisionProvider` | 通常 | 精密（`Set[T]{S(self) ≤ L(xs)}`） |
| `toList` | S21、精密 tel の8行目 | p292、`precisionProvider` | 通常 | 精密（`List[T]{L(self)=S(s)}`） |
| `add`・`remove` | S22 | p284・p290（通常） | 通常 | 保つ。J2 |
| `union`・`intersection`・`difference` | S23 | p293・p289・p286（通常） | 通常 | 保つ。J2 |
| `map` | S22、精密 tel の12行目 | b012・b110 | 通常 | 本体と精密（`S(self) ≤ S(s)`）。衝突18名 |
| `filter` | S22、精密 tel の13行目 | b013・b111 | 通常 | 本体と精密。衝突18名 |
| `fold`・`forEach` | 通常 | b014・b015 | 通常 | 保つ |

### 2.8 Codec（`std/Json/Codec.bnt`）

Lean の合成表に行が無い（`grep -rln 'Json.Codec' L/` は0件）。通常の言語の本体として、Lean の検査器（`Surface/CheckAccept.checkProgramAccepted`）と処理系の型検査が同じ規則で読む。篩を持つ欄の decode は、生成器が通常の decode の後に置く後処理（L40 の `StandardDecode.decodeThen`、`L/StandardDecodeBodies.lean`）で扱い、Codec の公開の関数の署名は変えない。

| 関数・型 | 契約 | 今の受理 | R40 |
|---|---|---|---|
| `data PathPart`（Field・Index・Key）、`record ConversionError`（extensible、path・expected・found・reason） | S25 の失敗 payload | 通常 | 保つ。篩の検査の失敗も同じ record で返す（文言は J-R40-6） |
| `kind`・`error`・`prepend`・`decodeObject`・`decodeField`・`missing`・`rejectExtra` | S25 の順（欄の宣言順、最初の失敗、余分な鍵は全欄の成功の後） | 通常 | 保つ |
| `encodeString`〜`decodeFloat`（8） | 通常 | 通常 | 保つ |
| `encodeOption`・`decodeOption`・`encodeList`・`decodeList`・`encodeMap`・`decodeMap` | 通常 | 通常 | 保つ |
| 非公開7（`rejectExtraFrom`・`finite`・`convertList`・`convertMap`・`some`・`array`・`object`） | 通常 | 通常 | 保つ |
| `implement Show[ConversionError]` | — | 通常 | 保つ |

decode の順（今のソースと README「JSON conversion contracts」）: `decodeObject` → 各欄を宣言順に `decodeField`（最初の失敗を返す。Field の経路を前に足す）→ 全欄の成功の後に `rejectExtra`（鍵の順で最初の余分な鍵）。R40 で足す後処理は、この通常の decode が `Ok` を返した後に、各欄の篩を宣言順に、次に record 全体の条件を検査する（L40 の `checksBody` は lo → hi → 全体の順）。余分な鍵の拒否と篩の検査の前後は J-R40-6 の (2) で決める。

### 2.9 Property（`std/Test/Property.bnt`）

Lean の合成表に行が無い。通常の言語の本体である。

| 関数・型 | 契約 | 今の受理 | R40 |
|---|---|---|---|
| `record Gen[T]`・`record Shrinker[T]`・`data ShrinkStep[T]`（Done・Yield・Skip） | 通常 | 通常 | 保つ |
| `record Config`（5欄）・`record Counterexample[T]`（10欄）・`data CheckFailure[T]`（InvalidConfig・Falsified） | 通常 | 通常 | 生成不能の表し方は J-R40-7 |
| `mapSteps`・`appendSteps`・`constant`・`map`・`both` | 通常 | 通常 | 保つ |
| `integer(low, high) -> Result[Gen[Integer], String]` | O119 の単純区間 | 結果の要素の型に区間の篩が無い。`low > high` は `Error` | 精密（signatures.md 第2.6節。乱数の結果を比較の枝で端点の中へ収める本体） |
| `boolean`・`float`・`string`・`list`・`option`・`stringMap` | 通常 | 通常 | 長さの篩付きの生成は第7節 A6 |
| `shrinkInteger`〜`shrinkStringMap`（7） | 通常 | 通常 | 縮小の候補の篩の維持は A6 |
| `check`・`formatFailure` | 試行の上限（trials 1〜10000 など）、縮小の上限（maxShrinks・maxShrinkWork）、`limitReached` | 通常 | 生成不能を 0 件の成功にしない（O119） |
| 非公開28（`trials`・`reduce`・`budgetReached`・`advance`・`tryCandidates`・`listFrom`ほか） | 通常 | 通常 | 縮小の駆動は保つ。Skip も `shrinkWork` を数えるので捨てる回数は上限で止まる（`advance` の本体） |

## 3. R40 で足す関数

| 関数 | 根拠 | Lean の行 | 今の処理系 |
|---|---|---|---|
| `Float.isFinite`・`isInfinite`・`isPositiveInfinity`・`isNegativeInfinity`・`isPositiveZero`・`isNegativeZero`（6） | L70 第2.9節、J70-11 | p381〜p386 | 篩の中の写しだけある（`float_classes_of`）。宣言なし |
| `Float32.isFinite`・`isPositiveInfinity`・`isNegativeInfinity`・`isPositiveZero`・`isNegativeZero`（5。`isNaN`・`isInfinite` は既存） | 同 | p387〜p391 | 同 |
| `String.charactersIn(text:, minimum:, maximum:)` | L70 第2.9節 | p380 | 同 |
| `Scope.pathMatches(pattern:, path:)`・`Scope.hostMatches(pattern:, host:)` | L70 第2.9節、J70-10、R30 の境界の表 | p378・p379 | 同。解析 `parse_pattern_text` と所属は R30 が公開の関数として置いた |
| `List.at(xs:, i:)` | U02 S12 | `Internal.safeGet`（本体は `%List.getFront` を呼ぶ） | 無い |
| 非公開の要素の取り出し（例 `List.getFront`） | `List.at`・`Range.getFrom` の本体（R40.15a） | p377 `%List.getFront`、`StandardSafe.frontSig` | `%List.getFront` は内部の型だけを持ち `.bnt` に宣言が無い |
| Property の `listOfLength`・`stringOfLength`・`refineShrinker` | O119（signatures.md 第2.6節） | 合成表の外 | 無い |
| `Range.getFrom(value:, values:)` | U02 S12 | `Internal.sameLengthGet` | 無い |
| 非公開 `Map.replaceValues` | L40 E 再開6 | p076 | 無い |

## 4. 道具（derive）と生成物の読者

生成物を読む全ての場所を `git grep -l 'derive_inventory\|tools/derive\|generated\.json\|benitoite-derive'`（`docs/archive` と本改造の文書を除く）で数えた。grep に当たるのは 27 ファイルである。grep の語を含まないが同じ生成物を読む `derive_inventory/{ranges.rs,config.rs,text.rs}`・`tools/derive/{property_gen.py,property_shrink.py,type_graph.py,config.example.json}`・`tools/derive/examples/{derive.json,derive.generated.json}` の9ファイルを足し、下表は 36 ファイルを読者として扱う。

| 読者 | 読むもの | R40 で変わる契約 |
|---|---|---|
| `crates/benitoite/examples/derive_inventory.rs`・`derive_inventory/{mod.rs,schema.rs,ranges.rs,config.rs,text.rs}` | 宣言の在庫（版4）を作る。読み込んだ全てのモジュールの関数（標準の非公開の関数を含む）を `functions` の表にし、`schema.rs` の `Ty::Refined(_) => Err(INVALID_SCHEMA)` で篩型を断るので、標準の宣言に篩を置くと在庫が全て失敗する（R40.03 の work）。欄の型は篩を除いた `adt.ctors[0].fields` から読む | 篩型の行と版の切り替え（R40.06b）、欄と全体と別名の読み出し元（R40.06c）。標準の非公開の関数を入れ続けるかは J-R40-17 |
| `crates/benitoite/examples/derive_inventory/README.md` | 在庫の契約の文書 | 篩型の行の形を足す |
| `tools/derive/derive.py`（`INVENTORY_VERSION = 4`・`HASH_VERSION = 4`・`GENERATOR_VERSION = '3.1.0-syntax-batch5'`、`generate_json`・`generate_property`・`generate_trait`、manifest・receipt・記録の版3） | 在庫・意味ハッシュ・生成・記録 | 版の番号、篩の欄の扱い（JSON の後処理、Property の区間・長さ・非空、自動化できない関係の拒否） |
| `tools/derive/property_gen.py`・`property_shrink.py`・`type_graph.py` | Property の生成器・縮小器の型板、型の辺 | 篩の欄の生成と縮小 |
| `tools/derive/test_derive.py` | 道具の自己検査（plan の W-P） | 篩の欄の試験を足す |
| `tools/derive/README.md`・`config.example.json`・`examples/{People.bnt,Address.bnt,derive.json,derive.generated.json}` | 文書・例・生成記録 | 例の再生成（版が変われば記録の移行） |
| `crates/benitoite/tests/declarations.rs`（`#[path = "../examples/derive_inventory/mod.rs"]`） | 在庫の統合試験 | 篩の欄の在庫の行の試験 |
| `crates/benitoite/tests/desugar_export/named.rs`（`tools/derive/examples/People.bnt` を書き出す） | 交換の書き出しの入力 | 例を変えたら書き出しが変わる。R50 の F-CONN の入力 |
| `crates/benitoite/src/typeck/tests/trust_boundary.rs` | 生成器が書く通常の関数の型検査 | 後処理を含む生成の形の試験 |
| `scripts/check.sh`（python_syntax の対象に `tools/derive/*.py`） | 構文だけ | 変わらない |
| 設計書 `docs/design/03-interop/03-06-stdlib.md`（「外部生成の宣言情報」「外部生成の管理と照合」「Propertyの候補の合成」）・`03-08-text-and-data.md`・`06-tooling/06-04-test-runner.md`・`06-06-agent-skills.md`・`07-quality/07-04-formal-semantics.md`（derive の宣言グラフ・縮小と生成記録の行は「対象外」） | 契約の説明 | 実装した内容だけを反映（R40 の最後の単位） |
| 利用者向けの文書 `docs/reference/benitoite.md`・`install.md`、`docs/ja/`、`crates/benitoite/skill/SKILL.md`、`README.md`・`CHANGELOG.md`・`AGENTS.md` | 説明 | D10・V10 で扱う（R40 は触らない） |

Codec の decode と Property の生成・縮小・生成不能・試行上限・縮小後の篩の維持の棚卸しは detail.md 第2.3節・第2.4節にある。
