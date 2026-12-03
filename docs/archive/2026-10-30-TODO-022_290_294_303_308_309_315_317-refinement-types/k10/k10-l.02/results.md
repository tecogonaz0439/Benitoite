# K10-L.02　Lean の本体別の証明上限

基準は `a46ab53d6943482d6bf638c64dca91aa55b6ad89`、枝は `m014/k10-l.02` である。S06・S07 の上限の割当と局所対照を実装した。取りまとめが mpgz690edgew で変更モジュールと既存の健全性定理をビルドした。局所対照は一回目の構文の誤りを直したが、実行結果はまだ確認していない。

## 変更した定義

| 定義 | 変更と理由 |
|---|---|
| `Exchange.CheckInput.bodyProofSteps`、`prepareCheckedParts` | 標準本体を追加する前の利用者材料を使う。関数は本体の形成と同じ `functionKey` の結果、メソッドは正規化後の実装名とメソッド名の組を鍵にする。照会や証明書の有無は読まない。選択済みの値と鍵の一覧を同じ表から作るため、選択済みの鍵に値がない状態はこの形成では生じない。 |
| `Check.Input` | S06 の `selectedProofFunctions : List FunName := []` と `selectedProofMethods : List (ImplName × MethName) := []` を加えた。上限は従来の `functionSteps` と `methodSteps` に設定する。 |
| `CertificateScan.withInheritedLimit` | CLI の継承指定は独立材料の未指定分にだけ適用する。本体で選択済みの実効値と標準固定表は保持する。 |
| `CertificateScan.comparisonInput`、`comparisonDefinition`、`collectWith` | 既存の倍率処理を変更せず、割当後の値を渡す。比較入口では表の値と関数の属性をそれぞれ一度換算し、個々の本体の検査では属性があればその値を優先する。走査では元の値と倍率から照会の上限を一度求める。どちらも積を u64 の最大値で止める。標準の固定本体の倍率は 1 である。 |

同じ本体の鍵が二度出れば、片方が独立材料の未指定であっても拒否する。メソッドの実装名の欠落も拒否する。実装・クラス・メソッドの宣言が実在するかは既存の `Input.validateMethodRanges` が確かめる。標準の鍵を利用者本体が使う場合は正規化または形成で拒否する。生成アクセサ・テスター、上位クラス用の単位は実効値の表に含めない。

版付きの読者は欄の欠落を拒み、明示の `null` だけを独立材料の継承として読む。Rust が生成した利用者本体の `null` を生成直後に拒む条件は S04 の writer 側に残る。Lean 内部で直接組み立てる未指定の材料でも継承を保つ。標準の採取資料など、実効値の欄を持たず関数属性だけを直接組み立てる既存例では、引き続き `Def.proofSteps` が優先される。実装メソッドの明示属性の許可は扱っていない。

## 予算を読む箇所

| 区分 | 上限の使用先 |
|---|---|
| 前処理 | `prepareCheckedParts` は表を形成する。`Parts.prepared` の述語行の形成、Scope の必須判定とその予算、Rust の固定予算は変更していない。 |
| 枝の事実 | `branchProofs` が候補の証明書を `q.proofSteps` で検査する。走査の `CertificateDraftCheck` は同じ上限を `CertificateScan.factsEntailed` と `proofDraft` に渡す。元の入口も独立の再検査で同じ本体の上限を使う。 |
| 必須の葉 | 関数の `bodyResult`、メソッドの `methodInput` から渡った上限は、引数の篩や部分型の証明書を検査する `LogicCertificate.result` と `checkAccounted` が読む。直接呼び出しでも、この照会の上限は呼び出し元本体の値である。K10/K11 の値・部分型・結果の鍵の計算は変更していない。 |

J-K10-9 の決定 (c) に従い、探索・候補の採否・証明書検査の予算の決め方は変更していない。主定理の前提・結論、項の規則、Scope の予算、公開の属性も変更していない。局所の操作列は Lean の検査入口だけの対照であり、Rust の実作業との手数の一致や P1 の採否を示さない。

## 対照の期待

