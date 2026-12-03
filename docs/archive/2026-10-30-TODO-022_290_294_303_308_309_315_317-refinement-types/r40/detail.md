# R40 標準本体・道具の起動単位（下書き）

2026-11-18。段 R40（plan の段の表の「R40 標準本体・道具」）の詳細の下書きである。Claude Opus 5.5 が、基準 `922bfdd7b74d2c272055c44b7dbdd1f0f2c4b6d0`（R30 を閉じた取り込み）のソース・設計書・Lean・改造の記録を読んで書いた。実装・Lean のビルドはしていない。処理系のデバッグビルドを一時の場所に作り、方式の確認の試行に使った（[results.md](results.md)）。

大きさのため、関数ごとの再棚卸しを [inventory.md](inventory.md)、作業単位を [units.md](units.md)、完全署名を [signatures.md](signatures.md)、検査の割り当てを [checks.md](checks.md)、義務と申し送りの対応を [obligations.md](obligations.md) に分けた。`<repo>` は作業ディレクトリ、`<tmp>` は一時の作業場所、`src/` は `crates/benitoite/src/`、`std/` は `src/prelude/stdlib/`、`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` を指す。

本書の見込みは能動時間であり、実測ではない。

**再開1（2026-11-18）**: 一回目の独立レビュー [RV-R40-plan](../reviews/RV-R40-plan.md)（ChatGPT Pro、不可。重は所見1・2・3・7・8）の全所見と、先行の単位 R40.01・.02・.03・.06a の結果を処置した。処置の表は [RV-R40-plan-handling](../reviews/RV-R40-plan-handling.md) にある。基準は `752caf7dd`。主な変更: 契約の定義・証明と実入口の使用を分けた（第4節）。R40-L.01 を必須にし、NonEmptyList の宣言表の接続（R40-L.02a・.02b1・.02b2）を足した。Lean の単位の完了条件に四条件（参照先の切り替え、実際の署名の確認、応答の証明の接続、実入口の局所確認）を置いた。群 A に、Checked* の宣言形の試験と宣言の変更の分割（.01a・.01b）、Property の最小本体と完全署名（.05a）、derive の篩の読み出し元・在庫のスキーマ・有限基底（.06b〜.06d）、`List.at` の本体方式（.15a）を足した。R40.03 は済んだ（`Map.replaceValues` を非公開の `@builtin` 宣言で置いた）。分岐する判断に J-R40-12〜17 を足し、見込みを判断ごとの積み上げにした。

**再開2（2026-11-18）**: 二回目のレビュー [RV-R40-plan-2](../reviews/RV-R40-plan-2.md)（ChatGPT Pro、不可。重は所見1）を処置した（[RV-R40-plan-handling-2](../reviews/RV-R40-plan-handling-2.md)）。基準は `18c3237cf`。主な変更: 精密にする標準の関数の署名が既存の交換の書き出しの試験に現れて止まる件を、到達の表（第7.1節）で数え、J-R40-15 を作り直して交換の書き出しの篩型の対応（群 X、R40-L.11a・.11b）を R40 へ前倒しした。`String.fromCharacters` の変換の関係を J-R40-18 にした。R11 の「Lean は断る」の読みを誤りとして直し、R40-L.08 を確認と分類の手順にした。`builtin_precise_scheme` に解決済みの標準の束縛を渡す形にした。単位の分割の同期を全て突き合わせ、見込みを済み・残り・判断の三欄に分けた。

**再開3（2026-11-19）**: 三回目のレビュー [RV-R40-plan-3](../reviews/RV-R40-plan-3.md)（ChatGPT Pro、不可。重は所見1）を処置した（[RV-R40-plan-handling-3](../reviews/RV-R40-plan-handling-3.md)）。基準は `4dd1aebfb`。主な変更: 群 X の範囲を「R40 による標準の型・契約の変更によって既存の交換の入力の署名・局所の型・型引数・区間の材料に現れる篩」と定め直し、出力の位置を列挙した（第7.2節）。R40.35 を .35a〜.35c に分け、利用者の位置の篩型の Lean の局所確認 R40-L.11c を足した。R40-L.11b を復号から実入口の受理・拒否までの一続きにした。参照先を切り替える Lean の単位の触るファイルに、行ごとの場合を持つファイルを足した。R40.03 の取り込みの時期を統一した。第10節を [judgments.md](judgments.md)、群 L を [units-lean.md](units-lean.md) へ分けた。

**再開4（2026-11-19）**: 四回目のレビュー [RV-R40-plan-claude](../reviews/RV-R40-plan-claude.md)（文脈を持たない Claude、条件付き可。重は N1・N2）を処置した（[RV-R40-plan-handling-4](../reviews/RV-R40-plan-handling-4.md)）。N2 は、式の型・型引数・区間の材料の篩の変数（`Local`・`ArgSlot`）を Lean の閉じ方（`closeCallResult`・`dropBound`・`outerType`）に合わせて写す規則を新しい判断 J-R40-19 とし、R40-L.11c にその読みを足した。N1 は、標準の写しを作らず、試験の中で `Ty` を組み立てるか公開の表を書き換える形と利用者の入力で位置を網羅し、実際の標準の変更は各単位の作業木の名指しの交換試験で確かめる形を新しい判断 J-R40-20 とし、R40.35c を書き直した。群 X は [units-x.md](units-x.md) へ分けた。R40-L.11d（Checked* の型）を足し、R40.36 を全ての型の位置へ広げて R40.01b と一回で取り込む形にした（N5）。正の向きは Lean の `#guard` の字面とした（N6）。起動してよい単位を第7.3節にまとめた。

**再開5（2026-11-19）**: 処置の確認（RV-R40-plan-claude の末尾の節。条件付き可）の C1〜C4 を処置した（[RV-R40-plan-handling-4](../reviews/RV-R40-plan-handling-4.md) の「処置の確認への対応」）。J-R40-19 の写しの規則と推す理由を Lean の `eligible`・`retainableLayer`・`Slot.retainable`・`bindingRelationEnabled` と候補の後戻りの名前で書き直し（C2）、行18 を R40.02・.07・.01b に割り当て（C3）、第7.3節を依存の欄から台本で作り直した（C4）。

## 1. 入口の点検

### 1.1 起動条件の状態

plan の段の表の R40 の行の起動条件は「R30、L40、詳細追記」である。

| 起動条件 | 状態 | 根拠 |
|---|---|---|
| R30 | 済み。R30.01〜.36 を取り込み、段末のレビュー（Claude、条件付き可、P1 の違反なし）の処置の確認は可。2026-11-18 に設計者が受け入れ、R40 へ移ると指示した | plan「計画の変更と取りまとめへの確認点」2026-11-18 の先頭の項、[r30/results.md](../r30/results.md) |
| L40 | 済み。2026-11-04 に設計者が段末を受け入れた。R40 への申し送り（精密 tel の17行、欄の等号、mapFrom/filterFrom、`%Map.replaceValues`、`decodeThen`）は [l40/stage-results.md](../l40/stage-results.md)「後段への実署名と申し送り」と [l40/e/results.md](../l40/e/results.md) 再開6 | README「設計者の決定」2026-11-04 |
| L50〜L70 | 済み。L70 は 2026-11-09 に受け入れ。R40 への申し送りは [l70/stage-results.md](../l70/stage-results.md) の #15〜#17 と [l70/detail.md](../l70/detail.md) 第8.4節の R40 の行 | plan 2026-11-09 の項 |
| U02（公開名と字面） | 確定（2026-11-05・06）。安全な入口は S12（`List.at`・`Range.getFrom`、既存15本は名前を保ち結果に篩）、R9(a)・R9(b)・R11 は決定済み | [u02/decisions.md](../u02/decisions.md) |
| U05（版の番号） | inventory・意味ハッシュの新しい版の番号は未定。在庫の篩型の行の形（signatures.md 第3.4節）を固めた上で、R40.06b の起動前に決める（J-R40-8。R40.06b は R40.06c より前なので、R40.06c の後に決めると循環する。RV-R40-plan-2 の所見6） | decisions の U05 |
| 詳細の追記 | 本書（下書き、再開1）。一回目の独立レビュー [RV-R40-plan](../reviews/RV-R40-plan.md)（ChatGPT Pro、不可）を処置した（[RV-R40-plan-handling](../reviews/RV-R40-plan-handling.md)）。処置の確認は未実施 | — |
| 先に起動した単位 | R40.06a（止めた形。Lean も t12 を受理しない）、R40.01（読みの段で止めた。R40-L.01 が要る）、R40.02（止めた。Some の欄を射影する表層の綴りが無い）。R40.03 は別の作業木で実装中 | [r40.06a](r40.06a/results.md)・[r40.01](r40.01/results.md)・[r40.02](r40.02/results.md) の results.md |

### 1.2 処理系に既にあるもの

基準のソースを読み、試行で確かめた。「作り直す」は型や表現を置き換えるもの、「広げる」は既存の入口に構成子・欄・腕・行を足すもの、「そのまま使う」は R40 の後も同じ定義を使うものである。

| R40 の項目 | 既にあるもの（ファイルと型・関数） | 扱い |
|---|---|---|
| 篩型の表現と述語の写し | `src/types/refine.rs` の `Pred`・`Term`・`Measure`（7構成子）・`FieldRef`、`src/typeck/refine_lower.rs` の `lower_call`・`measure_name`・`predicate_call`・`float_classes_of` | **広げる**: 構成子の判定と data の欄を含む精密な署名は組込みの表で与える（第7節 A2、J-R40-14）。R11 の公開の射影（`Range.minimum(c)`、試行 t10 で今は E0469）は Lean も断るので、J-R40-13 の案 A のときだけ広げる |
| 閉じた評価と含意の判定 | `src/proof/closed.rs`、`src/proof/search/`（R20） | **そのまま使う** |
| `Refinement.check` | `std/Refinement.bnt`、`src/builtins/funcs/refinement.rs`（R30.23〜.25） | **そのまま使う**: Codec の後処理と Property の再検査の部品（試行 t3 で局所の値を参照する期待型で書けた） |
| R10 の欄の依存する record | R10a の record の欄の型の表現と構築の検査（試行 t2 で `high: Integer{h \| low <= h}` を比較の枝で構築できた） | **そのまま使う**: Checked* の宣言（A1） |
| 生成する構成子の判定（R9(a)） | 利用者の data の `Shape.isCircle` 等（試行 t5 で受理） | **そのまま使う**。標準の Option・Result の手書きの `isNone` 等は判定へ写らない（t4・t5） |
| Range の本体 | `std/Range.bnt`（13 関数、6 型、Show 3）。opaque record 3 種は欄の篩を持たない | **作り直す**: 型を篩付きにし、9 射影と `get` を精密にする。旧の失敗の意味は保つ |
| NonEmptyList | `std/NonEmptyList.bnt` の `@opaque public record NonEmptyList[T]`（first・rest） | **作り直す**: 篩付きの List の別名へ（D33）。保証の対応は第3.7節 |
| List の本体 | `std/List.bnt` の `map`・`filter`（`get` と添字 `i` で進む `mapFrom`・`filterFrom`） | **作り直す**: `head`・`tail` と `rest` で進む本体（L40 の本体の字面）。他の5本（fold 等）は**そのまま使う** |
| Map・Set の本体 | `std/Map.bnt`・`Set.bnt` の `map`・`filter`（`fromList(List.map(..))` の一行） | **作り直す**: bind の列と `replaceValues`（Map.map） |
| 組込みの表 | `src/builtins/table.rs`（`builtin_kind`、`%` の名前の分類、`builtin_scheme` は `%` の名前だけ）、`src/builtins/funcs/{list,map,set,string,float,float32,scope}.rs` の `builtin!`、各 `DECLS`（番号は表の中の位置で決まり、末尾にだけ足す） | **広げる**: 新しい組込み 14（Float 6・Float32 5・`String.charactersIn`・`Scope.pathMatches`・`hostMatches`）。非公開の `Map.replaceValues` は R40.03 で置いた（`%` の無い名前と非公開の `@builtin` 宣言。交換の名前 `%Map.replaceValues` との対応は R50）。`List.at` の本体が呼ぶ非公開の組込みも同じ方式（R40.15a） |
| Scope の解析と所属 | R30 の `types::scope::text::parse_pattern_text`、`snapshot_member` | **そのまま使う**: `pathMatches`・`hostMatches` の本体 |
| 届く範囲の検査 | `src/typeck/reachable.rs` の `StdlibBodies::{All, Reachable}`、`DESUGAR_ROOTS`（7名）、`collect`（式の参照・辞書・`try` の Show・上位の辞書） | **そのまま使う**。R40 が足す本体（`List.at` 等）と非公開の `replaceValues` は通常の参照で届く。届くことを試験で確かめる（R40.26） |
| 標準の本体の全件の検査 | `src/typeck/effects/tests.rs` の `all_standard_library_sources_are_checked_without_diagnostics`（全モジュールを import して `check_files`）、`src/pipeline.rs` の `tests::cli_entry_checks_reachable_standard_bodies_only`、`src/ir/desugar/tests.rs` の `all_stdlib_sources_and_module_definition_order_and_names`、`src/resolve/tests.rs` の `all_stdlib_sources_resolve` | **そのまま使う**: R40 の各単位の完了条件に名指しする（第9節） |
| Json.Codec | `std/Json/Codec.bnt`（公開21・非公開7） | **そのまま使う**。篩の欄の検査は derive が生成する後処理に置く |
| Property | `std/Test/Property.bnt`（公開21・非公開28）。生成不能の表し方は無く、`integer(low > high)` は `Result.Error(String)` | **広げる**: 区間・長さ・非空の生成と縮小、生成不能（J-R40-7） |
| derive の在庫 | `examples/derive_inventory/schema.rs` の `Ty::Refined(_) => Err(INVALID_SCHEMA)`（篩型の欄を断る）、版4 | **広げる**: 篩型を在庫に書く新しい版（J-R40-8） |
| derive の生成 | `tools/derive/derive.py`（`generate_json`・`generate_property`）、`property_gen.py`・`property_shrink.py`、版の定数3つ | **広げる**: JSON の後処理、Property の区間・長さ・非空、自動化できない関係の拒否 |

