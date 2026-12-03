# R50-L.06ap の局所検査と引渡し

基準 B_WORK は `41431f5870b2cbf61846a64584bc7be2545a6ba7`（`m014/r50-l.06ap`）である。群 C の受け入れは保留である。現行カタログ識別子で六入口の正例・旧版の拒否を確かめた。実ソース由来の `request-in` と `ranged-valid` は現行の表層の入口で拒否された。リポジトリにある独立入力には更新前のカタログ識別子が残る。[単位表](../units.md#4-lean-先行と-r50-l06-の共同作業)・[合わせの記録](../r50-merge-int/results.md)

変更したファイルは本記録と [07-04](../../../../design/07-quality/07-04-formal-semantics.md#交換の形式の版) の二つである。07-04 に新版の読者、標準カタログと組込み表、区間の版の差、ビルド時の `sha256sum` を記した。Lean・Rust・台本・fixture・01-12 の差分は 0 件である。

## 完了条件と検査

`L` は `<repo>/formal` で、`LAKE_LOCK_DIR` を指定し、取りまとめの `lake-locked.sh codex-r50` を呼ぶ。以下で `T` は一時ディレクトリ、`B` は既定ビルドの実行ファイルのディレクトリ、`C` は合わせの標準本体の採取三文書、`D` は該当入力の採取先を指す。既定ビルドは `lakefile.toml` の `-M 12288` を使った。ファイル単体の Lean の実行にも同じ値を指定した。

| 完了条件 | コマンドと結果 |
|---|---|
| 既定ビルド | `L build` は終了 0、`Build completed successfully (2721 jobs).`、`wait=0s run=0s rc=0`。エラー、`declaration uses 'sorry'`、`sorryAx` は各 0 件。出力 386,828 バイト、SHA-256 は `dc9db49bd283862d699b92f662dbcace0c10539505b750d9990ea28c70c01e74`。 |
| 六入口の新版の正例と旧版拒否 | `python3 -B formal/tests/test_try_exchange.py` で下記の 3 メソッドを指定した。元の fixture は終了 1、`FAILED (failures=37)`。三文書のカタログのハッシュを現行値に揃えた一時コピーでは終了 0、`Ran 3 tests in 398.154s`、`OK`。 |
| 標準の宣言と全件表 | `L env lean -M 12288 T/Catalog.lean` は終了 0、`catalog coverage: (583, 583, [], [])` と実入口の `accepted: 602 catalog, internal and supplemental composed keys`。閉包に必要な `Process.exit` を外すと `builtin operation membership mismatch: Process.Exit`。 `File.Read` の所属列は検査器と完成表で一致した。 `Map.replaceValues` と `%Map.replaceValues` の登録・署名・応答の対照も通った。 `L env lean -M 12288 --run T/SigDiffAll.lean C` は終了 0、`rows=121 agree=121 differ=0 []`。 |
| 標準の対象内の本体 | 八束が終了 0、対象内 550 行を実現し、528 行を受理した。残る 22 行は証明書待ち。 `L env lean -M 12288 --run T/Ledger.lean C` は終了 0、`capture=552 assigned=550 duplicates=0 missing=0 outside=2 groups=84 parents=14 core=103`。 |
| 構成の定理・旧保証の埋込み・脱糖の型の保存 | `L env lean -M 12288 T/Axioms.lean` は終了 0。113 宣言の依存は `propext`・`Classical.choice`・`Quot.sound` の範囲であり、`sorryAx` と許可外の公理は各 0 件。公開の進行・保存・列の保存・実行関数の健全性・エフェクト・対象の健全性は `Config` の言明である。 `nonresource_guarantees` は旧応答と資源から独立した状態で旧保証を導く。 `Surface.desugar_typed`・`HasTypeQ.desugar`・`HasBlockQ.desugar` は型付けられた表層と本体の脱糖先を型付ける。 |
| 実入口の定理 | `git show` で L.06an の `b17605652` と B_WORK の宣言を比較した。 `checkCanonical_linked_transfer`・`checkCanonical_complete_sound`・`checkCanonical_resource_sound`・`checkCanonical_simulation` の四言明は一致した。`checkCanonical_complete_sound` と `checkCanonical_resource_sound` は同じ `P`・完成表 `B`・`CompletedResponseContract P B reply` を取り、前者は核の整形式・型・効果と組込みの信頼条件・対象の一致、後者は状態付き応答での `ProgramGuarantees` を与える。篩の模倣は `CompletedSimulationResponseContract` と main の宣言・開始条件の下で、対応する事象列を持つ有限実行の終端観測と資源表、非停止の選択を両方向に対応させる。 |
| 資源の観測 | `L env python3 -B tests/test_resource_trace.py --traces tests/resource_trace_v1 --report T/resource-trace-report.json -- lean -M 12288 --run tests/resource_trace.lean` は終了 0、`3 traces, 15 rows accepted; 23 mutations rejected`。File の明示 close と、解放済みの自動解放の公開事象 0 件、HTTP の二重応答と解放を含む。報告は 6,514 バイト、SHA-256 は `e5527d5d57ce519599c6ffb5acaa53ee091b646b7581609147927b366b29a315`。 |
| C19 の観測と範囲付き操作 | 下記の六入力を `B/surfaceCheck D/effects-corpus.json D/effects-builtins.json D/effects-stdlib.json effects NAME T/NAME.json` で確認した。発行と差し引きの 4 例は一致した。範囲付き操作の正例と負例は同じ署名の拒否に達したため、範囲の判定の対照は未成立である。 |

### 六入口の正例と版の拒否

実行したメソッドは `TryExchangeTests.test_six_entries_accept_new_try_information`、`TryExchangeTests.test_current_input_and_old_version_refusal`、`TryExchangeTests.test_old_document_shape_is_refused_by_version` である。元の fixture では正例 5 件、版だけを変えた対照 16 件、旧版の形の対照 16 件が失敗した。たとえば `surfaceCheckAll` は stdlib 9 を渡したとき `unsupported stdlib exchange version: 9; regenerate with version 10` より先に、変更していない corpus を `corpus standard table identity mismatch` で拒否した。

再実行では、試験台本と fixture を一時ディレクトリに写し、実行ファイルは B_WORK の既定ビルドのものを使った。 `corpus19.json`・`builtins.json`・`stdlib.json` の `standardTable.digest` だけを `28f39c9621fbe0bd90a3c60002f1f98ea7831d92b4be9dc2dea2dbca9c6632a8` から現行カタログの `45b70f67be1c903bea1656e82fac7ebc27d5ad8a510aa3db8e31873d37c456b5` へ変えた。残る本文と期待は元の試験と一致する。[try の固定例と期待](../../../../../formal/tests/test_try_exchange.py)・[カタログの識別子](../../../../../formal/Benitoite/Exchange/StandardDigest.lean)

| 入口 | 現行識別子での固定期待との照合 |
|---|---|
| `desugarDiff` | 終了 0、`matched=11, mismatched=0, outside=0, excluded=0`。 |
| `builtinCheck` | 終了 0、`checkedInputs=1, nonconvergedCount=0, summaryMismatchCount=0, errors=[]`。table 10 の要約の伝送はなく、要約の照合 0 件は要約の一致の証拠に数えない。 |
| `coverageDiff`・`coverageProgramDiff` | それぞれ終了 0、`matched=2, mismatched=0, fuelExhausted=0`。入力は coverage 8、後者は builtins table 10 も読む。 |
| `surfaceCheck` | 終了 0、`result={"ok":true}`。 |
| `surfaceCheckAll` | 終了 0、`matched=12, mismatched=0, outOfScope=0, q11=0, lazyRestriction=0, preparationFailure=0`。 |
| 版だけを変えた対照 28 件・旧版の形の対照 26 件 | 全件が終了 2。版 17・18、表 8・9、網羅性 7 を `unsupported … exchange version: …; regenerate with version …` で拒否した。 `surfaceCheckAll` は同じ文言を報告の `preparationErrors` に書き、`preparationFailure=1` を返した。 |

旧読者と旧版の起動参照は、L.06am と同じ `git grep` で再照合した。該当は `Version.lean` が使う現行の版定数 1 行と、三つの manifest に残る `sidecarVersion` の欄だけであった。カタログの SHA-256 は `90c210ab4` で変わった。 `rg -l <旧ハッシュ> formal/tests` は、固定文書と試験台本を含む 21 ファイルを返した。元の fixture での失敗は、版拒否の回帰とは分けて扱う。[L.06am「完了条件」](../r50-l.06am/results.md#完了条件)

### 標準の採取と八つの束

合わせと同じ採取資料を使用した。三文書のバイト数と SHA-256 は合わせの記録の「採取資料」と一致した。資料は `supplementalData` の標準 data の 67 対応を持つ。正規名の準備では `Regex.Pattern` と `Regex.Match` をカタログの不透明型名へ写す。[合わせの記録「採取資料」](../r50-merge-int/results.md#採取資料)・[名前の写し](../../../../../formal/Benitoite/Exchange/CanonicalNames.lean)・[採取の書き手](../../../../../crates/benitoite/tests/desugar_export/exchange.rs)

合わせと同じ `RunBundles.lean` をコピーした一時プロジェクトから B_WORK の `formal/` を参照し、`L -d T/native build runBundles` を実行した。終了 0、`Build completed successfully (2327 jobs).`、実行 7 秒。各束について `L env T/native/.lake/build/bin/runBundles N C` を実行した。台帳、全署名、実入口のカタログ照合も合わせの台本を使った。カタログ照合の正例は現行識別子に揃えた try の三文書である。[合わせの記録「束の検査」](../r50-merge-int/results.md#束の検査)・[八つの束の固定期待](../r50-l.06ak/results.md#完了条件と全件の台帳)・[束・台帳の台本](../r50-l.06ak/results.md#局所検査の台本)・[全署名の照合の台本](../r50-l.06g2/results.md#計画からのずれと申し送り)

| 束 | 実現 | 受理 | 証明書待ち | 閉包の本体 | 旧核の署名一致 | 実行秒数 | 終了 |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 64 | 60 | 4 | 74 | 9 | 145 | 0 |
| 2 | 72 | 72 | 0 | 82 | 27 | 173 | 0 |
| 3 | 68 | 59 | 9 | 80 | 25 | 135 | 0 |
| 4 | 75 | 70 | 5 | 75 | 20 | 63 | 0 |
| 5 | 54 | 54 | 0 | 86 | 15 | 153 | 0 |
| 6 | 70 | 67 | 3 | 109 | 4 | 135 | 0 |
| 7 | 76 | 76 | 0 | 80 | 0 | 88 | 0 |
| 8 | 71 | 70 | 1 | 75 | 3 | 84 | 0 |
| 計 | 550 | 528 | 22 | — | 103 | — | — |

全八束で `agrees with the bundle file: true` と `negatives as expected: true` を得た。負例は計 23 件である。時刻・所要を除く各束の出力は合わせの実行と一致し、証明書待ちの鍵と位置は下表と一致した。対象外の 2 行は `Http.serve` と `serveLoop` である。対応する依存は `TaskGroup.open` と `TaskGroup.spawn` である。[対象外の本体](../r50-l.06ak/results.md#対象外の本体)

### 証明書を待つ本体と束 7 の正負例

証明書待ちの理由は全 22 行で `type or certificate check failed` である。位置は束の全行を置いた検査での位置である。[R50-L.06ak「項目ごとの判定で拒否された行」](../r50-l.06ak/results.md#項目ごとの判定で拒否された行)

| 束 | 入力鍵 | 採取名 | 位置 |
|---:|---|---|---|
| 1 | `fn:973` | `Property.integer` | `[0, 29, 1]` |
| 1 | `fn:980` | `listOfLengthFrom` | `[0, 36, 1]` |
| 1 | `fn:981` | `Property.listOfLength` | `[0, 37, 1]` |
| 1 | `fn:982` | `Property.stringOfLength` | `[0, 38, 1]` |
| 3 | `fn:160` | `List.map` | `[0, 0, 1]` |
| 3 | `fn:161` | `mapFrom` | `[0, 1, 1]` |
| 3 | `fn:162` | `List.filter` | `[0, 2, 1]` |
| 3 | `fn:163` | `filterFrom` | `[0, 3, 1]` |
| 3 | `fn:1184` | `NonEmptyList.fromList` | `[0, 41, 1]` |
| 3 | `fn:1187` | `NonEmptyList.tail` | `[0, 44, 1]` |
| 3 | `fn:1188` | `NonEmptyList.map` | `[0, 45, 1]` |
| 3 | `fn:202` | `Set.map` | `[0, 15, 1]` |
| 3 | `fn:203` | `Set.filter` | `[0, 16, 1]` |
| 4 | `fn:1149` | `Range.checkInteger` | `[0, 6, 1]` |
| 4 | `fn:1162` | `Range.checkLength` | `[0, 10, 1]` |
| 4 | `fn:1165` | `Range.checkedLength` | `[0, 13, 1]` |
| 4 | `fn:1166` | `Range.lengthValues` | `[0, 14, 1]` |
| 4 | `fn:1173` | `Range.checkIndex` | `[0, 15, 1]` |
| 6 | `fn:187` | `Map.map` | `[0, 0, 1]` |
| 6 | `fn:188` | `Map.filter` | `[0, 1, 1]` |
| 6 | `fn:1128` | `Scope.checkEndpoint` | `[0, 40, 1]` |
| 8 | `fn:1174` | `Range.indexValue` | `[0, 11, 1]` |

束 7 は `rejectExtraFrom`（`fn:916`）の分岐に、固定の証明書 2 件を渡して 76 行を受理した。証明書を外した対照は `[0, 11, 1] type or certificate check failed` で拒否した。[R50-L.06ak「束 7 の証明書」](../r50-l.06ak/results.md#束-7-の証明書)・[固定の証明書の台本](../r50-l.06ak/results.md#runbundle7lean)

| 束 | 本体 | 分岐 | 位置 | 番号 |
|---:|---|---|---|---:|
| 7 | `fn:916` | 真 | `[0, 11, 1, 0, 0, 1, 1, 0, 0]` | 1 |
| 7 | `fn:916` | 偽 | `[0, 11, 1, 0, 0, 1, 1, 0, 0]` | 5 |

### C19 の発行・差し引きと範囲付き操作

合わせで採取済みの `effects-{corpus,builtins,stdlib}.json` を使用した。 `ranged-valid` の書き手は元ソースの Rust の型検査とコア検査の成功を要求し、`ranged-rejected` は許可範囲を変えた元ソースに Rust の E0519 を要求する。現行の `surfaceCheck` では両方とも本体 `probe (fn:45)` の `op:44`（`fetch`）の位置 `[0,0,1,0]` で先に拒否された。[書き出しの固定期待](../../../../../crates/benitoite/tests/desugar_export/named.rs#L1706)・[R50.08c「新版の実入口での正負例」](../r50.08c/results.md#新版の実入口での正負例)

| 入力 | 終了と報告 |
|---|---|
| `environment-complete`・`environment-unused-issuer` | 終了 0、`result.ok=true`。両側で発行の所属あり、差し引きなし。観測位置は `probe (fn:43)/[0,0,1,0]`。 |
| `ordinary-complete` | 終了 0、`result.ok=true`。両側で発行の所属なし、差し引きあり。 |
| `ordinary-partial` | 終了 0、`result.ok=true`。両側で発行の所属なし、差し引きなし。 |
| `ranged-valid`・`ranged-rejected` | 各終了 1、`{"path":[0,0,1,0],"reason":"call signature is invalid"}`。正例の型検査と負例の拒否理由の照合は未達。 |

`L env lean -M 12288 --run T/EntryHeads.lean D_request D_effects` は終了 0、実行 19 秒。六入口と同じ `readInputs`・`normalizeV19`・`materialize`・`prepareCanonical` の後で、呼出しの頭に必要な情報を調べた。最初の試行は一時台本で予約語 `prefix` を引数名に使い、構文解析で終了 1 になった。引数名を変えて再実行した。

- `ranged-valid` の `op:44` には範囲パラメータが 1 個あった。呼出しの範囲 `/data/**` で `q.formation.atoms` の全要素を `instR` すると、2 要素の像が一覧にない。両方の元の原子は交換上で `Http.Connect` の `rvar:0` だった。閉じた操作の頭は原子一覧全体について具体化後の所属を要求するため、この条件で失敗する。[操作の頭の検査](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckArguments.lean#L766)
- `request-in` では、stdlib の標準参照に `fn:557` と `Benitoite.Network.Http.ClientRequest.url` の対応があった。準備後に同じ正規名を `input.D.funs` と `materials.program.accessors` で引いた結果は、いずれも `none` だった。[呼出しの頭を検査する入口](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L170)

採取資料の SHA-256 は corpus が `8fc832558cc188e018a6dfd077d5402391d04d907283aa8c4b103749e743fc49`（48,166 バイト）、builtins が `7aa1e8f33d05ebbd1618b57cb41ec3d64781d24f833e567e73c97a88c5c8200c`（16,839 バイト）、stdlib が `618da19824328b09400a04acdb16676218eee0b2eee147490dafd1d76bc01627`（161,327 バイト）である。

## 群 C のレビューへの申し送り

| # | 状態 | 根拠と引渡し |
|---:|---|---|
| 1 | 後の単位へ | 証明書待ち 22 行と束 7 の固定証明書 2 件は「証明書を待つ本体と束 7 の正負例」のとおりである。L.07a の照会、L.07b の再検査、R50.09 の書き出し・応答を接続した後、取りまとめが群 C の締めで未受理 0 を確認する。 |
| 2 | 本体の生成名の不在は解けた。外部応答の同値は残る | `originalTable B B₀` は `B₀` の署名・純粋な応答と `B` の外部応答を使う。`checkCanonical_source` が解決前の材料と内部行の収集表を与え、`collected_linked_avoid_extra` が、収集した生成名を結合済みの元の本体が含まないことを示す。 `checkCanonical_coreSetting` はこれを `CoreSetting.programAvoid` に入れる。 `checkCanonical_overlay` は内部行を重ねると `B` に等しいことを示す。 `originalTable B B₀` と `B₀` で元の実行が同値になるという補題は未証明である。[実入口からの篩の模倣の設定](../../../../../formal/Benitoite/Exchange/CheckInputSimulation.lean#L185)・[L.06an「申し送り（十回目）」](../r50-l.06an/results.md#申し送り十回目) |
| 3 | 停止と変換の同値は残る | `BodyFormation.formedBlock` は本体と支持の証拠を返す `partial def` である。 `prepareCheckedParts` の正規名の経路が呼び、実入口の定理は `checkCanonical … = .ok entry` を前提にするので、定義を経由する依存はある。証明は返った部分型の支持と受理の証拠を使う。全入力で `formedBlock` が停止することと、従来の `Block.toSurface` と同じ項を返すことは未証明である。[本体の形成](../../../../../formal/Benitoite/Exchange/BodyFormation.lean#L548)・[準備と実入口](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L2484)・[L.06i「申し送り」](../r50-l.06i/results.md) |
| 4 | 後の単位へ | 区間の埋め込み Surface は Lean が 18、Rust の書き出しが 17 である。L.06am の版拒否の実行記録と双方の定数を照合した。本単位で区間の比較は未実施。R50.13・R50.16b へ渡す。[区間の独立交換の読者](../../../../design/07-quality/07-04-formal-semantics.md#区間解析の独立交換の読者)・[区間の読者](../../../../../formal/Benitoite/Interval/Exchange.lean#L663)・[書き出し](../../../../../crates/benitoite/tests/desugar_export/interval.rs#L735)・[L.06am「検査」](../r50-l.06am/results.md#検査) |
| 5 | 07-04 は解けた | 07-04 の通常の corpus 16〜18・表 8 の現行契約としての記述を corpus 19・table 10・coverage 8 に直した。区間は版の差を明記した。編集範囲外の `formal/README.md`「状態」と「検査」には旧版の記述が残る。[07-04「交換の形式の版」](../../../../design/07-quality/07-04-formal-semantics.md#交換の形式の版)・[formal の README](../../../../../formal/README.md#状態) |
| 6 | 残る | `B/surfaceCheck D/request-in-corpus.json D/request-in-builtins.json D/request-in-stdlib.json golden request-in T/request-in.json` は終了 1、`result.ok=false`、位置 `[0,0,1,1,0,0,1,0,0]`、`call signature is invalid`。元ソースは `Http.ClientRequest.url(Http.requestInValue(request: request))` で Rust の型検査とコア検査を通る。R50.08c と同じ拒否である。[R50.08c「編集範囲の追加と申し送り」](../r50.08c/results.md#編集範囲の追加と申し送り)・[元ソースと固定の試験](../../../../../crates/benitoite/tests/desugar_export/scope_tables.rs#L140) |
| 7 | 解けた | 07-04「道具と置き場所」に `sha256sum` の依存を記した。 `sha256sum formal/Benitoite/Exchange/standard/catalog.json` は `45b70f67be1c903bea1656e82fac7ebc27d5ad8a510aa3db8e31873d37c456b5` を返し、`StandardDigest.lean` と一致した。[道具と置き場所](../../../../design/07-quality/07-04-formal-semantics.md#道具と置き場所)・[埋込み時の照合](../../../../../formal/Benitoite/Exchange/StandardSource.lean#L8) |
| 8 | table 10 の経路では解けた | Rust の内部採取表は範囲パラメータがない署名にも `any` を出す。table 10 の利用者の文書は規則を持たず、`StandardDocument.materialize` がカタログから復元する。 `standardRangeRules` は範囲のない署名では `any` のみ許したうえで行を除く。範囲の検査は署名の引数数を照合し、この場合に渡せる空列は規則を読まずに通る。範囲引数のある `any` 12 行と `covers` 2 行は残る。 `L env lean -M 12288 T/RangeAudit.lean` は終了 0、`range rules: no parameters=576 any=12 covers=2`。カタログの 590 組を名前と順序で照合し、抽出後の規則を各行で `CompletionAgreement.checkRangeRule` に渡した。 実ソース由来の `path-in` は終了 0、同じ table 10 の入力行に `admitsR` を足した対照は終了 2、`unexpected exchange field: admitsR` であった。[Rust の採取表](../../../../../crates/benitoite/tests/desugar_export/scope.rs#L125)・[table 10 の組立て](../../../../../formal/Benitoite/Exchange/StandardCatalog.lean#L203)・[規則の抽出](../../../../../formal/Benitoite/Exchange/Builtins.lean#L545) |
| 9 | 解けた | 07-04 は 583＋18＋1＝602 鍵を記す。追加の 1 鍵は `Map.replaceValues` の核の登録であり、交換名の写しの `%Map.replaceValues` と並ぶ。 `prepareCheckedParts` が重複と完成表との定義域を照合する。[交換の形式の版](../../../../design/07-quality/07-04-formal-semantics.md#交換の形式の版)・[実入口の照合](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L2452) |

`request-in` の採取三文書はいずれも現行識別子を持つ。SHA-256 は corpus が `a0eeeffd3e742a69ff2798aee577537c67eab07602efc4711b6c78751ce79193`（6,937 バイト）、builtins が `f19192cb9110d6f73e4220e711bbf76cb4b66311beb4cdf6fde69ac28ff86a7a`（2,096 バイト）、stdlib が `0fb12c167f443988f99f886f850e28e34793e5d1a0e6c01dd00a705635583796`（27,094 バイト）である。

## A-L の出力

各行に対応する完全名を `#print axioms` に渡した。内訳は三公理に依存する 105 件、`propext` にだけ依存する 3 件、公理依存なしの 5 件である。監査ファイルは `Benitoite` と `Benitoite.Exchange.StandardCatalog` を import する。初回は後者の import が欠けており、4 宣言の名前を解決できず終了 1 であった。表の件数を照合する一時台本も、初回は変数の名前が `none` として解釈され終了 1 であった。いずれも一時ファイルを修正して再実行した。

<details>
<summary>113 宣言の公理依存</summary>

```text
'Benitoite.Release.Refinement.config_progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_reachable_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_reachable_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.legacy_surface_guarantees' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.CoreSetting.config_related_observations' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.CoreSetting.config_related_divergence' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_simulation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.configStep' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.configRun' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.configPrim' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.releaseConfig' does not depend on any axioms
'Benitoite.Release.Refinement.configStep_ordinary' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStepSelection.legacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.step_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStepSoundStatement' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_step_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Builtins.StatefulResponses.selectResource_response' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Builtins.StatefulResponses.selectIO_response' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Builtins.StatefulResponses.selectReleaseOutcome_response' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Builtins.StatefulResponses.select_selection' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.config_step_sound_selected' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.selected_primitive_step' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ConfigPreservationStatement' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStepsPreservationStatement' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.config_steps_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_initial_typing' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_effect_soundness_resources' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.config_effect_soundness_noLamNames' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.config_step_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_reachable_target_sound_event' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.program_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Builtins.legacyResponses' does not depend on any axioms
'Benitoite.Release.Refinement.ConfigStep.of_legacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.to_legacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigSteps.of_legacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigSteps.to_legacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Builtins.legacyStatefulCore' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.legacy_progress' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.legacy_preservation' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.legacy_steps_preservation' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.legacy_effect_soundness' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.legacy_step_target_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.legacy_reachable_target_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.nonresource_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_steps_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_step_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.state_initial_typing' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_step_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_reachable_target_sound_event' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.legacy_effect_soundness_noLamNames' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.LegacyProgramGuarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_program_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.included_guarantees' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.included_legacy_guarantees' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.ApplicationExamples.noAssumptions_responses' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.ApplicationExamples.user_guarantees' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.legacy_surface_effect_soundness' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.legacy_surface_target_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_config_effect_soundness' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_config_target_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_config_target_sound_event' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.desugar_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ResourceTraceCheck.responses' depends on axioms: [propext]
'Benitoite.Release.Refinement.ResourceTraceCheck.RowResponse' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceTraceCheck.Chain' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceTraceCheck.checkResourceTrace' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceTraceCheck.checkResourceTrace_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceTraceCheck.RowResponse.closeConfigStep' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceTraceCheck.RowResponse.automaticConfigStep' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceTraceCheck.RowResponse.ioStopConfigStep' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceTraceCheck.decodeInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.canonicalInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.canonicalStandardFunctions' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_checkedUnder' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_basis' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_static_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_pure_response' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_source' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_io_responses' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_shapes' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_calls' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.originalTable' does not depend on any axioms
'Benitoite.Exchange.CheckInput.checkCanonical_overlay' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_original_sig' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.collected_linked_avoid_extra' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_coreSetting' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.BodyFormation.formedBlock' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.checkRangeRule' depends on axioms: [propext]
'Benitoite.Exchange.CompletionAgreement.standardRangeAdmits_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.V19.readHeader' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.readCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.readStdlib' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.loadStandardDocument' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.StandardDocument.readInputs' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.StandardDocument.materialize' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.rangeAdmissible_without_params' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.readBuiltins' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.standardRangeRules' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.HasTypeQ.desugar' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.HasBlockQ.desugar' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.io_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>

## 差分と残りの検査

`git diff --check 41431f5870b2cbf61846a64584bc7be2545a6ba7` は終了 0、出力なし。次の照合は `grep` が終了 1、該当 0 行であった。

```sh
git diff 41431f5870b2cbf61846a64584bc7be2545a6ba7 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

リポジトリに追加・変更した試験は 0 件である。計画からのずれは、旧カタログ識別子を持つ try の正例・負例を一時コピーでも検査したことと、追加の局所対照で `ranged-valid` の拒否を確認したことである。 `request-in` と `ranged-valid` の受理を変える処置、fixture の更新は今回の編集に含めていない。ディスクの空きは既定ビルド前が 40 GiB、束の実行ファイルのビルド前が 39 GiB、その後に 16 GiB、束の検査中に 14 GiB を確認した。以降は生成済みの実行ファイルと単体の Lean 検査を用いた。

| 残る手順 | 状態と見込み |
|---|---|
| 実入口の再検査 | `request-in`・`ranged-valid` と `ranged-rejected` の署名・拒否を、取りまとめが割り当てた処置後に照合する。現行カタログで元の独立 fixture も六入口に通す。未実施、見込み不明。 |
| 証明書の照会・応答・再検査 | L.07a・L.07b・R50.09 の後に 22 行と束 7 を再検査する。未実施、見込み不明。 |
| 取りまとめの検査・測定・レビュー・受け入れ | 作業末の work、sandbox 外、別機、全比較、群 C short、独立レビュー、処置確認と最終受け入れは本単位では未実施、見込み不明。Rust lib の HTTP 6 件は sandbox の既知の失敗で、合わせでの sandbox 外の結果を参照する。[合わせの記録「作業末の検査」](../r50-merge-int/results.md#作業末の検査) |

## 局所台本の再現

A-L は上の完全名を `#print axioms` に渡す。標準本体の八つの台本と台帳は既存の台本を使う。カタログ照合は L.06an の `ThirdCatalogAudit` と `ThirdFullEntry` を現行の識別子で走らせ、合わせの記録の二組の登録の対照を含める。[L.06an のカタログ照合](../r50-l.06an/results.md#続き三回目)・[合わせのカタログ照合](../r50-merge-int/results.md#検査)・[八つの束の台本](../r50-l.06ak/results.md#局所検査の台本)

<details>
<summary>RangeAudit.lean</summary>

```lean
import Benitoite.Exchange.StandardCatalog
import Benitoite.Exchange.CompletionAgreement

open Lean Benitoite.Exchange Benitoite.Release.Refinement

private def audit : Except String (Nat × Nat × Nat) := do
  let catalog ← Json.parse V19.standardCatalogText
  let prims ← catalog.getObjValAs? (List BuiltinEntry) "primitives"
  let raw ← catalog.getObjValAs? (List AdmitsEntry) "admitsR"
  let rawKeys := raw.map (·.name)
  unless prims.length == 590 && rawKeys.eraseDups == rawKeys &&
      rawKeys == prims.map (·.name) do
    throw "expected one raw range rule per catalog primitive in order"
  let rules ← standardRangeRules prims raw
  let mut withoutRange := 0
  let mut any := 0
  let mut covers := 0
  for p in prims do
    CompletionAgreement.checkRangeRule rules p.name
    let rule := (rules.find? (·.name == p.name)).map (·.rule)
    match p.rkinds, rule with
    | [], none => withoutRange := withoutRange + 1
    | [_], some .any => any := any + 1
    | [_, _], some (.covers 0 1) => covers := covers + 1
    | _, _ => throw s!"rule and range parameters disagree: {p.name}"
  unless (withoutRange, any, covers) == (576, 12, 2) do
    throw "unexpected range rule counts"
  return (withoutRange, any, covers)

#eval show IO Unit from do
  let (withoutRange, any, covers) ← IO.ofExcept audit
  IO.println s!"range rules: no parameters={withoutRange} any={any} covers={covers}"
```

</details>

<details>
<summary>EntryHeads.lean</summary>

```lean
import Benitoite.Exchange.CheckInput
import Benitoite.Exchange.StandardCatalog

open Lean Benitoite.Exchange Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface

private def prepared (dir sourcePrefix group name : String) : IO CheckInput.Prepared := do
  let read (suffix : String) : IO Json := do
    IO.ofExcept (Json.parse (← IO.FS.readFile (dir ++ "/" ++ sourcePrefix ++ "-" ++ suffix ++ ".json")))
  let doc ← V19.loadStandardDocument
  let rows ← IO.ofExcept (doc.readInputs (← read "corpus") (← read "builtins") (← read "stdlib"))
  IO.ofExcept do
    let some (i, b, refs) := rows.2.find? fun row => row.1.group == group && row.1.name == name
      | throw "input missing"
    let n ← CheckInput.normalizeV19 doc.catalog i refs
    let (n, b, s) ← doc.materialize b refs n
    CheckInput.prepareCanonical n b s doc.operators

def main (args : List String) : IO Unit := do
  let [requestDir, effectDir] := args | throw (IO.userError "expected two directories")
  let request ← prepared requestDir "request-in" "golden" "request-in"
  let name := "Benitoite.Network.Http.ClientRequest.url"
  IO.println s!"request-in: accessor key present in callable declarations = {(request.input.D.funs name).isSome}"
  IO.println s!"request-in: accessor key present in program = {(request.materials.program.accessors name).isSome}"
  let ranged ← prepared effectDir "effects" "effects" "ranged-valid"
  let q := ranged.input
  let some od := q.D.ops "op:44" | throw (IO.userError "operation op:44 missing")
  let rs : List RangeExpr := [.absolute (.path (.tree ["data"]))]
  let missing := q.formation.atoms.filter fun a => !(q.formation.atoms.contains (a.instR rs))
  IO.println s!"ranged-valid: operation range parameters = {od.rkinds.length}; missing after instR = {missing.length}"
  for atom in missing do IO.println (toJson (fromAtom atom)).compress
```

</details>