`formal/Benitoite/Exchange/BodyProofStepsExamples.lean` は corpus 20 と table 10 二文書を組み立て、本番と同じ読取、正規化、材料形成を使う。通常の準備では独立入力だけが 4,096 を用いる。次の表は、さらに継承の引数 53,000 を指定してから確認する値である。倍率 1 と 10 のそれぞれで、表の値と走査の本体・照会の値を照合する。

| 本体と用途 | 倍率 1 | 倍率 10 |
|---|---:|---:|
| `fn:0`。呼び出される関数。自身の照会なし | 22,000 | 220,000 |
| `fn:1`。入口の明示属性。枝を持つ | 9,000 | 90,000 |
| `fn:2`。入口から継承。依存の `fn:3` を呼ぶ | 17,000 | 170,000 |
| `fn:3`。依存から継承。 `fn:0` を呼ぶ | 100,000 | 1,000,000 |
| `fn:4`。u64 の最大値 | 18,446,744,073,709,551,615 | 18,446,744,073,709,551,615 |
| `fn:5`。独立入力の `null`。照会なし | 53,000 | 530,000 |
| `impl:0 / meth:0`。入口側の実装 | 17,000 | 170,000 |
| `impl:1 / meth:0`。依存側の実装 | 100,000 | 1,000,000 |
| `Benitoite.List.at`。カタログから選んだ標準本体 | 40,960 | 40,960 |

u64 の最大値を倍率に指定する別の対照では、17,000 の関数と 100,000 のメソッドを最大値で止め、標準本体は 40,960 を保つ。実入口の対照では、次の採否を確認する。

| 変える箇所 | 期待 |
|---|---|
| `fn:1` の真の枝の追加事実。照会は本体の直下の式、番号 1 | 妥当な証明書は元の入口で 9,000 手なら受理し、9,001 手ならその本体で予算の停止を報告する。倍率 10 では同じ 9,001 手の証明書を受理する。 |
| `fn:2` から `fn:3` を呼ぶ必須の引数。照会は本体直下の式の値の子 1、番号 0 | 妥当な証明書は元の入口で 17,000 手なら受理し、17,001 手ならその本体で予算の停止を報告する。倍率 10 では同じ 17,001 手の証明書を受理する。範囲外の前提番号を参照する証明書は、操作数が 0 でも両入口で拒否する。 |
| `fn:0` の `effectiveProofSteps` 欄だけを削除 | 版付きの読者が欠落を拒否する。 `null` として継承しない。 |
| 所有者を欠いたメソッド、同じ鍵の関数、同じ実装内の同じメソッドを各一行追加 | それぞれ欠けた所有者、関数鍵の重複、実装とメソッドの組の重複として拒否する。 |
| 標準の束縛 `fn:100` を利用者関数にも割り当てる | 正規化が標準束縛との衝突を拒否する。 |

### 作成時の関門

1. 持ち主の境界は交換から準備する入口と、その出力を読む元の検査・比較の検査である。同じ鍵から得た値と、観察可能な採否・診断を照合する。
2. 継承指定による上書き、メソッド名だけでの検索、呼び出し先の値の使用、照会のない本体の脱落、倍率の二重適用、最大値を超える積、欠落や重複の読み替えを区別する。証明書の妥当性と操作列の長さは別々に変える。
3. L.01 の対照は、読者から返った欄までを確認した。元の入口で 17,001 手の証明書が停止することや比較の同じ照会に 170,000 が届くことは、読者の例では観察できない。負例は同じ入力から一箇所ずつ変える。基準での失敗と修正後の成功はここでは未実行である。
4. 試験用の公開関数、実行フラグ、代用の検査器は加えていない。

## ソースで照合した名前

下表の番号は照合箇所を数えたものである。同じファイルにある関係する定義・型は一行にまとめた。新規の非公開定義は「変更した定義」に記した。