### 1.3 Lean の側で同じ形を作る相手

読んで確かめた（ビルドはしていない）。各単位の P1 の確かめ方（第4節）は、この表の「実入口が使う参照先」まで辿る。契約の定義・証明が Lean にあることと、実入口がその契約を使うことは別であり、後者は `Primitive.provider`・`Primitive.signature`・`Body` の本体の参照先で決まる（RV-R40-plan の所見1〜3）。

| 処理系に作るもの | 契約の定義・証明（ファイル） | 実入口が使う参照先 |
|---|---|---|
| 実入口 | `S/CheckAccept.lean:16` の `checkProgramAccepted`（`checkProgram` の後に `acceptProgram`） | `checkProgram` は `S/CheckTables.lean:21`。標準表は `Check.Input` の `B`（組込みの署名 `B.sig`）と宣言表 `D` |
| List.head・tail・append の精密な署名 | `L/StandardHeadTailContracts.lean` の `headSignature`・`tailSignature`・`appendSignature` | `L/StandardModelSignatures.lean` の p260・p267・p255 は `source0 = StandardHeadTail.builtins`（1003行） |
| Map・Set の toList・fromList、`%Map.replaceValues` | `L/StandardCollectionPrecision.lean` の `signature`、`L/StandardMapReplaceValues.lean` の `signature`・`delta` | p271・p277・p288・p292・p076 は `source1 = precisionProvider` |
| 長さ・大きさの関係の21関数（今は通常） | `StandardCollections.reverse_reply`・`concatenate_reply`、`StandardMapSet.set_union_reply_bounds` 等（応答の補題だけ） | p256・p261〜p263・p265 は `source9`（`StandardListResponse.table`）、p273〜p276・p278・p284・p290・p291・p293 は `source22`（`collectionProvider`）、p295・p298・p125・p129・p135 は `source7`（`StandardBytesResponse.table`）。どれも通常の署名 |
| 合成表の本体 | `L/StandardModelDeclarations.lean` の `Body`（b001〜b130） | 精密側の印（`StandardModelDeclarations.lean` の277行からの表）が `true` なのは b092〜b111（Range の9射影・List の map・filter と From の二本・NonEmptyList.map・Pair の射影・Map と Set の map・filter）。安全な入口の `Internal.*`（b086〜b091）は印が `false` の別の名前の本体である。b129・b130 は通常側（`%List.mapFrom.ordinary`・`%List.filterFrom.ordinary`）、b001〜b033 も通常側 |
| 衝突18名 | `L/FunctionNameMap.lean` の `collisionNames`・`rename`、`PublicNames.collision_refined` | 公開名から `rename true` の本体（精密側）へ写るのは `safeEntries` の `composed` を持つ行だけ |
| 安全な入口19行 | `L/StandardSafeContracts.lean` の `InternalContracts.all`、`L/PublicNames.lean` の `safeEntries`・`unified_same_tel` | `unified_same_tel` は二つの契約の依存列の等号だけを示す。`NonEmptyList.tail` は `composed = none` で、宣言表の `.b032` は通常側の旧 getter（所見1） |
| 篩付きの Checked* | `checkedIntegerType`・`checkedLengthType`・`checkedIndexType`（射影の引数の型）、`StandardSafeFieldGap` | 公開の `Range.checkInteger`・`checkLength`・`checkIndex` は b016・b020・b025 で、結果は篩の無い data（`StandardOrdinaryCoreBodies` の `Record.fields`。r40.01/results.md） |
| 安全な入口の本体 | `L/StandardSafeBodies.lean:116` の `safeGetBody`・`sameLengthBody`（`%List.getFront` を直接呼ぶ） | p377 は `source25 = StandardSafe.builtins`、署名は `StandardSafe.frontSig`（`(xs: List[T], index: Integer) -> T`、篩なし、範囲外は `.err`） |
| 篩の中の関数の写し | `S/Predicates.lean` の `predicateOfCall`（Float の分類・リテラルの端の `charactersIn`・生成した判定）、`fieldTermOf`（構成子と欄の名前から `Term.field`） | Lean の入力の篩の注釈は名前解決の後の `Ty.refined` で、欄の項は `S/CheckFormation.lean:34` の `declaredTerm` の `.field` → `fieldCheck` で検査され、`Program.lookupFun` を通らない。`Range.minimum(c)` の受理は、処理系がその名前をどの `FieldRef` と観測の項へ写すかで決まる（RV-R40-plan-2 の所見2。前回の「Lean は断る」は誤り） |
| 判定の関数の結果の篩 | `S/PredicateRows.lean` の `Entry.result`、`L/BooleanResult.lean` の `accepts`・`typed` | p378〜p391 は `predicateProvider (…)` |
| match の腕の事実 | `S/CheckInfer.lean:547` の `.matchE`、`S/CheckPatternFacts.lean:101`、`L/PathFacts.lean` | 照合の対象は新しい変数で、外側の変数との等号は作らない（所見4、r40.06a/results.md） |
| リストのリテラル | `S/CheckInfer.lean:499` の `.list` の `E_ListRefined` | 篩付きの List の期待型で、要素の束縛の上で述語を `listValue` で開いた論理の証明を要求する |
| decode の後処理 | `L/StandardDecodeBodies.lean` の `checksBody`・`postprocessBody`・`constraintError`、`StandardDecodeConnection.decodeThen_normal`・`decodeThen_firstReturn` | 合成表に行は無い。通常の言語の本体として `checkProgram` が読む |

Codec と Property の本体、derive の生成物は合成表に行を持たない（`grep -rln 'Json.Codec' L/` は0件）。乱数の `IO.Random.nextInteger` の署名の行も合成表に無い（`StandardModelSignatures.lean` に Random の語は0件）。plan の「形式化の内外」の表のとおり、生成の道具は外側で、標準本体と生成コードは通常の型付け/脱糖を通る。

## 2. 再棚卸し

### 2.1 標準の本体

関数ごとの表は [inventory.md](inventory.md) 第2節にある。件数は次のとおりである（同第1節の台本）。

| 区分 | 件数 |
|---|---:|
| 九モジュールの公開の関数 | 153（組込み 78、本体 75） |
| 非公開の関数 | 42 |
| 型（data・record） | 16 |
| 実装（implement） | 5 |
| R40 で足す関数 | 17（公開の組込み 14、新しい本体 2〔`List.at`・`Range.getFrom`〕、非公開の組込み 1〔`Map.replaceValues`〕）。ほかに型の別名 1〔`NonEmptyList`〕 |

R40 の扱いの集計（公開・非公開の関数 195 と型 16 の計 211 項目）:

| 扱い | 件数 | 内訳 |
|---|---:|---|
| 精密（署名だけを Lean の精密な行へ） | 17 | List.head・tail・append、Map.toList・fromList、Set.toList・fromList、Range の9射影、Range.get |
| 本体と精密 | 13 | List.map・filter・mapFrom・filterFrom、Map.map・filter、Set.map・filter、NonEmptyList の5関数（別名へ移すので本体も書き換える） |
| 結果の型を篩付きへ | 3 | Range.checkInteger・checkLength・checkIndex（A1） |
| 作り直す（型） | 4 | CheckedInteger・CheckedLength・CheckedIndex（篩付き）、NonEmptyList（別名へ） |
| 未確定（A6 の結果で精密にするか決める） | 2 | Property.integer・list |
| そのまま使う | 172 | 上の39項目を除く全て。うち21は J-R40-2 の対象 |
| うち J-R40-2 の対象（Lean の合成表に精密な行が無い長さ・大きさの関係） | 21 | List.length・isEmpty・prepend・concatenate・reverse、Bytes.fromList・toList・length、String.byteLength・characterCount、Map.size・set・remove・keys・values、Set.size・add・remove・union・intersection・difference。案 A なら群 F で精密にする |

計は 17＋13＋3＋4＋2＋172＝211 である。

### 2.2 道具の読者

[inventory.md](inventory.md) 第4節の36ファイルである。生成物（在庫・意味ハッシュ・manifest・receipt・生成記録・生成した `.bnt` の管理領域）を読むのは、在庫の読み手（Rust の example と統合試験 `declarations`）、`tools/derive/` の5本の Python と自己検査、例の4ファイル、交換の書き出しの試験 `desugar_export`（`tools/derive/examples/People.bnt` を入力にする）、型検査の試験 `typeck::tests::trust_boundary` である。設計書と利用者向けの文書は説明として読む。

版の定数は `derive.py` の `GENERATOR_VERSION = '3.1.0-syntax-batch5'`・`INVENTORY_VERSION = 4`・`HASH_VERSION = 4`、記録・manifest・receipt の封筒の版3、Property の `libraryVersion` は `"2.0.0"`（`std/Test/Property.bnt` の `trials` の本体の字面）、Property の型板の改訂3、Show・Order の型板の改訂2 である（`tools/derive/README.md`「Generation rules 3.1 transition」）。

### 2.3 Codec の decode の順

今のソースと README の「JSON conversion contracts」を読んだ。

1. 生成した decode は `Codec.decodeObject(value)` で object を取り出す。
2. 欄を宣言順に `decodeField(members, key, decode, decodeMissing)` で読む。最初の失敗を返し、経路に `PathPart.Field(key)` を前から足す（`Codec.prepend`）。
3. 全欄が成功した後に `rejectExtra(members, keys)` で、鍵の順の最初の余分な鍵を断る。
4. record を構築して `Ok` を返す。

R40 で足すのは、4 の構築の前に置く後処理である（L40 の `StandardDecode.decodeThen`）。L40 の代表（`L/StandardDecodeBodies.lean` の `checksBody`）は、通常の decode の `Result` を受け、`Error` はそのまま返し、`Ok(raw)` の欄を宣言順（lo → hi）に検査し、最後に record 全体の条件を検査し、失敗の位置ごとに `ConversionError` を返す。代表の四欄は path が `[Field("lo")]`・`[Field("hi")]`・`[]`、expected が `"nonnegative Integer"`・`"lo <= hi"`、found が `"constraint violation"`、reason が `"record constraint failed"` である。この文言は代表の値であり、生成器の文言は J-R40-6 で決める。

欄の decode と record 全体の decode の関係: 通常の decode は欄の篩の無い型で値を読む（Raw）。後処理は各欄を `Refinement.check` で篩付きの型へ移し（試行 t3）、全ての欄の成功の後に record を構築する。record が R10 の欄の依存を持つときは、前の欄の検査済みの値を参照する期待型で後の欄を検査する（t3 の `Integer{h \| a <= h}` の形）。record 全体の篩は、篩付きの別名（U02 S5）を target にし、構築した基の record を `Refinement.check` で別名の型へ移す。

群 A で固める代表（R40.04、RV-R40-plan の所見9）は次の三条件を持つ。

| 条件 | 置き場所 | 失敗の経路 |
|---|---|---|
| 欄の条件 `low >= 0` | 基の record `Span` の欄 `low: Integer{l \| 0 <= l}` | `[Field("low")]` |
| 欄の依存 `high >= low` | 同じ record の欄 `high: Integer{h \| low <= h}`（R10） | `[Field("high")]` |
| 全体の条件 `high - low <= 10` | 篩付きの別名の target `type Window = Span{s \| Span.high(s) - Span.low(s) <= 10}` | `[]`（root） |

