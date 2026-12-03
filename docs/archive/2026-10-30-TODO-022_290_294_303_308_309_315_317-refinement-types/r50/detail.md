# R50 全交換と接続

## 1. 起動条件

| 条件 | 2026-11-20 の状態 |
|---|---|
| 開始版 | `m014/r50-plan`、`00791ee7dba488cbbb4e62226db243ab7a36b94a`。実装の B_STAGE と各 B_WORK は取りまとめが起動時に指定する |
| R40 | 受け入れ済み。段末の P1 の処置は R40.42・R40-L.13g。区間、依存する関数の型、証明書、混在の呼び出しは R50 の担当となる。[段の締め](../r40/results.md#15-r40-の段の締め2026-11-20)・[義務](../r40/obligations.md#r40-で-r50-へ送った義務2026-11-20-の追加) |
| L70 の交換版 | J70-1 により旧版を廃止。現行は corpus 17 と sidecar 8。区間は別に corpus 1 と traversal 1 を持つ。L70 の形式化の受け入れと Rust の接続の受け入れは別の判定とする。[段の記録](../l70/stage-results.md) |
| U05 | J70-1 の判断を継承する。交換の欄・reader・比較結果の版の案は [完全署名と形式](signatures.md) に置く。起点差、利用者向け JSON と既存符号、inventory と意味ハッシュの独立した版は [判断](#5-設計者の判断) に従う |
| 詳細の追記 | 本書は下書きである。取りまとめが現行コードと照合し、独立レビューの処置を確認し、設計者の了承と plan への反映を経て起動する。[共通依頼文](../implementation-request.md) |

## 2. 前後の段との境界

| 段 | 境界 |
|---|---|
| R40 | 標準の署名・本体・生成・利用者向けの範囲を引き継ぐ。精密な署名を含む交換と、標準の本体も検査する全比較は R50 |
| R50 | Rust の静的比較、脱糖と網羅性、独立交換、区間の正常・早期 return・別本体、既存 VM 観測、外部宣言と完成表を同じ関係状態で照合する。F-CONN で `externalType`・外部関数の両理由を0件、依存関数の一時許可も0件にする |
| R60 | parser/fmt の残りと診断・check report・表示の契約。R50 の比較用形式と利用者向け JSON の版は別に確定する。比較では現存する符号と位置を証拠に保持する |
| D10 | L70 #36 の反映。R50.20 は段末の 07-04「目的と範囲」と 02-05「篩の義務から判定への接続」・02-06「コア IR の検査器」、07-04 の全比較・外部・return の本文を実装・読者・結果の範囲に照合し、古い記述の場所と変更案を渡す。設計書への反映と改造末の整合は D10 で確認する |
| R70 | project、実行形、EntrySpec、設定の継承と既定 steps の再評価。R50 は現行入口と設定の由来を記録し、R70 の設定を先取りしない |
| K10 | 最終読者・manifest と合成レビュー。F-CLOSE は同じ関係状態を引用し、影響段と未完段を実行する |
| V10 | 最終候補の実 CLI・同梱物との照合。F-FINAL の引用は 07-03 の全欄で同一性を説明する |

## 3. 再棚卸し

件数の単位を表ごとに定める。交換は同じ欄を使う構成子を一種類と数え、読者は同じ検査を呼ぶ入口を一組と数える。静的な期待の件数は開始版にあるファイルの値である。実行で生成する件数は、最初の書き出しから根拠とともに確定する。[試行の記録](results.md)

### 3.1 書き出す種類（12）

Lean の `Exchange.Syntax.Input` にある18欄は、下表の1・5・8・9・12に分かれる。残りの行は各定義の内側か、同じ入力鍵を持つ別文書にある。`crates/benitoite/tests/desugar_export` を Rust 側のパスの基準とする。

| # | 種類・欄 | Rust の書き手 → Lean の読み手 |
|---|---|---|
| 1 | 文書・入力の同定。corpus の `version,operators,annotations,inputs`、入力の `group,name,excluded`、定義の `name,annotations,scope` | `exchange.rs::InputStream`・`exchange::to_vec`・`named.rs::input` → `Exchange.Version.readCorpus`、`Syntax.Corpus/Input/Definition` |
| 2 | 通常・取得・交換不能の各定義。表層と核の head/body、package/view、辞書・実装・メソッド・親辞書、lambda の効果 | `definition/core_definition/getter_definition`、`Surface`・`Core` → `Syntax.Scope/SurfaceDef/CoreDef/Header/RecordConDecl`、`Convert` |
| 3 | 式・値・パターン・閉じた定数。型注釈と型引数、効果・範囲の引数、呼出し先・名前/順序、guard・match・return・try・handler・構築器 | `Surface`・`Core`・`constant_table_recorded` → `Syntax.Expr/Val/Comp/Pattern`、`Version.validateSyntaxFields`・`validateRanges` |
| 4 | 篩の型・有限述語と項、束縛の番号、依存列、範囲式 | `Surface::ty`、`refined.rs::RefinementScope` と `predicate` → `Syntax.decodeTy`、`RefinedJson` の `Term/Pred/RangeExpr/RangeIx`、`FormationTypes` |
| 5 | 利用者の宣言8群（`dataTypes,constants,ops,effects,classes,impls,aliases,records,testers` のうち ops/effects を一群とする） | `attach_metadata`・`named_operation_tables`・`named_class_tables`、`exchange_fields`（後三欄は空配列の補完） → `CheckInput.prepareParts`、`Syntax` の各 Entry。現在の `EffectEntry` は `name,ops`。C19 で `issuers`・宣言の範囲、`CoreProgram.issuer_effects` と差し引きの観測を接続する |
| 6 | 標準宣言 sidecar。関数・信頼する実装等 | `named_stdlib_declarations`・`named::write_tables` → `CheckInput.StdlibCorpus/StdlibInput/FunEntry/TrustedImpl` |
| 7 | 組込み sidecar。prim、データ・構成子・要約・変性、演算・範囲署名、State の純粋な形 | `builtins.rs::named_builtin_tables/export_prim` と `complete_stdlib` → `Exchange.Builtins.readBuiltins/BuiltinCorpus/BuiltinInput/DataEntry`、`BuiltinAgreement`。組込み側の発行は `B.effects`・`B.sig.kind` との対応を C19 で確かめる |
| 8 | 必須の範囲判定。入力の `candidates,primOps,scopeAcceptance`、出現位置・上限・範囲・理由 | `scope.rs` の `acceptance`、`builtins.rs::candidate_atoms` → `Observe.ScopeAcceptanceEntry`、`CheckInput.atomsFor/prepareParts`、`CheckAccept` |
| 9 | 外部の型・関数の宣言表と参照。 `externals`、型・名前・呼出しに保持した専用 ID | `ResolveOutput.externals` は存在する。`exchange_fields` は空欄を補い、総合の `export` は外部を一括で除外する → `Syntax.ExternalEntry`、`CheckSupport.formedExternal`、`CheckInput.prepareParts` |
| 10 | 網羅性。プログラムの case/view/初期領域/判定と独立の通常・将来の case | `CoverageExport`・`attach_metadata`、`coverage_export.rs::export_named_coverage/export_coverage/export_batch4_integer` → `CoverageProgramDiff.Main`、`CoverageDiff.Main` |
| 11 | 区間の material・観測・元定義/全別本体と予算台帳、評価の成果と VM 観測。正常・早期 return の値 | `interval.rs` の identity/manifest/range と `interval/vm.rs`、`source.rs::connect/corpus/reader_input`、型検査側 `Approx::json` の `returnedInteger` → `Interval.Exchange.decodeCorpus/readOutcomeExpected/reportFlowJson`、Python の比較と索引 |
| 12 | 論理証明書。入力の `logicCertificates` と鍵・証明書・操作列、頭部の `proofSteps` | Lean の照会 → `proof::decide::decide_recorded`・`steps::ActionLog` による応答 → `RefinedJson.LogicCertificateEntry`、`CheckInput.certificateTable`、`CheckInferCertificates` による再検査。予算は有効な設定と頭部の指定から決める |

### 3.2 読者（23組）

| # | 実入口または集計 | 読むものと検査 |
|---:|---|---|
| 1 | `DesugarDiff.Main` | corpus・期待コア。通常/取得/除外、全定義の型・効果・本体 |
| 2 | `BuiltinCheck.Main` | corpus/builtins。署名・登録・候補・収束 |
| 3 | `CoverageDiff.Main` | 独立網羅性、通常と view の二文書 |
| 4 | `CoverageProgramDiff.Main` | coverage/builtins。プログラムの case と宣言 |
| 5 | `SurfaceCheck.Main.run` | corpus/builtins/stdlib、入力単位の `checkProgramAccepted` と任意の普通の定義の選択。全プログラムでの照会の書き出しと応答の再検査 |
| 6 | `SurfaceCheck.Batch.run/checkInput`（`SurfaceCheck.All.main`） | 同じ三文書、準備、定義/実装、必須判定、正規化の件数 |
| 7 | `IntervalDiff.Main`・`Interval.Exchange` | 区間 corpus。analyze/eval、別本体、値と事象 |
| 8–14 | `formal/tests/test_{width,named,extensible,try,batch2,batch3,batch4}_exchange.py` | 独立に書いた期待、各旧入口と拒否。batch3 は Rust b3 も読む |
| 15 | `formal/tests/test_batch5_exchange.py` | 独立入力・負例と Rust 書き出し |
| 16 | `formal/tests/test_range_exchange.py` | 範囲の独立注釈と負例 |
| 17 | `formal/tests/test_range_sources.py`・`test_range_budget_sources.py`・`test_range_known_differences.py` | 受理・拒否・非 Top、入口の予算・既知差。三つの台本を範囲の読者一組と数える |
| 18 | `formal/tests/test_interval_exchange.py` | 独立・Rust・評価・実 VM、元定義/別本体・故意の破損 |
| 19 | `check_named.py` | `exchange-manifest.json` と `routing-manifest.json`、六入口の報告、入力別の実入口、coverage の総数 |
| 20 | `check_batch3.py`・`check_at.py`・`check_failure.py` | 個別の旧交換、At の対照、型付き失敗。三つの台本を局所比較一組と数える |
| 21 | `interval/{prepare-range,check-manifest,surface_keys}.py` | material と観測、独立の番号・本体列、固定期待 |
| 22 | `scripts/check/formal_interval.py`・`interval_artifacts.py` | 収集・manifest・再読、10系統、非 Top、全入力/報告のハッシュ |
| 23 | `crates/benitoite/src/lib.rs::exchange_tests`（path は `../tests/desugar_export/lib.rs`） | 同じ `exchange.rs` の旧 corpus 10 の独立試験。書き手を変える単位の局所で `cargo test -p benitoite --lib exchange_tests`。既定 work の lib 全件でも対象 |

Lean 内の共通読者は1〜7の内数である。`Version.readCorpus/exchangeJson` に続き、`readBuiltins`、`CheckInput.prepareParts/prepare`、`CheckSupport.formedMaterials`、範囲の `Observe` が入力を形成する。`tools/spec-coverage` はゴールデンの仕様節を集計する別の道具である。R50 でゴールデンを触る場合はその読者も work に入れる。

案 B で新設する Rust の照会読者は、上の23組の在庫に対する追加である。Lean の書き出しと再検査は 5 の入口に加える。 [C1〜C4](signatures.md#1-証明書)

### 3.3 除外と既知の差

| 根拠・単位 | 開始時点の件数 | R50 の処置 |
|---|---|---|
| `routing-manifest.json` と `exchange-manifest.json::programs` | 同じ在庫各1,792（golden 792、random 1,000）。除外419入力、理由555出現、接頭辞で205種類。Rust の診断386入力・522理由、外部関数30入力・30理由、`NoMainFile` 3入力・3理由。同じ台帳なので二表を加算しない | R50.10 で一括除外を外し外部宣言・型・呼出しを通す。R50.18 で旧入力と全て突き合わせ、外部関数理由0。診断386と入口3は入力ごとの実行を保ち `expectedRejection` で照合。診断は符号と位置、入口は `NoMainFile` と元指定を保つ |
| 区間の `export_interval_manifest` | 固定18入力、総除外30定義。理由タグは5種（`externalType,outsideRangeVariable,outsideRefinement,outsideDependentFunction,outsideGeneratedTester`）。名前を断定できる内訳は外部型2（`.compare,.pointers`）、範囲変数2（`.size,.main`）、依存12以上（json-wasm-same 10＋tester 2、うち tester 2 は生成判定と重複）。seed の2名（`formalPatternLists/formalPatternNested`）もソースのコメントで指定され、同じコメントは二つの seed に言及する。残る内訳は報告の全行が必要 | R50.06 で依存、R50.11 で外部型を各0。R50.14 で別名/篩・生成判定・開いた範囲の残りを行ごとに再評価し、元順・別本体を含む台帳に残す。分類漏れは `enumerationComplete=false` として失敗 |
| identity の range と VM 用 range | `DEPENDENT_RANGE_DEFINITIONS` 30名、VM は同一覧＋`.importedAlias,.savedResult` の32名 | R50.12 で全30・全32が元の位置で比較され、対応する `outside-dependent.json` は各0。これらは区間 manifest の30とは別の検査集合 |
| 交換の関門 | `named_program_parts_allowing` の利用者定義の一時許可1（`stdlib/l40-collections.bnt::main`、依存する `Map.remove`） | R50.06 で両方の書き出しを実装し、R50.18 で許可欄・呼び出しの参照0、`Benitoite.Map.map` の要求と元の定義の比較を回復 |
| 表層準備と表層分類 | manifest の named 9中準備拒否2（At 1、結果型の篩1）、全体準備拒否32（原因出現は結果型の篩22、Http.sendIn 10、At 1）、outOfScope 8、q11 1、lazyRestriction 0、単独の失敗8（未知組込みの名付き7）。旧実行では版の外12。namedExcluded/namedOutside は各0 | 準備拒否は原因ごとに R50.05/.08/.10/.15 へ戻す。q11 は旧変換・元の実入口の結果を併記し、書き換え後の一致で P1 を隠さない。版の外を維持する行は設計者が原因と証拠を確認する |
| 取得関数の既知差 | `KNOWN_PROGRAM_DESUGAR_DIFFERENCES` は1形、manifest は golden 23入力70定義、random 1,000入力7,000定義。独立の `test_named_exchange.py::KNOWN_DESUGAR_DIFFERENCES` は `Pair.left (fn:12)` の1件 | R50.05 で `record_refinements` と `accessorRet` を一致させ、R50.18 で既知差の分類・一致への繰入れを廃止。全7,070は旧記録、候補版では差0を直接検査 |
| 範囲 | `at-entry/cases.json` 37、`range-sources/expected.json` 33（受理17、拒否16）、報告26、契約対照3、予算3（Rustだけの対照1、旧の準備拒否2）、独立の既知差2（E0711 1・leanStringPrecision 1、成功対照1） | R50.15/.17 で全行を比較台帳に保持。予算打切りや承認された狭さは一致件数へ加えない |
| 独立区間・VM | `test_interval_exchange.py` の評価だけの理由 `parameters,notClosedOrFuel,unknownFailure`、故意の破損と深さ/燃料不足、VM shifts の `independentOnly` を `formal_interval.py` が個別に検証 | R50.13/.14 で評価不能の入力は理由・対象を記録し、型・解析比較を実施する。解析対象の深さ除外は0。故意の破損は拒否を確認し成功側の件数に加えない |

全ての除外・準備エラー・評価不能は、入力鍵と、定義があるときは元定義と別本体の鍵で書き出す。一時許可の欄が消えたことと、その入力が比較へ戻ったことを別々に機械検査する。旧 manifest の差を R50.18a で直す。`routing-manifest.json` の1,792行と `exchange-manifest.json` の交換版16は、開始版の版17と改訂基準の Lean 読者18・Rust 書き手17との差を履歴に残す。R50.08c が19/10に切り替え、R50-L.06al/am が旧読者と旧比較の入口を撤去する。最上位の `version=1` は manifest 自身の版である。経路の元はゴールデンの発見規則・モード、seed/生成の設定、現存の仕様、決定・独立の正負例である。実出力は期待を固定した後、比較に使う。 [C14〜C16](signatures.md#4-全比較の台本と後段への形)

| 読者と黙って結果が落ちる箇所 | 割り当てと改訂の判定 |
|---|---|
| `SurfaceCheck/Batch.lean::run` の正規化側 `c.inputs.filter …`、元入力側の除外件数を加算する `continue` | L.11。どちらの側もキー付きの結果だと確かめる。既存の集計、3文書の入力と順を保つ |
| `SurfaceCheck/Batch.lean::category/record/outcomeJson`。変換できない prim があると判定に先立って `outOfScope`、拒否が `lazyDifference` に合うと `lazyRestriction` へ移る。既存の `error` の報告は残る | L.11 で分類とその下の判定を別々に書き、.18 で C16 の期待と照合する。既知の分類・名前が同じでも新しい拒否、既知の拒否の符号・位置・理由の変更、打切り、判定欠落は `mismatched` とする |
| 同じ `Batch.lean` の定義・実装の `(lookup ws n).getD {}` | L.11。期待した WalkState が無ければキー付きの失敗を返す。未知・拒否を空の集計へ写さない |
| `check_named.py::check_programs` の除外・準備拒否の `continue` と sidecar の除外フィルタ | .18。実際の元入力の診断・入口拒否を記録し、型付きの読者が無い理由も同じキーで台帳へ出す。準備失敗は承認のある既知の差または失敗 |
| `check_named.py::classify_program_desugar` の取得関数の差の分類 | .05/.18。取得関数を直し、実報告の既知差取り出し・一致への繰入れを廃止する |
| `check_named.py::run/run_surface` の `timeout=60` と `AssertionError` だけの捕捉 | .18。 `TimeoutExpired` をそのキーの失敗にし、生の終了と残りの実行結果を残す |
| `interval.rs::export_interval_manifest` の `excludedDefinitions.unwrap_or("0")` | .14。型・必須欄・合計を検査。欄欠けの破損を拒否 |
| `scripts/check/formal_interval.py` の `counts.get('excludedBodies', '0')` | .14/.18。必須欄が無い資料を拒否し、区間の analyzed−excluded の数と報告の件数を照合 |
| `scripts/check/interval_artifacts.py::exclusions` と `interval/check-manifest.py::check_source` の除外欄の既定値 | .14。必須の `excluded`、`counts.excludedDefinitions`、`counts.excludedBodies` を要求する。空列・0を明記した正常例は通し、各欄を1個ずつ消した資料を両読者の入口で拒否。 `check_source` 側の集計でも欠落を空列に変換しない |
| `at_entry.rs::exports_at_entry_comparison` の `accepted.unwrap_or(true)` | .15。旧表で省略された20行は旧契約から受理を明記する。全37行と新しい行に真偽値を要求し、欠落・型違いを拒否 |
| `interval/manifest.rs` の `notAnalyzed` 補完 | .14。元の定義・本体ごとに未解析を明示し、対象の解析が得られなければ比較失敗。採用済みの未解析の境界だけに独立期待を置く |
| `scripts/check-formal.sh` の六入口の一部で `\|\| status=$?` が失敗を一変数へ上書き | .17。全子プロセスの状態を記録し、早期失敗で未起動の段もキーと件数を出す |

対象と機械抽出の件数は [比較の読者の棚卸し](comparison-readers.md) に置く。担当は各ファイルの候補を分類し、追加で読者を変更した場合は同じ方法で範囲を広げる。抽出が0件のファイルも結果に残す。

### 3.4 既存の部品（17組）

| 扱い | 個数 | 部品 |
|---|---:|---|
| そのまま使う | 6 | `ExchangeJson` の精密な整数と `UniqueJson` の重複検出、`proof::decide_recorded/ActionLog`、`complete_stdlib` の全標準の検査入口、`Scope` の `acceptance` 書き出しと At の対照、独立網羅性の通常/view 生成器、区間 VM の既存の実 CLI と番兵 |
| 広げる | 8 | `Surface/Core/refined` の型と本体、`getter_definition` と宣言書き出し、`named_builtin_tables/named_stdlib_declarations`、`prepareParts` と完成表の接続、`Export/InputStream` と外部表、`Approx::json` と区間 reader、`surfaceCheck/surfaceCheckAll` の報告、独立入力・網羅性の実プログラム側 |
| 作り直す | 3 | `check-formal.sh` の段制御、`formal_interval.py` の実行単位を合わせる部分、`check_named.py` の既知差の繰入れと報告の再実行の境界。旧保証の対応は [検査](checks.md) |

## 4. P1 と証明書の扱い

Rust の型検査を通った入力は、同じ標準・組込み・外部の表、名前・型・効果・view・予算・範囲出現を用いて `CheckAccept.checkProgramAccepted` を通す。 `CheckInput.prepareParts`、`ScopeSound.productionRules`、`acceptOccurrence`、`returnE`、`directCallee`、`Expr.valueOf?` と `argValueOf?` のどちらが項を作るかまで読む。`surfaceCheckAll` の正規化や定義別の成功は、未変換の入力を使う `surfaceCheck` の全プログラム受理と照合する。構文が同じでも標準名の認定・成分の選択が変わる場合は別の対照を置く。

| 探り | 独立に確かめる期待 |
|---|---|
| `List.at(xs: [1, 2], i: 1)`、`(List.at)(xs: [1, 2], i: 1)`、`(((List.at)))(xs: ([1, 2]), i: 1)`、同じ裸の頭で括弧付き引数、名前へ束縛した頭、範囲外の `i: 2` | 裸の成功・R40.42 の括弧付きの頭と間接の拒否 E0474 を再照合する。引数だけの括弧は R40.42 の対照と元の `argValueOf?` の結果を独立に比較する |
| `(need)(xs: [1, 2, 3], g: h)`。g の引数型が `Integer{v \| v < List.length(xs)}`、h の引数型が `Integer{v \| v < 3}` | 逆変の位置と同じスロット番号。裸と括弧付きの頭、引数を括弧で囲む／二重の関数型に入れる対照。R40.42 q11 は E0474 |
| `apply(n: zeroE(), g: lambda(x) need(n: 0, k: x) end lambda)` | RV-R40-stage 情報1の形。混在の引数のラムダにスロットを持つ期待型を渡すかを、ラムダの宣言位置の Γ と比較。食い違いの判定は J50-3 |
| Range の形 D/E と f2、連言の else if と入れ子、逆変・入れ子・record 構成・List 要素の二重の義務 | 指定の証明書付きで実入口が受理し、削除、別の鍵、異なる前提/ゴール、異なる true/false 番号の移植、操作列の欠落は拒否または独立した負例の失敗となる |
| `budget-whole-inner` | R30.33 と同じ生成・既定予算。Rust は E0519 と `whole operations limit`。Lean が600秒で確定しない場合の分類は J50-10。小予算の一致は別件とする |

探りは R50.15 の固定入力表に個々の鍵と期待を置き、未変換の全プログラムを F-CONN の `surfaceCheck` で検査する。各入力の Rust の判定・拒否符号と Lean の実入口の判定を別の欄に持つ。候補版の出力を使う前に、既決の規則と独立例から符号・位置を固定する。

新しい P1 の差は成功の分類から外し、同じ入力を一つの処置単位に割り当てる。表・交換の欠落なら書き手を直す。規則が既に一致し実入口の欠けが原因なら、Lean の定義・言明・仮定と実入口の正負例を先に受け入れてから Rust を接続する。新規の規則、受理を狭める変更、主定理の前提変更は設計者に実用への影響を添えて諮る。担当は比較不能を一致へ移したり、分からない型を Top にしたりしない。

既知の狭さは、R30 の4行（TODO-341・345・346・347）、`legacy-relative`、R40.17 の `PredicateAccessorTargets`、外部の値参照、mapped host、係数表現外のように、根拠と両側の判定を個別に記録する。R40 の denials の if/else if は R40.14b で解消済み。連言の旧行は R40-L.16・R40.15b の真の枝を含めて再判定する。まだ定義を読んだだけの行は両側を実行するまで確認済みに数えない。旧の否定の制限は、拒否の理由とテストの持ち主を [義務](obligations.md) に引く。

処理系の拒否の対照は、元ソース・符号・位置を保存し、交換不能な入力から型付きの材料を生成したとは扱わない。Lean の同じ負例には独立に手書きした型付き入力か、受理対照から最小の一箇所を変えた明示の変換と期待を与える。比較で確かめていない元ソースまで受理の一致に数えない。

開始版の `Interval.ReportFlow.view` は `Report.sharedFlow type .unknown` を返し、`returned` の所属は全値について成立する保守的な近似である。`BudgetAnalysis.expr` の return は子の `abrupt` で正常成分を落とし、返却値を保存しない。既定の定理から点区間の一致は得られない。D64/D65 の接続には、Lean が同じ予算走査で得た return の近似と従来の正常・失敗・到達・会計の保証をともに示す。書き手だけで return を補って両側を同じ値にする処置は失敗とする。[署名 C11〜C12](signatures.md#3-区間の必須欄)

## 5. 設計者の判断

| 判断 | 推す案と理由 |
|---|---|
| J50-1 交換と版（U05） | 2026-11-21 の決定により corpus 19・table 10・coverage 8。C19 の必須欄と全件表への参照を照合する。16と17の基準の食い違いは履歴に残し、新版の接続後に17・18の読者を撤去する。過去の出力を再実行しない |
| J50-2 証明書の作り方 | 【決定】2026-11-21、設計者は案 B を採った。Lean の実入口が要る問い合わせを交換に書き出し、Rust の解き手が答え、Lean が証明書の表を使って同じ入力を実入口で検査し直す |
| J50-3 混在のラムダの受理 | まず今の規則で Lean の Γ と対応させる。対応に規則変更を要し、R40.14c と同じ制限を採る案を検討する場合は独立に諮る。対象、補っていた型注釈、拒否の候補符号 E0474/E0407、型を明記する等の回避例を添える。同じスロットを使う呼び出しの実用への影響を見て決める |
| J50-4 比較で見つけた差の処置 | 表・来歴・観測の差を直す。既決の形を Lean の実入口が断る場合は Lean 先行で接続を補う案を推す。静的に断る案は、この問いの回答から一律に導かない。形ごとに受理と拒否の例・実用への影響・符号を独立に提示し、設計者の判断を得る |
| J50-5 診断の符号と文言 | E0474・E0519 等の現行の符号・一次位置と理由を保存する。新規の符号・文言と起点差警告、W0405 の衝突、check report の版は R60 で決める。inventory 5・意味ハッシュ5・derive 記録3は独立の読者の現行契約を使う |
| J50-6 外部の観測 | 有限表と抽象応答で、外部の照合・型・効果・応答の型を検査する案を推す。実 IO・ABI の評価を決定的な値として比べると、ここで照合できる意味が変わる |
| J50-7 全比較の分割 | 段と全入力の半開区間を別機で実行する案を推す。定義単位に切ると準備・鍵・参照が変わる。通常の per-input 制限60秒を維持し、F-LOCAL で不足が見えた場合に対象、上限、実行時間を再提示する |
| J50-8 段末のレビュー担当 | Lean の実入口を読める独立の Claude を推す。R30/R40 では別の担当の依頼受付が止まった。段末の担当は設計者が決める。群・処置と取りまとめは Claude |
| J50-9 区間の返却の強化 | `BudgetAnalysis` の同じ走査で全幅の返却の近似を出す。旧の保守的な所属と新しい返却の所属を併記し、予算・到達・失敗を保つ。開いた本体を扱うため、閉じた例の具象評価だけでは足りない |
| J50-10 600秒の終了状態 | 所定の `budget-whole-inner` 1行だけに、独立承認で `notComparable` を認める案を推す。元の記録では Rust が E0519 で拒否したため、候補でも同じ拒否を確かめれば、この入力は Lean 側の判定によらず P1 の反例にならない。短い試行から負荷の増大は見えるが600秒満了の実装上の原因は未確定である。Lean の実装の不具合が判明した場合はこの案を再検討する。例えば他の全行が通りこの1件だけ600秒に達した場合、承認前は F-CONN 終了1。事前に鍵・E0519・予算・証拠が承認され、それ以外の失敗が0なら終了0、比較不能1、実行結果は timeout と記録する。期待の打切りが現れず通常の結果が返った場合も旧期待のままでは終了1。新しい結果を独立に判断する |
| J50-11 比較不能が残る段の受け入れ | F-CONN の終了0と段の受け入れを別に判断する案を推す。既決の観測境界についてのみ、比較不能の個々の対象と保証・残る確認を再点検して段の受け入れを検討する。例えば J50-10 の1件でも未承認の境界が残れば段を閉じない |
| J50-12 比較用の公開 API | 比較専用の Cargo 機能 `formal-exchange` を既定で無効とする。J50-2 の応答の受け口と、R50.21 の一入力の比較サブコマンドをこの機能で有効にする。C10 の公開 struct への必須欄追加は利用者の struct リテラルに影響するため、局所の観測で取得できるかを A で確かめる |
| J50-13 括弧の変種の自動生成 | R50.15 の固定対照を F-CONN に入れる。追加の自動生成は、受理済みの篩付き golden の対象 N 呼び出しへ、頭のみ・引数のみ・両方入れ子の最大3N件を足す案。増分は生成時間＋3N×F-LOCAL の対象一件の時間（配布・RSS を別記）。N と負荷が分かるまでこの追加を割り当てない案を推す。見込みが出れば既定の F-CONN へ含めるかを設計者に問う |
| J50-14 区間の交換版 | C11/C12 の区間 corpus・報告・観測の関係する版を v2 にする。正常と返却の六幅の必須欄を持つ資料だと読者が判定でき、以前の欄欠けを成功に数えない。返却の近似そのものは J50-9 で判断する |
| J50-15 比較の計画・結果の版 | C14〜C17 の計画・部分結果・集約の新しい文書は v1、Lean のバッチ報告は v2 を推す。旧報告に無い実際の判定、期待訂正の鎖、区間・ハッシュを読者が必須欄として照合できる。終了状態の契約は J50-10 で判断する |
| J50-16 F-CONN の実行・別機の割り当て | F-LOCAL の結果でメモリと一入力当たりの時間を見たうえで、高負荷の表層段を手元と速い別機に配分する。実 CLI は生成した機械へ置き、軽い段は空いた別機に置く案を推す。余裕のない機械に高 RSS の段を置くと完走の見込みが下がる。回数・所要・割り当ての承認は F-CONN の前に行う |
| J50-17 既存枠の残額と見込みの更新 | K10 の回帰・全比較の準備の枠から共通台本の3〜4時間だけを先に使う案を推す。K10 の残る準備と外部 Rust の枠を保ち、共通の不足を明記する。外部の見込みが A の結果で固まってから plan 全体の更新を判断する。[枠との照合](units.md#既存枠との照合) |

J50-10 の根拠は、[既定予算の入力と600秒の実行記録](../r30/r30.33/results.md#続き6d4f-の署名と既定予算の比較2026-11-18) にある。64・512 個の At の短い試行は約3.3秒・26.3秒、既定予算の全体超過の行は600.011秒で打ち切られ、Lean の受理・拒否の報告が得られなかった。

### J50-2 の選択肢

案 A は、処理系が採用した証明書を Lean の鍵に写す方式である。R50.09a の局所試行では、record `R(a: x, b: y)` の全体の篩について、処理系は欄ごとに二葉を採り、Lean は二つの欄の射影を含む連言を一件で問い合わせた。二つの証明を `cases` で結んだ候補は Lean の実入口で拒否された。 `need(xs: [x])` では、処理系が要素の型の葉を採り、Lean が外からの証明書を求めたのは値の照会だった。明示 `return` の一対一の例にも、処理系にだけ末尾の `True` があり、順序付き前提に差があった。案 A を続けるには、鍵の変換に加えて、前提の付け替え、証明の合成、処理系に採用葉のない照会への応答が要る。 [R50.09a の材料](r50.09a/results.md#j50-2-の材料)

案 B では、Lean の収集専用の走査が証明書の要る箇所を保留にし、後続の箇所と残りの定義・実装を一回で辿る。Rust が返した証明書を Lean が検査し、未変更の実入口が同じ入力を判定する。先行の証明書によって次の問い合わせの内容が変わるときだけ応答を繰り返す。P1 で必要な証拠は Rust が受理した入力について Lean の実入口が受理したことであり、Rust だけが採用した葉の再生を受け入れ条件に含める必要はない。 [C1〜C4](signatures.md#1-証明書)

record の欄の射影は、両案とも解き手の拡張を要する。R50.09a で同じ14前提と4整数スロットの Lean の照会を解いたときは、既定上限で `Unproved(UnsupportedKey)` だった。R50.09b は本番と比較の共通の解き手を広げる。既定構成で新しく受理する形と E0519 で断る形を列挙し、前者を F-CONN の P1 の必須入力にする。比較用に立てた照会は、分解や前提数が変わるため、操作上限を本番の照会の暫定10倍とする。比較用上限を超えた Rust 受理の入力は P1 候補である。本番の上限と E0519 の契約は維持する。 [R50.09b の本番の完了条件](units.md#r5009b-の本番の完了条件)

### 一つのプログラムを検査する道具

2026-11-21、設計者は、Rust と Lean の不具合を切り分けるために一つのプログラムの静的な判定を並べる道具を R50 で作ると決めた。群 E の後に R50.21 を置く。比較機能付きの `benitoite` のサブコマンドが Lean のビルド済み実行ファイルを呼ぶ。macOS と Linux で Lean の実行ファイルの依存を調べ、両ツールチェーンなしで動かす。 [道具の契約](signatures.md#5-一つのプログラムを検査する道具)

## 6. 段の完了と引き渡し

| 入口 | 段末の判定 |
|---|---|
| `desugarDiff` | 利用者・標準本体の型・効果・脱糖の一致。取得関数の旧差と依存の一時許可は0。外部呼出し・非穴式の評価順・消去の境界を独立期待で確かめる |
| `builtinCheck` | 完成表へ対応する実表で、発行と操作の所属・差し引きの対照、宣言と登録、外部の名目型、範囲署名、変性、鍵と名前の照合。未形成・未知名・未収束の未処置は0 |
| `coverageDiff`／`coverageProgramDiff` | 独立の通常・view と、型付け済みの case。篩で不可能な腕の検査、外部型を含む元定義、期待しない不一致は0 |
| `surfaceCheck`／`surfaceCheckAll` | Rust が受理した各入力で照会・応答・実入口の再検査を完了し、同じ標準表・必須判定・比較上限で元入力全体と定義・実装を比較する。R50.09b の新規受理とバッチの追加照会を全件確認する。処理系だけの受理、未処置の P1 候補、未処置の準備失敗・unknown は0。証明書の無い対照、既知の狭さ、既決の比較不能は各々の理由と件数を保存 |
| `intervalDiff` と VM、独立交換 | identity/manifest/range/vm の全元定義・別本体、正常/return と全幅、評価・到達、非 Top、失敗、予算、位置、VM の番兵が指定の期待を満たす。外部型、区間の依存関数の理由は0 |
| 台本と manifest | 旧入口の負例と件数、各部分の元結果と SHA-256、全キーの集約と読み戻しに成功。先の比較の不一致を集約器で一致へ移さない |
| 一入力の比較 | 群 E 後に比較用 CLI を完成し、macOS と Linux の配布形で静的な受理と拒否、位置・理由と照会・応答を確認する |
| R60/R70/K10 へ | R60 は診断・位置・既知の差と現行の版、R70 は元の指定・形・root・依存・有効な上限の一覧、K10 は関係状態と影響段の判定を使う |

R50 の担当の主な決定は D06（証明書）、D07〜D16（有限述語・変性・型付け）、D21（値域）、D27（脱糖・網羅性・消去）、D30（区間の接続）、D50（EntrySpec）、D53〜D58（起点・σ）、D64〜D68（return と外部）、D71（範囲・篩・外部の原因を分ける停止条件）である。対応する DET は `decisions.md` の DET-L と DET-R の否定の制限に従う。J70-1〜5 と R30/R40 の設計者の変更をその上に適用する。W0405・起点差の表示と設定の規則は D62、D69/D70、U05/U09 に従って後の担当へ渡す。[決定と義務の対応](../decisions.md)

## 7. 起動単位・検査・証拠

[起動単位](units.md)・[完全署名と形式](signatures.md)・[検査と分割](checks.md)・[義務の対応](obligations.md)・[証明書の鍵](certificate-keys.md)を起動依頼に添える。本文の計画と署名は実装の指定案である。基準との差で実際に変更される宣言・言明・読者を先に照合し、設計変更を伴う新しい事実が出たときは該当作業を止めて出し直す。

現計画に値の確保・保持や VM の安全点を変える単位は無い。VM の地点に対する試験用の計装と既存 CLI の評価を R50.12〜.14 に割り当てる。実装中にヒープ・安全点の変更が必要になった場合の検査は [検査の例外](checks.md#5-検査の停止と再確認) に従う。