| 番号 | ファイル | 名前と確認したこと |
|---:|---|---|
| 1 | `Exchange/Syntax.lean` | `SurfaceDef.effectiveProofSteps`、`SurfaceDef.implementation`、`SurfaceDef.method`、`Header.proofSteps`。実効値と属性は別欄。 |
| 2 | 同 | `Input`、`Definition`、`Scope.inScope`、`CoreDef`、`MethodEntry`、`ClassEntry`、`ImplEntry`。対照の表層の本体、期待コア、宣言と実装の欄。 |
| 3 | `Exchange/Version.lean` | `V19.readCorpus`、`checkCorpusSurface`、`materialSurface`、`coverageView`。版付きの欄と `null`、版なし材料、パッケージ別の view。 |
| 4 | `Exchange/Convert.lean` | `functionKey`、`SurfaceDef.toSurface`、`Input.operationProgram`、`Input.validateMethodRanges`。関数の鍵と、実装メソッドの既存の確認・属性制限。 |
| 5 | `Exchange/CanonicalNames.lean`、`Exchange/Version.lean` | `V19.Names.rewriteInput`、`V19.rewrite`、`V19.nameFieldKinds`、`V19.StdlibInput.canonicalNames`。書き換える名前欄と書き換えない数値、標準束縛の一覧。 |
| 6 | `Exchange/CheckInput.lean` | `normalizeV19`、`rejectV19Collisions`、`canonicalDocuments`、`canonicalSource`、`addBundledBodies`。正規化、利用者材料と固定本体の順、標準との衝突。 |
| 7 | 同 | `prepareCheckedParts`、`prepareCanonical`、`prepareWithProofSteps`、`Parts.prepared`、`ClassEntry.convert`、`certificateTable`、`defaultProofSteps`。実際の本体と表、既存の継承入口、宣言側の制限、論理証明書の鍵。 |
| 8 | `Exchange/StandardProofs.lean`、`Exchange/StandardBodyBundles/Check.lean` | `StandardProofs.limit`、`StandardProofs.attach`、`accept`、`itemChecks`。固定の 40,960 と、型付きの独立材料に属性だけを置く既存入口。 |
| 9 | `Release/Refinement/Surface/CheckInput.lean`、`CheckMaterials.lean`、`CheckPreparation.lean` | `Check.Input`、`Check.Input.Sound`、`Materials.input`、`CheckPreparation.input`、`CheckPreparation.prepare`。既存の値の関数を検査の入力に保つこと。 |
| 10 | `Release/Refinement/Surface/CertificateScan.lean` | `comparisonLimit`、`comparisonInput`、`comparisonDefinition`、`functionMultiplier`、`methodMultiplier`、`withInheritedLimit`。一回の換算・飽和・固定本体の倍率。 |
| 11 | 同 | `collectWith`、`collect`、`observe`、`collectDefinition`、`collectMethod`、`inTel`、`body`、`ScanResult`、`BodyOutcome`。走査に入るときの本体位置と両方の上限。 |
| 12 | `Release/Refinement/Surface/CheckTables.lean`、`CheckDeclarations.lean`、`CheckOpenDeclarations.lean` | `checkPreparedProgram`、`checkDef`、両側の `definitionInput` と `bodyResult`。関数名で選んだ値と属性の優先・診断。 |
| 13 | `Release/Refinement/Surface/CheckDeclarationBase.lean` | `methodInput`、`checkMethods`、`methodInput_sound`。実装名とメソッド名から選び、同じ表を健全性の言明が読むこと。 |
| 14 | `Release/Refinement/Surface/CheckInfer.lean`、`CheckInferCertificates.lean`、`CertificateDraftInfer.lean` | `Certificates.forInput`、`logicProof`、`logicProofAt`、`inferArg`、`inferValsTel`、`argumentValuePath`、`argumentObligationPath`、`inferExprFuel`、`branchProofs`。直接呼び出しの引数と枝の鍵、探索の上限。 |
| 15 | `Release/Refinement/Surface/CertificateDraftCheck.lean`、`CertificateScanBase.lean`、`CheckSupport.lean`、`CheckNoRangeClauses.lean` | 走査側の `factsEntailed`、`proofDraft`、`Draft.obligations`、元の入口の `factsEntailedAt`、`factsEntailed`、`checkBlockAt`。枝の事実に実際に渡る値と、式への子の位置。 |
| 16 | `Release/Refinement/Surface/CheckSubtyping.lean`、`CheckPropositional.lean`、`CheckEntrypoints.lean`、`Release/Refinement/ProofContract.lean`、`StepAccounting.lean` | `LogicCertificate.result`、`Decision.isProved`、`automatic`、`proofFailure`、`checkAccounted`、`replayProof`、`runActions`、`Action.work`。対照の操作数、妥当性、拒否と停止。 |
| 17 | `SurfaceCheck/Main.lean`、`SurfaceCheck/Batch.lean` | `run`、`runQueries`、`timedCheck`、`runV19`、`checkInput`、`Target.check`。両 CLI の準備と本体・比較入口。 |
| 18 | `Release/Refinement/Surface/CheckAccept.lean`、`Exchange/ProofRecheck.lean`、`Exchange/ProofRecheckSound.lean` | `checkProgramAccepted`、`withCertificates`、`checkTable`、`proofRecheck_sound`、`inheritedPreparation`、`inheritedRecheck`、`inheritedStrict`。両検査の接続と、既存の前提・結論。 |
| 19 | `Exchange/StandardCatalog.lean`、`Exchange/StandardRefinedEntryExamples.lean`、`Exchange/CorpusProofStepsExamples.lean`、`Exchange/ProofSearchExamples.lean`、`Exchange/Observe.lean` | `V19.loadStandardDocument`、`V19.StandardDocument.readInputs`、`V19.StandardDocument.materialize`、`listAtEntry`、`originalEntry`、`document`、`andFalseScan`、`ScopeAcceptanceEntry`。文書、標準束縛、固定の検査例と `#eval` の形。 |
| 20 | `Exchange/CheckInput.lean`、`Exchange/CanonicalNames.lean`、`Exchange/Version.lean`、`SurfaceCheck/Batch.lean`、`Exchange/ProofSearchExamples.lean` | 既存の `List.any`、`contains`、`reverse`、`filterMap`、`lookup`、`find?`、`idxOf`、`replicate`、`Option.map`、`getD`、`bind`、`Json.getObjValAs?`、`getObj?`、`toArray`、`setObjVal!`、`Except.mapError`、`IO.ofExcept` の使用形。 |