`low = 0, high = 11` は欄を通り全体だけで失敗する対照である。在庫では、全体の述語は別名の行に置き、基の record の行には欄の篩だけを置く（R40.06b・.06c）。今の在庫は `Item::Record` だけを target にする（`examples/derive_inventory/mod.rs:343` 以降）ので、別名の target の収集は R40.06b で足す。

### 2.4 Property の生成と縮小

| 観点 | 今の本体（`std/Test/Property.bnt`） | R40 の要求（O119・D35・DET-L26） |
|---|---|---|
| 生成 | `Gen[T]` は `run(generator, size) -> Pair[T, Random.Generator]` の純粋な関数。`integer(low, high)` は `low > high` を `Result.Error(String)`、`low = high` を `constant` | 単純区間・長さ・非空の篩を満たす値を、捨てる繰り返し（rejection sampling）なしに作る。任意の関係の良い生成器の合成は約束しない |
| 篩付きの値を作る根拠 | `Random.nextInteger(generator, low, high)` は上端を含まない篩の無い `Pair[Integer, Generator]` を返す（`std/IO/Random.bnt:21`）。Lean の合成表に乱数の行は無い | 乱数の結果を精密にせず、比較の枝の事実で端点の中へ収める構成で篩を示す（R40.05a）。`Gen` の共変は、篩付きの生成器を通常の生成器として渡せる根拠であり、篩付きの値を作る根拠ではない |
| 長さの生成 | `list(element)` は長さ 0〜size | 長さの下限・上限を満たす List を、精密な `List.append`（R40.07）で数えながら作る |
| 生成不能 | 表し方が無い。`check` は `trials`（1〜10000）回の試行を必ず行う | 空の区間・満たせない長さを 0 件の成功にせず、構築時の `Result.Error` にする（J-R40-7 案 B） |
| 試行の上限 | `Config.trials` 1〜10000、`size` 0〜10000、`maxShrinks` 0〜100000、`maxShrinkWork` 0〜1000000。範囲外は `CheckFailure.InvalidConfig` | 保つ |
| 縮小 | `Shrinker[T]` の `candidates: function(value: T) -> ShrinkStep[T]`（T が引数と結果の両方にある）。`advance` は呼ぶ前に `shrinkWork` を一つ数え、`tryCandidates` は Yield ごとに `shrinks` と `shrinkWork` を数える | 通常の縮小器から篩付きの縮小器へ移すアダプタ（候補を `Refinement.check` で調べ、通った値だけを Yield、落ちた候補を Skip）を置く（R40.05a）。Skip も `shrinkWork` を数えるので、捨てる繰り返しは `maxShrinkWork` で止まる |
| 関係のある record | derive は「Field relationships are not inferred」（README）。手書きの関数を求める | 自動化できない関係は derive が断り、手書きの生成器を求める（D35）。手書きの経路でも、全体の条件を通った候補だけが結果になる例を R40.23 で確かめる（O119） |
| 再帰と有限基底 | `tools/derive/type_graph.py:116` の `cost` は Option・List・Map を 0 とし、空の容器を有限基底に使う | 長さの下限を最小の費用へ反映する（R40.06d、J-R40-16） |

## 3. 範囲の確定

### 3.1 R40 が受け持つもの

L40・L70 の定義と定理に一つずつ対応させる。単位は [units.md](units.md) の ID である。「Lean を先に」の列は、実入口がその契約を使うために Lean の作業が要るかを示す（第4節）。

| R40 の受け持ち | Lean の定義・定理 | Lean を先に | 単位 |
|---|---|---|---|
| Checked* の篩付きの型と Range の検査の結果 | `InternalContracts.checkedIntegerType` 等、b016・b020・b025 | 要る（R40-L.00・.03a・.01a1・.01a2・.01b・.01c） | R40.01a・.01b・.12 |
| 標準の組込みの精密な署名の与え方 | `headSignature`・`tailSignature`（`.constructorIs result "Option.None"`、`someField`） | 要らない（Lean の署名は既に実入口が使う） | R40.02（J-R40-14） |
| 非公開の組込み `Map.replaceValues` | `StandardMapReplaceValues.signature`・`delta`・`delta_aligned`・`response` | 要らない（p076 は `source1`） | R40.03 |
| Codec の後処理の形 | `StandardDecode.checksBody`・`postprocessBody`・`decodeThen_normal`・`decodeThen_firstReturn` | 要らない（通常の本体） | R40.04・.21 |
| Property の篩付きの生成器と縮小器、生成不能 | Lean の外（plan「形式化の内外」）。O119 | 要らない | R40.05a・.05b・.22・.23 |
| derive の篩の読み出し・在庫のスキーマ・有限基底 | Lean の外（07-04 の derive の行は対象外） | 要らない | R40.06b〜.06d・.20・.24 |
| 精密 tel の17行のうち Lean の実入口が既に使う行 | head・tail・append（`source0`）、Map・Set の toList・fromList（`source1`）、精密側の本体 b101〜b111 | 要らない | R40.07〜.10 |
| 欄の等号の検査 | `FieldFacts`・`fieldFacts n obs links`・`LinksValid`・`FactsWF`・`HasTypeArmsQ.plain/guarded` | 要らない | R40.11 |
| NonEmptyList の別名と `tail` | `nonemptyType`、`safeTail`、`safeEntries` の `NonEmptyList.tail`（`composed = none`）、b032 | 要る（R40-L.02a・.02b1・.02b2） | R40.14 |
| 新しい安全な入口 `List.at`・`Range.getFrom` | `Internal.safeGet`・`Internal.sameLengthGet`、`safeGetBody`・`sameLengthBody`、`StandardSafe.frontSig` | 要らない（本体の方式は R40.15a） | R40.15a・.15 |
| 衝突18名と合成済みの名前の一覧 | `FunctionNames.collisionNames`・`rename`、`StandardModelCompletion` | 要らない（照合だけ） | R40.16 |
| R11 の公開の射影（`Range.minimum(c)` を篩に） | 写しの `FieldRef` と観測の項は未確定。Lean の検査の経路は `declaredTerm`→`fieldCheck` | 確認が要る（J-R40-13 の案 A のとき R40-L.08a・.08b、要るなら .08c） | R40.13（条件付き） |
| 新しい判定の関数 | `PublicNames.floatPredicate`・`charactersInPredicate`・`memberPredicate`、`predicateProvider`、`S/PredicateRows.lean`、p378〜p391 | 要らない | R40.17〜.19 |
| 届く範囲の計算 | Lean の外（処理系の段の選び方） | — | R40.26 |
| 交換の書き出しの篩型（R40 の標準の変更が既存の交換の入力の署名・式の型・型引数・組込みの表・区間の材料に及ぼすもの） | Lean の交換の層は篩型を読む（`Exchange/Syntax.lean` の `decodeTy`、`RefinedJson.lean`） | 局所確認が要る（R40-L.11a〜.11d） | R40.34・.35a〜.35c・.36（J-R40-15 の案 A） |
| `String.fromCharacters` の変換の関係（J-R40-18 の案 A のとき） | p309 は今 `source5` の通常の署名 | 要る（R40-L.12a・.12b） | R40.37 |
| 長さ・大きさの関係の21関数（J-R40-2 の案 A のとき） | `StandardCollections.reverse_reply`・`concatenate_reply`、`StandardMapSet` の応答 | 要る（R40-L.03b1〜.06x2） | R40.30〜.33 |
| リストのリテラル（J-R40-5 の案 A のとき） | `E_ListRefined` | 局所確認が要る（R40-L.07） | R40.15 |
| 照合の対象と外側の変数を結ぶ事実（J-R40-12 の案 A のとき） | `.matchE` の規則の変更 | 要る（R40-L.09） | 未割り当て（案 A を採ったとき単位を足す） |

### 3.2 前後の段との境界

| 項目 | 受け持つ段 | R40 での扱い |
|---|---|---|
| `Refinement.check` の宣言・型付け・δ | R30（済み） | 使う |
| `Scope.pathMatches`・`hostMatches` が使う解析と所属 | R30（済み。`parse_pattern_text`・`snapshot_member`） | 宣言・δ・篩の結果の型を R40 で足す（r30/detail.md 第3.2節） |
| 算術・比較の精密な行（`%Integer.add.refined` 等、p393〜p458） | R10b・R20（J-R10b-1b） | 触らない |
| 交換の書き出し（`desugar_export`・`coverage_export`）と Rust/Lean の全比較 | R50（F-LOCAL・F-CONN）。ただし R40 の標準の変更が既存の交換の入力に及ぼす篩の書き出しは R40 へ前倒しする（J-R40-15 の案 A、群 X） | R40 は `Surface::ty` が全ての型の位置（利用者と標準の header、式の型、型引数、組込みの表、区間の材料）で篩型を出す形と、Lean の入口の局所確認（R40-L.11a〜.11d）まで。R50 に残すのは、record の欄の篩の取り出しと data の宣言の record 全体の篩、`RefineCheck`、依存する関数の型、外部の宣言、全 corpus の書き出しと全比較 |
| 合成表の `CheckError.expected` の比べ方（L70 申し送り #17） | R40・R60 | 比べ方の決定を J-R40-9 に置く。表示器の実装は R60 |
| 診断の符号と文言（derive の拒否、篩の検査の失敗の表示） | R60（CLI の診断）、R40（derive の道具の拒否の名前） | derive の拒否の名前（`derive.*`）は道具の中で R40。処理系の診断の符号を足すなら J-R40-10 |
| 文書（設計書の反映） | R40（実装した内容だけ）、D10（参考文書・Skill・訳） | 設計書だけ R40.28 で反映する |
| CLI の設定と入口 | R70 | 触らない |
| `StandardModel.Completion` の合成済みの名前の一覧と実登録の対応 | R40（名前の一覧の照合）、R50（実登録との全比較） | R40.16 で処理系の登録名と一覧を突き合わせる |
| Float の模型と Rust の f64 の NaN の差、Decimal の割り算の分岐 | R50 | 触らない |

### 3.3 Lean より狭い・広い点

| 点 | 処理系 | Lean | R40 での扱い |
|---|---|---|---|
| リストのリテラルの長さの事実（`[1, 2]` を `List[Integer]{v \| List.length(v) = 2}` へ） | 断る（試行 t7） | `E_ListRefined`（`S/CheckInfer.lean:499`）が要素の束縛の上で述語を `listValue` で開いた論理の証明を求める。受理すると見込むが、実入口での確認は未実施 | J-R40-5。案 A なら R40-L.07 の局所確認の後に処理系を広げる |
| 関数の結果と measure の等号（`List.length(xs)` の結果が `List.length(xs)` に等しい） | 無い（試行 t9） | p262 は `source9` の通常の署名 | 狭い同士。J-R40-2 |
| `Option.isNone` 等を利用者が篩に書く | 断る（E0469、t4） | 表層に写しが無い（`grep -rn '"Option.isNone"' S/` は0件。r40.02/results.md） | 同じ。標準の組込みの精密な署名は処理系の表で与え（J-R40-14）、利用者には断ったままにする |
| `Range.minimum(c)` を利用者が篩に書く（R11） | 断る（E0469、t10） | 名前から `Term.field` への写しが決まれば、注釈は `declaredTerm`→`fieldCheck` で検査される。今の入口での受理は未確認（RV-R40-plan-2 の所見2） | J-R40-13。案 A なら R40-L.08a・.08b で確かめ、要るときだけ .08c の後に処理系を広げる |
| `match xs with case [h, ..rest] -> need(xs)` で外側の `xs` の非空を使う | 断る（E0474、t11・t12） | 断る。照合の対象は新しい変数で、外側の `xs` との等号を作らない（r40.06a/results.md、RV-R40-plan の所見4） | 同じ（P1 に合う）。広げるかは J-R40-12 |

### 3.4 段の終わりの入口の状態

