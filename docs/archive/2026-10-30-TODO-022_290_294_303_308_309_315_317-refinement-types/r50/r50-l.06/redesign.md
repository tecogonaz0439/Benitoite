# R50-L.06 の再設計

基準は `m014/r50-l.06` の `67f9cbfff4e04a2f8aa21bbf4ca1cf8deae7cc5f` である。2026-11-21 に設計者が案 A、明示 close の公開観測、単一タスクの呼出し前後、対象内の標準本体の全件、推論済み変性、corpus 19・table 10 への切替を決めた。[決定の記録](../../plan.md#計画の変更と取りまとめへの確認点)2026-11-21 の設計者の指示に従い、(1) 全件の静的な標準表を使い、閉包の絞り込みを接続後の最適化とする、(2) 資源関連16名の静的な契約を標準宣言と揃える、(3) R50 で資源状態を形式化する。以下の型・関数名のうち「案」としたものは実装時の境界を示す。所要の見込みは既存の記録とコードの読解に基づく。[停止と再開の記録](results.md)・[相談回答](../../reviews/RV-R50-L06-chatgpt.md)

## 1. 反例と現在の到達点

| 種類 | 反例と原因 | 基準版までに済んだこと | 残ること |
|---|---|---|---|
| 参照の表し方 | 再開1。交換名の `Benitoite.IO.Process.pathBases` を核が保持し、照合だけが `Example.pathBases` を使った。完成表の交換名での lookup は `none` | `canonicalDocuments` を準備と受理で共有し、標準名の発行を実入口で受理した | 新入口で、注釈・証明書・観測の鍵を含め、同じ対応が検査と結合に使われることを証明する |
| 参照の表し方 | 再開2。`List.map` の束縛番号 `fn:103` と `fn:9001` は、どちらも署名を引けたが結合先に本体がなかった | `functions[].bodyKey` と署名照合を加え、両番号から `%List.map.refined` の本体を引けた | Rust が解決済みの束縛から鍵を出し、結合の実現を準備から導く |
| 参照の表し方 | 再開4〜5。実装・クラス・メソッド・super の入力内の鍵から、標準の本体へ至る対応がなかった | `impls[].bodyKeys`、所有者・全メンバー・一意性の検査を加えた。資源の不透明型名と `isResource` も同じ対応にした | 全標準の鍵を照合し、名前の支持と本体の実現の証拠に使う |
| 参照の範囲 | 初回。`File.Write` に `writeBytesIn` が欠けた。Console の一節だけで空効果を得た入力は、`print` を所属に加えると拒否された | ハンドラが読む組込みの全所属と発行を照合する局所の正負例が通った | 効果の全所属を全件表から供給し、順序を含む等式と新規効果の不在を示す |
| 参照の範囲 | 再開1。`%String.add` の有無で補間の受理が変わったとき、閉包はどちらも空だった | 実際の脱糖から暗黙の組込みを見つける。済んだ局所例には生成した内部述語の参照と未知組込みの拒否もある | 全件表と演算子表を組み合わせ、入力ごとの内部述語を完成表にも登録する |
| 参照の範囲 | 再開3。標準本体を残しても `Option.None` と `Pair` の構成子が結合先から欠けた | 再開4で標準の130本体の参照を調べ、標準の構成子を補完した。構成子を省く `List.map` の例が結合する | 標準 data の構成子・順序・変性を一つの宣言に揃え、`consClosed` と `dataInfoOld` を証明する |
| 参照の範囲 | 再開4。`Show[Integer]` の署名だけでメソッド呼出しを受理し、結合先の辞書が欠けた | 再開5で13実装の本体を材料に取り込んだ。`Monoid[String]` から `Semigroup[String]` の本体まで辿る対照も通った | 全件の実装と本体、親辞書の出どころを確定し、`Realizes` を導く |
| 宣言の契約 | 再開5。`File.closeReader` の `(.pure, none, State)` と、完成側が資源関連の全名に要求する `(.io ∨ .exit, some l, l)` が両立しない | 名前と資源型を揃えても関数値を返すだけで矛盾することを証明した。現行の準備は分類で拒否する | 16名を個別の契約で登録し、資源を解放する δ と自動解放を状態付きにする |

現行の `checkCanonical_linked_transfer` は、追加宣言の型付けを両表の一致から移して標準本体の証明と合成する。準備だけから供給済みなのは、定理内で `checkCanonical_parts` と `parts_transfer_names` を使って得る名前の全件性である。局所の正負例と条件付きの定理は、静的な前提を全入力で供給する証明と区別する。[現行定理](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L1583)

## 2. 全件の静的な標準表

### 標準 data の変性と `dataInfoOld`

標準 data は Rust の `TypeckOutput.data_variances` を書き出し、Lean の標準プログラムと結合先が同じ metadata を使う。現在の Rust は `Option`・`Result`・`Pair` を共変とする試験を持つ。旧の書き手の一律 `invariant` と旧 Lean の `dataInfo = none` は基準版の記録として残す。

`Program.Extends.dataInfoOld` は両側が同じ標準行を引く等式から得る。`StandardModelGeneral` の変性と `StandardModelWellFormed` の metadata の証明を更新する。標準の構成子集合、構成子順、欄、変性、制約・公開境界を照合し、入力による変更を拒む。Map・Set と `RoundingMode` の5構成子については `DataTable.keyNames` が読む順序も確かめる。[旧の書き手](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L145)・[Rust の試験](../../../../../crates/benitoite/src/typeck/tests/variance.rs#L497)・[拡張の条件](../../../../../formal/Benitoite/Release/Refinement/ProgramExtension.lean#L25)

### 表の型と配置

`formal/Benitoite/Release/Refinement/StandardStatic.lean` に有限の記述の型と標準表の公開点を置く。表（案）は下表の行を持つ `StandardStatic.Catalog` とし、各欄は正規の鍵付きの有限列とする。構成子・メソッド・super は所有者の行に順序付きで置く。検索索引は同じ列から作る。合成済みの署名・本体・宣言は既存の定義を共有し、表の生成で同じ行を再定義する必要をなくす。既存の定義と相互 import になる場合は、行の記述とその解釈を別のモジュールにし、`Exchange` の復号・検査器に依存するのは解釈より後の結合モジュールに限る。通常の `def` から lookup と判定を評価できることを受け入れ条件とする。

| 静的な記述 | 型の形と利用先 | 出どころと照合する値 |
|---|---|---|
| 正規名と実体の鍵 | 種別付きの鍵、標準宣言の名、通常・精密などの解決先。本体の鍵と所有者の索引、演算子と型の組から組込みへの写像 | 解決済み Rust の標準宣言・束縛、組込み登録、精密側の選択、既存の `CanonicalNames` と本体の表。数値 ID は入力内の別名として扱う |
| 型・行・範囲パラメータ、依存列、潜在効果 | パラメータの宣言と制約、仮引数名、型、戻り値、効果の構文。解釈して `PrimSig`、関数・メソッドの宣言を作る | 型検査後の標準 `.bnt` と Rust の組込み署名。引数順、辞書引数、篩・型別名の展開、通常側と精密側を照合する |
| 実行区分、操作所属、発行 | 操作ラベルの有無、実行規則の区分、発行・対象の形。全所属と発行を計算する。空の `State` 行も持つ | 操作性・潜在効果は `.bnt` と仕様、登録された実行区分・発行は Rust の組込み表。範囲付きの操作には型・効果の対象の種類も照合する |
| data と全構成子 | `StandardKeyTyping.DataDecl` 相当の宣言、`DataVarianceDecl`、順序付きの構成子と欄・取得・tester の鍵、制約・公開境界 | 標準 `.bnt` の型検査後の宣言と組込み型・構成子の登録。型の要約はこの宣言から計算する |
| 型クラス、実装と本体 | クラスの全メソッドと super、実装対象と型・辞書パラメータ、メソッドの本体と super の辞書、通常関数と生成定義の本体への対応 | 標準 `.bnt` の解析・脱糖結果と既存の標準本体。すでに証明した130本体はその核の定義を引く。追加本体は `standard-bodies` から得る表層の検査材料を含め、検査で同じ鍵と所定の核へ結び付ける |
| 不透明型、資源、対象の種類、内容型 | 正規鍵、資源の印、対象の種類の `Option Kind`、内容型の `Option Ty`。 `isResource`、`valKind`、`valContent` を別々に解釈する | 不透明型の登録と所有・使用の取り決め。ファイルと HTTP の4資源、`PathIn`、`RequestIn` などを型・対象・内容で照合する |
| 型引数と範囲の許容規則 | 型引数の制約列と範囲の規則をデータとして持つ。`ModelConstraints` と `AdmitsRule` に相当する規則の意味と決定手続きに変換する | Rust の署名の制約と範囲判定、Lean の `ScopeSignatures`。既定値・表に項目がない場合・Top の別規則も照合する |

カタログの生成は、標準 `.bnt` の独立した宣言採取と Rust の組込み登録の採取から Lean へ一方向に行う。文法上の宣言・操作性・潜在効果は標準 `.bnt` と仕様を正とする。組込みにしかない型・演算子・実行登録・対象の規則は処理系の登録と仕様を読む。

- 既存の合成済み組込みは Lean の署名・許容規則の定義を共有する。既存の130本体は核の本体表から引く。生成するのは鍵・出どころと各定義への参照である。合成済みの lookup を Lean で照合し、仮定側143名（δ 80、IO 47、資源関連16）の行は名前・署名の領域・形と、従前の契約が定める欄を照合する。従前の `A` が定めていなかった署名の内容は、正規の行から構成する新しい `A` と正確に一致させる。
- 仮定側の署名、追加の標準 data・クラス・実装と本体の材料は、固定した標準の宣言採取・`standard-bodies` から生成する。解決済みの宣言・変性・本体は処理系の型検査と脱糖の結果を使う。各入力の書き手とは別に、`.bnt` の構文木からヘッダ・所有者・構成子順を採取し、型検査後の宣言、組込みの登録、必要な生成定義の対応を比較する。個別交換の書き手を使わない採取経路を設け、同じ生成物の再読だけで一致を判定することを避ける。
- 双方向の鍵集合、順序に意味のある列、行の全欄、130本体の鍵・署名を照合する。再生成の差分が空になることは、同じ入力からの再現性の検査である。宣言または証明と食い違った場合は該当するソース・Rust の登録・Lean の行を記録し、利用者向け契約に疑義があるものは仕様 01-07 と標準宣言を示して設計者に諮る。全件の行数、評価・`decide` の時間と最大常駐量を b で測る。

「全件」は、同じ比較対象構成の Rust の静的宣言全件である。対象外も在庫に残す。`outsideNames` の7件、その本体への依存、未採取の本体を別々に数える。対象内の全標準本体を実現し、対象外に達する場合は鍵と依存の鎖を報告する。標準本体と実装の規模は第6節に示す。[名前の区分](../../../../../formal/Benitoite/Release/Refinement/StandardModelNameLists.lean)・[標準本体の出力契約](../signatures.md#c7-型パラメータdata標準表)

### 完成表への射影

`A` を構成する案を推す。照合済みの標準の記述と、各入力の生成済み述語行から `L` と `A.sig`・`A.isResource`・`A.effKind` を作る。標準の契約に沿う応答だけを引数に取って `A` を組む。`Completion` の署名・分類・形・名前の領域は表から、応答の存在・保存・対象・解放は証明済みの行または署名付きの応答契約から得る。任意の `A` を受け入れる案では、呼出し側に型引数の許容を含む全行の対応と応答が同じ署名に適合する証拠が必要になる。構成する案では、静的な一致の証明を入口で一度共有できる。`registerAssumed` による入力署名の上書きだけでは応答の型付けも `Completion` も得られない。

検査側と完成側は、結合先 `P` の**同じ**標準＋入力固有 data の正規列を用いて `T` と検査用の要約を作る。`T.cons_eq`、名前の一意性、要約の収束、変性の妥当性を準備または受理から得る。構成子の比較が集合で済む場合も、要約と鍵に渡す列は正規順から構成する。

| `Builtins.TypingFieldsEq` の欄 | 一致の証明 |
|---|---|
| `sig` | 合成済み側は `T.base.sig` とカタログの同じ行。仮定側は構成した `A.sig`。述語は入力ごとの同じ行を同じ鍵で加える。`ShapeEq` と全型文脈・型引数での `admits` の同値を `signature_eq` に渡す。一覧外は双方 `none` |
| `sat` | 同じ宣言列と `dataSummaries` から `ModelConstraints.sat` を解釈し、全域で等しいことを示す。Boolean 判定の健全性もこの解釈に結ぶ |
| `ranges` | 記述から `admitsR` と判定器を作り、`ScopeSignatures.admitsR` と列全体にわたって同値を示す。既定の `False` と Top を許す `RangeAdmissible` を区別する |
| `resources` | 資源の種別と `A.isResource` を同じ行から取り、通常の4資源及び他の既存行と、登録外の `false` を証明する |
| `kinds` | 不透明型の `valKind` を全件と既定の `none` について照合する |
| `content` | `valContent` の型を正規名で照合し、既定の `none` も保存する。`ConstOK` が二つの `none` を読む |
| `effects` | 合成側の所属に仮定側の全操作を正規順で併合し、`completeBase` と列の等式を得る。`some []` と `none`、発行の行の分類を保持する |

`effKind` と IO の対象観測は七射影と別に照合し、`ShapeOk`・`TargetAgreement` に用いる。外部の応答は同じ外部宣言を使う。`checkCanonical_predicate_rows` は生成行の出どころを固定するために使う。生成名と衝突しないことを確認し、正規の生成行から署名・許容と既存の述語の正当性を得て、応答契約に結ぶ。

全件で `Builtins.TypingFieldsEq q.B (StandardModel.complete L T A)` を直接示す案を推す。仮定側の署名を共通の解釈関数から作る箇所では定義を展開して等式を得る。`ShapeEq` と `signature_eq` は既存の別定義との境界で使う。直接の移送では `BuiltinTypingTransport` と既存の `additionsOfFields` を使う。現行の合成を呼ぶ経路では有限な全定義域 `Reads` を作り、両側の制限が各射影を保つ一つの補題と全域等式から `sourceLocal`・`targetLocal`・`agreement` を得る。`admitsR` の定義域も含め、未登録の効果や不透明型に対する既定値を保つ。設計者の決定1のとおり、閉包の絞り込みは接続後の最適化とする。

### 交換と書き手

corpus 19・table 10（builtins と stdlib）・coverage 8 に切り替える。coverage は対応する corpus の鍵・順・件数と照合する。新しい書き手と読者を接続した後、版17・18および表8・9の読取分岐を撤去する。過去の結果と期待は履歴として保存し、再実行しない。[版と読者](../signatures.md#c18-バージョンと読者)

| 版18／table 9 の欄 | 新しい組での扱い |
|---|---|
| `BuiltinInput.prims,effects`、標準分の `resources,opaqueNames,dataDecls`、`statePure,supplementalData,supplementalPrims,effKinds,valKinds,admitsR,valContents` | 標準の内容は表に置く。入力内の不透明型・data・構成子の番号を参照する場合は、種別付き番号と正規鍵の対応を出す。入力固有の宣言と分類は残す。 `statePure` は全件照合の実行登録側から得る |
| `summaries` | 検査の入力欄から外し、標準＋固有の宣言から再計算する。比較に使う Rust の要約は観測結果として採取する |
| `StdlibInput.functions[].header,dictParams` と `impls[].signature,methods,supers` の標準分 | 標準宣言は参照先から引く。`name → bodyKey` と、実装・クラス・メソッド・super の鍵の対応を保つ。旧欄のうち `signature.name` にあった入力内の実装鍵は独立の欄に移す |
| `Input` の宣言列、`Corpus.operators`、`issuerEffects` | 標準の重複する宣言・演算子選択・発行の登録はカタログから作る。入力固有の宣言、型・行・範囲の具体化、発行とハンドラの観測、外部宣言・証明書・必須判定・実効の検査上限は保持する。観測に残る交換名を準備で正規鍵へ解決し、報告の識別子は元入力に対応させる |
| 新しい欄 | corpus と sidecar の上位に `standardTable: {revision, profile, digest}`、入力ごとに `standardRefs`を置く。各参照行は種別・入力内の鍵・標準の鍵を持つ。標準関数の `bodyKey` と実装の `bodyKeys` の対応を再利用し、必要な標準定数・取得・tester 等も実参照を鍵で表す。単独の宣言照合出力は各入力の束と別に作る |

書き手は解決済みの束縛・宣言・選ばれたオーバーロードから対応を出す。署名が等しい別本体を鍵で区別し、文字列の名前やシグネチャから本体を推定しない。複数の別名が同じ実体を指す場合は同じ宣言が解決されることを確認する。異なる実体が同じ鍵を使う場合、所有者の違うメンバー、未知鍵、標準への上書き、必要な対応の不足を拒否する。表の識別子は書き手と読者の組を確かめるために使い、宣言と本体の対応は全件照合と lookup の証明で確かめる。R40 の標準本体の比較は `standard-bodies` の被検査の本体として残す。比較対象の本体は入力が出力した本体を検査し、カタログの本体による補完はその依存先に適用する。

## 3. 準備・受理・完成表の合成

旧標準の130本体の署名は検査の宣言表に置き、本体は `linkProgram` が標準の核から補う。標準の構成子・クラス・metadata と、プログラム側の表に属する標準の宣言は脱糖前の材料に併合する。組込み効果の所属は `B.effects` で供給する。

`linkProgram` が補うのは定義表だけである。旧標準にない実装とその super、本体、新しい標準関数と生成定義は実際の材料に置き、既存の `checkProgramAccepted` で検査する。追加する標準定義の鍵には、`Includes.internal` を満たす標準専用の名前空間を使う。既存の `%` の鍵は旧標準の側で保持する。利用者の鍵と生成鍵は衝突を検査する。既存の本体の保護と公開の衝突18名の扱いは `Includes` の証明に含める。

入口の結論の対象は、受理した `entry` から定義する次の一つの `P` である。

```lean
let P := Surface.linkProgram (StandardModel.program externals)
  entry.val.input.opPrim entry.val.materials.program
-- 得る結論
P.WellTyped (StandardModel.complete L T A) ∧
  CheckAccept.Accepted entry.val.accept entry.val.input entry.val.materials.program
```

新版の読者の後に、正規化した入力を検査する。以下の関数名は新設案を含む。各検査について、成功から右欄の命題を得る補題を用意する。成功値に有限列とその由来を含め、定理でその証拠を取り出せる形にする。任意の静的関係を入口の引数として引き継がない。

| 段階 | 現行の引数・義務 | 証拠の供給元 |
|---|---|---|
| A | `DefSupport` | `prepareCanonical` の材料・原子の形成。型と効果を含む依存列と `BlockSupport` を、名前変換・内部述語解決後の本体について導く。入力、表、生成物の原子を含む |
| A | `ImplSupport` | 同じ形成で実装対象型、lookup で得る全メソッドの `BlockSupport`、super の辞書の型・値の支持を得る |
| A | `ImplNamesComplete` | クラスと実装を有限列から組み立てる。メソッドと super の所有者・全メンバー・引数名を照合し、成功した lookup が `q.methods`・`q.supers` に載ることを示す |
| A | 定義・実装そのものの名前の全件性 | 現行の `checkCanonical_parts` と `parts_transfer_names` の経路を、併合した材料の一覧に適用する |
| A | `CheckTables.Extends q.D p.declarations` | `mergeDeclarations`（案）の非衝突・所有者・同じ型情報の検査。利用者の署名を同じ材料から引き、標準の補完で置換しない |
| A | 表層の `WellFormed` | 構文の形成、閉性とスコープ、型と効果の注釈、record の取得・tester、外部と実装の形成を `prepareCanonical` の検査に結ぶ。受理側にある形成判断はその成功と合わせる |
| A | `linked` | 受理した材料、同じ `opPrim`、同じ `externals` で `P` を定義する。任意の `P` を受けた場合の等式は `rfl` から供給する |
| A | `D.Realizes P` | `link_realizes` を利用者の宣言に使う。標準の補完については `checkFunction_sound` と材料の lookup を用い、核で定義・実装・外部・範囲が実現されることを証明する |
| A | `StandardModel.Includes externals P` | `mergeDeclarations` の成功から `Program.Extends` の各欄を得る。旧 lookup、`consClosed`、`dataInfoOld`、外部表の等式、生成を含む内部鍵の衝突拒否、公開衝突名の不在を含む |
| A | `externalWF` | 同じ有限の外部宣言を、opaque ID、関数 ID、component、使用と所有の位置を含めて検査する。標準と結合先に同じ宣言を置く |
| A/B | `T : StandardModel.DataTable P` | 併合した data の列と `cons_eq`、両種の一意性、収束の証拠を準備から得る。変性はその列に対する検査の成功を `P.VarianceValid` へ移す |
| B | `accepted` | 新 reader の成功後、正規化・形成した同じ材料を `checkCanonical` の検査に渡す。 `checkProgramAccepted_sound` で `CheckedUnder` と必須判定の `Accepted` を得る |
| B | `values : Builtins.ValueAssumptions P q.B` | 共通の `sat` と各行の許容規則を用い、値の改名・置換に対する4条件を `ModelConstraints` の補題と行ごとの補題から得る。合成側は既存の行の証明を再利用し、生成述語も含める。この条件には実行応答を使わない |
| B | 移送元の `Program.Additions` | 上記と `Surface.link_additions` を合成する。利用者の新規効果と標準効果の非衝突は `Additions.builtinEffects` に含まれる |
| C | `L.WF`、`A` の静的な欄 | `completeStatic`（案）が表と同じ生成述語行から作る。区分の非交差、合成行・効果の全件性、資源の領域、生成名の非衝突を照合する |
| C | `reads`、`sourceLocal`、`targetLocal` | 全 lookup の有限な定義域から `Reads` を作り、両側で制限が七射影を保つことと、`Additions` の七射影による移送を使う |
| C | `agreement : Reads.Agrees` | `completeStatic` の七射影の等式から得る。 `sat` は全域、`admitsR` は全範囲列、所属は列として一致する |
| D | `completion : StandardModel.Completion L T A` | 静的な欄は `completeStatic` の証拠と型・許容規則の補題で埋める。標準本体・合成済みの応答の証明を再利用する。仮定側の IO と解放等の意味論は、同じ静的な行に対する応答の契約を受け取る |
| D | 完成表の型付けと抽象の主定理への接続 | `checkCanonical_linked_transfer` の合成を内部で呼ぶ。`additions_complete` で移した `Additions` を `included_premises` に渡し、同じ `P,L,T,A` について整形式・型付け・`EffectsOk`・抽象の信頼条件・対象条件を得る |

公開の入口は、対応する版・カタログで成功した同じ準備値から `P`・`L`・`T` と `A` の静的な欄を定める。以下の `reply` は状態付きの意味論の解釈であり、`B = StandardModel.complete L T (assumeFromCatalog prepared reply)` とする。

```lean
checkCanonical_complete_sound
  (accepted : checkCanonicalNew request = .ok entry)
  (replyOk : CompletedResponseContract P B reply) :
    P.WellFormed ∧ P.WellTyped B ∧ P.EffectsOk B ∧
    B.CoreAssumptions P ∧ B.TargetAgreement P ∧
    CheckAccept.Accepted entry.val.accept entry.val.input entry.val.materials.program

checkCanonical_resource_sound
  (accepted : checkCanonicalNew request = .ok entry)
  (replyOk : CompletedResponseContract P B reply) :
    ProgramGuarantees P B σ
```

`CompletedResponseContract` は仮定側の署名について、既存の応答の型・適格性・範囲閉性・対象と、第5節の状態付き応答の存在・保存を要求する。合成済みの規則の応答は Lean の証明から、外部応答は同じ外部宣言から供給する。静的な形成・有限支持・全域の一致は実入口の成功から導く。`ProgramGuarantees` は任意の `σ` を取るが、各性質内の開始条件、観測環境の条件、実行関数の選択条件は保つ。R50-L.07 はこの入口を証明書つきの再検査に適用する。

## 4. 資源関連16名の分類

次の名前は `stateNames` にある正規鍵である。署名の型は公開宣言の短い名前で示す。型・行・範囲パラメータは全行で空であり、操作の範囲は Top である。 `R[T,E]` は `Result[T,E]`、`IOError` と `NetworkError` はそれぞれ宣言の型を指す。

| 正規鍵 | 静的署名と潜在効果 | 操作所属 | 実行区分 | 資源の役割 | 証明の出どころ |
|---|---|---|---|---|---|
| `File.openReader` | `(path: String) → R[Reader,IOError]`、`File.Read` | `File.Read` | `.io` | Reader を作成 | 登録と型付き IO 応答、成功時の新規 ID |
| `File.readLine` | `(reader: Reader) → R[Option[String],IOError]`、`File.Read` | `File.Read` | `.io` | Reader を使い読み取り位置を進める | IO 応答と Reader の使用条件 |
| `File.readChunk` | `(reader: Reader, maximumBytes: Integer) → R[Option[Bytes],IOError]`、`File.Read` | `File.Read` | `.io` | Reader を使い読み取り位置を進める | IO 応答、引数域・Reader の使用条件 |
| `File.openWriter` | `(path: String, mode: WriteMode) → R[Writer,IOError]`、`File.Write` | `File.Write` | `.io` | Writer を作成 | IO 応答、成功時の新規 ID |
| `File.write` | `(writer: Writer, text: String) → R[Unit,IOError]`、`File.Write` | `File.Write` | `.io` | Writer を使い、失敗があれば記録 | IO 応答、Writer の使用・失敗の条件 |
| `File.writeLine` | `(writer: Writer, text: String) → R[Unit,IOError]`、`File.Write` | `File.Write` | `.io` | Writer に行を加え、失敗があれば記録 | 同じ Writer の条件と行の書き込みの応答 |
| `File.writeChunk` | `(writer: Writer, content: Bytes) → R[Unit,IOError]`、`File.Write` | `File.Write` | `.io` | Writer にバイト列を加え、失敗があれば記録 | 同じ Writer の条件とバイト列の応答 |
| `Http.listen` | `(host: String, port: Integer) → R[Listener,NetworkError]`、`Http.Listen` | `Http.Listen` | `.io` | Listener を作成し実際のポートを保持 | IO 応答、引数域と成功時の新規 ID |
| `Http.listenerPort` | `(listener: Listener) → Integer`、`Http.Listen` | `Http.Listen` | `.io` | 開いた Listener のポートを読む | IO 応答と保持したポートの一致 |
| `Http.accept` | `(listener: Listener) → R[Exchange,NetworkError]`、`Http.Listen` | `Http.Listen` | `.io` | Listener を使い Exchange と要求を登録 | IO 応答、成功時の新規 ID と要求の型 |
| `Http.respond` | `(exchange: Exchange, response: Response) → R[Unit,NetworkError]`、`Http.Listen` | `Http.Listen` | `.io` | Exchange の応答の状態を進める | IO 応答、引数域・二重応答・失敗時の状態の契約 |
| `File.closeReader` | `(reader: Reader) → R[Unit,IOError]`、`State` | なし | 専用 kind の資源応答 | Reader を解放 | `begin_release` に対応する解放関係。発行済み Reader の解放は成功 |
| `File.closeWriter` | `(writer: Writer) → R[Unit,IOError]`、`State` | なし | 専用 kind の資源応答 | Writer を解放し書込・flush の失敗を返す | `begin_close` に対応する解放関係と戻り値の契約 |
| `Network.Http.closeListener` | `(listener: Listener) → R[Unit,NetworkError]`、`State` | なし | 専用 kind の資源応答 | Listener を解放し待受を止める | `begin_close` に対応する解放関係と戻り値の契約 |
| `Network.Http.closeExchange` | `(exchange: Exchange) → R[Unit,NetworkError]`、`State` | なし | 専用 kind の資源応答 | Exchange を解放し未応答時の既定応答を試みる | `begin_close` に対応する解放関係、既定応答と失敗の契約 |
| `Network.Http.requestOf` | `(exchange: Exchange) → Request`、空効果 | なし | 専用 kind の資源応答 | 開いた Exchange の要求を読み、状態は保持 | `request_of` に対応する要求の型・読取り専用・解放済みの停止の契約 |

各行の型・潜在効果・操作性は標準宣言と仕様から、実行と解放の義務は対応する Rust の分岐から定める。実行側の11件の IO 応答は OS が成功することを仮定しない。 `statePure` は書き出しでの実行上の能力 `Capability::State` と通常関数の分類を表す。この欄から潜在効果を推定すると `requestOf` に誤って `State` が加わる。[File の宣言](../../../../../crates/benitoite/src/prelude/stdlib/IO/File.bnt)・[Http の宣言](../../../../../crates/benitoite/src/prelude/stdlib/Network/Http.bnt)・[01-07](../../../../design/01-spec/01-07-effects.md#組み込みのエフェクト)

仮定側の `L.state` は16名を列挙する。静的な署名の `opEff`・潜在効果と、実行区分を各行から独立に取る。実行区分に `.resourceClose`（4件共通）と `.resourceRequest`（1件）を加える。前者は `opEff = none ∧ eff = State`、後者は `opEff = none ∧ eff = empty` である。両者は `E_Prim/E_Err` の `.pure` の分岐と、操作を扱う規則の両方から外れる。資源関連の11操作だけが `.io` と `ShapeOk` を要求する。`Completion.ioKind`、`CompletionAgreement.assumedKind` と `BuiltinCheck` は同じ行を読み、`stateFree` と `B.effects State = some []` を保つ。

新形式の書き手は解決した組込みの鍵から実行区分を出す。Lean では `PrimSig.StoreShape` や `store_admits` の従来の専用区分と、資源応答の区分を分ける。潜在効果を Rust の `Capability::State` から推定しない。旧 Release の `embedPrimKind` は既存の写像を維持する。新版では鍵に対応する実行区分を直接供給する。新しい二種を旧型の `.pure` に戻して実行に使う経路は設けない。`closeReader` を関数値として返す例と、4件をハンドラ節に置いて拒否される例を実入口で確かめる。

## 5. 案 A の実行の構成と定理

### 資源表と実行の規則

`Config = State × ResourceState` を唯一の実行の構成とする。既存の `State` は計算・継続・ストアを表し、`ResourceState` はプログラムの外部の状態を実行の関係で明示する。初期構成は `(.run q [] Store.empty, ResourceState.empty)` である。資源表は不透明値の ID で引き、Reader・Writer・Listener・Exchange の種別、発行済みかと開閉、Listener の実ポート、Exchange の要求と応答段階、Writer の先行書込失敗を保持する。閉じた ID は再利用しない。 `ResourceWF P B R` は鍵と種別の一致、登録時の値と表の整形式を含む。型付きの値が閉じた ID を指すことはあり得る。

| 規則 | 構成・応答の変更 |
|---|---|
| 通常の `E_Prim/E_Err` | `delta` は引数から決まる関数として保ち、資源表をそのまま渡す |
| 普通の資源関数 | `E_ResourceClose/E_ResourceCloseErr/E_ResourceRequest/E_ResourceRequestErr` を加える。専用 kind と `resourceResponse … R out relErr R'` を読む。`requestOf` は開いているとき保持した要求を返し、閉じていれば停止する。いずれも表を保持し、事象は出さない。close は `Result.Error` を値として返す場合も解放済みにする |
| `E_IO/E_IOErr/E_Exit` | `ioResponse … R out obs R'` を読む。作成が成功したときだけ返す ID を一つ登録する。状態不適合の使用と二重応答は対応する停止にする。資源を扱わない IO は表を保持する。`E_OpPrim` でハンドラに渡すときは IO 応答を選ばず表を保持する |
| `with` と継続 | `releaseResponse v R r R'` を正常復帰、脱出、エラー、終了、継続破棄に使う。破棄で解放の枠を積む一段は表を変えない。解放済みの自動解放は無事象で成功し、表を保つ。旧の状態なし解放を4資源の応答の代わりに選ぶ経路は除く。旧モデル専用の `File.Handle` など、4資源に属さない従前の抽象解放は、資源表と事象を保存する持ち上げを使う |
| 非資源の規則と実行関数 | 外部呼出し、参照セル、遅延、継続復帰などは外部の資源表を保つ。`step` と `StepSelection` は始点の表から同じ応答関係の値・事象・終点を選ぶ |

Reader の解放は Rust の `FileReader` の実装に合わせ、発行済みの Reader について成功に固定する。Writer・Listener・Exchange は仕様どおりの失敗を返せる。Exchange の自動解放では許された解放失敗を捨てる。未登録・種別違いの型付き不透明値も抽象の進行の量化に入るため、専用の停止へ進む。Rust の接続の証拠には、発行済み ID の対応を要求する。単一タスクの一呼出しの前後を比較し、貸出・解放待ちの途中は畳む。別の Benitoite タスクに資源を触らせる `Task.*`・`TaskGroup.*` と、それらに依存する `Http.serve/serveLoop` は、静的な行を照合した上で実行の対象外とする。[資源表](../../../../../crates/benitoite/src/runtime/io/resources.rs)・[File](../../../../../crates/benitoite/src/builtins/funcs/file.rs)・[HTTP](../../../../../crates/benitoite/src/builtins/funcs/http_server.rs)

### 01-12 の規範と公開の観測

01-12「解放の枠と実行時エラーの継続：`with`」の「リソースが解放済みかどうかは、プログラムの外部の状態の一部とする」を保つ。状態の組の外側に資源表を明示する。δ が引数だけで決まる規範も保つ。「解放したリソースの使用は、そのリソースの操作の IO の応答 `error(r)`（E-IOErr）として扱う」は操作に適用し、普通の関数には専用規則を加える。「解放済みの V についての `release(V)`」を観測に数えない文は、自動解放に適用する。[現行の解放規則](../../../../design/01-spec/01-12-core-calculus.md#解放の枠と実行時エラーの継続with)

観測列に加える規範の文は次のとおりとする。

> 明示の解放関数の呼出しが応答を返すか実行時エラーで停止するとき、その呼出しを解放の事象一件として観測の列に加える。解放済みの資源に対する明示の呼出しも一件とする。自動解放はそこで実際に解放を開始したときだけ一件とし、解放済みの資源の解放の枠を取り除くだけの場合は数えない。

内部には既存の `.release v r` を使う。 `Event.Covered` はすでに `State` を要求し、範囲付きの IO の対象観測は空である。 `r` は解放の成否を表し、明示関数が `Result.Error` を値として返すか、実行時エラーに移るかは規則の終点で表す。公開の列では明示の事象を落とさない。例えば `with` の末尾で `closeReader` を一度呼ぶと、観測は明示の一件、自動は0件、実際の解放は一度である。定義のない二重解放の副作用を追加する必要はない。明示を二度呼ぶ場合は観測二件、実際の解放は一度である。01-12「実行の規則」と「確かめる性質」、07-04 の信頼条件と主定理の写しは ac で合わせる。[事象の被覆](../../../../../formal/Benitoite/Release/Refinement/Semantics.lean#L11)

### 新しい言明と従前の保証

`ConfigTy P B σ (s,R) := StateTy P B σ s ∧ ResourceWF P B R` とし、末尾効果付きの型付けにも同じ資源条件を加える。 `Step` と `Steps` はこの構成を取る。進行・保存・エフェクトの健全性は、従前の `P.WellFormed`・`P.WellTyped B`・`P.EffectsOk B` と、新しい `B.CoreAssumptions P` を共通前提とする。旧の公開言明は下表の新しい言明に置き換える。

| 性質 | 新しい言明 | 旧の保証との関係 |
|---|---|---|
| 進行 | `∀ c, ConfigTy P B σ c → c.state.Final ∨ ∃ l c', Step P B σ c l c'` | 型付きの構成に終端か一段を供給する。使用不能でも停止の応答がある。任意の旧の抽象表・資源表なしの状態をそのまま量化する旧言明は含まない |
| 一段・列の保存 | `ConfigTy P B σ c → Step P B σ c l c' → ConfigTy P B σ c'`。列も同様 | 到達する構成の核の型付けを射影で得る。旧の状態なしの関係でだけ許される応答列は対象外になる |
| エフェクトの健全性 | `ClosureTy P B StoreTy.empty [] none q a Eff.empty` と `StartCondition P B σ q` を満たすとき、初期構成から `Steps P B σ initial evs c` で到達したすべての `c` について、`(∀ ev c', ¬ Step P B σ c (some ev) c') ∧ ¬ UnhandledOp c.state` | 明示 close を含む事象について無事象を保証するため、空効果について従前の観測を排除する。再解放の自動の無事象化は公開観測の規範に従う。空効果の呼出しが4資源の表を変えないことも示す |
| 脱糖の型の保存 | `Surface.desugar_typed` の `WellFormed ∧ WellTyped ∧ EffectsOk` | 同じ言明を保持する。表層の型付けには実行の資源表を加えない |
| 開始・対象・実行関数の系 | 初期型付けは空資源表を含める。一段と到達先の対象健全性は構成上で述べる。`step_sound` は状態付き選択の成功を同じ `Step` に移す | IO の対象の被覆と計算から関係への向きを保持する。資源解放に対象観測はない。開始条件と応答選択の契約を引き続き要求する |

非資源の従前のモデルは状態保存の応答と空資源表へ持ち上げ、同じ結果と観測を得る補題で確認する。資源を含むモデルでは、新しい契約を満たす構成がこれまでの型・効果の保証を持ち、さらに資源表を保存する。任意の旧モデルに対する定理や、例えば解放後に同じ Reader を正常に読める抽象応答列は新定理からは得られない。したがって適合する実行について型・効果の保証の後退を認めず、旧の量化範囲全体との論理的同値を受け入れ条件にしない。

`CoreAssumptions` には次を加える。

- `ResourceWF P B R` と任意の型付き引数の下で、その `R` について専用応答と IO 応答が存在する。型付き資源の自動解放にも応答が存在する。これらは正常終了や OS 側の待ちの終了を仮定しない。
- 関係が許すすべての応答について、戻り値の型、適格性、範囲閉性、応答の区分、IO の対象条件を保ち、`ResourceWF P B R'` を得る。作成は成功値の ID と登録が一致し、他行・保持した要求とポートを保存する。失敗は作成行を増やさない。
- `requestOf` と非資源応答は表を保持する。専用 close と自動解放は同じ開閉関係を使い、他行を変えない。解放を実際に始めたかと応答の成否から、上の事象と停止を定める。

`StandardModel.core` の合成側は非資源の応答を持ち上げて証明し、該当する資源の行は更新した応答から証明する。`CompletedResponseContract` は仮定側の応答に対するこの契約を、任意の整形式の表・型付き引数・許される応答について量化する。新しい公理は加えない。[旧の主言明](../../../../../formal/Benitoite/Release/Refinement/MainStatements.lean)・[信頼条件](../../../../design/07-quality/07-04-formal-semantics.md#形式化で仮定するもの)

### Rust の比較と証明の波及

`resource-trace-v1` は正規鍵、呼出し種別、連番、発行順で正規化した資源 ID、前後差分、値または停止、公開事象と対象、実際の解放開始の有無を記録する。 `checkResourceTrace_sound` は、整形式の始点での検査成功から各行が状態付き応答に属し、その終点が次の始点になることを示す。核の代表例では同じ応答から `Step` を作る。Reader の解放失敗は比較対象の Rust に存在しない。Writer の先行失敗・flush、HTTP の二重応答と解放後の使用、明示 close の後の自動解放を含める。群 C の局所で確かめ、群 E の F-LOCAL と群 F の F-CONN では、同じ版の少数束とその結果を共有する。R50.21 の一入力の静的な比較ツールとは別に扱う。[検査の割り当て](../checks.md)

基準版を `rg -l -g '*.lean'` で検索した影響候補は169ファイルである。式は `ioResponse\|releaseResponse\|B\.delta\|Step P B\|Steps P B\|StateTy P B`、範囲は `formal/Benitoite` である。この中で `Release/Refinement` の IO・解放の応答の参照は94ファイル、名前に `Model/Scope/Example/Transport/Leaves` を含むものは59ファイルである。grep は改稿確定数を与えない。各候補の主担当を一覧に固定し、n の試行では間接の依存と実際の改稿範囲を確かめる。[169ファイルの割り当て](resource-impact.md)

| ファイル群 | 単位 |
|---|---|
| `RuntimeSyntax`・`StateTyping`・`Syntax`・`BuiltinResponse`・`ConstraintAssumptions` | n・o |
| `Semantics` と状態付き IO、`ResourceReleaseModel/Leaves`・継続の規則 | p〜r |
| `Model`・`ModelHttp`・`ModelTargets`・`ScopeModels`・`ExternalModelTransport`・`RangeScopedIOResponses`・`BuiltinResponseTransport`・標準表の構成 | s〜u |
| `PredicateSimulation*`・`SafeCheck*`・`ScopeConnection/ScopeReach` と対応する例 | v |
| `MainProgress`・`FiniteStepPreservation` と参照・遅延・ハンドラ・解放の葉 | w〜y |
| `MainEffects`・`MainTargets`・`SurfaceMain`、`Step/StepLeafSelection/MainStepSound`、`MainStatements/MainTheorems` と標準モデルの適用 | z〜ac |
| 新しい入口・交換の読者・応答記録、既定ビルドと公理監査 | al〜ap |

A は抽象の旧言明を残す B と比べて応答の型を読む箇所へ波及する。ストアに資源セルを置く C ではさらにストア・継続の不変条件を共有する。設計比較の見込みを、A の具体的な枠へ展開した結果は次節に示す。[比較のレビュー](../../reviews/RV-R50-L06-redesign.md)

## 6. 実装の起動単位と見込み

### 標準本体の規模

基準版の `crates/benitoite/src/prelude/stdlib/` の64個の `.bnt` について、コメントを除いて宣言行を数えた。関数と本体は同じインデントの `end function` と対応させ、`trait/effect/implement` の内外を分けた。実装は `^implement(\[|[[:space:]])` に当たる行を数えた。super の位置は、各実装の型クラスが宣言する直接の親の個数の和である。

| 対象 | 読み取りで確かめた数 | 接続と見積もりへの使い方 |
|---|---:|---|
| モジュール直下の `function` | 622（公開530、非公開92）。うち本体あり273、本体なし349 | 622はモジュール直下の数である。下のメンバーを含めると `function` は790件 |
| メンバーとしての `function` | 操作の宣言66、型クラスのメソッド宣言15、実装のメソッド本体87 | メソッド本体は実装と一緒に採取し、別の実装枠として二重に数えない |
| `implement` | 84（型パラメータなし68、あり16） | 既存の台帳13件と比較すると未収録の宣言候補は71件。正式な対応は鍵で照合する |
| super | 12実装の14位置 | メソッドと同じ実装の枠で、親の辞書に達することを検査する |
| 130件の旧核本体との重なり | モジュール名・宣言名で対応候補となる旧本体111件、ソース本体は93件 | `Body.name` と本体を持つモジュール直下の宣言を照合し、先頭の `Benitoite.` と `Unofficial.` を省いた同名を数えた。同一名の通常側・精密側を含む。残る旧本体19件は内部補助7件と生成取得12件で、鍵・由来を d で確かめる |
| 対象外の呼出し | `outsideNames` 7件。直接の参照が見える本体は `Http.serve` と `serveLoop` の2件 | 2件はそれぞれ `TaskGroup.open/spawn` を使う。残りの推移的な到達先は解決済みの鍵から求める |
| 書き出し・Lean の検査への未対応 | 全数は不明 | Rust には高階型構成子の `unsupported_target`、未対応の式を記録する分岐がある。字面から適用件数は決まらない。d で全構文の採取結果を「本体あり・組込み・生成・対象外・未対応」に分け、g で Lean の受理を測る |

この数え方では、未照合のソース本体の候補は `273 − 93 − 2 = 178` 件、未収録の実装候補は71件である。余分な重なりや対象外・生成物をまだ含む概数として使う。g の初回は、通常の本体、篩付きの本体、複数メソッドまたは super を持つ実装を含む小さい束を試す。同じ束の変換・形成・検査・修正の所要を測り、残りをモジュールで分ける。初期の割り当ては g の後に8枠（1枠45〜90分）とする。249候補を単純・複合の区分を含む1枠おおむね31候補の束として置いた予算である。複合の証明や未対応の構文の修正がその枠に入るかは不明であり、g の実測と対象範囲の判断で更新する。[標準のソース](../../../../../crates/benitoite/src/prelude/stdlib)・[本体の名前](../../../../../formal/Benitoite/Release/Refinement/StandardModelDeclarations.lean#L144)・[書き出しの対象外判定](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L402)

### 案 A の起動枠

各行は30〜90分の能動時間と局所検査の枠である。同じ ID・見込みを [R50 の単位表](../units.md#r50-l06-の受け渡しと依存する単位) に割り当てる。Lean の短い名前は `formal/Benitoite/Release/Refinement/` からの相対パスとする。

| ID | 担当 | 目的 | 触る箇所 | 完了条件 | 依存 | 見込み |
|---|---|---|---|---|---|---:|
| R50-L.06a | Lean | 標準 data の metadata | `StandardModelGeneral/WellFormed`、`StandardStatic` | 推論済み変性の代表3型と旧証明への影響を確定 | L.04 | 45〜75分 |
| R50-L.06b | Lean | 静的表・交換の署名 | `StandardStatic`、C7/C18/C19 | 鍵と版を凍結。代表行の `decide`、時間・最大常駐量を記録 | a | 45〜75分 |
| R50-L.06c | Rust・台本 | 標準宣言の独立全件照合 | `tests/declarations.rs`、`desugar_export/builtins.rs` の照合用入口 | 構文木・型検査結果・組込み登録を双方向比較し、欠落・改変を検出 | b、.08 の採取値 | 60〜90分 |
| R50-L.06d | Rust・台本 | 標準本体の採取 | `desugar_export/exchange.rs` の `standard-bodies` | 本体・実装・super を採取。対象内・外・未対応を区別し、被検査本体を信頼欄から外す | b | 60〜90分 |
| R50-L.06e | Lean | 資源関連16名の分類 | `Syntax`、`StandardModelNameLists/Completion`、`LegacyTables`、`Exchange/{Builtins,CompletionAgreement}`、`BuiltinCheck/Main` | 11・4・1件を照合。資源通常関数を旧 δ および操作の節から除き、新版の実行区分を検査 | b | 60〜90分 |
| R50-L.06f | Lean | 標準 data の統合・共通要約 | `StandardModel{General,WellFormed,Completion}`、`StandardStatic`、`Exchange/CheckInput` | `dataInfoOld`・`consClosed`・変性・収束・`T.cons_eq`、Map/Set と構成子順 | a、c | 60〜90分 |
| R50-L.06g | Lean | 標準本体の接続試行 | `StandardStatic`、旧の核本体の表、`Exchange/CheckInput` | 130件の鍵と小束の受理。対象内の全件を ad〜ak に一意に配り、所要を測る | d、f | 45〜75分 |
| R50-L.06h | Lean | 新版の読者と正規名 | `Exchange/{Version,Refined,CanonicalNames,CheckInput}`、`SurfaceCheck/{Main,Batch}` | 19/10 で鍵と本体・観測を正規化。版・種別・所有者・衝突を拒否 | b、L.04a、L.05 | 45〜75分 |
| R50-L.06i | Lean | 準備から支持と形成 | `Exchange/CheckInput`、`Surface/{CheckSupport,CheckDeclarationBase}` | `prepareCanonical_support` から `DefSupport`・`ImplSupport`・名前の全件性・表層の整形式 | f、h | 60〜90分 |
| R50-L.06j | Lean | 準備から結合・宣言の一致 | `Exchange/CheckInput`、`SurfaceLibrary`、`ProgramExtension` | `prepareCanonical_realizes` から `Extends`・`Realizes`・`Includes`・外部の整形式 | i、g | 60〜90分 |
| R50-L.06k | Lean | 生成述語と置換 | `Exchange/CheckInput`、`Surface/PredicateProjection*` | 同じ述語行の lookup と `ValueAssumptions` の4欄 | e、f、h | 45〜75分 |
| R50-L.06l | Lean | 七射影と移送 | `Exchange/CompletionAgreement`、`BuiltinTypingTransport`、`StandardModelCompletion` | `completeStatic_fields` と全定義域の `Reads` 三前提を証明 | e、f、k | 45〜75分 |
| R50-L.06m | Rust・台本 | 標準の参照鍵の書き手 | `desugar_export/{builtins,exchange}.rs` の標準参照の生成 | 実 ID から種別付きの鍵を出す。署名を重複させず、同じ標準本体を引く | b、d。接続検査は h | 45〜75分 |
| R50-L.06n | Lean | 構成と影響範囲の試行 | `RuntimeSyntax`、`StateTyping`、一時のモデル | 資源表付きの構成を定め、旧ファイルの候補を担当に配り、代表2〜3件で波及を測る | e | 45〜75分 |
| R50-L.06o | Lean | 応答の型と信頼条件 | `Syntax`、`BuiltinResponse`、`ConstraintAssumptions`、`StandardModelCompletion` | 状態付き応答の存在、全応答の保存・型・観測の契約を定義 | n | 60〜90分 |
| R50-L.06p | Lean | 普通の関数の資源遷移 | `Semantics`、File・HTTP の専用応答 | `requestOf` と明示 close を専用規則で型検査。旧 δ は表を保つ | o | 60〜90分 |
| R50-L.06q | Lean | IO の資源遷移 | `Semantics`、File・HTTP の応答モジュール | 11操作の登録・参照・作成失敗・二重応答、ハンドラ枝の表の保持 | o | 60〜90分 |
| R50-L.06r | Lean | 自動解放と継続 | `ResourceReleaseModel/Leaves`、`Semantics` | 正常・脱出・失敗・終了・継続破棄を確認。再解放は無事象 | p、q | 60〜90分 |
| R50-L.06s | Lean | 旧の非資源応答とスカラーモデル | `Model`、`StandardModel*Response`、`NormalReplyExamples` | 状態を読まない旧 δ と非資源 IO を持ち上げ、元の結果と表の保持を検査 | o | 60〜90分 |
| R50-L.06t | Lean | 外部・対象・範囲のモデル | `ModelHttp/ModelTargets/ScopeModels`、`ExternalModelTransport`、`RangeScopedIOResponses` | 旧の外部・範囲条件と観測を保つ。資源4種の応答を迂回しない | q、s | 60〜90分 |
| R50-L.06u | Lean | 応答・表の構成と移送 | `BuiltinResponseTransport`、`StandardModelCompletion/ComposedRows`、`StandardModelApplication` | 合成済みの表の前提と、完成表への応答取り込みを示す | r、s、t | 60〜90分 |
| R50-L.06v | Lean | 篩・消去・シミュレーションの追随 | `Surface/PredicateSimulation*`、`SafeCheck*`、`ScopeConnection/ScopeReach` | 各関係に資源表を通し、既存の結果、事象と範囲の射影を証明 | r、t | 60〜90分 |
| R50-L.06w | Lean | 構成の進行と開始 | `MainProgress`、`StateTyping`、解放の葉 | 任意の型付き構成で終端か一段。空資源表の初期型付け | r、u | 60〜90分 |
| R50-L.06x | Lean | 通常規則の保存 | `FiniteStepPreservation`、ストア・継続・ハンドラの葉 | 通常規則の型と資源表を保存し、既存例を通す | r、u | 60〜90分 |
| R50-L.06y | Lean | 資源の保存と列 | `FiniteStepPreservation`、`ResourceReleaseLeaves`、`HandlerStoreExamples` | 資源の全応答で構成の型と資源表の整形式を保存 | x | 60〜90分 |
| R50-L.06z | Lean | エフェクトの健全性・公開観測 | `MainEffects`、`Event.Covered` の証明と観測読者 | 空効果の無事象・未処理操作の排除、明示 close と自動解放は規則どおり計数 | y | 60〜90分 |
| R50-L.06aa | Lean | 対象健全性と表層の系 | `MainTargets`、`SurfaceMain` と対象の例 | 一段・到達先の対象観測を保存。解放事象の対象は空。脱糖の型の保存は同じ言明 | v、y、z | 60〜90分 |
| R50-L.06ab | Lean | 実行関数の選択と健全性 | `Step`、`StepLeafSelection`、`MainStepSound` | 状態付きの選択関数を同じ応答関係に結び、`step_sound` の計算から関係への向きを証明 | w、y | 60〜90分 |
| R50-L.06ac | Lean | 新しい主定理と規範の合成 | `MainStatements/MainTheorems`、`StandardModelApplication`、01-12・07-04 | 旧言明を置換。新言明、非資源の埋込み、適用範囲、許可公理をレビュー | w、z、aa、ab | 60〜90分 |
| R50-L.06ad | Lean | 標準本体の束1 | カタログと本体の照合 | 小束を基準に定めた束1の対象内全件を実現 | g | 45〜90分 |
| R50-L.06ae | Lean | 標準本体の束2 | 同じ表の束2 | 対象内全件を実現 | g | 45〜90分 |
| R50-L.06af | Lean | 標準本体の束3 | 同じ表の束3 | 対象内全件を実現 | g | 45〜90分 |
| R50-L.06ag | Lean | 標準本体の束4 | 同じ表の束4 | 対象内全件を実現 | g | 45〜90分 |
| R50-L.06ah | Lean | 標準本体の束5 | 同じ表の束5 | 対象内全件を実現 | g | 45〜90分 |
| R50-L.06ai | Lean | 標準本体の束6 | 同じ表の束6 | 対象内全件を実現 | g | 45〜90分 |
| R50-L.06aj | Lean | 標準本体の束7 | 同じ表の束7 | 対象内全件を実現 | g | 45〜90分 |
| R50-L.06ak | Lean | 標準本体の束8と全件確認 | 同じ表の束8と台帳 | 全束の和で対象内の未採取・未実現・未受理0、対象外は依存の根拠付き | ad〜aj | 45〜90分 |
| R50-L.06al | Rust・台本 | 旧版に依存する比較・fixture の整理 | `formal/tests`、Rust の fixture、`scripts/check-formal.sh` の旧経路 | 現役の期待はソースから19/10へ移す。旧版での受理・再生だけを目的とする入口と試験を削除 | R50.08c | 60〜90分 |
| R50-L.06am | Lean | 版17・18の読者の撤去 | `Exchange/{Version,Refined,Builtins,CheckInput}`、六入口の旧 adapter | 19/10のみ受理し旧17/8・18/9を版検査で拒否。旧読取と旧 fixture の起動参照が0 | al、h | 60〜90分 |
| R50-L.06an | Lean | 実入口から完成表と新保証へ | `Exchange/{CheckInput,CompletionAgreement}`、R50-L.07 への署名 | `checkCanonical_complete_sound` と `checkCanonical_resource_sound` を同じ P/B に適用。静的な前提を成功から供給 | j、l、ac、ak、am | 60〜90分 |
| R50-L.06ao | Rust・台本 | 資源記録と比較器の接続 | File/HTTP の既存試験、`ResourceTraceCheck`、群 C/E/F の読者 | `resource-trace-v1` の正負例、`checkResourceTrace_sound` と公開の観測を検査 | r、ac の規範レビュー | 60〜90分 |
| R50-L.06ap | Lean | 群 C の受け入れ | 既定 build・A-L・レビュー・引渡し | 新版六入口、全宣言・本体、定理、観測、旧版拒否が一致し指摘の未処置0または了承 | an、ao、am | 45〜75分 |

標準本体の8枠 ad〜ak は、g で得る採取結果をモジュールと実装のまとまりで配る。各枠は、対応する範囲の関数・実装・super を実入口で照合する。同一の宣言を複数回数えず、所有者の境界をまたぐ親辞書は別の枠の同じ鍵に解決する。g で採取・変換に要る時間を測る。8枠から外れる未対応の扱いと見込みは、その具体例が出た時点で設計者に諮る。

### 旧版の読者・比較入口・試験の撤去

R50.08c が新版の書き手と h の読者を接続する。その後に al と am を実施する。基準の Lean の版検査はすでに corpus 17・table 8 を拒否するので、旧17の成功を復元する作業は発生しない。

| 対象 | 撤去と移行 |
|---|---|
| Lean の読者 | am が `Refined.readVersion` と `Version.exchangeJson/readCorpus`、`Builtins.readBuiltins`、stdlib の復号・準備から版17・18専用の成功経路と欄補完を外す。新版の不正入力を旧形式へ戻して再試行しない |
| 比較入口 | `desugarDiff`・`builtinCheck`・`coverageDiff`・`coverageProgramDiff`・`surfaceCheck`・`surfaceCheckAll` は新版の実入口として使う。旧形式の成功を確認する各入口の呼出し方、旧版だけのアダプター・スクリプト分岐、旧キーの報告との突き合わせを al・am で撤去する。区間独自の版、旧 corpus 10 の独立した lib の規則試験、公開 CLI の診断形式は別契約である |
| 独立 fixture と試験 | al が `formal/tests/*-exchange` の corpus／builtins／stdlib と `test_named_exchange.py`・`test_batch2_exchange.py`〜`test_batch5_exchange.py`・`test_try_exchange.py`・`test_extensible_exchange.py`・`test_range_exchange.py`・`test_range_rejections.py` を点検する。現役の正負の期待は元ソースと仕様から19/10で作る。旧版の受理、旧 sidecar の署名補完、旧バッチによる再生だけを証明する起動・試験は削除する。過去の出力と期待を変更・再実行しない |
| 版の負例 | 新版の組の成功、corpus 17/18 と table 8/9 の拒否、版の組違い・表の識別子・必須欄の欠落の拒否を残す |

### 見込みと受け入れ

42枠の内訳は Lean 37枠（1,980〜3,210分）、Rust・台本5枠（285〜435分）で、合計 **37時間45分〜60時間45分** である。資源構成の16枠 n〜ac は15時間45分〜23時間45分、標準本体の8枠は6時間〜12時間である。R50-L.06 の了承時の概算31時間15分〜62時間45分に対し、下端が6時間30分増え、上端が2時間減る。R50 全体への差は [所要時間](../units.md#5-所要時間能動時間) に示す。

静的表と資源の証明は e の分類以降に並行できる。共有ファイルは n・o の構成と応答の署名を固定してから担当を分け、`Semantics` と主定理の合成は順に取り込む。Rust の宣言・本体採取は b から、資源応答の試験の調査は Lean と並行して進める。規則に依存する Rust の比較の取り込みには ac の定義・言明・仮定のレビューを先行させる。R40-L.13b の68ファイル・4,773秒、R40-L.13c の31ファイル・3,460秒と R50 の静的接続の実績を参考とし、169ファイルへの一律換算は用いない。全比較・ロック待ち・独立レビューの待ちの所要は別に測る。[作業実績](../../effort-ledger.md)・[検査の割り当て](../checks.md)

ap の公理監査は `prepareCanonical_support/prepareCanonical_realizes/completeStatic_fields`、新しい `progress/preservation/effect_soundness/step_sound`、`Surface.desugar_typed`、`checkCanonical_complete_sound/checkCanonical_resource_sound/checkResourceTrace_sound` を完全名で確認する。既定ビルドとレビューを通し、許可三公理以外と `sorryAx` は0とする。旧の非資源モデルの持ち上げ、01-12・07-04 の写し、新版の実入口と旧版の拒否、標準全件の根拠を照合する。群 F の一回の F-CONN は、R50-L.07 以後の接続も含めて別に受け入れる。

## 7. 設計者に諮る点

現時点で追加の判断を要する事項はない。設計者が決めた公開観測の数え方は第5節に明記した。実装の試行で、同じ保証を得るために第5節にない前提を足す必要が判明した場合、または標準在庫に対象を追加・除外する必要が出た場合は、個別の反例・依存・見込みを示して諮る。