## 検査と申し送り

| 手順 | コマンドと対象 | 実施状況・見込み |
|---|---|---|
| 基準照合 | `git rev-parse HEAD`、`git branch --show-current` | 手元で終了 0、指定と一致。外側の時間は 1 秒未満。 |
| 静的な確認 | `git diff --check`、`git status --short`、`python3 -B` で新規二ファイルの行末と記録の点検、局所ビルドの import と固定カタログの照合 | 手元で終了 0。各呼出しの外側の時間は 1 秒未満。Lean の型検査ではない。 |
| 変更モジュールと健全性のコンパイル | `cd formal` の後、`lake build +Benitoite.Exchange.StandardCatalog` と `lake build +Benitoite.Exchange.ProofRecheckSound` を順に実行した。前者に準備と上限の表の三変更を含み、後者で再検査の既存定理を確認した。 | mpgz690edgew。順に終了 0、外側の時間は 295 秒と 6 秒。ログは `<tmp>/build-1/`。 |
| 局所の対照 | 同じ `formal` で `lake env lean -M 12288 Benitoite/Exchange/BodyProofStepsExamples.lean`。割当、停止・拒否、倍率と上限を確認する。 | mpgz690edgew。一回目は終了 1、外側の時間は秒単位の記録で 0 秒。出力は `<tmp>/build-1/example.log`。修正後は未実行で、所要は不明。出力は `<tmp>/build-2/` に置く。 |
| 群 A の受け入れ | 実装メソッドの明示属性と旧 fixture を移行した後、既定ビルド・公理監査・定義と言明と仮定の独立レビュー・01-12 の写しの照合を行う。 | L.04 と L.03 の割り当て。既定ビルドは既存キャッシュがあれば数分、公理監査は既往 1〜5 分、レビューの見込みは不明。[検査の割り当て](../checks.md#局所作業末群末) |

最大常駐量は未取得（計画上の非採取）。義務 O016・O027・O118 に関するこの単位の証拠は上限の割当と局所入口の対照に限る。群末の既定ビルド、公理監査、独立レビューと受け入れは未完である。J-K10-9 の 24 入力は実際の Rust の設定と照合する後続の作業であり、この対照で代用しない。

### 一回目のビルドと対照の修正

`<tmp>/build-1/status` と三つのログを照合した。二つのモジュールのビルドは成功した。対照ファイルの 60 行 60 列では `unexpected identifier; expected '}'`、211 行の `#eval` では `sorry` 公理への依存による評価中止が報告された。この実行では対照の本体には到達していない。

60 行の入れ子の構造体リテラルは、開き括弧と同じ行に `patterns` と `hosts` を置き、次の `limits` をそれらより浅い列に置いていた。欄名は正しいが、次の欄として読めない配置であった。構造体リテラルを型付きの局所束縛 `scopeEntry : ScopeAcceptanceEntry` に分け、同じ階層の欄を同じ字下げに揃えた。`Input.scopeAcceptance` には従来と同じ値を `toJson` で渡す。対照の入力値や期待は変えていない。

`#eval` は直接 `fixture` を読み、そこから材料を作る `prepared` も `fixture` を参照する。この依存と、ログに構文の失敗が先に出ていることから、211 行の評価中止は `fixture` の構文の誤りから派生したものと判断した。`#eval` はそのままとし、修正後に二つの診断が消えることは再実行で確認する。

欄名は、`Exchange/Syntax.lean` の `Input.scopeAcceptance`、`Exchange/Observe.lean` の `ScopeAcceptanceEntry.patterns`・`hosts`・`limits` とその `ToJson`、`Surface/ScopeState.lean` の `Limits.body`・`whole` と `Cap.operations`・`items` で照合した。例の残りの構造体式も、`Syntax.lean` の `Header`・`Definition`・`SurfaceDef`・`CoreDef`・`ClassEntry`・`MethodEntry`・`ImplEntry`・`Input` と、`Surface/CheckInput.lean` の `Check.Input.logicCertificates` に照らして点検した。名前を書かずに構成する欄の順は、`Exchange/Version.lean` の `V19.StdlibInput`・`V19.FunctionRef` と `Exchange/RefinedJson.lean` の `LogicCertificateEntry` で確認した。同じ構造体の中で後続の欄を先頭の欄より浅く置いた箇所はほかになかった。

手元では `git diff --check` と二ファイルの行末の確認が終了 0（いずれも 1 秒未満）で、Lean は起動していない。前回成功した二対象のソースには変更がないため、取りまとめは例だけ再実行する。

## 二回目の実行（取りまとめ、mpgz690edgew）

統合の枝の先頭 `a46ab53d6` の取り出しに L.02b の直しを写し、`lake env lean -M 12288 Benitoite/Exchange/BodyProofStepsExamples.lean` は終了 0 だった（ビルドの成果物は一回目のもの。`StandardCatalog` 295 秒・`ProofRecheckSound` 6 秒、ともに終了 0）。割り当ての 18 行（倍率 1 と 10 の各 9 本体）は期待どおりで、採否の対照（9,001 手の枝の事実と 17,001 手の必須の引数が倍率 1 で停止し倍率 10 で受理）と、欄・所有者の欠け、鍵の重複、標準の固定の束縛との衝突の拒否も期待どおりだった（[evidence/example.log](evidence/example.log)）。不正な証明書を両入口で拒否する対照は、例のファイルの 207〜209 行の `require` で検査され、失敗すれば評価が止まる形なので、終了 0 で通ったと判断した（出力の行は出さない）。

| 単位 | 担当 | 外側の時間 |
|---|---|---:|
| K10-L.02 | Codex（GPT-6.2-Sol、high） | 761 秒 |
| K10-L.02b（例の構文の誤りの直し） | Codex（同じセッションの続き） | 114 秒 |