| 入口 | R40 の終わりの状態 |
|---|---|
| `List.head`・`tail`・`append`、`Map`・`Set` の `toList`・`fromList` | 精密な署名（処理系の組込みの表で与える。J-R40-14）。正常な結果の篩を呼び出し側が事実として使える |
| `List.map`・`filter`、`Map.map`・`filter`、`Set.map`・`filter`、`NonEmptyList.map` | 精密な署名と L40 の本体。callback の順・回数・効果・失敗は旧と同じ |
| Range の検査と射影・`get` | Lean の検査関数の結果が篩付きになった後（R40-L.01c）、篩付きの Checked* を返し、射影は欄との等号を返す。旧の失敗の値は同じ |
| `NonEmptyList` | 篩付きの List の別名（R40-L.02b2 の後）。`fromList` は `Result[NonEmptyList[T], EmptyListError]` のまま。非空は `fromList`・精密な `append`・引数の篩から得る（外側の変数の非空は J-R40-12） |
| `List.at`・`Range.getFrom` | 新しい公開の関数（本体は `%List.getFront` を呼ぶ。R40.15a） |
| Float の分類・`charactersIn`・`pathMatches`・`hostMatches` | 宣言・δ・結果の一致の篩を持つ関数。篩の中ではリテラルの引数のときだけ述語へ写る |
| `Map.replaceValues` | 非公開の組込み。利用者は名前で呼べない |
| 篩の中の `Range.*` の射影 | J-R40-13 の案 A なら欄へ写る（R40-L.08a・.08b〔要るなら .08c〕の後）。案 B なら今と同じく断る |
| 長さ・大きさの21関数 | J-R40-2 の案 A なら精密な署名（R40-L.03b〜.06 の後）。案 B なら通常のまま（`List.length` だけは A1b により精密） |
| derive | 篩型の欄と篩付きの別名の target を在庫に書き、JSON は後処理を生成し、Property は単純区間・長さ・非空を生成・縮小し、関係と有限基底の無い再帰の容器は断る |
| 交換の書き出し | 版は変えない。`Surface::ty` が全ての型の位置で篩型を Lean の交換の層が読む形で書き出す（群 X。J-R40-15 の案 A）。R40 の標準の変更が及ぶ既存の通常の交換試験（`batch3::export_batch4_checked_lists` ほか、第7.2節）は、篩を保った出力で通る。record の欄の篩の取り出し・`RefineCheck`・依存する関数の型は今と同じく版の外（R50） |
| 届く範囲の計算 | R40 の新しい本体と組込みを落とさない |

### 3.5 義務と申し送りの対応

[obligations.md](obligations.md) にある。plan の義務の対応表で受け持ちに R40 を含む行は 22 行、L40・L70・R10a・R10b・R20・R30 の申し送りで R40 を名指しするものは 17 項目である。

### 3.6 申し送りの処分の要約

| 出どころ | 項目 | 処分 |
|---|---|---|
| L40 申し送り（R40 の4行） | 精密 tel の17行・十一 core 定義・八純粋署名・`%Map.replaceValues` | R40.03（済み）・.07〜.10・.14。NonEmptyList.tail の宣言表への接続は R40-L.02a |
| 同 | 欄の等号の検査（FieldLink 等） | R40.11 |
| 同 | head/tail による mapFrom/filterFrom の実行検査と性能・確保回数の測定 | R40.08・.10（実行検査）、性能 short（取りまとめ） |
| 同 | `decodeThen` の生成器の後処理 | R40.04・.21 |
| L70 #15 | 衝突18名を精密側へ | R40.16 |
| L70 #16 | `Example.pathBases` の改名 | J-R40-9 |
| L70 #17 | `CheckError.expected` の比べ方 | J-R40-9 |
| L70 第8.4節 | 第2.9節の新しい関数の δ の行、`Completion` の合成済みの名前の一覧 | R40.16〜.19 |
| R10a 境界の表 | 標準本体の篩、Float の分類・`charactersIn`・`pathMatches`・`hostMatches`・安全な入口・衝突18名 | R40.07〜.19 |
| R10b 第2節 | 標準本体と標準の署名の篩、結果型の篩で準備の段に断った23入力（L70 #8） | R40 の標準の署名の変更と、標準の宣言・組込みの型の篩型の書き出し（群 X）で準備の段の失敗が減る。0件の確認は R50 の F-CONN（R40.29 で書き出しの件数だけを記録） |
| R10b N-9 | 型引数を持つ単一対象の組込み | R40 で新しい形を足さない（`Map.replaceValues` は範囲を持たない） |
| R20 第4節 | 標準本体の篩、衝突18名 | R40.07〜.16 |
| R30 第3.2節 | `pathMatches`・`hostMatches` の宣言と δ | R40.19 |
| R30.28 の DET-R12 | PathBases を Codec・decoder から偽造できない | R40.06c（在庫）と R40.20（道具）で derive が PathBases の欄を断ることを試験に足す |

### 3.7 保証の対応表（置き換える判断）

AGENTS.md の求めにより、置き換える前に旧の保証ごとの新しい対応を表にする。「型で保証」は篩・署名で静的に示す部分、「実行の試験」は型に現れない保証を実行で確かめる部分である（RV-R40-plan の所見12）。

**NonEmptyList の名目の record から篩付きの List の別名へ**（D33）

| 旧の保証（設計書 03-06「NonEmptyList」） | 新しい対応 | 型で保証 / 実行の試験 | 欠け |
|---|---|---|---|
| 外部の構築・更新・表現パターン・自動アクセサを E0340 で拒否 | 非空を証明した List なら誰でも NonEmptyList として渡せる | 型（非空の篩） | 名目の境界は無くなる（D33 の互換変更。J-R40-4） |
| `fromList` が空なら `EmptyListError.EmptyList`、定数の空 List も `Result.Error` | 同じ本体の意味 | 実行の試験（R40.14） | なし |
| `head` が Option で包まず T を返す | 非空の List を受け T を返す（`safeHead`） | 型 | なし |
| `tail` は空でもよい List | `List[T]{r \| L(r) = L(value) - 1}` | 型（R40-L.02a の宣言表の接続の後） | なし（強くなる） |
| `map` が先頭から一度ずつ、効果 E、失敗を包まない、成功は非空 | `List.map` を呼ぶ一行 | 型（非空）、実行の試験（順・回数。R40.08） | なし |
| 等値は first・rest を構造で比べる | List の構造の等値 | 実行の試験（golden `test/opaque-wrapper-equality`） | 真偽は同じ。Assert の失敗の表示が変わる |
| 鍵の順は first・rest の辞書式 | List の辞書式の順 | 実行の試験（golden `test/opaque-wrapper-key`） | 同じ順 |
| Trait.Show を実装しない | List の Show が使える | — | 表示できる形が増える |
| 要素内の Reference の共有 | 同じ（List の値） | 実行の試験（R40.14） | なし |
| 型引数は不変（`@opaque`。`src/typeck/tests/variance.rs` の `inferred_variances_verify`） | List の別名なので型引数は共変 | 型（R40.14 の (h) で共変を確かめる行） | 書ける形が広がる（J-R40-4 の BREAKING_CHANGES に含める。RV-R40-plan-claude の N3） |
| 構成子 `NonEmptyList.NonEmptyList` と欄 `first`・`rest` の名前がある（`tests/declarations.rs` の `checked_lists_hide_representation_and_bind_indices_to_their_list` が E0340 を確かめる） | 構成子と欄の名前は無い | 実行の試験（R40.14 の (g) で、名前が無いことの診断を確かめる行へ置き換える） | 名前の消失（J-R40-4） |

**Checked* の篩の無い opaque record から篩付きの record へ**

| 旧の保証（設計書 03-06「Range」、`std/Range.bnt` の文書） | 新しい対応 | 型で保証 / 実行の試験 | 欠け |
|---|---|---|---|
| `checkInteger` は逆転を `InvalidBounds`、範囲外を `OutOfRange`、それ以外を三入力のまま保持（DET-L21） | 同じ本体の意味。成功値の型は篩付き（R40-L.01 の後） | 型（篩）、実行の試験（失敗の値と Show。既存の Range の試験と文書の例） | なし |
| 各射影は対応する入力を返す | 精密な射影が欄との等号を返す | 型（R40.12） | なし |
| `CheckedLength` は端点・実長・元の List を保持し、元の List の要素・順序を変えない | 欄の依存で `length = L(values)` と端点を型に持つ。要素・順序は型に現れない | 型（長さ）、実行の試験（`lengthValues` が元の List と構造の等値で同じ。R40.12） | なし |
| `CheckedIndex` は元の List・添字・成功した要素を保持し、`element` は `values` の `index` 番目 | 型は `0 <= index < L(values)` だけを持つ。`element = values[index]` は Lean の型にも無い | 実行の試験（`Range.get` が `List.get(values, index)` の `Some` と同じ。R40.12） | 型では保証しない（Lean と同じ） |
| 要素内の Reference の共有 | 同じ | 実行の試験（R40.12） | なし |
| 等値は保存した欄全体を構造で比べ、鍵の順は欄の宣言順の辞書式 | 欄の名前・順・opaque を保つので同じ | 実行の試験（既存の Range の等値・鍵の試験を名指し。R40.12） | なし |

**`List.map`・`filter` の添字の本体から head/tail の本体へ**

| 旧の保証 | 新しい対応 | 型で保証 / 実行の試験 | 欠け |
|---|---|---|---|
| callback を先頭から順に一度ずつ | head の Some ごとに一度、tail は callback の正常な返りの後に読む | 実行の試験（R40.08） | なし |
| 失敗・効果は E を通り、失敗後は進まない | bind の後に tail・append・再帰をしない | 型（効果）、実行の試験 | なし |
| 長さの関係なし | map は等号、filter は ≤ | 型 | なし（強くなる） |
| 計算量（`get` の O(i) を毎回呼ぶ） | `tail` は部分列の生成を含む | 性能 short と確保の回数 | 性能。退行は設計者へ報告する |

**Map.map・filter、Set.map・filter の一行の本体から bind の列の本体へ**

| 対象 | 旧の保証 | 新しい対応 | 型で保証 / 実行の試験 | 欠け |
|---|---|---|---|---|
| Map.map | 鍵は同じ、値は f の結果、鍵の順に callback を一度ずつ | 元の鍵の表現と順を保ち、値だけを位置で入れ替える（`delta_aligned`） | 型（大きさの等号）、実行の試験（R40.10） | なし |
| Map.filter | p が真の鍵と値を残す、結果は鍵の順、callback を鍵の順に一度ずつ、失敗後に進まない | `toList` → `List.filter` → `fromList` の bind の列 | 型（大きさ ≤）、実行の試験（残す鍵と値・順・回数・失敗後。R40.10） | なし |
| Set.map | f の結果を集め、等しい結果を一つに縮約、要素の順に callback を一度ずつ | `toList` → `List.map` → `fromList` | 型（大きさ ≤）、実行の試験（縮約・順・回数・失敗後。R40.10） | なし |
| Set.filter | p が真の要素を残す、要素の順に一度ずつ | `toList` → `List.filter` → `fromList` | 型（大きさ ≤）、実行の試験（R40.10） | なし |

## 4. P1 の確かめ方

原則 P1: どの単位の後も、処理系の受理は Lean の実入口 `S/CheckAccept.checkProgramAccepted` の受理の範囲に収まる。R30 の群 B・C で、核の型付けだけを読んで「Lean も受理する」と誤った。R40 の一回目のレビューでは、契約の定義・証明が Lean にあることを、実入口がその契約を使うことと取り違えた（RV-R40-plan の所見1〜3）。R40 では、各項目を次の二つの欄で分けて確かめる。

- **契約の定義・証明**: 依存列・本体・応答の補題が Lean にあるか。
- **実入口が使うか**: `Primitive.provider`・`Primitive.signature`（組込み）か `Body` の本体の参照先（定義）が、その契約を指すか。指さないなら、Lean の単位で参照先を切り替え、`checkProgramAccepted` の局所確認を置く。

