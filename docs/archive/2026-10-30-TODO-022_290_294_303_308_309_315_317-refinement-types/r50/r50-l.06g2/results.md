# R50-L.06g2 の結果

再開の基準 B_WORK は `a151788b0590cee7aa3ba694c6b5543538ef63a3`、ブランチは `m014/r50-l.06g2` である。2026-11-22 に Codex が、Claude（Opus）の途中の差分を引き継いだ。下の変更一覧と 39 行の表は、最初の基準 `038bd692a1b2773c26e40f04e7476dd83a11fac7` からの差分を対象とする。

依頼の (b)〜(d) と、引き継いだ (e) `Map.replaceValues` および (f) Map の旧核 4 行の鍵制約を同じ検査にかけた。(f) は (c) の 39 行に含まれる。

## 完了条件

| 項目 | 結果 |
|---|---|
| (b) 証明書を待つ旧核の行 | 受理待ちの旧核の行も束が指定した核の鍵で照合する。`Show[List]` が参照する受理待ちの `List.map` に `Range.checkIndex` の鍵を指定すると、署名の不一致で拒否した。受理待ちに許す拒否理由は `Check.Error.reason` がちょうど `type or certificate check failed` の場合であり、型実引数を欠く `List.at` は受理待ちとしても拒否した |
| (c) 旧核の署名の差 39 行 | R50-L.06g の照合では 82 件一致・39 件不一致であった。手元での修正後の照合は `rows=121 agree=121 differ=0 []`。39 行の変更を下表に示す |
| (d) `List.getFront` | `Primitive.p460` を組込みに加えた。`%List.getFront`（p377）との署名と実引数に対する応答の等式を Lean で検査した。束 3 の `List.at` は実現し、実入口が受理した |
| (e) `Map.replaceValues` | `Primitive.p461` を組込みに加えた。`%Map.replaceValues`（p076）との署名と実引数に対する応答の等式を、鍵の符号化に使う任意の構成子順について Lean で検査した |
| (f) Map の旧核 4 行の鍵制約 | (c) の b008〜b011・b108・b109 のうち、束 6 が使う b108・b109・b010・b011 を照合した。4 行とも一致した |
| R50.08c のカタログ | `catalog.json` と `StandardDigest.lean` をバイト単位で再現した。`primitiveRow` は `List.getFront` と `Map.replaceValues` を `.composed` として読み、採取署名と合成側の署名および静的な登録の情報が一致した |
| 束 1〜4・6 の対照 | 束 1・2 の件数、拒否理由、依存、負例は既存記録と一致した。束 3 の一時コピーは `deferred` を行順にそろえて通り、束 4・6 のコピーはそのまま通った |

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Exchange/StandardBodyBundles/Check.lean` | (b)。旧核の行を受理待ちにできる。署名の照合では、受理の閉包がすでに核の鍵で参照した行も束が指定した鍵に置き換える。拒否理由は `Check.Error.reason` の値を直接比べる |
| `formal/Benitoite/Exchange/CheckInput.lean` | 診断用の公開の `canonicalStandardFunctions` を加えた（照合の差を行ごとに調べるため。判定には使わない） |
| `StandardModelSignatures.lean`・`StandardModelPrimitiveLookup.lean`・`StandardModelScoped.lean`・`StandardModelIOInputs.lean`・`StandardModelIORows.lean`・`SurfaceStandardSupport.lean`・`Surface/PredicateStandardSupport.lean`・`Surface/PredicateStandardSupport4.lean`・`Surface/PredicateSimulationFixedProviders.lean`・`Surface/PredicateSimulationListArguments.lean`・`StandardSafeAccess.lean`・`RangeStandardPureRows.lean` | (d)。p460 の行・lookup・形成・支持・応答・模倣。`frontDelta` は名前の分岐と引数の応答（`frontArgs`）に分け、二つの名前に同じ応答を返す |
| `StandardModelSignatures.lean`・`StandardModelGeneral.lean`・`StandardModelCollectionRows.lean`・`StandardModelCollectionInputs.lean`・`StandardMapReplaceValues.lean`・`RangeCollectionProviderResponses.lean`・`Surface/PredicateSimulationFixedResponses.lean`・`Surface/PredicateStandardSupport1.lean` ほか (d) と同じファイル | (e)。p461 の行。`precisionProvider`・`precisionDelta` は二つの名前を同じ `%Map.replaceValues` の δ と署名に渡す。`StandardMapReplaceValues.response` は名前を引数にした |
| `StandardModelDeclarations.lean` | (c)。通常側の 17 行と `Range.get` を共有先の本体へ向け（`Body.target`・`Body.renaming`・`Body.same_target`）、取得 9 行を `StandardSafe.FieldGetter` に置き換え、旧名目型の `legacyResult` を除いた |
| `StandardFieldGetters.lean`（新規）・`StandardModelFieldGetters.lean`（新規） | (c)。篩付きの結果を持つ Range の生成取得 9 行の定義と、本体の型付けの環境での型付け |
| `StandardModelProgram.lean`・`StandardModelWellFormed.lean`・`StandardModelListBodies.lean`・`StandardModelCollectionBodies.lean`・`StandardModelCoreBodies.lean`・`StandardModelResponse.lean` | (c)。共有先と生成取得の型付けと深さの証明へ付け替えた |
| `StandardOrdinaryCoreProgram.lean`・`StandardCollectionBodies.lean`・`StandardCollectionRefinedBodies.lean`・`StandardModelCollectionBodies.lean` | (c)(f)。鍵の型パラメータ `keyParam` を `{equality := true, key := true}` にした。組込みの署名は鍵の印だけのままにした（`primitiveKeyParam`） |
| `StandardSafeAnnotations.lean`・`StandardSafeBodies.lean`・`StandardOrdinaryCoreBodies.lean`・`StandardOrdinaryCoreProgram.lean`・`StandardModelCoreBodies.lean`・`StandardModelSafeBodies.lean`・`StandardModelGeneral.lean` | (c)。旧核の Result を標準の `Result`（構成子 `Result.Ok`・`Result.Error`）にした |
| 表層の例 15 ファイル（`Surface/*EntryExamples.lean`・`SurfaceCheckedMainExamples.lean`）・`Exchange/CheckedDataEntryExamples.lean` | (c)。例の Result の名前を同じく改めた |
| `formal/Benitoite.lean` | 新しい二ファイルの import |
| 本記録 | |

## 39 行の表

差は、正規名に写した採取の署名と修正前の核の署名を並べて特定した。`r` は戻り値、`len` は列の長さを表す。鍵制約を持つ型パラメータの印は、旧核の `(equality=false, key=true)` から採取値の `(equality=true, key=true)` にそろえた。

| 行 | 核の鍵 | 差の中身（採取の署名と旧核の署名） | 直した定義 | 直した証明 |
|---|---|---|---|---|
| b001 | `%List.map.ordinary` | 結果の長さの篩 `len(r) = len(xs)` が旧核に無い | 精密側 b103 の本体を共有（`Body.target`） | `list_bodies_typed_of` で b103 の証明を `Body.same_target` で写す |
| b002 | `%List.filter.ordinary` | 結果の長さの篩 `len(r) <= len(xs)` が無い | b104 の本体 | 同上（b104） |
| b129 | `%List.mapFrom.ordinary` | `i: Integer` を `rest: List` に替え、`len(acc) + len(rest) = len(xs)` と `len(r) = len(xs)` を加える | b101 の本体 | 同上（b101） |
| b130 | `%List.filterFrom.ordinary` | `i: Integer` を `rest: List` に替え、`len(acc) + len(rest) <= len(xs)` と `len(r) <= len(xs)` を加える | b102 の本体 | 同上（b102） |
| b008 | `%Map.map.ordinary` | 鍵の型パラメータの印 `(eq=false,key=true)` と `(eq=true,key=true)`、`mapSize(r) = mapSize(m)` が旧核に無い | b108 の本体 | `refined_collection_typed_of true false` を `Body.same_target` で移す |
| b009 | `%Map.filter.ordinary` | 鍵の型パラメータの印と `mapSize(r) <= mapSize(m)` | b109 の本体 | `refined_collection_typed_of true true` を `Body.same_target` で移す |
| b012 | `%Set.map.ordinary` | 二つの型パラメータの印と `setSize(r) <= setSize(s)` | b110 の本体 | `refined_collection_typed_of false false` を `Body.same_target` で移す |
| b013 | `%Set.filter.ordinary` | 型パラメータの印と `setSize(r) <= setSize(s)` | b111 の本体 | `refined_collection_typed_of false true` を `Body.same_target` で移す |
| b108 | `%Map.map.refined` | 鍵の型パラメータの印だけ | `StandardCollectionRefinedBodies.keyParam` を `(eq=true,key=true)` に | `refined_collection_typed_of true false` を再利用（`satisfiesB` の鍵制約） |
| b109 | `%Map.filter.refined` | 同上 | 同上 | `refined_collection_typed_of true true` を再利用 |
| b110 | `%Set.map.refined` | 二つの型パラメータの印 | 同上 | `refined_collection_typed_of false false` を再利用 |
| b111 | `%Set.filter.refined` | 型パラメータの印 | 同上 | `refined_collection_typed_of false true` を再利用 |
| b010 | `Map.fold` | 鍵の型パラメータの印だけ | `StandardOrdinaryCoreProgram.keyParam` を `(eq=true,key=true)` に | `core_bodies_typed_of .mapFold`。充足の事実 `key1e`〜`key3e`、`satKeyEq` を追加 |
| b011 | `Map.forEach` | 同上 | 同上 | `core_bodies_typed_of .mapForEach`。b010 と同じ充足の事実 |
| b014 | `Set.fold` | 同上 | 同上 | `core_bodies_typed_of .setFold`。b010 と同じ充足の事実 |
| b015 | `Set.forEach` | 同上 | 同上 | `core_bodies_typed_of .setForEach`。b010 と同じ充足の事実 |
| b016 | `Range.checkInteger` | 結果の data の名前（採取 `Result`、旧核 `Benitoite.Result.Result`） | `StandardSafe.names.result` を `Result`、構成子を `Result.Ok`・`Result.Error` に。合成側の `legacyResult` を除く | `checks_row_typed .integer` と `checks_scoped .integer` |
| b020 | `Range.checkLength` | 同上 | 同上 | `checks_row_typed .length` と `checks_scoped .length` |
| b025 | `Range.checkIndex` | 同上 | 同上 | `checks_row_typed .index` と `checks_scoped .index` |
| b029 | `NonEmptyList.fromList` | 同上 | 同上 | `publicFromList_row_typed` と `publicNonempty_scoped` |
| b017 | `%Range.minimum.ordinary` | 引数 `value` を、`minimum <= value <= maximum` を満たす `checked` に替え、結果に `r = checked.minimum` を加える | 精密側 b092 の本体を共有 | `body_typed_of` で b092 の証明（`precise_row_typed .minimum`）を写す |
| b018 | `%Range.maximum.ordinary` | b017 と同じ引数。結果に `r = checked.maximum` を加える | b093 | `precise_row_typed .maximum` を `Body.same_target` で移す |
| b019 | `%Range.value.ordinary` | b017 と同じ引数。結果に `r = checked.value` を加える | b094 | `precise_row_typed .value` を `Body.same_target` で移す |
| b021 | `%Range.lengthMinimum.ordinary` | 引数を、`length = len(values)` と長さの上下限を持つ `checked` に替え、結果に `r = checked.minimum` を加える | b095 | `precise_row_typed .lengthMinimum` を `Body.same_target` で移す |
| b022 | `%Range.lengthMaximum.ordinary` | b021 と同じ引数。結果に `r = checked.maximum` を加える | b096 | `precise_row_typed .lengthMaximum` を `Body.same_target` で移す |
| b023 | `%Range.checkedLength.ordinary` | b021 と同じ引数。結果に `r = checked.length`、`r = len(checked.values)`、長さの上下限を加える | b097 | `precise_row_typed .checkedLength` を `Body.same_target` で移す |
| b024 | `%Range.lengthValues.ordinary` | b021 と同じ引数。結果に `len(r) = checked.length` と長さの上下限を加える | b098 | `precise_row_typed .lengthValues` を `Body.same_target` で移す |
| b026 | `%Range.indexValue.ordinary` | 引数を、`0 <= index < len(values)` を持つ `checked` に替え、結果に `r = checked.index` と `0 <= r < len(checked.values)` を加える | b099 | `precise_row_typed .indexValue` を `Body.same_target` で移す |
| b027 | `%Range.indexValues.ordinary` | b026 と同じ引数。結果に `len(r) = len(checked.values)` を加える | b100 | `precise_row_typed .indexValues` を `Body.same_target` で移す |
| b028 | `Range.get` | b026 と同じ引数。戻り値は要素型のまま | 内部の `Internal.CheckedIndex.get`（b087）の本体を共有 | b087 の証明（`checked_row_typed`）を写す |
| b117 | `Benitoite.Range.CheckedInteger.minimum` | 結果に `r = value.minimum` を加える | `StandardSafe.FieldGetter.integerMinimum` | 新しい `field_getter_typed_of`（`StandardModelFieldGetters`）。深さは `fieldGetter_scoped` |
| b118 | `Benitoite.Range.CheckedInteger.maximum` | 結果に `r = value.maximum` を加える | `.integerMaximum` | `field_getter_typed_of`・`fieldGetter_scoped` |
| b119 | `Benitoite.Range.CheckedInteger.value` | 結果に `r = value.value` を加える | `.integerValue` | `field_getter_typed_of`・`fieldGetter_scoped` |
| b120 | `Benitoite.Range.CheckedLength.minimum` | 結果に `r = value.minimum` を加える | `.lengthMinimum` | `field_getter_typed_of`・`fieldGetter_scoped` |
| b121 | `Benitoite.Range.CheckedLength.maximum` | 結果に `r = value.maximum` を加える | `.lengthMaximum` | `field_getter_typed_of`・`fieldGetter_scoped` |
| b122 | `Benitoite.Range.CheckedLength.length` | 結果に `r = value.length` を加える | `.length` | `field_getter_typed_of`・`fieldGetter_scoped` |
| b123 | `Benitoite.Range.CheckedLength.values` | 結果に `len(r) = len(value.values)` を加える | `.lengthValues` | `field_getter_typed_of`・`fieldGetter_scoped` |
| b124 | `Benitoite.Range.CheckedIndex.values` | 結果に `len(r) = len(value.values)` を加える | `.indexValues` | `field_getter_typed_of`・`fieldGetter_scoped` |
| b125 | `Benitoite.Range.CheckedIndex.index` | 結果に `r = value.index` を加える | `.index` | `field_getter_typed_of`・`fieldGetter_scoped` |

- 処理系は通常側と精密側を区別せず、一つの篩付きの署名の本体を持つ。通常側の鍵 17 行は、同じ署名の精密側の本体を共有する。本体の関数参照に施す名前の写像を `Body.renaming` で精密側にし、同じ元の定義を置くので、共有先の本体と構文の上で同じ定義になる（`Body.same_target`、証明は `rfl`）。鍵の名前の対応（`Body.key_correspondence`）は変えていない。
- 既存の `satisfiesB` は鍵の判定に等値を含める（`p.key || (!key && p.equality)`）。`checkFunction` は採取値と核の型パラメータの印を引き続き比較する。
- Result は合成表の標準の `Result` 一つにした。旧名目型の `Benitoite.Result.Result` の行は合成側から除き、独立した旧核の証明も同じ名前に改めた。
- 生成取得 9 行の本体は、旧核の取得と同じ一腕の構成子パターンであり、署名の結果だけが欄の観測との関係の篩を持つ。型付けは、同じ形の精密な getter の証明（`StandardModelSafeBodies`）と同じ構成で、腕の欄の事実（`fieldFacts`）から結果の篩を得る。

進行、保存、到達先の対象健全性、`Surface.surface_guarantees`、`checkCanonical_linked_transfer` の言明は引き継いだ。補助定理では、`Body.correspondence` に本体参照の写像 `Body.renaming` を使い、`ordinary_collection_typed_of` に共有先の本体を使う。`getters_typed_of` と `getters_typed` は旧取得の定義の型付けを述べ、公開射影と篩付き生成取得をそれぞれの定理で型付けする。`StandardMapReplaceValues.response` と `PureRow.replaceValues` は二つの組込み名に対応する。`Result` の構成子を参照する `ok_result`・`error_result`・`result_value` の型も正規名にそろえた。`StandardOrdinaryCoreProgram.Ref.usesNominalList` は通常側の `List.map` の参照を旧名目型の `NonEmptyList.map` が使う参照として扱う。

`body_scoped` も `Body.same_target` で共有先の深さの証明を移し、篩付き生成取得では `fieldGetter_scoped` を適用する。この全 130 本体の型付けと深さの証明を `program_typed` と `program_wellFormed` に使う。

## 束での対照

束 1・2 はこの作業木の `Bundle1.lean` と `Bundle2.lean` を使った。束 3・4・6 は次のコミットの `formal/Benitoite/Exchange/StandardBodyBundles/Bundle<N>.lean` を一時台本に写した。`git show <コミット>:<ファイル>` で本文を取り、`RunBundlesLocal.lean` では共通の `import` を先頭にまとめた。

| 束 | 単位 | コミット |
|---|---|---|
| 3 | R50-L.06af | `fe8474efe8a62b91a17ccda4818718bcf100948e` |
| 4 | R50-L.06ag | `67e1ae28554ac8b8a3177b1bf3df3cc1db1e24e5` |
| 6 | R50-L.06ai | `7bced0b07c18e0cba969dc57dba02b020ed09891` |

`RunBundlesLocal.lean` は各束について `check` を呼び、実現・受理の内訳と旧核の照合数が `Summary.agrees` を満たすことを検査した。「閉包の本体」は束の外の本体を含む。「署名一致」は束の旧核の行だけを数える。

| 束 | 実現 | 受理 | 受理待ち | 閉包の本体 | 署名一致 |
|---|---:|---:|---:|---:|---:|
| 1 | 64 | 60 | 4 | 74 | 9 |
| 2 | 72 | 72 | 0 | 82 | 27 |
| 3 | 68 | 59 | 9 | 80 | 25 |
| 4 | 75 | 70 | 5 | 75 | 20 |
| 6 | 70 | 67 | 3 | 109 | 4 |

束 1・2 は、R50-L.06ad・ae の内訳と依存の一覧を再現した。束 1 の受理待ちは `fn:973`、`fn:980`、`fn:981`、`fn:982` で、理由と位置も一致した。束 4 は 19 件の取得関数を実現・受理し、12 件の Range の署名差を含む旧核 20 行の照合に通った。束 6 の受理待ちは `Map.map`・`Map.filter`・`Scope.checkEndpoint` の 3 行である。束 3・4・6 のすべての受理待ちの理由は `type or certificate check failed` であった。

束 3 を元の並びで渡すと、拒否される 9 行を列挙して `rejected bundle rows differ from the deferred rows` となった。元の `deferred` は Set の 2 行を NonEmptyList の前に置く。`.rows` の順で `deferred` の鍵を取り直した一時コピーでは、9 行が期待と一致し、`List.at` を含む 59 行を実入口が受理した。

| 束 | 負例 | 拒否理由 |
|---|---|---|
| 1 | `Traversable[List]` の親辞書を除く | `[1, 9] implementation declaration or body is invalid` |
| 1 | `Property.Gen.run` を除く | `[0, 27, 1, 0, 0, 0, 0, 0, 0] call signature is invalid` |
| 1 | `Float64.toString` に `Float64.isNaN` の核の鍵を渡す | `standard function signature disagrees with its body: Float64.isNaN` |
| 2 | `Property.Shrinker.candidates` を除く | `[0, 45, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0] call signature is invalid` |
| 2 | `Scope.CheckedEndpoint.maximumPort` を除く | `[0, 62, 1, 0, 0] call signature is invalid` |
| 2 | `UnsignedInteger8.toString` に `UnsignedInteger8.fromInteger` の核の鍵を渡す | `standard function signature disagrees with its body: UnsignedInteger8.fromInteger` |
| 3 | `Show[String].show` または `Scope.CIDR.network` を除く | それぞれ `implementation declaration or body is invalid`、`call signature is invalid` |
| 3 | `Pair.first` に `Pair.second` の核の鍵を渡す | `standard function signature disagrees with its body: Pair.second` |
| 4 | 依存の `List.map` の核の鍵を除く | `[1, 12, 1, 1, 0] call signature is invalid` |
| 4 | `Range.minimum` に `%Range.maximum.refined` の核の鍵を渡す | `standard function signature disagrees with its body: %Range.maximum.refined` |

受理待ちの行を受理の閉包が参照する対照には、`List.map`（fn:160）、`mapFrom`（fn:161）、`Show[List[T]].show`（fn:691）、その実装（impl:6636）の 4 行を使った。最初の 2 行を受理待ちにすると、`acceptedSelection.core` に fn:160 が入り、`Show[List]` の 2 行が受理された。fn:160 の宣言だけを `Range.checkIndex` に変えると、再開基準の `check` は受理した。修正後は `standard function signature disagrees with its body: Range.checkIndex` で拒否した。

## 局所検査

`L` は `<repo>` または `<repo>/formal` での下の包み、`T` は作業木の外の一時ディレクトリである。既定のビルドには `lakefile.toml` の `-M 12288` が適用される。`env lean` では同じ値を明示した。`<3 ファイル>` は下表の上からの順である。

```sh
L() {
  LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,308,018 | `1f1b2da059e46786132de1786f88a1125a707d9a9a42595fc57815e660ebfc06` |
| `standard-bodies-builtins.json` | 135,687 | `dfd0d35d6e6a721e1ef80057509dedbaf3cc0303fe8b49c0e8e7d2c2d19b7929` |
| `standard-bodies-operators.json` | 9,273 | `b43f977ba00ef607d0345ecbce05181c31376381b3fcff1232b43c48528d0918` |

束と旧核全件の検査には、R50-L.06ad と SHA-256 が一致した引き継ぎの採取資料を使った。カタログ用の採取には R50.08c の `bf89682802d155c9b4d429ba8155fc9860c168a4` のソースを一時ディレクトリに展開した。`CARGO_TARGET_DIR` に依頼で指定された共用の置き場を設定した。試験の採取出力はソースの写しの下に作られた。

| コマンド | 終了と出力 |
|---|---|
| `L build`（既定、生成物のない状態から） | 終了 0。`Build completed successfully (2600 jobs).`、`wait=0s run=2241s rc=0`。`declaration uses 'sorry'`、`sorryAx`、`error:` は各 0 件。警告を差分の行と照合した結果、変更行への警告は 0 件 |
| `L env lean -M 12288 --run T/SigDiffAll.lean <3 ファイル>` | 終了 0、`wait=0s run=24s rc=0`。`rows=121 agree=121 differ=0 []`。121 組の入力鍵・核の鍵が L.06g の対応表と同じであることも別に検査した |
| `L env lean -M 12288 --run T/CheckBefore.lean <3 ファイル>` | 終了 0、`wait=0s run=11s rc=0`。再開基準の `Check.check` を一時ファイルに写し、`Show[List]` が参照する受理待ちの `List.map` に誤った核の鍵 `Range.checkIndex` を宣言した。`before fix: accepted a wrong core key` を再現した |
| `L env lean -M 12288 --run T/DeferredReason.lean <3 ファイル>` | 終了 0、`wait=0s run=7s rc=0`。対照の `List.at` は受理し、`List.getFront` に渡す型実引数を表層から除いた `List.at` を `deferred rows were rejected for another reason: [(fn:174, [0, 0, 1, 0, 0] call signature is invalid)]` で拒否した |
| `L env lean -M 12288 --run T/RunBundlesLocal.lean <3 ファイル>` | 終了 0、`wait=0s run=447s rc=0`。5 束の件数、負例、受理待ちの依存の対照は上表のとおり。`negatives as expected: true` |
| `L env lean -M 12288 --run T/CatalogProbe.lean OUT/standard/catalog.json` | 終了 0、`wait=421s run=1s rc=0`。`List.getFront: .composed, signature and metadata agree`、`Map.replaceValues: .composed, signature and metadata agree`、`composed primitive count: 461` |
| `scripts/check.sh --level work --base a151788b0590cee7aa3ba694c6b5543538ef63a3` | 終了 0、`[formal_build]` が既定ビルドと `sorry` の検査を選び、`selected checks passed`。ビルドの包みは `wait=2872s run=83s rc=0` |
| `git diff --check 038bd692a1b2773c26e40f04e7476dd83a11fac7` | 終了 0、出力なし |
| `L env lean -M 12288 T/AxiomsG2.lean` | 終了 0。39 件の出力は下記。`sorryAx` は 0 件 |
| R50.08c の写しで `cargo test --offline --locked -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture` | 終了 0。`1 passed; 0 failed; 0 ignored; 84 filtered out`。関数 381（取得を含む）、組込みの宣言 349、実装 84。ビルドとロック待ちを含む Cargo の時刻表示は 2 分 36 秒、試験は 4.65 秒 |

### R50.08c の生成資料

R50.08c の確定コミットから `standard/Keys.lean`、`standard/generate.py` と比較元の二つの生成物を取った。`Keys.lean` はこの単位のビルド済みの標準表を参照する。`CAPTURE` は前節の試験が表示した採取先、`S` はそのコミットの `formal/Benitoite/Exchange` の写し、`OUT` は一時ディレクトリである。

```sh
L env lean -M 12288 --run "$S/standard/Keys.lean" "$CAPTURE/catalog-capture.json" > "$OUT/keys.json"
python3 "$S/standard/generate.py" "$CAPTURE/catalog-capture.json" \
  "$CAPTURE/standard-bodies.json" "$OUT/keys.json" "$OUT/standard/catalog.json"
cmp "$OUT/standard/catalog.json" "$S/standard/catalog.json"
cmp "$OUT/StandardDigest.lean" "$S/StandardDigest.lean"
```

`CatalogProbe.lean` は同じコミットの `StandardCatalog.lean` の `signature`・`rangeRules`・`primitiveRow` を一時ファイルに写し、上の生成資料の二つの行を復号した。採取署名を `BuiltinAgreement.normKeys` でそろえてから `standardCheck` に渡し、範囲パラメータのない行の追加条件が空であることも確かめた。

各生成・比較コマンドは終了 0。`catalog.json` は 1,845,468 バイト、SHA-256 は `28f39c9621fbe0bd90a3c60002f1f98ea7831d92b4be9dc2dea2dbca9c6632a8` で、`StandardDigest.lean` とともに R50.08c の生成物とバイト単位で一致した。

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| `catalog-capture.json` | 470,807 | `fde2fe12f43e5ef3e5faa809c4f0cabd78a5b4822e3078266995e675bc04853c` |
| `standard-bodies.json` | 1,284,176 | `6389e9108d14256af13b5afae7580cf691ff2772651ebd64fb06dd5db9b0be99` |

初回の `CatalogProbe.lean` とその再試行は、交換側と核側に共通する型名を一時台本で修飾していなかったため終了 1 だった。`DeferredReason.lean` の初回は呼び出しのラベルを変えたところ `type or certificate check failed` で受理待ちになったため、別の理由を出す入力として型実引数を除く形に変えた。

`check.sh` が呼ぶ `lake` は一時ディレクトリの起動用スクリプトから指定の包みを経由させた。`scripts/check.sh` の内容はそのまま使った。Rust のソースと試験の差分は 0 件である。全比較と独立レビューは取りまとめの検査に割り当てられている。

### 実行記録の照合値

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| 既定ビルドの全出力 | 580,324 | `101fe312c9f6cc3269103702c7d4377e0d08a05e4e0a809e234af194093b1244` |
| 121 行の署名の出力 | 69,754 | `538d561a6ed1eb26797b89eca774a7786e73bee1eb9946d07ca6adfa865dcb06` |
| 束の対照の全出力 | 7,229 | `fe84158087bd2bca8032875cfe404aa64003e496b59e443f8a8a5a0a04afafb0` |

### A-L

変更した定義と補題、主な定理の `#print axioms` を手元で実行した。出力中の改行は詰めた。すべて許可された三公理の範囲にあり、`sorryAx` は 0 件である。

```text
'Benitoite.Exchange.StandardBodyBundles.check' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.canonicalStandardFunctions' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.Body.renaming' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.Body.target' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.Body.same_target' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.body_typed_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.program_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.body_scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.fieldGetter_scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.program_wellFormed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.primitive_lookup' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.sig_scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.scope_rows_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.collection_rows_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.PureRow.frontSource' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.PureRow.replaceValues' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.getters_typed_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.list_bodies_typed_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.ordinary_collection_typed_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.FieldGetter.definition' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardSafe.Composed.field_row_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.Composed.field_getter_typed_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.frontDelta' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardSafe.frontDelta_names' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardSafe.front_response_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.front_response' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.frontDelta_rangesClosed' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardMapReplaceValues.response' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.safe_front_response_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardOrdinaryCoreProgram.body_typed_under' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.reachable_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.Body.correspondence' depends on axioms: [propext]
'Benitoite.Exchange.CompletionAgreement.checkFunction_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### 試験の作成時の関門

恒久の試験は加えていない。照合の探り（`SigDiff.lean`・`SigDiffAll.lean`）と束の対照（`RunBundles.lean`）は採取資料を読むので既定のビルドに入れず、一時の台本から公開の関数を呼んだ。

| 問い | 答え |
|---|---|
| 守る契約 | 旧核の本体を持つ全 121 行の署名が、処理系の採取した署名と照合で一致する。証明書を待つ旧核の行も署名の照合を受ける。`List.getFront`・`Map.replaceValues` を参照する本体が標準表で解決する |
| 捕まえる退行 | 旧核の署名が処理系から外れる、旧核の行の照合を受理待ちで落とす、受理を待つ行が別の理由で拒否される、二つの名前の組込みの一方が登録から落ちる |
| 既存の試験との違い | 既存の束の検査は束ごとの行だけを照合し、旧核の全行を並べて照らさない |
| 試験専用の差し込み口 | 照合の差を行ごとに出す公開の診断 `CheckInput.canonicalStandardFunctions` を加えた（判定には使わない） |

## 編集の範囲の追加

この単位が最初の基準から変更したファイルは「変えたファイル」に示した。再開後は `Check.lean` のほか、`StandardFieldGetters.lean` の参照先の訂正と未使用の `FieldGetter.all` の削除、合成表の行数を記す次の七つのファイルの注釈を更新した。

- `RangeStandardIORows.lean`、`RangeStandardPureRows.lean`、`StandardModelScoped.lean` は合成済みの 461 行に合わせた。
- `StandardModelCollectionInputs.lean`、`StandardModelCollectionRows.lean` は文字列とコレクションの 80 行に合わせた。
- `StandardModelCoreRows.lean` は総数 461 行と純粋な 445 行の内訳を更新した。
- `StandardModelGeneral.lean` は型制約の判定を参照する 29 行の注釈を更新した。

処理系のソース・試験と交換の欄に差分はない。`CompletionAgreement.checkFunction` と `checkRegistration` は引き継いだ判定を使う。

## 計画からのずれと申し送り

`CheckInput.lean` の `canonicalSource` に隣接する `canonicalStandardFunctions` は、採取署名の診断に使う。新版の交換を接続する単位と取り込む際は、この箇所が重なる。`RangeStandardPureRows.lean`・`RangeStandardIORows.lean`、`StandardModelGeneral.lean`・`StandardModelCoreRows.lean`・`StandardModelResponse.lean`、`Surface/PredicateSimulation*` には、二つの組込みを合成側の署名・応答・範囲の閉性・模倣に含める変更がある。R50-L.06s〜u・v の資源状態の変更と合わせる際は、これらの行を両方の契約で検査する。[再設計のファイル割り当て](../r50-l.06/redesign.md#rust-の比較と証明の波及)

| 後続 | 検査・受け入れ | 見込み |
|---|---|---|
| 束 3・4・6 の取り込み直し | 束 3 の `deferred` を `.rows` の順に並べ、各束の旧核の受理待ちと組込みの未登録についての注釈を更新する。束の検査で上表の件数と理由を照合する | 取り込み直しの所要は不明。今回の束 3・4・6 の各正例はそれぞれ約 59・38・81 秒 |
| R50-L.07a・L.07b、R50.09 | 証明書の照会と応答を実入口につなぎ、受理待ちの本体を再検査する。証明書を渡した際の受理はこの単位の対照の後に確かめる | 接続後の再検査の所要は不明 |
| R50-L.06ap の群 C の受け入れ | R50.08c を取り込んだ新版の入口で、標準の全宣言と対象内の本体を照合する。二つの組込みはこの単位で調べた `.composed` の行として照合する。全比較でこの二行を含む組込みの照合件数を確認する | 再設計の受け入れ枠は 45〜75 分。取り込み待ちは不明 |

<details>
<summary>SigDiff.lean の照合の関数（抜粋）</summary>

```lean
def report (m : Material) (ix : Index) (tag key body : String) : Except String String := do
  let entries ← coreEntries m ix [(key, body)] [key]
  let (i, b, ops) ← readMaterial m (← selectInput m ix [key])
  let s : StdlibInput := { group := i.group, name := i.name, functions := entries, impls := [] }
  let (atomsR, [(bodyKey, d)]) ← canonicalStandardFunctions i b s ops | throw "expected one function"
  let all := atomsR ++ Benitoite.Release.Refinement.Surface.StandardSupport.atoms
  let verdict := match CompletionAgreement.checkFunction all bodyKey d with
    | .ok () => "AGREE" | .error e => s!"DIFF ({e})"
  let some std := (Benitoite.Release.Refinement.StandardModel.program []).defs bodyKey
    | throw s!"no core body {bodyKey}"
  -- 型パラメータ・効果の数・範囲の数・依存列を両側について印字する
  ...
```

`SigDiffAll.lean` は同じ関数を、R50-L.06g の「旧核の鍵と Rust の採取鍵」の表の 121 行に適用して件数を数える。`RunBundlesLocal.lean` は R50-L.06ad の `RunBundle1.lean` の形で 5 束に `check` をかける。束 3 の並び替えには `(b.rows.map (·.key)).filter b.deferred.contains` を使った。負例には `negative`・`withoutParents`・`swappedCore` を使い、束 4 の `List.map` 依存の欠落は `accept` に核の鍵を渡さずに検査した。

</details>