| R40 で足す・変えるもの | 契約の定義・証明 | 実入口が使うか（参照先） | 処置 |
|---|---|---|---|
| List.head・tail・append の精密な署名 | `headSignature`・`tailSignature`・`appendSignature` | 使う（p260・p267・p255 は `source0`） | Rust だけ（R40.07） |
| Map・Set の toList・fromList | `StandardCollectionPrecision.signature` | 使う（`source1`） | Rust だけ（R40.09） |
| `Map.replaceValues` | `StandardMapReplaceValues.signature` | 使う（p076 は `source1`） | Rust だけ（R40.03）。交換の名前の差は R50 |
| 精密な本体（List・Map・Set の map・filter と From、NonEmptyList.map） | 精密側の本体 b101〜b111 | 使う（衝突18名の公開名は `rename true` の本体へ。J70-3） | Rust だけ（R40.08・.10・.14） |
| Range の9射影と `Range.get` の精密な署名 | 精密側の本体 b092〜b100、`Internal.CheckedIndex.get` | 使う。ただし引数の型 `checkedIntegerType` 等を満たす値を公開の検査関数が返さない（次行） | R40-L.01 の後（R40.12） |
| Checked* の篩付きの型と Range の検査の結果 | `checkedIntegerType` 等（射影の引数の型だけ） | 使わない。b016・b020・b025 の結果は篩の無い data | **Lean を先に**（R40-L.00・.03a・.01a1・.01a2・.01b・.01c）。R40.01b（宣言の変更）は R40-L.01c の後 |
| NonEmptyList の別名と5関数 | `nonemptyType`、`safeHead`・`safeTail`・`nonemptyFromList` 等、`Internal.NonEmptyList.*`、`%NonEmptyList.map.refined` | 一部。`NonEmptyList.tail` は `composed = none` で宣言表の `.b032` は通常側の旧 getter。型の名前 `NonEmptyList` の宣言表の扱い（別名か名目の record か）も合わせる | **Lean を先に**（R40-L.02a・.02b1・.02b2）。R40.14 はその後 |
| 標準の組込みの精密な署名に構成子の判定と Some の欄を書く口 | 署名の述語（`.constructorIs`・`someField`）は Lean の内部表現 | 使う（`source0`）。表層の綴りは Lean にも無い | 処理系の表で署名を与え、標準の `.bnt` に綴りを足さない（J-R40-14 の推す案。R40.02） |
| R11 の公開の射影（利用者の篩の `Range.minimum(c)`） | — | 注釈の `.field` は `declaredTerm`→`fieldCheck` で検査される。写しの `FieldRef` と今の入口での受理は未確認 | J-R40-13。案 A なら R40-L.08a（`FieldRef` の固定と今の入口の局所例）→ .08b（分類）→ 要るときだけ .08c、その後に R40.13。案 B なら断ったまま |
| Float 分類11・`charactersIn`・`pathMatches`・`hostMatches` | `PredicateResponse.API`、`PublicNames.floatPredicate` 等、`S/PredicateRows.lean` の `Entry.result` | 使う（p378〜p391 は `predicateProvider`） | Rust だけ（R40.17〜.19） |
| `pathMatches` の動的な相対形の pattern | `PredicateResponse.matchString`（相対形・解析の失敗は false） | 使う | Rust だけ（R40.19） |
| `List.at`・`Range.getFrom` | `safeGetBody`・`sameLengthBody`（`%List.getFront` を呼ぶ）、`StandardSafe.frontSig` | 使う（`safeEntries` の fresh の2行、p377 は `source25`） | Rust だけ。本体の方式は R40.15a |
| 長さ・大きさの関係の21関数 | 応答の補題だけ（`reverse_reply` 等） | 使わない（`source9`・`source22`・`source7` の通常の署名） | J-R40-2。案 A なら **Lean を先に**（R40-L.03b1〜.06x2）、案 B なら処理系も通常のまま |
| リストのリテラルの長さ | `E_ListRefined` | 使う見込み。実入口の局所確認は未実施 | J-R40-5。案 A なら R40-L.07 の局所確認の後に処理系を広げる |
| 外側の変数の非空（match の照合の対象との等号） | 無い | 使わない | J-R40-12。案 A なら **Lean を先に**（R40-L.09） |
| 交換の書き出しに現れる篩型（標準と利用者の header、式の型、型引数、組込みの表、区間の材料、Checked* の型） | Lean の交換の層の `decodeTy`（`Exchange/Syntax.lean:110`） | 書き出しの側が今は版の外として止まる（`exchange.rs:961`・`3525`、`builtins.rs:540`）か、利用者の定義を `outOfScope` にする（`exchange.rs:2832`・`2840`） | J-R40-15 の案 A。R40-L.11a〜.11d の後に R40.34・.35a〜.35c・.36。標準の宣言に篩を置く全ての単位は R40.35a〜.35c の後 |
| `String.fromCharacters` の変換の関係 | — | 使わない（p309 は `source5`） | J-R40-18。案 A なら **Lean を先に**（R40-L.12a・.12b） |
| Codec の後処理・Property の新しい本体・derive の生成物 | 通常の言語の本体。使う組込みは `Refinement.check`（p392）と既存の行だけ | 使う | 新しい組込みを足さない。足す必要が出たら止める |
| 交換で渡す通常の標準の関数の header（`List.map` の b103 などの精密な header、Property の新しい関数の header） | 合成表に宣言のある関数は宣言の tel。Property の新しい関数は合成表に行が無い | 交換の入口は標準の関数の header を `trustedFuns`（`Exchange/CheckInput.lean:393`）としてそのまま信頼し、Lean の宣言と照合しない（RV-R40-plan-claude の N12） | 合成表に宣言のある関数は、各単位の「署名が Lean と一致する」試験（`list_map_filter_signatures_match_lean` 等）と R40-L.11b の対応の例で一致を確かめる。行の無い Property の関数（R40.05b）の P1 は、処理系の型検査が本体から header を示すこと（共通の指示9 の四件）に依る。「Lean が Property を検査する」とは書かない |
| 篩の受理を広げる単位の探り | — | — | スロットを参照する篩を引数の位置（逆変の位置）に置く形を探りに必ず入れる。対照の表は checks.md 第10節（P3 の対照例を含む） |

Lean の単位の完了条件（四条件、RV-R40-plan の所見3）: (1) 参照先（`Primitive.provider`・`Primitive.signature` か `Body` の本体）を切り替える。(2) 合成表の `builtins.sig name`（又は `defs name`）が新しい依存列を返すことを `example … := rfl` か `#guard` で示す。(3) 合成表の応答の証明（`StandardModelResponse` 等）へ接続する。(4) 新しい契約を使う小さなプログラムを `checkProgramAccepted` が受理し、契約を越える主張を拒否することを `#guard` で示す。(4) は R50 の全比較の前倒しではなく、R40 で変えた行を実入口が使うことの局所の証拠である。

Rust の単位は、対応する Lean の単位の四条件がそろった取り込みの後にだけ起動する。途中の成果（参照先を切り替えていない Lean、篩付きの宣言だけの Rust）を P1 を満たさない状態で取り込まない。

## 5. 完全署名の固定

[signatures.md](signatures.md) にある。新しく置く Rust の型と公開の関数、変える関数、標準の `.bnt` の関数の署名（篩の契約を含む）を、Lean の対応する定義の名前とともに書いた。件数は同書の第6節の表のとおり、再開2の後で、条件付きを除き Rust の新規 19・変更 7、標準の `.bnt` の新規 21・変更 30、交換の書き出しの関数（試験のモジュール）の新規 2・変更 1 である。

## 6. 作業単位

### 6.1 群と単位

単位の詳細は [units.md](units.md)（群 X は [units-x.md](units-x.md)、群 L は [units-lean.md](units-lean.md)）。

- **Rust の担当（Codex）の残りの必須の単位: 40**。群 V 4（.38〜.41。J-R40-22）、群 A 8（.01a・.02・.04・.05a・.06b・.06c・.06d・.15a）、群 X 5（.34・.35a・.35b・.35c・.36）、群 B 10（.01b・.07〜.12・.14〜.16）、群 C 3（.17〜.19）、群 D 7（.05b・.20〜.25）、群 E 3（.26〜.28）。
- **済み・止めた単位**: R40.03（実装。取り込みは R40.06b と R40.35a〜.35c の全ての取り込みの後）、R40.06a（止めた形）、R40.01・R40.02（読みの段で止め、.01a・.01b と新しい .02 に置き換えた）。
- **判断で増える Rust の単位**: R40.13（J-R40-13 案 A）、群 F の4（J-R40-2 案 A）、R40.37（J-R40-18 案 A）。
- R40.29（段の検査）は取りまとめが行い、担当を起動しない。
- **Lean の担当（Codex）の必須の単位: 16**。R40-L.00・.03a・.01a1・.01a2・.01b・.01c・.02a・.02b1・.02b2・.11a・.11b・.11c・.11d・.13b・.13c・.13d（.13a は済み。J-R40-22）。
- **判断で増える Lean の単位**: R40-L.03b1〜.06x2 の8（J-R40-2 案 A）、.07（J-R40-5 案 A）、.08a・.08b（と分類の結果で .08c。J-R40-13 案 A）、.09（J-R40-12 案 A）、.10（J-R40-9 の #16 案 A）、.12a・.12b（J-R40-18 案 A）。

| 群 | 単位 | 内容 | 群の完了条件（要約） |
|---|---|---|---|
| A 方式の確認 | .01a・.02・.04・.05a・.06b・.06c・.06d・.15a、Lean の .00 | Checked* の宣言形の試験、head・tail の精密な型の表（解決済みの束縛を受ける）、Codec の後処理の代表（三条件）、Property の最小本体と完全署名、在庫の篩型の対応（標準の宣言に篩を置く全ての単位より前）・欄と全体と別名の読み出し元・有限基底の判定、`List.at` の本体方式、`checkLength` の本体の方式 | 第7節の A1〜A14 を「確かめた形」か「止めた形」に判定し、signatures.md の未確定の欄を閉じる |
| X 交換の書き出し（[units-x.md](units-x.md)） | .34・.35a・.35b・.35c・.36、Lean の .11a〜.11d | 述語の交換の出力と変数の写し（J-R40-19）、標準の宣言と組込みの表の篩型、利用者の header・式の型・型引数・区間の材料の篩型、篩が現れる位置の網羅（J-R40-20）、Checked* の型（全ての位置） | `desugar_export` の全件。Lean の入口の一続きの `#guard` と同じ JSON。標準の宣言に篩を置く全ての単位はこの群の .35a〜.35c の後 |
| L 必須の Lean | R40-L.03a・.01a1〜.01c・.02a・.02b1・.02b2 | `List.length` の精密な行、Checked* の検査の結果、NonEmptyList の宣言表 | 各単位の四条件（units units-lean.md の冒頭）、既定の `lake build`、A-L |
| B 精密な署名と本体 | .01b・.07〜.12・.14〜.16（.13 は条件付き） | Range の宣言の変更、List・Map・Set の精密な署名と本体、欄の等号、Range の射影、NonEmptyList の別名、新しい安全な入口、衝突18名の照合 | L40 の精密 tel の17行と安全な入口19行を、処理系の宣言が同じ依存列で持つ表の試験。`StdlibBodies::All` の四件。`desugar_export` の全件 |
| V 値の引数の依存列（J-R40-22。[units-v.md](units-v.md)） | .38〜.41、Lean の .13a（済み）〜.13d | 呼び出しで値の引数を束縛し直さず元の値で依存列を具体化する（全値、メソッド・外部・名前付き・辞書・範囲、値と値でない引数の混在）、IR の脱糖を Lean に揃える | Lean の `#guard` と同じ入力の受理・拒否、`desugar_export`・`golden` の全件 |
| C 新しい判定の関数 | .17〜.19（.37 は条件付き） | Float・Float32 の分類、`String.charactersIn`、`Scope.pathMatches`・`hostMatches` | 宣言・δ・結果の篩・篩の中の写しが Lean の p378〜p391 と一致する表の試験 |
| D Codec・derive・Property | .05b・.20〜.25 | Property の本体、欄の篩の行の検査、JSON の後処理の生成、Property の区間・長さ・非空の生成（String は J-R40-18 に従う）と縮小、例、往復の試験 | `tools/derive/test_derive.py` の全件、`declarations`・`property_library`・`l21_json`・`desugar_export`、例の三コマンド |
| E 段の締め | .26〜.29 | 届く範囲の計算の確認、再棚卸しの表と義務の閉鎖、設計書への反映、段の検査 | 第9節の段の検査 |
| F 長さ・大きさの関係（J-R40-2 案 A） | .30〜.33、Lean の .03b1〜.06x2 | 20関数の精密な署名 | Lean の四条件がそろった後に、同じ依存列を処理系の表の試験で示す |
| 条件付きの Lean | R40-L.07〜.10・.12a・.12b | リテラルの局所確認、R11 の確認と分類、照合の対象の等号、内部名の改名、`fromCharacters` の変換の関係 | 各単位の四条件（.08a・.08b は局所例と分類） |

### 6.2 Rust と Lean の並行

Rust と Lean の担当を一人ずつ、それぞれ直列に動かす。どの取り込みの後も P1 を保つため、Rust の単位が Lean の行に依るときは、Lean の単位の四条件がそろった取り込みの後にだけ起動する。標準の宣言に篩を置く全ての単位（R40.03 の取り込み、.02・.07・.09・.01b・.05b・.12・.14・.15a・.15・.37・群 F）は、在庫の R40.06b と交換の R40.35a〜.35c の全ての取り込みの後にだけ取り込む。

| 順 | Lean の担当 | Rust の担当（並行してよいもの） | 待ち合わせ |
|---:|---|---|---|
| 1 | R40-L.00（`checkLength` の本体の方式の読み）→ R40-L.03a（`List.length` の精密な行。A1b の推す案 (i)）→ R40-L.01a1 → .01a2 → .01b → .01c | R40.06b（在庫の篩型。R40.03 の変更は試験用に写して使い、取り込まない）、R40.01a・.04・.05a・.06c・.06d | R40.01b は R40-L.01c の後に起動し、取り込みは R40.36 と一回（R40.35a〜.35c の後） |
| 2 | R40-L.11a → .11b → .11c（交換の入口の局所確認と閉じ方の読み）→ .11d（Checked* の型。R40-L.01c の後） | R40.34（R40-L.11a・.11c と J-R40-19・20 の回答の後）→ R40.35a（R40-L.11b の後）→ R40.35b → R40.35c、R40.02・.15a（作業は進めてよく、取り込みは R40.35a〜.35c の後） | R40.03 の取り込みと、標準の宣言に篩を置く全ての単位は R40.06b と R40.35a〜.35c の後 |
| 3 | R40-L.02a → .02b1 → .02b2、R40-L.13b → .13c → .13d（J-R40-22） | R40.07・.09・.11・.17〜.19、R40.38 → .39 → .40 → .41（対応する Lean の単位の後） | R40.14 は R40-L.02b2 の後 |
| 4 | 判断の回答に従い、条件付きの R40-L.03b1〜.06x2・.07・.08a〜.08c・.09・.10・.12a・.12b | R40.01b → R40.36（同じ作業木。R40-L.11d の後。一回で取り込む）、R40.08・.10・.12・.05b・.20〜.25 | 群 F の各単位は対応する R40-L.03b2〜.06x2 の後。R40.13 は R40-L.08b（要るなら .08c）の後。R40.15 のリテラルの行は R40-L.07 の後。R40.37 は R40-L.12b の後。.05b・.22 の String の部分は R40.37 の後 |
| 5 | — | R40.14〜.16・.26〜.28 | R40.29（段の検査）は全ての取り込みの後 |

Lean の作業の全比較（`scripts/check-formal.sh`）は R50 の F-CONN に残す（設計者の指示「長時間の作業を計画に無く足さない」）。並行は経過の時間を縮めるが、能動時間の合計は減らさない。

### 6.3 各単位の依頼に付ける共通の指示

units.md の冒頭に全文を置いた。要点は次のとおりである。

1. 読むものは AGENTS.md「実装の規約」「テストの運用」、units.md の冒頭と当該の単位の節、そこに挙げた signatures.md の節と Lean のファイルだけとする。
2. 触るファイルは単位の節の「触るファイル」に限る。署名を変える必要が生じたら止めて報告する。
3. 黙って弱める形を書かない（失敗を真として返す、検査を外す、層や義務を捨てて受理する、範囲や篩を Top・空・既定値に落とす、型の外形が想定と違うと正常に抜ける、`unwrap_or`・`=> true`・`continue`・`filter_map` で事実や義務を落とす、試験を弱める）。各単位の節に、その単位で起こりやすい弱め方を具体的に書いた。
4. P1 の確かめ方は単位の節に名指しした Lean の定義まで辿る。核の型付けで止めず、契約の定義と実入口の参照先（第4節）を分けて確かめる。P3 の対照例（checks.md 第10節）を完了条件に入れる。
5. 報告と実装を一致させる。完了条件の各項目は、実行したコマンドと出力の行を写したものだけを「済み」とする。
6. 局所の検査が lib の一部だけで閉じないよう、作業末の work は lib の全件と名指しの統合試験を含む（第9節）。再帰の関数に局所や欄を足さない。
7. 標準のソースを変えた単位は `cargo run -p benitoite --example gen_skill` で生成の Skill を作り直す（AGENTS.md「ディレクトリ構成」の `crates/benitoite/skill/` の行）。
8. 完全名は、存在の確認（`cargo test -p benitoite --lib -- --list` と各統合ターゲットの `-- --list` の出力）と成功の確認（`--exact` の実行）を分ける。
9. 途中の成果を P1 を満たさない状態で取り込まない。Lean の行に依る単位は、Lean の単位の四条件がそろった取り込みの後にだけ起動する。

## 7. 最初の群: 方式の確認

後で作り直すと波及が大きい形を最初の群に置いた。最初の下書きの間に一時の場所のビルドで形を確かめ（[results.md](results.md) 第2節）、先行の単位 R40.01・.02・.06a の結果と RV-R40-plan の所見を受けて再開1で直した。

| # | 形 | 状態 | 根拠と残り | 単位 |
|---|---|---|---|---|
| A1 | Checked* の篩付きの宣言と Lean の対応 | **一部確かめた**。R10 の欄の依存する record を比較の枝の事実で構築できる（t2）。三つの宣言案が Lean の述語へ連言の入れ子・等号の向きまで同じ形で写ることをソースで読んだ（r40.01/results.md の (b)）。Lean の公開の検査関数の結果は篩の無い data（同 (a)） | 未確定: 実際の `record_refinements` の出力の試験（R40.01a、標準のソースを変えない試験用の宣言で）。宣言の変更は R40-L.01c の後（R40.01b） | .01a・.01b、Lean .00・.01a〜.01c | R40-L.00 の判断（`Refinement.check` で包む案を採らない）は、R40-L.01a2 で案2（比較の後に構築した record を `Refinement.check` へ渡し、`Error` の腕は比較の範囲外の失敗と同じ誤りを返す）に改めた（RV-R40.A の所見4）。
| A1b | `checkLength` の本体の前提（t9: `List.length(values)` の結果と measure の等号が無い） | **未確定** | Lean の本体（R40-L.01a2）を先に決め、処理系はその写しにする。R40-L.00 で次の二つを比べて決める。(i) `List.length` に精密な行（結果 `r = L(xs)`）を足し、本体はそのまま `bind length <- List.length(values)` とする。この行は J-R40-2 の案に関わらず要り、R40-L.03a の `List.length` の行を R40-L.01a1 の前に置く。(ii) 既存の規則だけで等号を得る本体（`Refinement.check` で `values` を `List[T]{xs \| length = List.length(xs)}` へ移す）。起こらない `Error` の枝に旧の失敗の値を入れることになり、旧の失敗の意味を持たない枝を本体へ足すので推さない。推す案は (i) | Lean .00 |
| A2 | 標準の組込みの精密な署名に、構成子の判定と Some の欄を書く方法 | **止めた形を確かめた**: `Option.isNone` を篩に書けない（t4・t5）。data の `Option.Some` の欄を射影する表層の綴りが処理系に無い（r40.02/results.md）。Lean の `someField` も内部の欄参照で、表層の綴りは無い | J-R40-14 の案 a: 構成子の判定と data の欄を含む head・tail の精密な型だけを処理系の組込みの表で与える。表は `ResolveOutput::stdlib` で引いた `Option`・`Some`・`None` の束縛（`StandardNames`）を受け取って型を組む（RV-R40-plan-2 の所見4）。表層で書ける署名は `.bnt` に書く。型検査は表の型の基が `.bnt` の宣言の型と一致することを確かめる | .02 |
| A3 | Codec の後処理を `Refinement.check` で書く形 | **確かめた**（t3） | 代表を三条件にした（第2.3節）。失敗の文言は J-R40-6 | .04 |
| A4 | 非公開の組込み `Map.replaceValues` の名前と登録 | **確かめた**（R40.03 済み。別の作業木の `m014/r40.03`） | 名前は `Map.replaceValues`（`%` なし）、`std/Map.bnt` に非公開の `@builtin` 宣言で篩付きの署名を直接書いた。利用者の呼び出しは E0330。R40.15a は同じ方式で `List.at`・`Range.getFrom` が呼ぶ非公開の組込みを置く | .03（済み） |
| A5 | Property の生成不能の表し方 | 推す案 B（J-R40-7）: 構築時の `Result.Error` | 生成した全ての値の篩を型付けで示すこと（A6）と別に閉じる | .05a |
| A6 | 篩付きの値の生成器と縮小器の最小本体と完全署名 | **未確定**（RV-R40-plan の所見7） | 区間の整数（比較の枝で端点の中へ収める）、長さの List（精密な `List.append` で数える。R40.07 に依る）、文字数の String（文字の List から `String.fromCharacters` で作る。`characterCount(fromCharacters(cs)) = List.length(cs)` の変換の関係が要るので J-R40-18 に従う）、篩付きの縮小器のアダプタ（`Refinement.check` で通った候補だけを Yield）の四つを、signatures.md 第2.6節の署名で R40.05a が試験用の本体として書き、型検査が通るかを確かめる。通らない形は、要る標準の契約を名指しして止める | .05a・.05b |
| A7 | derive の在庫が篩型を表すこと、篩の読み出し元 | **止めた形を確かめた**: 在庫は `schema.rs` の `Ty::Refined(_) => Err(INVALID_SCHEMA)` で篩型を断り、読み込んだ全てのモジュールの関数（標準の非公開の関数を含む）を `functions` の表に入れるので、標準の宣言に篩付きの署名を一つ置くと在庫が全て失敗する（R40.03 の work で `declarations` の4件が落ちた）。欄の型は `adt.ctors[0].fields`（篩を除いた型）から読み、篩は `record_field_types`・`record_refinements` にある（RV-R40-plan の所見8） | 篩型の行と版の切り替えを R40.06b で最初に置き、標準の宣言に篩を置く全ての単位をその後にする。欄・全体・別名の読み出しは R40.06c。在庫が標準の非公開の関数を入れ続けるかは J-R40-17 | .06b・.06c |
| A8 | リストのパターンの非空の事実 | **止めた形を確かめた**: 照合の対象の新しい変数には非空の事実が付くが、外側の `xs` には付かない。Lean も同じで、今の拒否は P1 に合う（r40.06a/results.md） | 広げるかは J-R40-12。R40.14・O142 は実際に受理される非空の取り方で完了条件を書く | .06a（済み） |
| A9 | 在庫のスキーマ（自己・前の欄・record 全体の参照）と出力・読み・意味ハッシュ | **未確定**（R40.06b で篩型の行、R40.06c で欄と全体の行） | 交換の書き出しは篩付きの型と record の篩を断る（`tests/desugar_export/exchange.rs` の961・2422・2924〜2928行）ので共有しない。在庫用の形式を R40 で先に設け、交換の接続は R50 に残す（J-R40-15 の推す案） | .06b・.06c |
| A10 | 篩を持つ再帰の容器の有限基底 | **未確定** | 長さの下限を最小の費用へ反映する（J-R40-16 の推す案） | .06d |
| A11 | `List.at`・`Range.getFrom` の本体 | **未確定**（RV-R40-plan の所見6） | Lean と同じく `%List.getFront` を呼ぶ形を推す。標準のソースから `%` の組込みを呼ぶ宣言は R40.03 の方式に従う。`List.get` に精密な署名を足さない（K09） | .15a |
| A12 | R11 の公開の射影 | **未確定**（再開1の「Lean は断る」は誤り。RV-R40-plan-2 の所見2） | Lean の篩の注釈は `Ty.refined` の `.field` を `declaredTerm`→`fieldCheck` で検査し、`Program.lookupFun` を通らない。受理は公開名から `FieldRef` と観測の項への写しで決まる。J-R40-13 の案 A なら R40-L.08a で写しを固定して今の入口へ局所例を渡し、.08b で必要な作業を分類する | .13（条件付き） |
| A13 | 交換の書き出しに現れる篩（標準の宣言と、利用者の header・式の型・型引数・区間の材料） | **止めた形を確かめた**: 書き出しは参照された標準の関数の宣言の型と使われた組込みの型を出し、篩型があれば止まる（`exchange.rs:961`・`3525`、`builtins.rs:540`）。利用者の定義の header（`decl_types`）・式の型（`expr_types`）・型引数（`type_args`）に篩があれば、その定義は `outOfScope` になり、名前を持つ固定の入力は止まる（RV-R40-plan-3 の所見1。NonEmptyList の別名化で `batch4/checked-lists.bnt` の header に篩が現れる） | J-R40-15 の推す案 A で、Lean の入口の局所確認（R40-L.11a〜.11d）の後に、`Surface::ty` を全ての型の位置で篩型を出す形にする（R40.34〜.36）。出力の位置は第7.2節 | X 群 |
| A14 | `String.fromCharacters` の変換の関係 | **止めた形を確かめた**: 今の `fromCharacters` は通常の署名で、Lean の p309 も `source5` の通常の署名（RV-R40-plan-2 の所見3） | J-R40-18 | .37・Lean .12a・.12b（条件付き） |

群 A の独立レビュー（[RV-R40.A](../reviews/RV-R40.A.md)、条件付き可、P1 の違反なし）の A1〜A8 の判定を、次に写す。上の表の「状態」は計画の時点の記述として残し、群 A の後の状態はこの表を正とする。

| 行 | 判定（群 A の後） | 根拠の単位と申し送り |
|---|---|---|
| A1 | 確かめた形（宣言）。本体は案2 | R40.01a で `record_refinements` が Lean の述語と一致。本体は R40-L.01a2 の `Refinement.check` の形（RV-R40.A の所見4。R40.01b の節に写した）。R40.01b・R40-L.01b・.01c が残る |
| A1b | 確かめた形 | 案 (i)。R40-L.03a で p262 を精密にした（四条件）。処理系の `List.length` の精密化は R40.01b。Lean が新しく断る向きは R40.01b と R40-L.01c で確かめる（所見8） |
| A2 | 確かめた形 | R40.02（表の型、Lean と同じ）。取り込みの前に所見1（`List.head`・`tail` の結果を総称の型変数へ渡す形の終了3）を R40.02 のバイナリで確かめる |
| A3 | 確かめた形 | R40.04 |
| A4 | 確かめた形 | R40.03（取り込みは計画のとおり） |
| A5 | 確かめた形 | R40.05a の `Result.Error("empty interval")`（J-R40-7 案 B） |
| A6 | 一部確かめた形 | 整数・縮小器・変性は成立。List と String は空リテラルの長さで止まる（所見3。R40.05b の依存に R40.15・R40-L.07 を足した）。文の if と return で書く（所見6。[denials.md](denials.md)） |
| A7 | 確かめた形 | R40.06b・.06c（在庫の篩型・欄・全体・別名）。derive.py の明示の拒否は R40.20・.21（所見7） |
| A8 | 止めた形（済み） | R40.06a。J-R40-12 は案 B で docs/todo へ |

### 7.1 精密にする標準の関数の参照候補（字面による棚卸し）

RV-R40-plan-2 の所見1 に従い、R40 で署名を精密にする全ての標準の関数について、交換の書き出しを通る試験の入力のソースでの参照を数えた（台本と全表は [results.md](results.md) 第8.1節）。数はその関数の名前を字面で含むファイルの数で、字面による参照候補の棚卸しである。実際の到達の上への近似ではない（RV-R40-plan-3 の所見3。生成器の入力 `tests/random_programs/generator.rs` や検索集合の外の `include_str!` が入っていなかった）。入力源の種類ごとの列挙と、篩が現れる出力の位置は第7.2節にある。実際の到達は R40.35c の試験で確かめる。

| 区分 | 通常の書き出しの試験（`desugar_export` の ignored でない試験と同梱の入力）から参照されるもの | 全 corpus の書き出し（`export_desugar_corpus`、ignored、F-CONN）から参照されるもの |
|---|---|---|
| List | length（1）・map（1） | head（4）・tail（3）・append（6）・length（42）・map（31）・filter（16）・at（1） |
| Map・Set | Map.fromList（derive の例 2） | Map の toList（5）・fromList（16）・map（1）・filter（1）、Set の toList（3）・fromList（11）・map（1）・filter（1） |
| Range | checkInteger（9）・checkLength（1）・checkIndex（1）と9射影（各1〜9）・get（1） | checkInteger（1）・checkLength（2）・checkIndex（2）・minimum（1）・maximum（1）・value（1） |
| NonEmptyList | 5関数（各1） | fromList（2） |
| Property | integer（1、derive の例 1） | — |
| 群 F（J-R40-2 案 A） | concatenate（1。入力からの参照でなく、リストの展開を書き出す `exchange.rs:1638〜1664` の字面。RV-R40-plan-claude の N7）・Bytes.fromList（1）・characterCount（1） | 20関数の全て（1〜18） |
| J-R40-18 | — | fromCharacters（1） |

`coverage_export` からはどれも参照されない。精密にする関数のほぼ全てが、通常の試験か全 corpus の書き出しのどちらかから参照されるので、既存の API の署名を保って篩付きの API を別に置く案（J-R40-15 の案 B）は、ほぼ全ての関数を二重にすることになる。

### 7.2 篩が現れる交換の出力の位置（RV-R40-plan-3 の所見1・3）

交換の書き出し（`tests/desugar_export/exchange.rs`）は、型検査の後の型を次の五つの位置から出す。篩型は `Surface::ty`（961行）で版の外になり、利用者の定義は `outOfScope` になる（2832・2840行）。名前を持つ固定の入力は全ての定義が `inScope` であることを要求する。

| 位置 | 型の出どころ | 書き出しの箇所 |
|---|---|---|
| H 利用者の header | `decl_types` の Scheme | `definitions` の `s.header`（2769行） |
| S 標準の宣言の header | `decl_types` の Scheme | `named_stdlib_declarations`（3454行） |
| B 組込みの表 | `decl_types` か `builtin_scheme` | `named_builtin_tables`（`builtins.rs:323`） |
| E 式の型 | `expr_types` | `expression_ty`・`node_ty`・`annotation`（1008〜1045行。`node_ty` の呼び出しは12か所: let の束縛、match の照合の値、return と match の注釈、リストの型など） |
| T 型引数 | `type_args` | `targs`（1085行） |

区間の書き出し（`export_interval_identity`・`export_interval_manifest`）も同じ `Surface` の型の出力を通る（`record_origins` の印）。E・T と区間の材料の篩は、述語の中に局所の束縛（`Local`）と呼び出しの引数のスロット（`ArgSlot`）を持つので、J-R40-19 の写しを通る（RV-R40-plan-claude の N2）。

「受け持つ単位」の列の既存の交換試験は、その単位の作業木の実際の標準のソースで確かめる（J-R40-20 の案 A。R40.35c は位置の網羅だけを受け持ち、標準の写しを作らない）。

R40 の標準の変更ごとに、篩が現れうる位置と、影響する既存の通常の交換試験（台本 [plan-scripts/positions.py](plan-scripts/positions.py) で入力源の種類ごとに数えた候補。[results.md](results.md) 第10.1節）は次のとおりである。

| R40 の標準の変更 | 篩が現れうる位置 | 影響する既存の通常の交換試験（入力源） | 受け持つ単位 |
|---|---|---|---|
| NonEmptyList の別名化（R40.14） | H（利用者の関数の引数・結果）、E・T（`fromList` の結果の `Result[NonEmptyList[T], …]`）、S | `batch3::export_batch4_checked_lists`（同梱の `batch4/checked-lists.bnt`。header 3か所） | 位置は R40.35b・.35c、既存の試験は R40.14 の完了条件で名指し |
| List.length の精密な結果（R40.01b） | E・T、S・B | `export_interval_identity`・`export_interval_manifest`（生成器の型板の `List.length`）、`export_batch4_checked_lists` | R40.01b の完了条件 |
| List.map・filter の精密な結果（R40.08） | E・T、S | `named::standard_library_calls_require_named_arguments`（`named.rs` の直接の文字列）、区間の二試験（生成器の `List.map`） | R40.08 の完了条件 |
| List.head・tail・append（R40.02・.07） | E・T、B | 通常の入力の候補は0（全 corpus だけ） | R40.07 は `desugar_export` の全件 |
| Map・Set の toList・fromList・map・filter（R40.09・.10） | E・T、S・B | `named::export_generated_record_property`（derive の例の `Map.fromList`） | R40.09・.10 の完了条件 |
| Range の射影と get の精密な結果（R40.12） | E・T、S | `batch3::export_batch3_range`（`batch3/range.bnt`）、区間の二試験（`interval/` の8入力）、`export_batch4_checked_lists` | R40.12 の完了条件 |
| Checked* の篩付きの record（R40.01b） | 処理系は record の篩を `record_refinements` に置き、H・E・T の型に `Ty::Refined` を出さない（`src/typeck/decls.rs:2491` 以降）。Lean の Checked* は篩付きの data（`L/StandardSafeContracts.lean:32〜41`）なので、H・S・E・T と区間の材料の全てで篩付きの data として出す（RV-R40-plan-claude の N5） | `batch3::export_batch4_checked_lists`（`lengthSummary` などの利用者の header の Checked*）、`batch3::export_batch3_range`、区間の二試験 | R40.36（R40.01b と同じ作業木、一回で取り込む）、R40-L.11d |
| Property.integer の精密な結果（R40.05b） | E・T、S | `named::export_generated_record_property`（`People.bnt`） | R40.05b の完了条件 |
| 判定の関数の結果の一致の篩（R40.17〜.19） | E（`if` の条件の式の型） | 通常の入力の候補は0（関数が新しい） | `desugar_export` の全件 |
| 群 F の20関数（J-R40-2 案 A） | E・T、S・B | `batch3::export_batch3_builders`（`control.bnt` の `Bytes.fromList`）、`export_batch2_failure`（`String.characterCount`） | 群 F の各単位 |
| `fromCharacters`（J-R40-18 案 A） | E・T、S・B | 通常の入力の候補は0（全 corpus に1） | R40.37 |

`coverage_export` の入力と、`include_str!` で読む同梱の外の5入力（`testdata/traits/monad2-*.bnt` など。results.md 第10.1節）には候補が無かった。全 corpus の書き出し（ignored、F-CONN）の候補は第7.1節の表のとおりで、R50 で確かめる。

### 7.3 起動してよい単位（再開4・再開5。RV-R40-plan-claude の第6節と処置の確認の C4）

**設計者の回答の後（2026-11-19）**: judgments.md の「設計者の回答」で J-R40-1〜22 が全て回答されたので、下の表の「判断の回答を待つ」の区分は無くなった。今は、依存の欄の順だけで起動できる（R40-L.09 と R40-L.10 は回答で行わない。R40.26〜.28 は群 B〜D の後）。台本の出力は [results.md](results.md) 第14節を正とし、下の表は回答の前の記録として残す。

単位の節の見出しと「依存」の欄から、台本 [plan-scripts/startable.py](plan-scripts/startable.py) で機械的に求めた（規則と全表は [results.md](results.md) 第12節）。判断を待つ単位は、見出しか依存の欄に J-R40-n を書いた単位と、その単位に依る単位である。「取り込みの条件」と書いた依存は起動を妨げない。

| 区分 | 単位 | 理由 |
|---|---|---|
| 今すぐ起動してよい（Rust） | R40.01a・R40.04・R40.11 | 依存なし（R40.04 の J-R40-6 は「未回答なら推す案 A」で書くので待たない） |
| 同上（Rust。取り込みは群 X の後） | R40.17 → R40.18・R40.19 | 宣言の結果は篩の無い `Boolean` で在庫に影響しない。結果の一致の篩が式の型に現れるので、取り込みは R40.35a〜.35c の後（R40.17 の依存の欄） |
| 同上（Lean） | R40-L.00 → R40-L.03a → R40-L.01a1 → .01a2 → .01b → .01c | 依存は Lean の単位の順だけ |
| 同上（Lean） | R40-L.02a → R40-L.02b1 → R40-L.02b2 | 依存は Lean の単位の順だけ（D33 は決定済み） |

Lean の二つの列（R40-L.00〜.01c と R40-L.02a〜.02b2）は、`L/StandardSafeBodies.lean`・`L/PublicNames.lean` と本体の行のファイルを共に触るので、同じ担当が直列に行う（第6.2節。二人の担当を並べて起動しない。二回目の処置の確認の D2）。R40.18・.19 は R40.17 の作業木の上で続けて行い、取り込みは R40.35a〜.35c の後に R40.17 → .18 → .19 の順とする（D1）。
| 判断の回答を待つ | R40.02 | J-R40-14（見出し。回答が案 b なら節を書き直す）と、R40.06b を通して J-R40-8・17 |
| 同上 | R40.15a | R40.06b を通して J-R40-8・17。非公開の宣言 `List.getFront` は篩を持たないが、R40.03 の非公開の組込みの仕組みを作業木へ写して使い、その篩付きの宣言（`Map.replaceValues`）は在庫の篩型の対応（R40.06b）を要するので、依存から R40.06b を外さない |
| 同上 | R40.05a、R40.06b → R40.06c → R40.06d | J-R40-7、J-R40-8・17（R40.06d は J-R40-16 も） |
| 同上 | R40-L.11a〜.11d、群 X の全ての Rust の単位 | J-R40-15（R40-L.11a も J-R40-15 の案 A の単位なので回答を待つ）、J-R40-19・J-R40-20 |
| 同上 | 群 B の残り（R40.01b・.07〜.10・.12・.14〜.16）、群 D | R40.06b・R40.02 などを通して判断を待つ |
| 同上 | 群 F と R40-L.03b1〜.06x2、R40.13 と R40-L.08a〜.08c、R40-L.09、R40-L.07、R40-L.12a・.12b と R40.37、R40-L.10 | それぞれ J-R40-2・13・12・5・18・9 の回答 |
| 段の締め | R40.26〜.28 | 群 B〜D の後 |

## 8. ヒープと VM の不変条件

R40 で値の確保・保持に触れる単位は R40.03（`Map.replaceValues` の本体）と R40.17〜.19（新しい組込みの本体）である。どれも純粋な組込みで、既存の公開の層の関数（`map::map_insert`・`map::map_to_vec`・`list::cursor`・`ctx.alloc_str` 等）だけで値を作り、確保・回収・ポインタの生存・根・書き込みの障壁の不変条件を変えない。VM や参照インタプリタで安全点を越える値の保存も変えない（標準の本体の書き換えは通常の言語の関数で、VM の命令を足さない）。

したがって 07-03「四水準の責任と例外」の例外の表のうち、「確保・回収・ポインタの生存・根・書き込みの障壁の不変条件を変える」と「VM等で安全点を越える値の保存を変える」の行には当たらない。`check-heap.sh`・局所の heap-verify と gc-stress の追加は割り当てない。ただし、新しい組込みが大きさの上限を確保の前に確かめること（AGENTS.md「組み込みの関数の書き方」）は各単位の完了条件に入れ、`Map.replaceValues` の lib の試験は gc-stress の構成で一度走らせる（長いリストの大きさを `cfg!(feature = "gc-stress")` で下げる）。全件の特殊構成は V10 の change に任せる。

## 9. 検査の割り当て

[checks.md](checks.md) にある。要点:

- 各単位の作業末の work は `scripts/check.sh --level work --base <B_WORK>` に、関係する統合試験を `--test` で名指しする。R40 の単位は全て標準のソース・組込みの表・型検査のどれかを変えるので、lib の全件（`cargo test -p benitoite --lib` に当たる `lib_default`）を各単位の work に入れる。理由: R30 で、担当の局所の検査が `typeck::` などの一部だけで閉じ、全件の lib と統合試験で初めて落ちた。
- 標準の本体の全件の検査（`StdlibBodies::All`）を通す試験として、`typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics`・`ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names`・`resolve::tests::all_stdlib_sources_resolve`・`pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` を、標準のソースを変えた全ての単位の完了条件に名指しする。
- release_stack と stack_probe は、群 B の最後（R40.16）と段の検査（R40.29）の作業末に入れる。欄の等号（R40.11）は型検査の再帰に触れるので、R40.11 の作業末にも `pipeline` の `stages_fit_the_measured_stack_` で始まる lib の試験を名指しし、stack_probe で測り直す。
- 検査の台本は最初に失敗した単位で止まり、cargo は失敗した試験のバイナリより後を走らせない。work が失敗したら、走った単位と走らなかった単位を results.md に名前で分け、残りを `--only` で名指しして走らせる。件数（`test result:` の行の passed の数）を前の取り込みと比べる。
- 性能 short は処理系を変えた各群の取り込みの後に取りまとめが行う。群 B の後の short では、L40 の申し送りに従い `List.map`・`filter`・`Map.map` の確保の回数も見る。
- Lean の作業は既定の `lake build` と公理依存の確認（A-L）を割り当て、全比較は R50 の F-CONN に残す。

## 10. 分岐する判断

[judgments.md](judgments.md) にある（再開3で分けた）。J-R40-1〜21 の案・推す案・理由と、狭める・延期する・制限する判断の一覧（J-R40-11）を置いた。

## 11. 見込み

### 11.1 済み・残り・判断ごとの追加

plan の R40 の行は 52.4〜119.6 時間（中心 86）である。交換の書き出しの範囲（J-R40-15）と String の変換の関係（J-R40-18）の回答が出るまで総時間を一つの数に断定せず（再開3で群 X の広がり・R40-L.11c・R40-L.12b の接続・参照先を切り替える Lean の単位の触るファイルの追加を入れた。再開4で J-R40-19 の写し・R40-L.11d・R40.36 の広がり・R40.14 と R40.01b の既存の門の試験・第10節の行・R40.28 の利用者向けの文書・R40.30 の展開の型を入れた。J-R40-19 の案 C（Lean の項を広げる）は推さないので積まず、選ぶなら見込みは不明。再開5で処置の確認の C2・C3 の分として、R40-L.11c と R40.02・.07・.01b に各 15〜30 分を足した。RV-R40.A の処置で、所見7・8 の分（R40.20・.21・.01b・R40-L.01c）と J-R40-21 を足した。R40.18 の再開は、原因の直しを R40.38 に含めたので、R40.18 の残りは走らせ直しと残りの行の確認だけで、R40.18 の見込みの中に収まる見込みである。J-R40-22 の分として群 V と R40-L.13b〜.13d と接続のレビューを足した）、済みの実績・残りの見込み・判断による追加を分けて示す（RV-R40-plan-2 の所見7）。見込みは能動時間で、実測ではない。取りまとめの能動時間（依頼文、取り込み、work の再実行、short、段の検査）と、レビュー・設計者の待ちは含めない。

**済みの実績**（見込みに含めない）

| 単位 | 状態 | 記録 |
|---|---|---|
| R40.03 | 実装済み（別の作業木 `m014/r40.03`）。取り込みは R40.06b と R40.35a〜.35c の全ての取り込みの後 | `r40/r40.03/results.md`（別の作業木） |
| R40.06a | 止めた形（読みと確認） | [r40.06a/results.md](r40.06a/results.md) |
| R40.01・R40.02 | 読みの段で止めた（.01a・.01b と新しい .02 に置き換えた） | [r40.01](r40.01/results.md)・[r40.02](r40.02/results.md) の results.md |

外側の時間は取りまとめの台帳へ記録する（この枝の effort-ledger.md には R40 の行は未記入）。

**残りの見込み（必ず行う分）**

| 区分 | 単位 | 能動時間 |
|---|---|---|
| Rust 群 V | .38 120〜180、.39 90〜150、.40 90〜150、.41 60〜90（J-R40-22） | 360〜570分 |
| Rust 群 A | .01a 30〜45、.02 75〜120、.04 60〜90、.05a 45〜60、.06b 60〜90、.06c 60〜90、.06d 45〜60、.15a 30〜45（分） | 405〜600分 |
| Rust 群 X | .34 90〜135、.35a 45〜60、.35b 90〜135、.35c 45〜75、.36 60〜90 | 330〜495分 |
| Rust 群 B | 10単位（.01b 75〜120、.07 60〜105、.14 75〜105、.08・.09・.12 は第10節の行で各 +0〜15） | 510〜825分 |
| Rust 群 C | 3単位 | 135〜195分 |
| Rust 群 D | .05b・.20〜.25（.20 60〜75、.21 75〜105。RV-R40.A の所見7） | 375〜525分 |
| Rust 群 E | .26〜.28（.28 75〜105） | 135〜210分 |
| Rust の計（40単位） | | 37時間30分〜57時間 |
| Lean の必須（16単位） | .00 30〜45、.03a 60〜90、.01a1 45〜75、.01a2 45〜75、.01b 60〜90、.01c 60〜105、.02a 60〜90、.02b1 45〜75、.02b2 30〜60、.11a 30〜45、.11b 45〜75、.11c 75〜120、.11d 30〜60、.13b 180〜300、.13c 90〜180、.13d 180〜300（分。.13b〜.13d は J-R40-22。参照先を切り替える単位は行ごとの場合のファイルの接続を含む） | 17時間45分〜29時間45分 |
| 群のレビューの処置・段末の処置 | R40-L.13b〜.13d の接続のレビューと受け入れの 30〜90 分を含む（レビューの待ちと全比較は不明） | 6時間30分〜16時間30分 |
| **必ず行う分の計** | | **61時間45分〜103時間15分** |

**判断による追加**

| 判断と案 | Lean | Rust | 計 |
|---|---|---|---|
| J-R40-2 案 A（推す案） | .03b1 30〜60、.03b2 45〜75、.04x1〜.06x2 の6単位 各 45〜75（分） | 群 F 180〜255分（R40.30 は N7 で 60〜90） | 8時間45分〜14時間 |
| J-R40-5 案 A（推す案） | .07 30〜60分 | R40.15 へ 30〜60分 | 1〜2時間 |
| J-R40-13 案 A（推す案） | .08a 30〜60、.08b 30〜90（分。.08b が規則の不足と分類したら .08c 60〜120分） | R40.13 45〜60分 | 1時間45分〜3時間30分（.08c を含めると〜5時間30分） |
| J-R40-18 案 A（推す案） | .12a 45〜75、.12b 60〜90（分。p309 の行ごとの場合の接続を含む） | R40.37 30〜45分 | 2時間15分〜3時間30分 |
| J-R40-21 案 A（推す案） | R40-L.11c +30〜45分 | R40.35b +30〜45分 | 1時間〜1時間30分 |
| J-R40-12 案 A | .09 180〜360分 | 60〜120分 | 4〜8時間 |
| J-R40-9 #16 案 A | .10 30〜60分 | — | 30分〜1時間 |
| J-R40-15 案 B・C | 推さないので積まない（案 B は精密にする関数の大半を二重にする作業になる。judgments.md の J-R40-15） | | — |

| 組合せ | 計 |
|---|---|
| 必ず行う分だけ（J-R40-2・5・13・18・21 が案 B か C） | 61時間45分〜103時間15分 |
| 回答の組合せ（J-R40-2・5・13・18・19・20・21 が案 A、J-R40-22 が案 B、J-R40-12・9 #16 が案 B） | 76時間30分〜127時間45分（.08c を含めると上端は129時間45分。plan の R40 の行の上端 119.6 時間を超える） |
| 全て案 A（J-R40-22 は案 B） | 81時間〜136時間45分（同 138時間45分） |

群 A・群 X の方式の確認で止めた形が出ると、Lean を先に置く単位が増えうる。群 A と群 X の終わりに積み上げを更新する。

### 11.2 前段の実績の使い方

effort-ledger.md を数え直した（台本と出力は [results.md](results.md) 第6.2節と第8.4節）。

| 区分 | 行 | 外側の時間 |
|---|---:|---:|
| R30 の段の名前を持つ Codex の行のうち、実装担当（実装・処置） | 65 | 59,670秒 |
| 同、レビュー（RV-R30.32） | 1 | 384秒 |
| 同、計 | 66 | 60,054秒（約16.68時間） |
| R30 の Lean L1（設計と D1〜D4f、Codex） | 10 | 21,259秒（約5.9時間。計画は 11.5〜18.5 時間） |
| R10b の段の名前を持つ Codex の行 | 37 | 約29.4時間 |
| R10b の段の名前を持つ DeepSeek の行 | 74 | 約34.8時間 |

再開1の表の「Lean 2行・2,135秒」は、二列目に Lean の語を含む Rust の作業（R30.33 の一回目 888秒、R30.35 の 1,247秒）を誤って Lean に分類したもので、上の表では実装担当に含めた（RV-R40-plan-2 の所見7）。比を一律に掛けない。R30 は取りまとめの検査・別機の実行・レビューの待ちが外側の時間の外にあり、R40 は derive の Python と標準のソースの書き換えと交換の書き出しが多く、作業の種類が違う。Lean の単位は、R30 の Lean L1 の D1（標準表の一行・δ・全応答、4,625秒）と D4（実入口への接続、4,744秒）を参考に、30〜90 分の区切りへ分けた。分けた成果の全ての条件がそろうまで Rust を起動しない。測るためだけの作業は置かない。

### 11.3 残りの手順

| 手順 | 担当 | 見込み |
|---|---|---|
| 再開4の処置の確認 | レビュー担当（J-R40-1） | 15〜30 分、待ちは不明 |
| 分岐する判断 J-R40-1〜21 の回答（[judgments.md](judgments.md)） | 設計者 | 不明 |
| 群 A・群 X と必須の Lean | Codex（Rust・Lean） | 第11.1節の必ず行う分のうち 23〜35 時間 |
| 群 B〜E と判断で増える単位 | Codex | 第11.1節の残り |
| 群のレビュー（7〜8回）と段末のレビュー | J-R40-1 の担当 | 各 15〜30 分、待ちは不明 |
| 取りまとめの work の再実行・short・段の検査 | 取りまとめ | work 一回 10〜20 分（別機）、short 一回 15 分以内＋二版のビルド、release_stack 約5分＋最適化ビルド |
| 設計者の受け入れ | 設計者 | 不明 |
