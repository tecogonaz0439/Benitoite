# R30 Lean L1 の実装結果

## 段 D1

### 結果と基準

2026-11-18、D1 の実装と検査を完了した。既定の全体ビルドは終了0、Lean の誤り0件で通り、`sorry`・`admit`・プロジェクト固有の公理は0件である。明示した既存定理の型、主な言明の定義本体、信頼条件の構成子の型を保存して比較し、変更がないことを確認した。標準表の旧行は保ち、了承済みの At の一行だけを追加した。

段の基準は `cac463e413be3486af8a4c022995ed94ce416cfd`、ブランチは `m014/r30-lean` である。作業開始時の HEAD は `688902ca9ba813138c7c43de5f3443f67bb80da4` で、作業木に差分はなかった。基準と開始時 HEAD の `formal/` の差分も0件である。処理系（`crates/`）は変更せず、git の書き込み操作もしていない。依存とツールチェーンは変えず、改造全体の勧告照合を継承した。新しい勧告照合をしたとは扱わない。

以下、`L/` は `<repo>/formal/Benitoite/Release/Refinement/` である。コマンドの `J` は、依頼文指定の `LAKE_LOCK_DIR` を設定し、指定の `lake-locked.sh codex` を呼ぶ包みを表す。Lean の実行に、この包みを使った。`<控え>` は依頼文指定の checkpoints の置き場を表す。文書には手元の絶対パスを記載しない。

### 変更したファイル

| ファイル | 内容 |
|---|---|
| [L/AtDelta.lean](../../../../../formal/Benitoite/Release/Refinement/AtDelta.lean)（新規） | 既存の準備を使う run、閉じた三入力の計算可能な特殊化と等号、全応答の性質 |
| [L/AtDeltaCore.lean](../../../../../formal/Benitoite/Release/Refinement/AtDeltaCore.lean)（新規） | 型付き入力の形、公開の専用の核との同一 payload の対応 |
| [L/AtDeltaExamples.lean](../../../../../formal/Benitoite/Release/Refinement/AtDeltaExamples.lean)（新規） | 比較用の期待署名、共通表・本番表の lookup、実 δ の一致、二つの `#guard` |
| `L/ScopeSignatures.lean`、`L/ScopeSignatureFormation.lean`、`L/ScopeConstraintInstances.lean` | 一行の追加、許容、全17行の型形成と置換条件 |
| `L/ScopeResponse.lean`、`L/ScopedIOResponse.lean`、`L/RangeScopedPureResponses.lean` | 新しい純粋応答の接続、IO 行の列挙の追随、正常値の範囲閉性 |
| `L/StandardModelSignatures.lean`、`L/StandardModelPrimitiveLookup.lean` | 本番の `p459`、出典の表、検索木と全行の lookup |
| `L/StandardModelScoped.lean`、`L/StandardModelIORows.lean`、`L/StandardModelIOInputs.lean` | 新行の形成、全応答、型付き入力の存在 |
| `L/StandardModelCoreRows.lean`、`L/RangeStandardPureRows.lean`、`L/RangeStandardIORows.lean` | 全行の数の注記を459行・純粋443行へ更新。既存の全称の証明は新行も含む |
| `L/SurfaceStandardSupport.lean`、`L/Surface/PredicateStandardSupport.lean`、`L/Surface/PredicateStandardSupport3.lean` | 表比較が使う有限の原子による新署名の支持 |
| `L/Surface/PredicateSimulationHttpProviders.lean`、`L/Surface/PredicateSimulationFixedProviders.lean` | 既存の全入力の応答の対応と、入力にない組込み名を作らない性質への接続 |
| `formal/Benitoite.lean` | 新しい小例を既定ビルドの入口へ追加 |
| [formal/tests/refinement_type_audit.lean](../../../../../formal/tests/refinement_type_audit.lean)（新規） | 型と主な言明を共有構造を保って保存する監査の台本 |
| [design.md](design.md) | 第8節に了承、実装の具体化、核との注釈の違いを追記 |
| 本書（新規） | 実装・検査・監査・見込み・申し送り |

`AtPrepare.lean`、`Typing.lean`、`Semantics.lean`、`Surface/ScopeRules.lean`、`MainStatements.lean`、`MainTheorems.lean`、`Surface/Theorems.lean`、`Surface/CheckAccept.lean` の本文は基準と完全一致する。

### 追加した定義と補題の言明

共通表の追加行は次のとおりである。

```text
Scope.checkPathInAt
names  = [bases, pattern, path]
params = [PathBases, String, String]
result = Result[Scope.PathIn[rvar 0], Scope.ScopeError]
rkinds = [path], kind = pure, effect = empty, opEff = none
```

許容は、新しい名前について範囲の具体化が一つであることを要求する。その種類・整形式・正規形は、従来の `RangeAdmissible` が検査する。起点の発行の効果を重ねていない。

| 定義・補題 | 言明・処理 |
|---|---|
| `ScopeSignatures.checkPathInAt` | 上記の署名。`entries` は17行となり、旧16行の名前と署名の参照は同じである |
| `AtPrepare.table_congr`（`AtDelta.lean` に追加） | 同じ name の `valKind` と `valContent` が等しい二表では、全入力の `AtPrepare` の結果全体が等しい |
| `AtDelta.preparationTable` | 共通表の種類・内容の lookup を読む固定の表。実行の σ は渡さない |
| `AtDelta.error`、`ok` | 同じ公開の Result と型引数で、`.atError detail` または `.checkedAt bound snapshot target none` を包む。既存の `ScopeDelta` の構築と定義上等しい |
| `AtDelta.run` | `RangeIx` と三つの値を受け、空の捕捉で `AtPrepare` を呼ぶ。準備の成功時だけ `checkAt` を呼ぶ。準備の失敗は元の detail、検査の失敗は `AtError.fromCheck` を保持する |
| `AtDelta.prepareClosed`、`prepareClosed_eq` | 閉じた `PathEnv, String, String, RangeExpr` の準備を計算可能に書き、同じ三値を渡した既存の `AtPrepare` と、診断全体を含む等号を証明する |
| `AtDelta.runClosed`、`runClosed_eq` | 上の準備と `checkAt` を評価できる形で呼び、同じ固定添字と三値の `run` に等しいことを証明する |
| `AtDelta.error_safe` | `HasHttp P` のもとで、任意の detail・r・入力列に対し、Error の型・適格性・Ground・非 exit を満たす |
| `AtDelta.prepared_snapshot` | 起点を渡した準備の成功から、閉じた bases が `.pathBases ρ`、`ρ.Valid`、`snapshot = some ρ` であることを得る |
| `AtDelta.run_safe` | `HasHttp P` と既存の PathIn の種類・内容の条件のもとで、任意の r と三値の run が、同じ Result の型・`AdequateResult`・正常値の Ground・非 exit を満たす |
| `AtDelta.run_ok` | `run (fixed r) … = ScopeDelta.ok r v` なら、同じ r の準備と検査が成功し、`SnapshotMem snapshot path r t` と `v = checkedAt r snapshot t none` を得る |
| `AtDelta.runArgs`、`runArgs_safe` | 三引数が `pathBases, String, String` の形なら `runClosed`、それ以外の内部入力なら既存の `err "InvalidArguments"` を返す。全列について型・適格性・Ground・非 exit を証明する |
| `AtDelta.run_rangesClosed`、`runArgs_rangesClosed` | 同じ run／runArgs の正常値の型注釈と保持値が範囲閉である |
| `AtDelta.delta`、`delta_rangesClosed` | 実名・空の型引数と効果行・一つの `RangeExpr` を照合して `runArgs` を呼ぶ。返した実応答の範囲閉性を証明する |
| `AtDelta.response` | 新署名の全 `BuiltinArgs P B Ψ …` から、同じ δ の応答の存在・型・適格性・Ground・非 exit を得る。任意の B に新しい条件を課していない |
| `AtDelta.typed_inputs` | 空の型・項文脈で型付きの三値は、`pathBases ρ, const(string p), const(string t)` の形である |
| `AtDelta.core_agrees` | 既存の PathIn の種類・内容の条件、上記の型付き三入力、`bases.Adequate σ` から、実 δ の `some(val(con c … [payload]))` と `PublicNames.checkPathInAt` の専用の核の一歩を、同じ c と同一の payload で結ぶ |
| `AtDeltaExamples.production_lookup`、`production_delta` | 任意の P の本番表の新名の署名は期待行、実 δ は `AtDelta.delta` に等しい |
| `StandardModel.PureRow.Satisfiable.checkPathInAt` | 本番のプログラムで、新行を満たす具体の `BuiltinArgs` が存在する。空の有効な起点、一つの Top の範囲、二つの文字列を使う |
| `Surface.PredicateSimulation.at_runArgs_equal`、`at_delta_related` | 既存の `Values` で対応する全入力列の `runArgs` は等しく、δ の全応答も既存の `OptionalOutcomeRel` で対応する |
| 同 `at_runArgs_noMint`、`at_delta_noMint` | 新しい実応答は、入力にない組込み名を作らない。型に合わない列は固定の err、照合した列の原入力は文字列であることを使う |
| `Surface.StandardSupport.support459`（private）、`Surface.PredicateStandardSupport.support_p459` | 新行の引数・結果・効果・依存列が既存の有限の原子で支持される |

核の Result の型注釈は `scoped`、公開署名の型注釈は `opaque` である。この違いを `core_agrees` の結論に明示した。payload 全体が同一なので、成功値の保存した上限・snapshot・対象と、Error の九欄は同じである。σ の一致は `AtPrepared.snapshot_source` と入力の適格性から導き、独立の信頼条件にしていない。

既存の `ScopeResponse.response`、全応答の読者、置換条件、全行の形成、正常値の範囲閉性、表比較と応答の対応の定理は、言明を変えずに証明を追随させた。

### 検査の割り当てと出力

途中は対象ビルドを使い、作業末は `scripts/check.sh --level work --base cac463e413be3486af8a4c022995ed94ce416cfd` を一度実行した。選択された検査は、既定の全 Lean ターゲットをビルドし、`declaration uses sorry` を拒否する `formal_build` だけである。Rust の全 lib、全比較、測定はこの段に追加していない。本番表の接続の検査はこの全体ビルドの証拠を使い、同じ検査を stage として重ねていない。

| 完了条件 | 実行したコマンド | 成功した出力 |
|---|---|---|
| 最初の応答の葉 | `J build Benitoite.Release.Refinement.AtDelta` | `Build completed successfully (397 jobs).`、`wait=0s run=1s rc=0` |
| 専用の核との対応 | `J build Benitoite.Release.Refinement.AtDeltaCore` | 対象ビルドの終了0。差分を `D1-04.patch` に保存 |
| 本番表・入力の存在・全応答・支持・応答の対応 | `J build Benitoite.Release.Refinement.StandardModelIORows Benitoite.Release.Refinement.StandardModelIOInputs Benitoite.Release.Refinement.Surface.PredicateSimulationHttpProviders Benitoite.Release.Refinement.SurfaceStandardSupport Benitoite.Release.Refinement.AtDeltaExamples` | `Build completed successfully (1043 jobs).`、`wait=0s run=18s rc=0` |
| 小さな閉じた入力の試行 | `J env lean -M 6144 <小例の台本>`（60秒の上限） | 終了0。実際の `AtDelta.delta` の Ok と StaticIndex の `#guard` がともに成功。最終の台本は `AtDeltaExamples.lean` に含めた |
| 作業末の既定ビルド | `/usr/bin/time -l bash scripts/check.sh --level work --base cac463e413be3486af8a4c022995ed94ce416cfd`（PATH の `lake` を J へ結ぶ shim を使用） | `Build completed successfully (2521 jobs).`、`wait=0s run=398s rc=0`、`selected checks passed`。Lean の誤り0件 |
| 監査用の台本の検査と型の保存 | `BENITOITE_TYPE_AUDIT_OUTPUT=<保存先> J env lean -M 12288 tests/refinement_type_audit.lean`（`formal/` で実行） | 基準92,294件・実装後92,377件。基準の保存18秒、実装後22秒、いずれも終了0 |
| 最終の関係状態の再確認 | `/usr/bin/time -l J build` | `Build completed successfully (2521 jobs).`、`wait=0s run=1s rc=0`。補助の監査ファイルの修正後であり、本体のモジュールはキャッシュを使用 |
| 禁止構文 | `rg -n '\b(sorry|admit)\b|^[[:space:]]*(private[[:space:]]+|protected[[:space:]]+)?axiom\b' formal --glob '*.lean'` | 出力なし、rg の終了1（該当なし） |
| 主な言明の公理 | 監査の台本にある13件の `#print axioms` を基準と実装後で比較 | 13件すべて同じ `{propext, Classical.choice, Quot.sound}` |
| 新補題と支持の公理 | 下記23件の `#print axioms` と環境の `axiomInfo` の列挙 | 追加・支持23件は上記の標準的な公理の部分集合。`project axioms: []`。終了0 |
| 定理の型と定義本体 | 保存した型の共有構造の全件比較（下記） | 明示した既存定理の型の変更0件、主な言明と信頼条件の変更0件、失われた宣言0件 |
| 標準表の全行 | 基準の名前・署名・出典の全枝との比較、全行の lookup・形成・応答・入力の存在の定理のビルド | 共通旧16行、本番旧458行をすべて保存。追加は各一行だけ |
| 差分 | `git diff --check` | 終了0、出力なし |

`J` が実際に呼ぶのは、依頼文指定のロック付きの包みである。check.sh 用の shim は元の PATH を戻してからその包みを呼ぶため、二重にロックを取らない。

#### 所要と最大常駐量

作業末の全体ビルドを含む work の外側の所要は **399.192秒**、ロック待ちは0秒であった。`resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` による最大常駐量は **7,036,583,936バイト（約6.55 GiB）** である。CPU 時間は user 2760.099143秒、system 232.983967秒であった。これは今回の増分ビルドの値であり、初回の全再作成の最大常駐量を測ったとは扱わない。

`/usr/bin/time -l` は実行したが、この sandbox では `sysctl kern.clockrate: Operation not permitted` のため詳細な資源表示に失敗し、time 側は終了1となった。work 内の検査と lake の終了は0である（shim の記録も `lake_workload_exit=0`）。そのため、最大常駐量を上記の子プロセスの資源統計から補った。time 側の終了1を Lean のビルドの失敗に数えていない。

監査ファイルの修正後の、キャッシュを使った最後の既定ビルドは外側 **0.616秒**、最大常駐量 **98,254,848バイト**、lake の終了0、誤り0件であった。この回も time 側だけは同じ制約で終了1である。

### 型・公理・全行の監査

型はハッシュだけで保存せず、`Expr` の構造を一宣言ごとの共有構造付き JSON Lines として保存した。主な言明の定義本体と、`*Assumptions` および `TargetAgreement` の構成子の型も含む。核が読まないメタデータを除く。比較では、まず保存内容をそのまま照合し、差分だけを構造で確認した。

```text
before_count = 92294
 after_count = 92377
raw_identical = 92291
alpha_only_changes = []
authored_theorem_changes = []
missing = []
added_count = 83
```

差分の3件は、了承された三つの定義の自動生成の等式定理だけである。

```text
Benitoite.Release.Refinement.ScopeResponse.delta.eq_1
Benitoite.Release.Refinement.ScopeSignatures.admitsR.eq_3
Benitoite.Release.Refinement.ScopeSignatures.entries.eq_1
```

これは新しい行・許容・応答の定義式そのものの更新であり、既存の独立した言明の変更とは分けて記録する。3件を黙って一致件数に含めていない。明示した定理、07-04 の主な言明、31の信頼条件には型・定義の変更がない。旧六規則と、規則の意味を与える型付け・遷移のソースも変更していない。

新しい公理の監査は、字面の検索に加え、次の23件について実施した。

```text
AtPrepare.table_congr
AtDelta.error_safe, prepared_snapshot, run_safe
AtDelta.prepareClosed_eq, runClosed_eq, runArgs_safe, run_ok
AtDelta.run_rangesClosed, runArgs_rangesClosed, response, delta_rangesClosed
AtDelta.typed_inputs, core_agrees
AtDeltaExamples.production_lookup, production_delta
StandardModel.PureRow.Satisfiable.checkPathInAt
Surface.PredicateSimulation.at_runArgs_equal, at_delta_related
Surface.PredicateSimulation.at_runArgs_noMint, at_delta_noMint
Surface.PredicateStandardSupport.support_p459
Surface.StandardSupport.primitive
```

いずれも `#print axioms` が返したのは `propext`・`Classical.choice`・`Quot.sound` の部分集合であり、`sorryAx` やプロジェクト固有の公理を含まなかった。環境の project の `axiomInfo` の列挙も0件であった。

全行の監査では、共通表の旧16の `(name, signature)` と、本番表の旧458の `Primitive.name`・`provider`・`signature` の全枝が、そのまま残っていることを確認した。旧 δ の分岐は同じであり、許容の差分も新しい名前の追加だけであった。新行を含む全459行の lookup・形成・応答の分類の既存定理が通り、純粋443行・IO/exit 10行・参照と明示遅延5行・起点発行1行の分類を保った。正常値の範囲閉性は実際の応答で証明し、任意の B の仮定へ移していない。

### 短い試行、所要、見込み

最初の応答の葉は `AtDelta.error_safe` とした。最初の対象ビルドは依存の作成を含め外側約350秒、`runArgs_safe` の連言の組立ての誤り1件で終了した。連言を明示して修正し、再実行は約1秒で成功した。調査を含む最初の区切りまでの外側の所要は約9分である。試行後は D1 の見込みを120〜210分へ更新し、D1 全体の依頼を続行の了承として作業を進めた。D2以降をこの依頼だけで開始していない。

変更前の全体ビルドは外側1399.91秒（約23分20秒）、2517ジョブ、終了0であった。型の保存を通常の文字列表示で試した回は、共有部分の繰返しの展開でメモリ上限に達し、96秒・終了134となった。上限を増やさず、共有構造を保って逐次書き出す台本に替え、18秒・終了0で保存した。

小例の最初の試行では、既存の `AtPrepare` と `closeVal` の非計算的な定義を評価器で実行できなかった。既存の定義を計算可能に変える試みは残さず、`prepareClosed_eq` と `runClosed_eq` で結ぶ形にした。以後の `-M 6144` の小例は終了0である。本番表の途中では、17行目の列挙、支持の新しい場合の配置、応答の対応での match の明示を修正した。いずれも既存定理の言明を変えずに解決した。

**D1 の外側の総所要は、初期読解・待ち・記録を含め約75分である（2026-11-18 08:20:44〜09:35:39、約74分55秒。記録確定時点）。** 見込みの上端240分の2倍に達していない。各 Lean コマンドも40分を超えていない。

| 段 | 検査・レビュー・受け入れを含む作業 | 更新した見込み |
|---|---|---:|
| D1 | 本段の実装、既定ビルド、型・公理・全行の監査、記録 | 実績約75分。途中の見込みは120〜210分 |
| D2 | At の事実と規則の健全性、局所の正負例、既定ビルドと型・公理の比較 | 120〜180分 |
| D3 | 走査・到達・予算の健全性、各境界の小例、既定ビルドと旧費用の監査 | 180〜300分 |
| D4 | 受理と振り分け、実入口の正負例、既定ビルドと主な言明・展開先の監査 | 150〜240分 |
| D5 | 独立レビュー・処置・受け入れ | 90〜150分。全比較・Rust の接続は不明 |

D2〜D4 の主な費用は、本段で測っていない走査と帰納の証明であるため、応答の葉の実績だけを根拠に枠を短縮しなかった。残る D2〜D4 は合計450〜720分、これに D5 のレビュー90〜150分と、全比較・Rust の接続の未見積分が加わる。

### 設計からの具体化と申し送り

- 標準表の一行追加という了承済みの案で実装した。表層の専用構文を追加していない。主な言明・信頼条件・旧六規則・旧標準行の意味を変える処置は不要であった。
- 型に合わない内部の値の列を、δ の入口で `InvalidArguments` とする。この列は新署名の型付き入力には現れない。公開の At の失敗種別を増やしたものではなく、型付き入力の準備と九欄は既存のものと同じである。
- 評価器用の計算可能な特殊化を追加し、既存の準備・run との等号を証明した。既存の `AtPrepare`・`closeVal` の定義は変更していない。
- 本番の新行は共通署名表を引く出典へ接続し、旧 `ModelTargets.entries` の列挙を保った。核と δ の Result の注釈の違いは、同一 payload の対応として明示した。
- 型の保存と比較では、自動生成の定義等式3件の変更を、明示した既存定理の言明の変更と区別した。前者は了承された表・許容・δ の定義式の更新だけである。
- D2 は `AtDelta.run_ok`・`response` と、`prepareClosed_eq`・`runClosed_eq` を利用できる。成功時の snapshot の現在環境との一致を、新しい信頼条件にしていない。
- D3・D4 の必須の判定と実入口の接続、85受理入力／55拒否入力の分類、D5 の独立レビュー・Rust の接続・最終の全比較は、本段の完了に含めていない。本段で Rust の実行と一致したとは主張しない。

設計者の追加判断を要する未証明目標・型検査した反例・停止条件の該当はない。取りまとめによる独立レビューは D5 の担当として残る。

### 作成時の関門

二つの `#guard` が守る契約は、同じ実 δ の入口で、同じ絶対対象が静的上限内なら Ok、上限外なら StaticIndex となることである。静的上限の検査の脱落、準備の誤りと検査の誤りの取り違えで失敗する。既存の核の例は今回追加する δ を呼ばないため、この境界で対にした。試験専用のフラグや信頼条件は加えていない。比較用の期待署名と `production_delta` は、入口の名前や署名、実際の本番表から δ への接続の脱落を検出する。

### 控えと大きい生の記録

対象ビルドの成功の区切りに `D1-01.patch`〜`D1-07.patch` を保存した。各回、基準からの `git diff … -- formal` に、新規ファイルの `git diff --no-index /dev/null …` を加えた。`git add -N` やコミットを使っていない。最後の控えは110,199バイトである。

200 KB を超える記録は依頼文の控えの置き場に保管し、本書には大きさと SHA-256 だけを残す。公開文書からその作業用の置き場へリンクしない。

| 記録名 | バイト数 | SHA-256 |
|---|---:|---|
| `D1-after-types.jsonl` | 466,555,039 | `03325b56fa34c5ff80750ec9ff1dc18d2b3d8e146ec44efcaf61bb3b299715a5` |
| `D1-baseline-build.log` | 393,646 | `6fb7731b7113570a924106f3c967bc0302b6e02791289d449d5758d512385778` |
| `D1-baseline-sources.json` | 19,157,929 | `06ce30dfc5770ae9a7c758a1652a990accea55ace31d460002575887028f3e15` |
| `D1-before-types.jsonl` | 466,368,891 | `ffe1a8e625267db912384a2235f7bc7e612a716683028da69f7a8a11539ade7c` |
| `D1-final-cached.log` | 228,748 | `b9efae9097794e463879ef198965f0019cc0933bf19b6086aa981a059c589c20` |
| `D1-final-lake.log` | 244,805 | `f83967ea2621bb786028697308667a83601b97dfbf8c21c65a761a90ffbc2c48` |

### 監査を再現するコマンド

型の書き出しは、基準と実装後のそれぞれのビルド済みの関係状態で、前掲の `formal/tests/refinement_type_audit.lean` を実行する。基準を採取したときには、ソースと `.olean` は基準の内容であった。実装後をビルドしてから、古いソースへ差し替えるだけで基準の採取を代用していない。`BEFORE` と `AFTER` に二つの保存先を指定し、リポジトリの根で次を実行すると、今回の全件比較の判定を再現できる。

```sh
python3 - <<'PY_AUDIT'
import os, json, hashlib
from pathlib import Path

def index(path):
    result = {}
    decoder = json.JSONDecoder()
    for line in Path(path).open():
        name, _ = decoder.raw_decode(line.split('"name":', 1)[1])
        result[name] = hashlib.sha256(line.encode()).hexdigest()
    return result

before = index(os.environ['BEFORE'])
after = index(os.environ['AFTER'])
missing = sorted(set(before) - set(after))
changed = sorted(n for n in before if n in after and before[n] != after[n])
expected = [
    'Benitoite.Release.Refinement.ScopeResponse.delta.eq_1',
    'Benitoite.Release.Refinement.ScopeSignatures.admitsR.eq_3',
    'Benitoite.Release.Refinement.ScopeSignatures.entries.eq_1',
]
assert not missing, missing
assert changed == expected, changed
print('before:', len(before), 'after:', len(after))
print('identical:', len(before) - len(changed), 'missing:', len(missing))
print('table definition equations:', changed)
PY_AUDIT
```

全行の監査の台本は次のとおりである。基準の各行をgitから読み、名前・出典・署名と旧分岐の保存を照合する。履歴を書き換える操作はない。

```sh
python3 - <<'PY_ROWS'
from pathlib import Path
import json,re,subprocess
root=Path.cwd()
base='cac463e413be3486af8a4c022995ed94ce416cfd'
prefix='formal/Benitoite/Release/Refinement/'
def old(name): return subprocess.check_output(['git','show',base+':'+prefix+name],cwd=root,text=True)
def current(name): return (root/prefix/name).read_text()
results={}
for name in ['AtPrepare.lean','Typing.lean','Semantics.lean','Surface/ScopeRules.lean','MainStatements.lean','MainTheorems.lean','Surface/Theorems.lean','Surface/CheckAccept.lean']:
 assert old(name)==current(name),name
results['unchanged_rules_statements_and_acceptance_sources']=8
def entries(s):
 text=s.split('def entries :',1)[1].split('\ndef effects',1)[0]
 return re.findall(r'\(("[^"]+"|pathBasesName),([A-Za-z0-9]+)\)',text)
a=entries(old('ScopeSignatures.lean'));b=entries(current('ScopeSignatures.lean'))
assert [r for r in b if r[0]!='"Scope.checkPathInAt"']==a
assert len(a)==16 and len(b)==17
results['common_rows']={'baseline':len(a),'current':len(b),'preserved':len(a),'added':['Scope.checkPathInAt']}
def branches(s,section,end):
 text=s.split(section,1)[1].split(end,1)[0]
 return dict(re.findall(r'^  \| \.(p\d+) => (.+)$',text,re.M))
checks=[]
for section,end in [('def Primitive.name','private def source0'),('def Primitive.provider','def Primitive.signature'),('def Primitive.signature','private inductive SignatureTree')]:
 a=branches(old('StandardModelSignatures.lean'),section,end);b=branches(current('StandardModelSignatures.lean'),section,end)
 assert len(a)==458 and len(b)==459,(section,len(a),len(b))
 assert all(b.get(k)==v for k,v in a.items()),section
 assert set(b)-set(a)=={'p459'}
 checks.append(section)
results['production_rows']={'baseline':458,'current':459,'preserved':458,'checked_fields':checks}
a=old('ScopeResponse.lean').split('def delta ',1)[1].split('/-- 任意',1)[0]
b=current('ScopeResponse.lean').split('def delta ',1)[1].split('/-- 任意',1)[0]
b=b.replace('else if b = "Scope.checkPathInAt" then AtDelta.delta b ts es rs ws\n  ','')
assert a==b,'old delta dispatch'
results['old_delta_dispatch_unchanged']=True
a=old('ScopeSignatures.lean').split('def admitsR',1)[1].split('/-- 実際',1)[0]
b=current('ScopeSignatures.lean').split('def admitsR',1)[1].split('/-- 実際',1)[0]
assert b.replace(' ∨ b = "Scope.checkPathInAt"','')==a
results['admission_change_only_new_name']=True
print(json.dumps(results,ensure_ascii=False))
PY_ROWS
```

この実行は、共通表 `baseline=16, current=17, preserved=16`、本番表 `baseline=458, current=459, preserved=458`、`old_delta_dispatch_unchanged=true`、`admission_change_only_new_name=true` を返した。

## 段 D2

### 結果と基準

2026-11-18、D2 の実装と検査を完了した。段の基準は `5d3b7b378d1fd5bcad49583cb4164b279e79226b`、ブランチは `m014/r30-lean` であり、開始時の HEAD は基準と一致し、作業木に差分はなかった。最終の既定ビルドは終了0、Lean の誤り0件で通った。`sorry`・`admit`・プロジェクト固有の公理は0件である。既存の定理の型、自動生成された補助定理、主な言明の本体、信頼条件の構成子の型を、開始版から変更していない。

本段の対象は At の事実と規則の局所の健全性である。標準表・応答・核の定義・処理系（`crates/`）は変更していない。git の書き込み操作、ネットワーク、Rust の実行と測定も行っていない。依存とツールチェーンを変えず、改造全体の勧告照合を継承した。新しい勧告照合をしたとは扱わない。

以下の `L/`・`J`・`<控え>` は D1 と同じ表記である。`S/` は `L/Surface/`、`A/` は本書と同じディレクトリの `audits/` を表す。

### 変更したファイル

| ファイル | 内容 |
|---|---|
| [S/AtScopeState.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AtScopeState.lean)（新規） | AtOrigin・AtFact、Result／成功値／束縛番号と具体値の対応、Ok の導入、番号の不一致、現在環境との対応 |
| [S/AtScopeRule.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AtScopeRule.lean)（新規） | 公開パス At だけを表す有限の規則、選択添字の転送、実 δ の run、同じ具体化での健全性 |
| [S/AtScopeSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AtScopeSound.lean)（新規） | 旧補助との等号、記号的な被覆と拡大、lookupAt の健全性、専用の核・実射影・実拡大との対応 |
| [S/AtScopeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AtScopeExamples.lean)（新規） | 九つの `#guard` と三つの小さな証明 |
| `S/ScopeRules.lean` | 七つ目の固定項目 `Rules.checkPathAt`、`lookupAt`、`Rules.Sound` の追加の証明義務。旧 lookup の健全性の証明は六条件への射影にする |
| `S/ScopeSound.lean` | 本番の七つ目を示す補題と、その健全性。旧 `productionRules` の格納する六項目の定義と既存定理の型は保存 |
| `S/OpenScopeAccept.lean` | 末尾に公開補題 `covers_close` を追加。既存の定義と private の証明は元の場所で保存 |
| `formal/Benitoite.lean` | 新しい小例のモジュールを既定のビルドへ含める |
| [formal/tests/refinement_type_audit.lean](../../../../../formal/tests/refinement_type_audit.lean) | D1 の型の保存の道具を再利用。At の補題の公理と、全 project axiom の列挙を追加 |
| [design.md](design.md#段-d2-での具体化2026-11-18)・本書 | 設計の具体化と結果 |
| [A/d2-source-audit.py](audits/d2-source-audit.py)・[JSON](audits/d2-source-audit.json) | 旧六規則・本番の実行・補助の定義の保存と、変更範囲の監査 |
| [A/d2-type-compare.py](audits/d2-type-compare.py)・[JSON](audits/d2-type-compare.json) | 保存した全件の型と、主な言明の公理の比較。変更・欠落を拒否する |
| `A/d2-before-types.log`・`A/d2-after-types.log` | 型の保存件数、主な言明と追加補題の公理、project axiom の出力 |

### 定義と補題の言明

| 定義・補題 | 言明と役割 |
|---|---|
| `AtScopeState.AtOrigin`・`AtFact` | 由来は出現の `Key` と選択済みの `RangeIx`。事実は Result と、同じ由来を持つ成功値番号付きの Checked。種類は path に限定 |
| `AtCheckedModels θ o v` | `∃ r ρ stored t, close θ o.index = some r ∧ v = checkedAt stored (some ρ) t none ∧ r.Mem ρ path t ∧ ρ.Valid`。保存した元の上限 stored を、拡大後の添字と同一視しない |
| `AtResultModels`・`factModel` | 指定した Ok の各 payload が上記に対応する。Checked は、成功値番号が読む位置の番号と一致することも要求 |
| `close_eq`・`okPayload_eq` | At の下位の二つの補助は、それぞれ旧 `OpenScopeAccept.close`・`ScopeState.okPayload` と等しい。`rfl` で証明し、旧関数を別ファイルへ移さない |
| `ok_models`・`checked_wrong_id` | Result の対応と実際の Ok から新しい成功値番号の Checked を得る。異なる番号ではその事実を使えない |
| `AtCovers`・`covers_close` | 被覆は既存の `OpenScopeAccept.covers` をそのまま呼ぶ。inner の具体化成功と記号的な被覆から、outer の具体化と `RangeExpr.Covers` を得る |
| `widen_models`・`widen_run_models` | 同じ snapshot に対する所属の単調性から、同じ値を拡大先の事実へ結ぶ。実拡大が返した値には、新しい bind の成功値番号を付ける |
| `checked_current` | 既存の `Val.Adequate σ` から、保存した ρ と σ の一致、現在環境での所属と有効性を導く |
| `AtScopeRule`・`run`・`transfer` | 規則の構成子は `.checkPath` の一つ。run は `AtDelta.delta` に固定の `RangeExpr` と三入力を渡し、値の応答だけを読む。transfer は同じ出現と選択添字の Result を作る |
| `AtScopeRule.Sound`・`production_sound` | 全ての θ で、選択した ix を閉じた「その r」による run が値を返したら、同じ ix の Result の事実が値に対応する。任意の別の r で実行した結果へ ix を付けない |
| `AtScopeRule.core_agrees` | D1 と同じ型付き・適格な入力から、規則の実行と専用の核の一歩が同じ構成子名・payload を返す。Result の注釈の差は D1 と同じ形で残す |
| `project_models` | 成功値の射影は、保持した絶対対象から文字列を返す。現在環境で起点を解決し直さない |
| `Rules.checkPathAt`・`lookupAt`・`lookupAt_sound` | 七つ目を公開パス At に固定し、その名前だけを別に解決する。旧 lookup は従前の六名だけを扱う。強めた Sound から七つ目の健全性を得る |
| `productionRules_checkPathAt`・`productionRules_sound` | 本番の七つ目は固定の公開パス At。既存の健全性定理の型のまま、追加の義務を実 δ から証明する |

`AtScopeRule.Sound` は適格な θ に限定せずに証明した。準備の成功と `checkAt.sound` から、有効な snapshot と静的上限への所属を得られるためである。Error には、`ok ≠ "Result.Error"` の下で Ok の payload がない。現在環境との一致を追加の信頼条件にはしていない。`RangeExpr.Covers` は変更せず、At の静的な判定にも σ を引数として渡さない。

### 検査の割り当てと出力

途中は対象ビルドを使った。作業末は、全 Lean ターゲットと `declaration uses sorry` の拒否を行う `formal_build` を、`scripts/check.sh --level work --base 5d3b7b378d1fd5bcad49583cb4164b279e79226b` から実行した。PATH の lake を J に結ぶ shim は、呼び出し前に元の PATH を戻す。二重のロックは取らない。本段の局所の接続は対象ビルドとこの全体ビルドで検査し、同じ検査を stage として重ねていない。

| 完了条件 | コマンド | 最終の出力・判定 |
|---|---|---|
| 規則の葉と旧六規則との接続 | `J build Benitoite.Release.Refinement.Surface.AtScopeRule Benitoite.Release.Refinement.Surface.ScopeSound` | 対象ビルド終了0 |
| 元の定義を保存した最終の局所例 | `J build Benitoite.Release.Refinement.Surface.AtScopeExamples` | `Build completed successfully (921 jobs).`、`wait=0s run=22s rc=0` |
| 作業末の既定ビルド | `/usr/bin/time -l bash scripts/check.sh --level work --base 5d3b7b378d1fd5bcad49583cb4164b279e79226b`（上記 shim） | `Build completed successfully (2527 jobs).`、`wait=0s run=267s rc=0`。`selected checks passed`、Lean の誤り0件 |
| 開始版の型の保存 | `BENITOITE_TYPE_AUDIT_OUTPUT=<控え>/D2-before-types.jsonl J env lean -M 12288 tests/refinement_type_audit.lean`（formal で実行） | `saved theorem types and statement bodies: 92377`、`wait=0s run=38s rc=0` |
| 最終環境の型の保存と公理 | 同じコマンドで保存先を `D2-after-types.jsonl` にする | `saved theorem types and statement bodies: 92434`、`wait=0s run=20s rc=0` |
| 全件の型・言明・信頼条件の保存 | 下記の `A/d2-type-compare.py` | `before_count=92377, after_count=92434, raw_identical=92377, changed=[], missing=[], added_count=57`。主な言明の公理の差分0件 |
| 旧六規則と共有する判定 | `python3 改造/r30/lean-l1/audits/d2-source-audit.py`（改造を実際のディレクトリ名に置く） | 26定義と三つの旧補助を保存。`Rules.Sound` の変更は旧六条件への `checkPathAt.Sound` の追加だけ。標準表・応答・核に差分なし |
| 禁止構文 | D1 と同じ `rg -n '\b(sorry|admit)\b|^[[:space:]]*(private[[:space:]]+|protected[[:space:]]+)?axiom\b' formal --glob '*.lean'` | 出力なし、終了1（該当なし） |
| 個人のパス、差分 | 変更した formal のソースと本段の文書・監査資料を検査し、`git diff --check` | 個人のパス0件、差分の空白エラー0件 |

監査はソースだけで代用していない。D1 の道具で、ビルド済みの開始版と最終環境の型を共有構造付きの JSON Lines として保存した。保存した全宣言の名前と内容を照合し、自動生成の補助定理も除外していない。主な言明の本体と `*Assumptions`・`TargetAgreement` の構成子の型も同じ比較に含む。本段には、D1 の標準表の追加のときのような自動生成の定義等式の例外もない。

主な言明13件の公理は開始版と同じ `{propext, Classical.choice, Quot.sound}` である。追加補題と既存の `productionRules_sound` を含む計27件の公理一覧は、この集合の部分集合であり、環境の列挙は `project axioms: []` であった。既存の信頼条件を追加・削除・強化していない。

### 正と負の局所例と作成時の関門

九つの `#guard` は、被覆・名前の振り分け・実 δ の境界を確かめる。

- At の名前は lookupAt だけで引き、旧 lookup に混ぜない。
- 起点付きの exact を同じ起点の tree が覆い、別の起点や絶対形は覆わない。secrets は secrets と Top が覆い、based は覆わない。
- 範囲変数を覆うのは同じ番号と Top だけであり、別番号・固定の狭い範囲・逆向きは拒否する。未束縛の具体化は none のままである。
- 規則の実行で、root の起点付き上限の成功値が、同じ上限・snapshot・解決済みの絶対対象を保持する。cwd の上限で同じ対象を実行すると StaticIndex になる。
- secrets は第二原子でも成功する。一覧外と空一覧は DynamicCondition で失敗する。

三つの小さな証明は、異なる成功値番号の拒否、R の成功値の Top への拡大、同じ θ で閉じた R の実応答と Result の事実の対応である。具体値を kernel へ大きく展開する評価はなく、`decide +kernel` を追加していない。

作成時の関門では、これらを「記号的に比較する範囲と、実際の応答が保持する対象・snapshot を取り違えない」という契約に割り当てた。異なる起点や変数の同一視、secrets を一原子だけに固定する変更、番号の再照合の脱落で失敗する。D1 の絶対形の δ の例はこの境界を検査しない。旧の低位の被覆の例だけでは、新しい At の規則から実 δ を呼ぶ接続を検査できないため、実応答の対を置いた。試験用のフラグや仮定は加えていない。既存テストの削除・弱化はない。formal の定義・証明（小例と監査の台本を除く）は +259 / -8行、小例と監査の台本は +105 / -0行である。

### 所要と資源統計

最終の全体検査の外側の所要は **267.785秒**、ロック待ちは0秒であった。`resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` による最大常駐量は **7,120,994,304バイト（約6.63 GiB）** である。CPU 時間は user 1669.568885秒、system 143.884367秒であった。これは今回の増分ビルドの値であり、初回の全再作成の値とは扱わない。

`/usr/bin/time -l` は実行したが、この sandbox では `sysctl kern.clockrate: Operation not permitted` のため詳細な資源表示に失敗し、time 側は終了1となった。内側の work と lake は終了0であり、shim の記録も `lake_workload_exit=0` である。time 側の終了1を Lean の失敗に数えず、最大常駐量を上記の子プロセス統計で補った。

| 全体検査の関係状態 | 内側の検査の終了 | 外側の秒数 | 子プロセスの最大常駐量（バイト） |
|---|---:|---:|---:|
| 最初の全体検査（小例の証明誤り1件） | 1 | 381.170 | 7,093,125,120 |
| 小例を修正した中間の状態（後の型監査で定義の移動を見直した） | 0 | 3.550 | 2,525,560,832 |
| 既存の型を全件保存した最終状態 | 0 | 267.785 | 7,120,994,304 |

最初の全体検査は、小例の文字列の不等号を cases で証明しようとした誤り1件で終了した。小さな判定による証明に直して、次の既定ビルドは終了0であった。その後の型比較で、関数の移動に伴う自動生成の補助定理の変更・欠落を検出したため、その状態を完了とは扱わず、旧定義を元のファイルへ戻した。下位の再比較を経て、最終の全体ビルドと全件の型の比較をやり直した。これらの再実行は、失敗と修正に対応するものである。

途中の対象ビルドでは、下位の import に必要な判定の instance、存在しない Repr の導出、run の match の取り出し、Surface.Step と核の Step の区別、guard の前のコメントの形式を修正した。secrets の一覧外と空一覧の期待する失敗名は、既存の checkAt の DynamicCondition に合わせた。いずれも標準表・既存規則・主な言明の変更で解決したものではない。

**外側の総所要は約31分（2026-11-18 09:38:32〜10:09:11、記録確定時点）である。** 読解・待ち・再検査・監査と記録を含む。見込みの上端180分の2倍に達しておらず、各 Lean コマンドも40分未満であった。

| 段 | 検査・レビュー・受け入れを含む作業 | 更新した見込み |
|---|---|---:|
| D2 | 本段の実装、局所例、既定ビルド、全型・公理・定義の監査、記録 | 実績約31分。依頼時の見込みは120〜180分 |
| D3 | 走査・到達・予算の健全性、各境界の小例、既定ビルドと旧費用の監査 | 180〜300分を維持 |
| D4 | 受理と振り分け、実入口の正負例、既定ビルドと主な言明・展開先の監査 | 150〜240分を維持 |
| D5 | 独立レビュー・処置・受け入れ | 90〜150分を維持。全比較・Rust の接続は不明 |

D3・D4 の走査・到達・振り分けは本段で実装していないため、局所の証明の所要だけで後段の見込みを短縮しなかった。

### 設計からの具体化と申し送り

- 七つ目は格納欄ではなく、唯一の公開パス At を返す固定の参照口 `Rules.checkPathAt` とした。格納欄を足すと旧構成子の自動生成の定理の型が変わるためである。交換入力が任意の At の転送関数を指定できる形にはしていない。`Rules.Sound` は七つ目も要求する。
- 旧 close・covers・okPayload を元の場所で保存した。At 側の二つの小さな補助は同一定義であり、等号も証明した。被覆の判断は複製していない。型の比較では、明示した定理と自動生成の定理をともに保存し、除外した宣言は0件である。
- D3 の呼び出し側は `AtScopeSound` を import すると、旧補助との等号・被覆・Ok・同じ値の拡大・現在環境・専用の核との対応を利用できる。AtOrigin.index を閉じる θ は、同じ実行の具体化を使う。
- 起点付き・secrets を絶対形へ変換して静的に被覆する規則、範囲変数を Top へ補完する規則は足していない。`stored` と明示拡大後の添字は区別する。
- D3 の走査・到達・予算、D4 の受理と振り分け、85受理入力／55拒否入力の実入口での分類、D5 の独立レビュー・Rust の接続・最終の全比較は後段へ残る。本段の局所の健全性を、それらの完了と同一視しない。

停止条件に当たる変更、未証明の目標、設計者の追加判断を要する点はない。D2 の実装と検査の結果を、取りまとめへ渡す。

### 控えと監査の再現

対象ビルドと全体ビルドの成功の区切りに `D2-01.patch`〜`D2-04.patch` を保存した。各回、開始版からの `git diff … -- formal` に、新規ファイルの `git diff --no-index /dev/null …` を加えた。最後の控えは25,506バイトである。git の index は変更していない。

型と公理の比較は、リポジトリの根から次で再現できる。型の入力は、前掲の D1 の Lean の道具を、該当するビルド済みの環境で実行して保存したものを指定する。

```sh
python3 改造/r30/lean-l1/audits/d2-type-compare.py \
  <開始版の型の保存先> <最終の型の保存先> \
  改造/r30/lean-l1/audits/d2-before-types.log \
  改造/r30/lean-l1/audits/d2-after-types.log
```

改造を実際のディレクトリ名に置き換える。比較の台本と小さな出力は本段のディレクトリへ保存し、上表から相対リンクした。200 KB を超える生の記録は依頼文指定の控えの置き場に保管し、次に大きさと SHA-256 を記録する。型をハッシュだけで保存したという意味ではなく、共有構造を持つ完全な型の保存も保持する。

| 記録名 | バイト数 | SHA-256 |
|---|---:|---|
| `D2-after-types.jsonl` | 466,638,987 | `5a2eb5d8e9b1af13d18e6ae9c5f237ee9499e22a97321a98115618d2421877f5` |
| `D2-before-preservation-lake.log` | 228,758 | `f2b36071ba59d2fe0cdd2b6724650143917de5331e370e50f4eb761fb8310e8e` |
| `D2-before-types.jsonl` | 466,555,039 | `03325b56fa34c5ff80750ec9ff1dc18d2b3d8e146ec44efcaf61bb3b299715a5` |
| `D2-final-lake.log` | 241,658 | `47d8cdfac51467df9fbaac1d131ee9f22df3138f83e1a44c2d839a74f393cd93` |
| `D2-first-lake.log` | 242,990 | `df2b586a6dd647cea954c63baea0d922c920ed809061b9f489853da521720670` |
| `D2-first-work.log` | 243,492 | `30597312ae64852866627473d314a451acc480d7d539288658a31b86c0ffc5e8` |
| `D2-leaf-types.jsonl` | 112,064,354 | `27af5bb577886f5f77154fa7059c38c2a16ae6e032913be279d1174acb3c9be9` |
| `D2-rejected-types.jsonl` | 466,623,819 | `bffc3ce2bb3f153ffec09ea887d3c5bcdf24d63801daddb893efa78b8607f133` |

## 段 D3

### 結果と基準

2026-11-18、D3 の実装と検査を完了した。段の開始版は `79291b6c1621382e0eec839f3cf710a57728665a`、ブランチは `m014/r30-lean` である。開始時の HEAD と基準は一致し、作業木は空であった。最終の既定ビルドは終了0、Lean の誤り0件で通った。`sorry`・`admit`・プロジェクト固有の公理は0件である。既存の92,434件の型・主な言明の本体・信頼条件の構成子の型を全件保存し、変更・欠落は0件であった。

At 専用の解析、追加の到達関係、到達した使用地点の記録と具体の局所の対応、超過した全記録の忘却、元の先行順の番号との対応を実装した。既存の1,515ファイルは、入口の import と監査用のファイルを除き、開始版とバイト単位で同じである。旧六規則・旧の費用と番号・標準表の全行・応答・核・既存の信頼条件を変えていない。処理系（`crates/`）、依存とツールチェーン、git の index と履歴も変更していない。ネットワーク、Rust の検査、測定は行わず、勧告の照合は改造全体の既存の記録を継承した。

以下の `L/`・`S/`・`J`・`<控え>` は D1・D2 と同じ表記である。`A/` は本書と同じディレクトリの `audits/` を表す。`J` は依頼で指定されたロック付きの lake の入口であり、単一ファイルの検査にも `env lean -M 12288` を付けた。

### 変更したファイル

| ファイル | 内容 |
|---|---|
| [S/AtScopeRun.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AtScopeRun.lean)（新規） | At 専用の状態と具体の局所との対応、直接 At・同じ成功値の拡大・Ok・未知・忘却の転送、独立した予算、超過後の転送の停止 |
| [S/AtScopeLower.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AtScopeLower.lean)（新規） | 名前・引数・契約位置の照合、部分式の使用地点の記録、通常／式内／式内ラムダの本体の走査、旧解析の保存 |
| [S/AtScopeReach.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AtScopeReach.lean)（新規） | 追加の具体の評価と到達、記録の健全性、全超過記録の忘却、節の範囲の束縛との対応 |
| [S/AtScopeNumbering.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AtScopeNumbering.lean)（新規） | 元の `Identity` の先行順と走査の部分列の対応、全記録と到達した使用地点の出現番号 |
| [S/AtScopeLowerExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AtScopeLowerExamples.lean)（新規） | 解析の入口を通す18個の小さな `#guard` |
| `formal/Benitoite.lean` | 新しいモジュールと小例を既定ビルドへ含める import |
| [formal/tests/refinement_type_audit.lean](../../../../../formal/tests/refinement_type_audit.lean) | D3 の21補題の公理出力を追加。D1・D2 の型の保存の道具と既存の出力を保つ |
| [design.md](design.md#段-d3-での具体化2026-11-18) | 中間の木と走査のモード、到達関係、番号・範囲の束縛、旧解析の保存の具体化を追記 |
| 本節と `A/d3-*` | 結果、型と公理の比較、保存監査、資源統計と小さな検査出力 |

### 定義と補題の言明

新しい定義と定理は `Surface.AtScopeLower` の名前空間に置いた。D2 の `AtScopeState` は変更せず、AtOrigin・AtFact・具体値との対応を再利用する。

| 定義・補題 | 言明・役割 |
|---|---|
| `State`・`State.Models`・`State.checked?` | 共有の BindingScope と At の事実列を持つ。既知の事実は、その位置の具体値と束縛番号に対応する。Checked を読むときに成功値番号を再照合する |
| `State.empty_models`・`forgetAll_models`・`extend_models`・`checked_models` | 空と忘却は任意の具体の局所に対応する。新しい位置への対応を保ち、同じ番号の Checked から `AtCheckedModels` を得る |
| `Action`・`transfer`・`absAction`・`blindAction` | 直接 At は選択した添字の Result、Ok は新しい番号の同じ成功値、拡大は被覆できる同じ値だけを記録する。未知は位置だけを作り、明示の忘却は位置を保つ |
| `heldItems`・`readCost`・`argCost`・`actionCost` | 事実を持つ位置ごとに一項。At は呼出し一回・各引数の読み取り・書込み一回、Ok は読み取りと成功した書込み、拡大は同じ成功値の照合を含む。明示の忘却は保持していた項目数。使用地点の記録と一般の bind は At の操作数を加えない |
| `ActionEval`・`transfer_models`・`Run.step_models` | 同じ θ で選択添字を閉じた r を本番の At の run へ渡す具体の一段に対し、抽象の一段と予算付きの一段が対応を保つ。At の葉は D2 の `production_sound`、Ok と拡大は D2 の値対応の補題を使う |
| `Run.enter_models`・`leave_models`・`rejoin_models` | 本体の入口で由来を仮定せず、出口と分岐の復帰で外側の対応を保つ |
| `State.FactFree`・`Run.Clean`・`Run.step_clean`・`Run.stopped_no_revive` | 停止状態の事実は全て未知であり、後続の At の bind を含む一段で再生しない |
| `Run.step_scope`・`unknown_cost` | 束縛を作る段は共有の `fresh` を一回進める。忘却は番号を保つ。一般の束縛は At の費用0で事実なし |
| `Site`・`Call`・`call?`・`bindAction` | 出現の元の番号と式、必要ならパイプの左辺の局所を持つ。同じ出現の標準の所有元・宣言名、直接の頭、全引数、契約位置の置換を照合する。At の選択添字は呼出しの範囲列から読む |
| `Plan`・`lowerExpr/Exprs/Holes/Block/Arms/Clauses` | 型付き表層から、記録・転送・逐次走査・復帰・本体の境界を持つ木を作る。定数の埋め込み本体から事実を作らない |
| `Mode.normal/at/atBind` | 通常の文、式内の一般の本体、式内ラムダ自身の本体を区別する。式内の一般の bind へ転送を増やさず、式内ラムダ自身の直接 At の bind は追跡する |
| `analyze`・`analyzeBody`・`analyzeBoth`・`legacy_preserved` | 木を予算付きで解析する。旧成分は、定義を展開すると同じ表を渡した旧 `ScopeLower.analyzeBody` と等しい。実入口では D4 の振り分け後の `legacyTable` で旧解析を動かす。振り分け前後の旧の記録・費用・番号の一致は述べない |
| `Eval`・`Reach`・`AtScopeReach` | 抽象状態・予算に依存しない追加の具体の関係。正常な前部分を評価して次へ到達し、本体の入口の値は任意、節の範囲の具体化は新しい prefix を前置する。AtScopeReach は本体から作った木への Reach |
| `eval_models`・`reach_sound`・`analyzeBody_sound`・`analyzeBody_checked` | 具体の評価で対応を保つ。到達した全使用地点には、同じ地点と具体の局所に対応する記録がある。同じ番号の成功値を読めば、保持した snapshot と静的上限への所属を得る |
| `analyze_clean`・`analyzeBody_budget_forget`・`whole_enter_stopped` | 結果の停止状態と全記録について忘却の条件を保つ。全体超過は内側の本体の入口で回復しない |
| `close_outer_shift`・`close_clause_local`・`close_checkRangeShift` | 新しい prefix の局所番号を読み、外側の番号は prefix の長さだけ移す。通常の検査器の `shiftIndex n 0` と同じ順序を保つ |
| `lowerExpr/Exprs/Holes/Block/Arms/Clauses_numbered` | 走査した出現列は、元の `Identity` の先行順の同じ番号を持つ部分列である |
| `analyze_trace`・`analyzeBody_occurrences`・`reach_occurrences` | 予算・状態によらず記録の出現列は走査の列と一致し、全記録と到達した使用地点が元の出現一覧に入る |

健全性の補題は、`ok ≠ "Result.Error"` という既存の Ok の識別条件を使う。At の成功は実際の準備と検査が与える値の対応から証明し、外側の値の型、節の witness、任意の別の範囲で実行した結果から事実を作っていない。新しい信頼条件は加えていない。

### 検査の割り当てと出力

途中は対象ビルドで葉・走査・証明・局所例を検査した。作業末は、全 Lean ターゲットと未証明宣言の拒否を行う `formal_build` を `scripts/check.sh --level work --base 79291b6c1621382e0eec839f3cf710a57728665a` から実行した。PATH の lake を J へ結ぶ shim は、呼び出す前に元の PATH へ戻して二重ロックを避ける。Rust の検査は追加していない。D3 内の接続は対象ビルドとこの全体ビルドで確認し、同じ集合を stage として重ねていない。

| 完了条件 | コマンド | 最終の出力・判定 |
|---|---|---|
| 葉・走査・到達・番号と小例 | `J build Benitoite.Release.Refinement.Surface.AtScopeLowerExamples` | `Build completed successfully (925 jobs).`、18個の `#guard` が成功 |
| 作業末の既定ビルド | `/usr/bin/time -l bash scripts/check.sh --level work --base 79291b6c1621382e0eec839f3cf710a57728665a`（上記 shim） | `Build completed successfully (2532 jobs).`、`wait=0s run=2s rc=0`、`selected checks passed`、Lean の誤り0件。[出力の抜粋](audits/d3-build.log) |
| 開始版の型と公理の保存 | `BENITOITE_TYPE_AUDIT_OUTPUT=<控え>/D3-before-types.jsonl J env lean -M 12288 tests/refinement_type_audit.lean`（formal で実行） | `saved theorem types and statement bodies: 92434`、`wait=0s run=28s rc=0`。[出力](audits/d3-before-types.log) |
| 最終環境の型と公理の保存 | 同じコマンドで保存先を `D3-after-types.jsonl` にする | `saved theorem types and statement bodies: 92749`、終了0、`project axioms: []`。[出力](audits/d3-after-types.log) |
| 全件の型・言明・信頼条件の比較 | `python3 A/d3-type-compare.py <前の型> <後の型> A/d3-before-types.log A/d3-after-types.log` | `raw_identical=92434, changed=[], missing=[], added_count=315`、公理の差分0件。[比較結果](audits/d3-type-compare.json) |
| 旧六規則・費用・番号・標準表の保存 | `python3 A/d3-source-audit.py`（根から実際のパスで実行） | 既存1,515ファイルが同一。既存ファイルの変更は入口と監査の二つだけ。標準表・応答・核・旧 Scope の定義は同一。[監査結果](audits/d3-source-audit.json) |
| 番号と範囲の束縛 | 上記対象ビルドと全体ビルド | `Run.step_scope`、元の先行順の部分列、全記録の出現、prefix と `CheckRangeShift` の対応を証明し、公理も出力した |
| 禁止構文 | `rg -n '\b(sorry|admit)\b|^[[:space:]]*(private[[:space:]]+|protected[[:space:]]+)?axiom\b' formal --glob '*.lean'` | 出力なし、終了1（該当なし） |
| 個人のパスと差分 | 新規 formal・本段の文書と監査資料を検査し、`git diff --check`。新規ファイルの行末も検査 | 個人のパス0件、空白の誤り0件。[最終確認](audits/d3-final-check.log) |

型の比較は、明示した定理に加え、Lean が自動生成した定義等式と補助定理を除外せずに行った。主な言明の本体と `*Assumptions`・`TargetAgreement` の構成子の型も、D1 の道具が保存した共有構造付き JSON Lines の全件比較に含む。型をハッシュだけで保存したという意味ではない。比較から除外した宣言は0件である。

主な言明13件と D2 の14補題の公理依存は、開始版と同じである。D3 の21補題を加えた48件の依存は全て `{propext, Classical.choice, Quot.sound}` の部分集合であり、プロジェクト内の `axiom` の列挙は空である。主な言明・既存の六規則・標準表の行・既存の定理の型・信頼条件の変更も0件である。

### 小例と作成時の関門

18個の `#guard` は、表層の本体から実際の解析と名前の照合を通し、各射影・拡大の使用地点で得た既知／未知の添字を観測する。

- bind の拡大では新しい番号へ拡大先の添字を保存し、別名では保存しない。
- パイプの射影と拡大では左辺の局所を位置0へ補い、右辺の元の番号を保つ。
- try の入力と die の説明の内部は読み、try の返す値への事実は作らない。
- 式内ラムダ自身の At は追跡し、外側の成功の事実は捕捉しない。
- 式内の一般の本体には、新しい At の bind の転送を増やさない。
- 節内の新しい At は `.rvar 0` のまま追跡する。節引数、外側の事実、同じ番号を使う前の節からは追跡しない。
- 未保存の直接 match、別の所有元、不足する範囲列と引数、重複する契約位置から事実を作らない。
- 同じ本体の超過後には、後続の At で復活しない。全体超過は内側のラムダにも及び、本体だけの超過は新しい本体で回復しても外側へ戻ると停止を保つ。
- 使用地点の記録の数で費用が増えず、At=3、Ok=2、拡大=4 の小例が九操作となる。

作成時の関門では、これらを「走査する使用地点、局所の番号、本体の境界と予算を取り違えない」という解析の契約に割り当てた。子の走査漏れ、パイプの契約位置の欠落、別名への誤った転送、式内の一般の bind への過剰な転送、境界を越す捕捉、全体超過の回復で失敗する。D2 の例は一段の規則と δ の境界であり、表層から走査して得る記録を検査しないため、本段の例をその境界に置いた。試験用の信頼条件・フラグ・交換入力の印は追加していない。既存のテストは削除・弱化していない。新規の解析・証明は892行、小例は129行である。これに入口の import、監査用の公理出力、監査の台本を加えた。

### 所要と資源統計

最終の全体検査の外側の所要は **2.101秒**、ロック待ちは0秒、子プロセスの最大常駐量は **2,527,035,392バイト（約2.35 GiB）** である。CPU 時間は user 1.327386秒、system 1.640711秒であった。[資源統計](audits/d3-build-resource.json)に保存した。D1・D2 と途中の対象ビルドの生成物を使った増分ビルドの値であり、全再作成の所要・最大常駐量とは扱わない。

`/usr/bin/time -l` は実行したが、`sysctl kern.clockrate: Operation not permitted` により詳細の表示に失敗し、time 側は終了1となった。内側の work と lake は終了0で、shim も `lake_workload_exit=0` を記録した。最大常駐量は D1・D2 と同じく `resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` で補った。

途中の対象ビルドでは、Option の bind の簡約、型注釈、予約語、部分列の名前空間と結合順、相互帰納の停止性の証明を修正した。番号の証明では全仮定を `simp_all` で簡約すると heartbeat を超えたため、変数を置換してから `simp_wf` と算術でサイズの減少だけを示す形にした。小例の型・構成子・Key の型の誤りも修正した。最初の作業末の全体検査は8.281秒で成功し、その後のコメントの修正を含む最終状態を上記の2.101秒の検査で確認した。いずれも、既存の言明や公理を変えて解決したものではない。一つの Lean コマンドは全て40分未満であった。

**外側の総所要は約32分（2026-11-18 10:10:34〜10:42台、記録確定時点）である。** 依頼の見込みの上端300分の2倍に達していない。

| 段 | 検査・レビュー・受け入れを含む作業 | 更新した見込み |
|---|---|---:|
| D3 | 走査・到達・全記録の健全性、予算・番号・範囲の束縛、局所例、既定ビルド、型と公理の監査、記録 | 実績約32分。依頼時は180〜300分 |
| D4 | 受理と振り分けの全件性、実入口の代表の正負例、既定ビルドと旧言明・展開先・公理の監査、形式化の写しの更新 | 150〜240分を維持 |
| D5 | 独立レビュー・処置・受け入れ、関係状態の全比較と Rust の接続 | レビュー・処置90〜150分を維持。全比較と Rust の接続は不明 |

D4 の受理と振り分けの証明、D5 の独立レビューは未実施である。今回の増分ビルドや走査の実績だけを根拠に、後段の見込みを短縮しなかった。

### 設計からの具体化と申し送り

- AtScopeLower は、表層から中間の木を作って解析する構成にした。到達関係もこの木の上で定義した。木を交換入力から受け取る入口はなく、型や任意の真偽値を由来の根拠にしていない。承認済み設計の範囲を変えるずれはない。
- `AtScopeReach` は追加の具体の到達関係であり、旧 Scope の到達関係や核の全実行を定義し直すものではない。At の実行葉と核の対応は D2 の補題へ依存する。核の全実行との一般の一致、Rust の85受理入力と55拒否入力の実入口の分類を完了したとは扱わない。
- D4 は `AtScopeNumbering` を import すると、解析・到達・忘却・番号・範囲の束縛の補題を利用できる。記録は `Record.site` に元の Key・式・パイプの補充位置、`Record.state` に At の状態、`Record.exceeded` に超過理由を持つ。`call?` の結果の実引数が一つの `.loc i` であることと、全ての該当記録の `checked? i` を照合して振り分ける。
- 既知の At 由来に対する被覆失敗を旧側へ戻す処置はしない。無記録・未知・超過、標準の所有元の不一致、不完全な引数は既知の由来へ補完しない。通常の型検査と At の受理は D4 で接続する。
- 旧解析の定義は変えず、新しい記録を旧の ScopeAccept へ追加しない。D4 の実入口では振り分け後の `legacyTable` を使い、振り分けた出現の旧側の段は規則なしとなる。`legacy_preserved` は同じ表についての定義上の等式であり、振り分け前後の旧の費用・番号・記録の一致は述べない。
- 混在する本体の At の費用と Rust の全 Scope 予算との限界値付近の対応は、設計どおり D5 の照合対象である。`analyzeBoth` の二成分の費用の和と Rust の一つの予算が等しいとは述べない。

停止条件に当たる変更、未証明の目標、型検査を通した反例で処置を保留したもの、設計者の追加判断を要する点はない。D3 の実装と検査の結果を取りまとめへ渡す。

### 控えと監査の再現

成功した対象ビルドと全体ビルドの区切りに `D3-01.patch`〜`D3-03.patch` を保存した。開始版からの `git diff … -- formal` に、新規ファイルの `git diff --no-index /dev/null …` を加えた。最終の控えは54,068バイトである。git の index は変更していない。

型の保存は前掲の J のコマンドで行い、比較は根から次で再現できる。型の入力は該当するビルド済みの環境で保存したものを指定する。

```sh
python3 改造/r30/lean-l1/audits/d3-type-compare.py \
  <開始版の型の保存先> <最終の型の保存先> \
  改造/r30/lean-l1/audits/d3-before-types.log \
  改造/r30/lean-l1/audits/d3-after-types.log
python3 改造/r30/lean-l1/audits/d3-source-audit.py
```

改造を実際のディレクトリ名に置き換える。小さな出力と比較の台本は上記の相対リンク先へ保存した。200 KB を超える生の記録は依頼で指定した控えの置き場に保持し、本段の文書には大きさと SHA-256 を残す。

| 記録名 | バイト数 | SHA-256 |
|---|---:|---|
| `D3-before-types.jsonl` | 466,638,987 | `5a2eb5d8e9b1af13d18e6ae9c5f237ee9499e22a97321a98115618d2421877f5` |
| `D3-after-types.jsonl` | 467,924,875 | `e70db87916722665800b24f3b4abf891eac702adf7f3005c87fe202da3acea04` |
| `D3-final-lake.log` | 228,715 | `7bd59c60684ec1a4b57868886931fee7d52292f4aaa73504db48360224cc6bc5` |


## 段 D4

### 基準と範囲

基準のコミットは `7a0f60de6dee55218464b2064ee2e5945199aad0`、ブランチは `m014/r30-lean` である。作業開始は2026-11-18 10:44:05、開始時の HEAD は基準と同じで、作業木に差分はなかった。処理系（`crates/`）・依存・固定したツールチェーンは変更せず、git の書き込みも行っていない。改造全体の勧告照合を継承し、新しい照合を行ったとは扱わない。

At の全記録の受理と旧六規則・元の引数の選択との振り分けを実装し、`checkProgramAccepted` へ接続した。最終の既定ビルドは終了0、Lean の誤り0件である。実入口の17個の `#guard` が成功した。標準表・署名・δ・組込みの許容表の行は開始版と同じで、追加の行は0件である。

本節の `L/` は `formal/Benitoite/Release/Refinement/`、`J` は依頼で指定されたロック付きの包み（担当 `codex`）、`A/` は本節の `audits/` を表す。Lean のコマンドは全て J を通した。一つのファイルを検査するコマンドには `env lean -M 12288` を付けた。

### 変えたファイル

| ファイル | 内容 |
|---|---|
| `L/Surface/AtScopeAccept.lean`（新規） | 全記録の認定、位置0と拡大先の受理、旧側への振り分け、全具体化の被覆、到達した保持対象の所属 |
| `L/Surface/CheckAcceptBase.lean` | `acceptAt` と旧側の成功の双方を要求する実入口、旧の結論の取り出し、定義とメソッドの At の結論 |
| `L/Surface/CheckAcceptedRanges.lean` | 既存の結論へ `acceptFn_legacy` を適用する証明の追随。言明は同じ |
| `L/Surface/RangeStandard.lean`、`L/Surface/CheckOpenArgumentLeaves.lean` | D1 の同じ At 一行を、開いた範囲引数の有限な許容の名前の列へ接続。旧の名前と条件は保存 |
| `formal/Benitoite/Exchange/Observe.lean` | `acceptInput_tableSound` の証明に既存の `primResolve` を明示。言明は同じ |
| `L/Surface/AtScopeEntryExamples.lean`（新規） | 実際の標準署名・宣言・型検査・受理を通す17個の正負の `#guard`。評価用の同値の証明 |
| `formal/Benitoite.lean`、`formal/tests/refinement_type_audit.lean` | 既定の import、公理の出力と全件の型の保存 |
| `docs/design/01-spec/01-12-core-calculus.md`、`docs/design/07-quality/07-04-formal-semantics.md` | At の定義・規則・到達・受理の写し、対応表、保証の範囲。標準17署名・459行／純粋443行の写し |
| `r30/lean-l1/design.md`、本節、`audits/d4-*` | 実装名への対応表、具体化、入力の再分類、検査と監査の記録 |

Lean の規則・定義・証明は新規232行を含めて **312行追加・15行削除**、実入口の例・監査・import は **195行追加・削除0行**である。[行数](audits/d4-lines.json)に内訳の集計を残した。既存の試験は削除・弱化していない。

### 定義と補題の言明

`source?` は標準の所有元・名前・完全な引数・契約位置・唯一の局所・成功値番号を照合する。`dispatched` は、同じ出現の記録が非空で、全記録に成功の由来がある場合だけ真になる。認定する段階で被覆を条件にせず、`acceptRecords` が全記録の被覆を別に検査する。このため既知の被覆失敗を旧側へ戻さない。`legacyTable` は認定した出現の `apiAt` だけを外し、宣言ごとの規則を保つ。

| 追加した公開の補題 | 前提と結論 |
|---|---|
| `AtScopeAccept.dispatched_sources` | 振り分けが真 → 記録が非空で、該当する全記録の `source?` が成功 |
| `source_local` | `source? = some (c,o)` → 唯一の実引数が `.loc i` で、同じ位置の `checked? i = some o` |
| `acceptIndex_sound` | 既知の添字の受理 → `AtCovers contract source = true` |
| `acceptCall_sound` | 呼び出しの受理、元の添字が θ で r に閉じる → 位置0に契約があり、同じ θ で閉じた契約が r を覆う |
| `acceptCall_widen` | 拡大の受理 → 範囲列は元・先の二位置を持ち、拡大先が元の添字を覆う |
| `legacy_rule` | 振り分けが偽 → 旧の規則の適用先は同じ |
| `at_dispatch_total` | 全記録の受理と振り分けが真 → 旧側の規則は外れ、同じ鍵の全記録で At の受理が成功 |
| `dispatch_cases` | 全記録の受理 → 各出現は旧規則を保つか、At の全記録検査を通って旧側から外れる |
| `no_at_legacy` | 全ての鍵で振り分けが偽 → 旧表が等しく、At の検査は空の成功。`legacy_preserved` は同じ表の旧解析についての定義上の等式であり、振り分けがない場合に表の一致と組み合わせられる |
| `record_ranges` | 受理した認定記録と元の添字の具体化 → 同じ θ の位置0の契約と被覆 |
| `record_target` | 受理した認定記録、状態と具体の局所の対応、同じ成功値 → 保存 snapshot の下で保持対象が契約に所属 |
| `acceptBody_target` | 本体の At の受理、追加の具体の到達、振り分け → 到達した使用地点の認定した成功値について契約の所属 |
| `CheckAccept.acceptFn_legacy` | At と旧側の合成した成功 → 従来の閉じた本体の成功 |
| `Accepted.at_body`、`at_method` | 全体の受理と定義／メソッドの lookup → その本体の At の検査の成功 |
| `Accepted.at_dispatch` | 全体の受理と定義の振り分け → 旧側から外した鍵の全 At 記録の成功 |
| `Accepted.at_ranges`、`at_method_ranges` | 全体の受理、認定した使用地点、元の添字の具体化 → 定義／メソッドの同じ θ の契約と被覆 |

`acceptFn`・`acceptDef` は同じ `acceptAt` の成功と旧側の成功の両方を要求する。`Accepted` の全定義・全実装メソッドの量化の形は保った。旧の `Accepted.def_body`・`def_body_no_ranges`・`method_body` の結論は後半の成功から取り出す。新しい所属の結論は追加の `AtScopeReach` に対するものであり、核の全実行との一般の一致を結論しない。

### 完了条件と実行した検査

| 項目 | コマンド又は比較 | 結果 |
|---|---|---|
| 受理と振り分け | `J build Benitoite.Release.Refinement.Surface.AtScopeAccept` | 対象ビルド成功。振り分けの全件性と被覆・所属を証明 |
| 旧の結論と実入口 | `J build Benitoite.Release.Refinement.Surface.CheckAcceptedRanges Benitoite.Release.Refinement.Surface.CheckAccept` | 対象ビルド成功。既存の定理の型は保持 |
| 実入口の正負 | `J build Benitoite.Release.Refinement.Surface.AtScopeEntryExamples` と最終の既定ビルド | 最終状態の17 guard が成功。最終の全体ビルドでは同モジュール38秒。最終状態のキャッシュを使う全体ビルドも成功 |
| 作業末の既定ビルド | `/usr/bin/time -l bash scripts/check.sh --level work --base 7a0f60de6dee55218464b2064ee2e5945199aad0 --only formal_build`（J へ全引数を渡す shim） | `Build completed successfully (2541 jobs).`、`wait=0s run=42s rc=0`、`selected checks passed`、Lean の誤り0件。[出力](audits/d4-build.log) |
| 開始版の型と公理の保存 | `BENITOITE_TYPE_AUDIT_OUTPUT=<控え>/D4-before-types.jsonl J env lean -M 12288 tests/refinement_type_audit.lean` | `saved theorem types and statement bodies: 92749`、終了0。[出力](audits/d4-before-types.log) |
| 最終環境の型と公理の保存 | 同じコマンドで保存先を `D4-after-types.jsonl` にする | `saved theorem types and statement bodies: 94987`、終了0、`project axioms: []`。[出力](audits/d4-after-types.log) |
| 型・言明・信頼条件と公理の比較 | `python3 A/d4-type-compare.py <前の型> <後の型> <前の出力> <後の出力>` | 手書きの定理の型の変更・欠落0件、主な言明・信頼条件の変更0件、公理依存の既存48件の差分0件。生成した等式等も下記のとおり全差分を分類。[比較結果](audits/d4-type-compare.json) |
| 旧六規則・標準表・展開先 | `python3 A/d4-source-audit.py`（根から実際のパスで実行） | 対象外の既存1,515ファイルが同一。標準全行・応答・許容表と、旧六規則・走査・到達・予算・番号・元の引数の選択が同一。[結果](audits/d4-source-audit.json) |
| 01-12 と07-04 の写し | 上のソース監査と本文の照合 | At の規則・到達・受理・保証の範囲と対応表を更新。01-12 の入力例の text ブロック24個は開始版と同じで、Rust の検査を追加しなかった |
| 禁止構文 | `rg -n '\b(sorry|admit)\b|^[[:space:]]*(private[[:space:]]+|protected[[:space:]]+)?axiom\b' formal --glob '*.lean'` | 出力なし、終了1（該当なし）。公理の実際の依存も別に検査 |
| 差分・個人のパス・行末 | `git diff --check`、新規 formal と本段の記録を検査 | 空白の誤り0件、個人の絶対パス0件。[最終確認](audits/d4-final-check.log) |

最初の全体の完了候補は、`Observe.acceptInput_tableSound` の `_` で指定していた resolve が推論できず、Lean の実エラー1件で終了1となった。その証明に同じ `primResolve key body` を明示した後、最終候補を再検査した。全体検査は最初399.147秒、証明修正後18.621秒、検査用の許容条件を使用する標準の三宣言へ揃えた最終42.165秒の計三回である。証明と検査入力の修正ごとに必要な確認を行った。stage の受理の新しい接続の確認には、同じ最終状態のこの既定ビルドと guard の成功を引用する。Rust との全比較はこの検査に含めない。

### 型の全件比較と展開先の監査

保存対象の92,749件のうち、92,712件は名前を含む記録が完全一致した。残り37件を除外せず、D1 と同様に手書きの定理と自動生成した定理を分けて照合した。

- 定義の右辺に追随する生成等式6件は、`CheckAccept.tableFor.eq_1`・`acceptFn.eq_1`・`acceptDef.eq_1` と `CheckOpenArguments.standardRanges.eq_1`・`eq_2`・`eq_def` である。右辺の変更は、At の全記録と旧側をともに要求すること、認定した鍵だけを外すこと、了承済みの At 一行の有限な許容に対応する。手書きの定理の言明を変えたものではない。
- `CheckInfer.coerceExpr.eq_1` と `CheckOpenInfer.coerceExpr.eq_1` の2件は束縛名だけの差分であり、束縛名を除く完全な型の DAG が一致した。両関数のソースは開始版と同じである。
- `Identity.preorderExprs` と `ScopeLower.argForm`・`lowerArgs`・`pick` の match の等式の私有コピー29件は、生成された所有モジュールの名前が変わった。各件について、同じ元の補助定理の残るコピーと**完全な型の DAG が一致**することを確認した。型のハッシュだけを保存したものではなく、未対応のコピーは0件である。これらの元の定義も開始版と同じである。

比較器は、この6等式・2束縛名・29コピー以外の既存の差分を拒否する。比較対象から除いた既存宣言は0件であり、主な言明の本体と `*Assumptions`・`TargetAgreement` の構成子の型も保存対象に含む。追加された名前は2,267件で、自動生成した補助定理も含む。全体の型の保存物にその内容を残した。

展開先では、`MainStatements`・核と表層の型付け・`Builtins.*Assumptions`・`TargetAgreement`・`Input.Sound`・`CheckedUnder`・`DefSupport`・`ImplSupport` を保存した。変更した `Accepted` の経路は、型付けの成功と At／旧側の二つの成功を要求し、全定義・全メソッドの量化を保つ。開いた範囲の `RangeCheck` と `standardRanges` は既存の標準名の条件を変えず、D1 の一行だけを加えた。この展開先の差分はソース監査でも固定した。

公理依存は主な言明13件と D2・D3 の補題を含む既存48件で同じであった。D4 の公開18補題と、評価の同値・実表の lookup の6補題を加えた72件は、全て `{propext, Classical.choice, Quot.sound}` の部分集合である。プロジェクト固有の `axiom` は空であり、`sorry`・`admit`・新しい `Builtins.*Assumptions`・信頼条件・結論の弱化はない。

### 実入口の代表と作成時の関門

17個の guard は、型付けだけでは不足する「At の受理が実入口に接続していること」を主に検査する。絶対形・based・secrets・R の射影、based exact から同じ起点の tree へ bind で拡大してからの射影、R から同じ R／Top への bind の拡大、パイプの射影と拡大、構成子の引数、リスト内のラムダ自身での At が正例である。

負例のうち、未知の狭い引数の二文脈、別名、外側の成功の事実を捕捉するラムダの四例は、通常の型検査が成功した上で実入口が `.cover … .unknownSource` を返すことを確認した。未知の Top の通常の受理は保つ。既知の異なる起点への拡大は、At の検査が `notCovered` を返し、実入口も拒否することを別に確認した。後者は標準の型検査側でも被覆を要求するので、「型が付いたのに At が拒否した」例としては数えない。

作成時の関門では、D3 の記録の観測だけでは、型検査との順序、`tableFor` の振り分け、At の検査の呼び忘れを検出できないことを確認した。At の検査を外す退行、パイプの供給元を失う退行、成功値と別名・捕捉を同一視する退行で失敗する。試験用の信頼条件・本番のフラグ・交換入力の印は追加していない。

実入口は noncomputable なので、cbv の評価結果を `#guard` の評価器へ渡した。被覆の Decidable をそのまま cbv で展開する試行では heartbeat 上限に達した。大きな具体値を作らず、`expressionCovers_spec`・`expressionCovers_decide`・`indexCovers_eval` で既存の判定との全入力の同値を証明し、その等号を局所の評価にだけ使う形にした。`decide +kernel` による具体値の展開は行っていない。通常の型検査の入力にも同じ有限な被覆判定を使う。標準の署名の lookup は実際の合成表と `rfl` で結んだ。

[85受理入力の代表と55拒否入力の分類](audits/d4-input-classification.md)は、三つの Rust の表を現在のソースから読み直した記録である。A=75、B=4、C=6 の計85入力、既存動作の対照10入力、拒否は未知29・被覆不成立26の計55入力である。Rust の試験を再実行したことや、85入力を交換器から全て読み出して全比較したことを意味しない。

### 所要と資源統計

最終の全体検査は外側42.165秒、ロック待ち0秒、最大常駐量 **2,576,072,704バイト（約2.40 GiB）**、CPU 時間 user 40.234614秒・system 2.822762秒であった。[資源統計](audits/d4-build-resource.json)に保存した。最初の全体の再構築は399.147秒で、最大常駐量6,823,952,384バイト（約6.36 GiB）であった。[最初の統計](audits/d4-first-build-resource.json)も残した。成功した最終検査は増分の値であり、全再作成の所要と扱わない。

`/usr/bin/time -l` は両候補で実行したが、`sysctl kern.clockrate: Operation not permitted` で詳細の表示に失敗し、time 側は終了1となった。最終の内側の work と lake は終了0であり、shim も `lake_workload_exit=0` を記録した。最大常駐量は依頼のとおり `resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` で補った。一つの Lean コマンドは全て40分未満であり、並行する Rust の作業のプロセスを止めていない。

**外側の総所要は約78分（2026-11-18 10:44:05〜12:01:51、記録確定時点）である。** 見込みの上端240分の2倍には達していない。

| 段 | 検査・測定・レビュー・受け入れを含む残る作業 | 更新した見込み |
|---|---|---:|
| D4 | 受理・振り分け・実入口の正負、既定ビルド、型と展開先・公理の監査、写しと記録 | 実績約78分。依頼時150〜240分 |
| D5 | 独立レビュー・指摘処置・受け入れ、Rust の交換器／比較器の接続と最終の関係状態の全比較 | レビュー・処置90〜150分を維持。Rust の接続・全比較は不明 |

### 設計からの具体化と申し送り

- At の入口の局所は全て未知なので、`bodyRecords` は空の局所番号から始める。既存の `tableFor` の型に引数数を足さず、At の成功値番号は同じ At の成分内で照合し、旧側との照合は元の Key で行う。`State.empty_models` は任意の具体の局所列についてこの入口を正当化する。旧の `entryScope`・費用・記録・選択は保つ。
- D1 の同じ標準行について、開いた範囲の有限な許容にも名前を接続した。追加の標準行、旧行の意味の変更、公理・信頼条件・主な言明の変更、書ける形の制限はない。
- `AtScopeReach` と実行葉・専用の核の At の局所の対応を、核の全実行と表層の評価の一般対応へ広げていない。型が付いた反例として処置を保留しているもの、未証明の目標はない。
- Rust が新しい Lean の規則を越える型検査済みの反例は、今回の三表の読み直しと代表例では得ていない。P1 の一般の成立や、Rust との全入力の一致を確認したとは述べない。85入力と55入力の交換、専用の核の At と純粋 δ の対応、混在した予算の限界値付近、節と部分式の番号の最終の全比較は D5 の取りまとめの担当である。

D4 の実装・検査の結果を取りまとめへ渡す。設計者の追加判断を要する停止条件には当たっていない。独立レビュー・受け入れと Rust との接続・全比較は未実施である。

### 控えと監査の再現

区切りに `D4-01.patch`〜`D4-03.patch` を保存した。開始版からの `git diff … -- formal` に、新規ファイルの `git diff --no-index /dev/null …` を加えた。最終の控えは38,870バイト、SHA-256 は `631491a2aab25a4127aa53495345cb04fffb921a06bba0223abac49f526425f7` である。git の index は変更していない。

比較は根から次で再現できる。改造を実際のディレクトリ名に置き換え、二つの型の保存物には各状態のビルド済みの環境から保存したものを指定する。

```sh
python3 改造/r30/lean-l1/audits/d4-type-compare.py \
  <開始版の型の保存先> <最終の型の保存先> \
  改造/r30/lean-l1/audits/d4-before-types.log \
  改造/r30/lean-l1/audits/d4-after-types.log
python3 改造/r30/lean-l1/audits/d4-source-audit.py
```

200 KB を超える生の記録は依頼で指定した控えの置き場に保持し、本節には大きさと SHA-256 を残す。[一覧](audits/d4-large-artifacts.json)も保存した。

| 記録名 | バイト数 | SHA-256 |
|---|---:|---|
| `D4-before-types.jsonl` | 467,924,875 | `e70db87916722665800b24f3b4abf891eac702adf7f3005c87fe202da3acea04` |
| `D4-after-types.jsonl` | 490,976,075 | `99e5623927cbba81794254ed4b9bc3bbb62763c3a337f237fddeb82edb42d16d` |
| `D4-first-lake.log` | 241,690 | `aadb9fc8f8ba3377250a22383ca6854c3c826fa749f6e8074e2a73acd6c28939` |
| `D4-final-lake.log` | 228,736 | `a9056caba18e561723af7c89fc2c83c956c016ab6c232bbaa7f93c5a365cef99` |


## 段 D4b

2026-11-18。開始版は `b7937f3fc9bbf4548c9c55af5563b6aed87ec707`、ブランチは `m014/r30-lean` である。独立レビュー RV-R30-L1 の所見1〜4を処置した。レビュー記録は読み取りだけとし、変更していない。git の index・参照・履歴への書き込みはしていない。

本節の `L/` は `formal/Benitoite/Release/Refinement/`、`A/` は本節の `audits/`、`J` は依頼で指定されたロック付きの包み（担当 `codex`、指定されたロックの置き場）、`C/` は依頼で指定された控えの置き場を表す。Lean のコマンドは全て J を通し、一つのファイルは `env lean -M 12288` で検査した。

### 変更したファイルと所見の処置

| ファイル | 処置と根拠 |
|---|---|
| `L/Surface/AtScopeLower.lean` | 所見1: `.withE` の値 `e` に `ordinary` を渡す。文の中の with の値を通常の式として辿る処理系の `scope/lower.rs` の `with`・`expression` に揃える。`ordinary = false` の値の走査は同じである。所見3: `analyzeBoth`・`legacy_preserved` の説明を同じ表についての定義上の等式へ限定する |
| `L/Surface/AtScopeRun.lean` | 所見2の案A: `.widen` と `.okArm` は転送が事実を作らなければ費用0とする。転送と保持数の定義は変えない |
| `L/Surface/AtScopeEntryExamples.lean` | 所見1の実入口の正例。with の値のブロックで At の Result を bind し、一変数の Ok 腕で非 Top の起点付き契約の射影を行い、値の末尾で資源型の引数を返す。通常の型検査と必須の受理を別々の guard で確認する |
| `L/Surface/AtScopeLowerExamples.lean` | 所見2の予算の境界例。由来のない式内の Ok 腕と、式内ラムダの拡大の後で新しい At を射影し、五操作の上限で成功することを一つの guard で確認する |
| `docs/design/01-spec/01-12-core-calculus.md` | 所見1の通常の式の扱い、所見3の定理の範囲、所見4の現在の件数を写しへ反映する |
| `docs/design/07-quality/07-04-formal-semantics.md` | 所見4の共通署名・範囲 API・標準行・純粋な行の件数を直す。処理系の静的な接続の「純粋六宣言」は D5 の範囲なので保つ |
| 本書の D3・D4 と本節、`A/d4b-*` | 所見3の過大な説明を直し、今回の検査・比較・定義からの集計を記録する |

`AtScopeNumbering.lowerExpr_numbered`・`lowerExprs_numbered`・`lowerBlock_numbered` などは、既存の証明が走査モードを任意に量化しており、そのまま新しい定義を証明できた。`transfer_models`・`Run.step_models`・`Run.step_clean`・`Run.step_scope`・到達と予算超過の健全性の証明も、費用の具体の値を使わない。予算検査の成功では転送の健全性、失敗では忘却した状態の健全性を使うためである。**処置1・2で証明ソースだけを変更した既存の定理は0件**である。言明を変更して解決した箇所はない。定義変更に追随した自動生成の等式は、後述の全件比較で別に分類する。

`legacy_preserved` は、`analyzeBoth` の第1成分が同じ表 T での `ScopeLower.analyzeBody` であることを、定義を展開して `rfl` で示す。実入口の旧解析は振り分け後の `legacyTable` を使う。振り分けた出現では旧規則が無くなり、旧側の書込みの費用も付かない。振り分け前後の異なる表で費用・番号・記録が一致するという説明は削った。振り分けがない場合の表の一致は、既存の `no_at_legacy` が別に示す。

### 処理系との段ごとの費用の比較

比較先は `crates/benitoite/src/typeck/scope/local.rs` の `step`・`arg_cost` と `scope/lower.rs` の通常・式内の走査である。下表の `readAt(i)` は Lean の `readCost st i`、`fact` は At の転送が返す事実を表す。処理系の段を同じ順に辿り、同じ `Limits` を使い、At の事実が処理系の `Selected` の事実に対応する場合を比較する。Rust の予算の総計には旧の事実と操作も含まれる。

| 対応する段 | Lean の At 成分 | 処理系の対応する計上と比較 |
|---|---|---|
| At の直接 bind | `1 + Σ argCost + 1` | 正常に同定・解決した At の Bind は `1 + Σ arg_cost + 1`。局所の読み取りは1、Checked の事実があれば追加1であり、At の事実だけを持つ Lean の読み取り費用は処理系以下 |
| 事実を作る拡大の bind | `1 + readAt(i) + 1` | 同じ Checked と成功値番号を持つ WidenPath の Bind も同じ式。事実を書き込む1操作を含む |
| 事実を作らない拡大の bind | `0` | 式内ラムダの `at_only = true` の Bind も0。通常の Bind は `1 + Σ arg_cost` を計上し得るので、モードを持たない Lean の0はそれ以下 |
| 保存した At Result の一変数の Ok 腕 | `2` | 処理系も `1 + origin.is_some()` の2 |
| At の由来のない Ok 腕 | `0` | 式内の `at_only = true` で由来がなければ0。通常の Ok 腕では1以上になり得るため、Lean はそれ以下。旧の Result に由来がある場合も At 成分では0 |
| その他の束縛・使用地点の記録 | `0` | 通常の束縛の処理系の費用は非負。Record・ReadAt は操作数を加算しない |
| 分岐の保存・復帰、本体の出入り | 操作数の追加0、内側の予算を引き継ぐ | 処理系の Save/Restore・Enter/Leave も操作数の追加0。At の保持数と外側の保持数は、対応する処理系の保持数の部分集合として数える |

この比較では、At 成分の本体・全体の操作数と保持数は、各段の処理系の総計を超えない。したがって、今回の事実を作らない段の過剰計上により Lean の At の予算が先に尽きる差はなくなる。一般の入力で走査と番号が対応することや Rust との全比較まで Lean で証明したという意味ではない。それらと旧側・At 側を合わせた限界値付近の照合は D5 へ残す。

### 例の作成時の関門と修正前後の確認

with の例が守る契約は、文の中の with の値で新しい At の由来を追跡し、同じ成功値の非 Top の射影を実入口で受理することである。`.withE` で `ordinary` を落とす退行で失敗し、既存17 guard には with の値のブロックがないため重複しない。既存の実入口と `at_entry%` を使い、本番用の差し込み口は追加していない。資源作成 API はこの模型の標準行に追加せず、既存の模型が資源とする `File.Handle` の引数をブロックの末尾で返す。標準表にある資源分類を評価するための `rfl` の補題を、既存の三署名の補題と同じ guard の評価器へ登録した。

予算の例が守る契約は、由来のない At 専用の段が後続の At の予算を減らさないことである。上限5に対して実際の At=3・成功の Ok=2を置き、事前の未知の Ok 又は拡大の計上が復活すると失敗する。既存の九操作の成功例と超過後の忘却の例はこの余分な計上を検査しない。内部の費用の式を期待値として写す代わりに、本体を走査した後の使用地点の由来を観測する。大きな具体値は作っていない。既存の guard の削除・弱化はない。

修正前のビルド済みの環境で with の通常の型検査は成功し、同じ本体の実入口の受理の正例は `false` で失敗した。予算の新しい guard も修正前は失敗した。with の最初の試行は、guard の資源分類を評価器へ登録していなかったため `dependsOnNoncomputable` となった。`File.Handle` の分類をその実定義の `rfl` で与えた次の試行で、型の不整合と区別して受理の失敗を確認した。修正後は既定 build で追加した三つの guard と既存の guard を全て確認する。

### 定義から数え直した件数

[集計の台本](audits/d4b-counts.lean)は `Primitive` の構成子を一つずつ読み、各行の実署名の kind を簡約して数える。459個の値を大きな評価用の項へ展開しない。共通署名は同じ `ScopeSignatures.entries` の長さ・非空の範囲パラメータ列・純粋な行の名前を評価する。[出力](audits/d4b-counts.log)は、標準行459・純粋443・その他16、共通署名17・範囲 API 14・範囲付きの純粋な行7である。7行の名前は checkPathIn・checkPathInAt・checkRequestIn・pathInValue・requestInValue・widenPathIn・widenRequestIn である。


### 完了条件の検査

| 検査 | コマンド | 結果と出力 |
|---|---|---|
| 修正前の with の例 | formal で `J env lean -M 12288 Benitoite/Release/Refinement/Surface/AtScopeEntryExamples.lean` | 通常の型検査の guard は成功し、受理の guard は `Expression false did not evaluate to true`。`wait=0s run=34s rc=1`。[出力](audits/d4b-before-guard.log) |
| 修正前の予算の例 | formal で `J env lean -M 12288 Benitoite/Release/Refinement/Surface/AtScopeLowerExamples.lean` | 新しい五操作の guard が失敗。`wait=0s run=1s rc=1`。[出力](audits/d4b-before-cost-guard.log) |
| 作業末の既定 build と禁止構文の検査 | 根で `/usr/bin/time -l bash scripts/check.sh --level work --base b7937f3fc9bbf4548c9c55af5563b6aed87ec707 --only formal_build`。lake への全引数を J に渡す shim を使う | `Build completed successfully (2541 jobs).`、`wait=0s run=31s rc=0`、内側の work は `selected checks passed`。追加した三つの guard も成功。[lake の要点](audits/d4b-build-summary.log)、[work と time の出力](audits/d4b-build.log) |
| 開始版の型・言明・公理の保存 | formal で `BENITOITE_TYPE_AUDIT_OUTPUT=C/D4b-before-types.jsonl J env lean -M 12288 tests/refinement_type_audit.lean` | `saved theorem types and statement bodies: 94987`、`wait=0s run=25s rc=0`、`project axioms: []`。[出力](audits/d4b-before-types.log) |
| 最終環境の型・言明・公理の保存 | 同じコマンドで保存先を `C/D4b-after-types.jsonl` にする | 型と公理の件数・比較結果は次節。`project axioms: []`。[出力](audits/d4b-after-types.log) |
| 既存の型・主な言明・信頼条件・公理の比較 | `python3 A/d4b-type-compare.py C/D4b-before-types.jsonl C/D4b-after-types.jsonl A/d4b-before-types.log A/d4b-after-types.log` | [比較結果](audits/d4b-type-compare.json)。D1〜D4 と同じ全件保存物と DAG の比較を使い、全差分を分類する |
| 定義からの件数の集計 | formal で `J env lean -M 12288 ../改造/r30/lean-l1/audits/d4b-counts.lean`。改造を実際のディレクトリ名に置き換える | `Primitive constructors: 459; pure: 443; other: 16`、続いて17・14・7行の名前。`wait=0s run=10s rc=0`。[台本](audits/d4b-counts.lean)、[出力](audits/d4b-counts.log) |
| 旧六規則・標準表・主な言明の展開先 | 根で `python3 A/d4b-source-audit.py`（A を実際の相対パスに置き換える） | 既存1,520ファイルがバイト単位で同一。変更した規則・証明の二ファイルも、コメントを除き了承済みの二定義の差だけ。既存の証明ソースの変更0件。標準表・応答・許容表、旧六規則・番号・予算・選択、主な言明と信頼条件は同一。禁止構文なし。[結果](audits/d4b-source-audit.json) |

01-12 の `text` の24ブロックは開始版と同一である。仕様の検査入力・構文・Rust は変更しておらず、Rust の検査は追加していない。作業末の work は Lean の既定 build と禁止構文だけに割り当てた。Rust との交換入力の再現・最終の関係状態の全比較は、この検査の成功に含めない。

### 所要と最大常駐量

最終の作業末の検査は **31.088秒**、ロック待ち0秒、子プロセスの最大常駐量は **2,594,422,784バイト（約2.42 GiB）**、CPU 時間 user 38.047332秒・system 1.956385秒であった。[最終の資源統計](audits/d4b-build-resource.json)に保存した。最初の全体 build は **288.972秒**、最大常駐量 **7,231,897,600バイト（約6.74 GiB）**、user 1737.700906秒・system 152.725471秒であった。[最初の統計](audits/d4b-first-build-resource.json)も保存した。全再作成の値ではなく、開始版の生成物を使った増分 build である。

最初の成功候補の後、既存の guard から生成する私有の補助定理の名前を保つために、新しい例と評価用の資源分類の補題を既存の例の後へ移した。追加例を移した中間候補も30.518秒で成功し（[中間の統計](audits/d4b-second-build-resource.json)）、補題も移した最終候補を上記の31.088秒で確認した。走査・費用・健全性の実装はこの配置変更では変えていない。各配置の変更後に build と型の保存・比較を行い、前の候補の結果を最終候補の証拠にはしていない。

三つの全体検査を `/usr/bin/time -l` で包んだ。いずれも sandbox の `sysctl kern.clockrate: Operation not permitted` により time 側が終了1になり、内側の lake と work は終了0であった。shim の記録も `lake_workload_exit=0` である。最大常駐量は D1〜D4 と同じく `resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` で補った。


### 全件の型・公理の比較と申し送り

最終環境は `saved theorem types and statement bodies: 94986`、`wait=0s run=20s rc=0` であった。開始版の94,987件と最終の94,986件を全件比較し、94,439件は保存した DAG がそのまま一致した。残りを次のとおり分類し、比較から除いた既存宣言は0件である。

| 差分 | 件数 | 確認した内容 |
|---|---:|---|
| 手書きの既存の定理の型の変更・欠落 | 0 | 主な言明の本体と `*Assumptions`・`TargetAgreement` の構成子の型を含む |
| 定義変更に伴う自動生成の等式 | 4 | `actionCost.eq_4`・`eq_5` は事実が無い場合の0、`lowerExpr.eq_33`・`eq_def` は with の値への ordinary の引き継ぎ。これ以外の実質的な型の変更は比較器が拒否する |
| 生成した等式の束縛名だけの変更 | 542 | 束縛名を除く完全な DAG が一致することを D4 と同じ方法で比較した。相互定義の `eq_def` と、各モジュールへ複製された match の等式も含む |
| 生成先が変わった私有のコピー | 2 | `OpenScopeForwardExamples` 内の `readCost.match_1.eq_1/eq_2`。最終環境の別モジュール内にある同じ補助定理と、型の完全な DAG が一致する |
| 新しい定理 | 1 | guard の資源分類の評価用の `handle_resource`。同じ標準表の `File.Handle` の分類の等式であり、証明は `rfl` |
| 公理依存の比較 | 72 | 全件で差分0。`project axioms: []`。使う公理は `propext`・`Classical.choice`・`Quot.sound` の範囲を超えない |

私有のコピー二つの実際の対応先と束縛名だけの542件の完全名は、[比較結果](audits/d4b-type-compare.json)に残した。四つの定義等式を既存の手書きの言明の変更と混同せず、全ての差分を分類している。既存の証明ソースだけを変更した定理は0件であり、`AtScopeNumbering` を含めて元の証明が通った。旧六規則・既存の標準行・公理・信頼条件・主な言明の変更や結論の弱化はない。依頼の停止条件には当たらない。

Lean の定義・説明は7行追加・6行削除、例は35行追加・削除0行である。既存の例を削除・弱化していない。文書の件数の修正以外に、標準表の行は追加・変更していない。差分の控えは依頼どおり `D4b-01.patch`〜`D4b-04.patch` を作成した。

独立レビューの所見1〜4の処置と Lean 側の完了条件の確認を終えた。Rust 側の with の完全なスクリプトの実行再現、85受理入力／55拒否入力の交換器との接続、混在した予算の限界値付近、節と部分式の番号、最終の関係状態の全比較は D5 の取りまとめへ残る。今回の段ごとの費用の比較を P1 全般の証明とは扱わない。追加の設計判断待ちはない。

200 KB を超える生の記録は依頼で指定された控えの置き場に保管し、[大きさと SHA-256 の一覧](audits/d4b-large-artifacts.json)を残した。型の比較はハッシュだけで代用せず、D1〜D4 の共有構造付きの型そのものを入力にしている。

[最後の確認](audits/d4b-final-check.json)で、本節の相対リンク、監査資料の個人のパスと行末、レビュー記録の不変を確認し、`git diff --check` は成功した。最終の formal の差分は `D4b-04.patch` とバイト単位で同一である。開始版の型保存を始めた12:23から12:40までの処置・検査・記録の所要は約17.5分である（事前の記録の読み取りを除く）。


## 段 D4c

### 先行する判断: 交換層と核の範囲の許容

2026-11-18。開始版は `a4b7f2511418d1cff82a1bd2197a82607cd3e3d5`、作業ブランチは `m014/r30-lean` である。R30.33 の停止記録・比較台本・保存した交換入力と、処理系の `at_literal`・`resolve_at`・`RangeSignature::admits_indices` を読み、交換層だけの絶対形への制限を取り除く。git の書き込みはしない。

交換層の `AdmitsRule.Holds`・`check`、`AdmitsEntry.admitsR`・`admitsRDec` は `List Range` から `List RangeExpr` を受ける形へ揃える。`any` は引き続き True、`covers i j` は同じ二位置の範囲式に対する核の `RangeExpr.Covers` とする。判定は絶対形の既存の有限な被覆判定、同一起点の path の被覆、secrets 同士、外側 Top を使い、その真偽と核の命題の同値を証明する。実行の PathEnv は参照しない。`builtinsOf.admitsR` はこの有限表を直接使い、`admitsRDecOf` も同じ範囲式の列を直接判定する。

核の `ScopeSignatures.admitsR` の一引数の行は、名前と個数を許容し、`Builtins.RangeAdmissible` が署名の `rkinds` との個数・種類・WF・Canonical を別に要求する。交換層でも後者の検査は既存の `CheckArguments.rangeAdmissible` と開いた範囲の検査に保つ。したがって `any` 自体へ個数と種類を重ねて書く必要はない。拡大の二行は核と同じ向きの `outer.Covers inner` を使う。At、旧検査、File の六行、Http.sendIn、二つの射影と二つの拡大が共通の経路を通る。path の起点付き・secrets は path の署名に適合する。Http の endpoint の署名に path の起点付き・secrets を渡すものは拒否のままである。

`BuiltinInput` の欄、交換形式の版、`AdmitsEntry` の JSON は変更しない。書き出す側は従来どおり `any` 又は `covers {inner,outer}` を渡す。範囲列を絶対形や Top に置き換えず、R30.33 の既存の absolute／based／secrets の出力をそのまま読める。核の規則・標準行・信頼条件は変更しない。

### 実装と健全性の旧・新の言明

`Exchange/Range.lean` に `rangeExprCovers` とその完全な同値 `rangeExprCovers_spec` を加えた。新しい仮定はない。`Exchange/Builtins.lean` の絶対形への取り出しは不要になり、`absoluteRanges` と `absoluteRanges_eq` を削除した。核の `RangeExpr`・`Covers`・標準表・At の受理の規則には変更がない。

| 対象 | 旧 | 新 |
|---|---|---|
| `AdmitsRule.Holds`・`check` | `List Range` に対する `any`／二位置の `Range.Covers` | `List RangeExpr` に対する `any`／同じ二位置の `RangeExpr.Covers`。`check` は有限な被覆判定を使う |
| `AdmitsRule.check_sound` | `rs : List Range` について `a.check rs = true → a.Holds rs` | 同じ含意を `rs : List RangeExpr` 全体で証明する |
| `AdmitsEntry.admitsRDec_sound` | `rs : List Range` について `admitsRDec xs b rs = true → admitsR xs b rs` | 同じ含意を `rs : List RangeExpr` 全体で証明する。名前のない項目を拒否する規則も保つ |
| `builtinsOf.admitsR` | `∃ old, rs = old.map RangeExpr.absolute ∧ AdmitsEntry.admitsR b.admitsR n old` | `AdmitsEntry.admitsR b.admitsR n rs`。絶対形への制限を取り除く |
| `admitsRDecOf_sound` | `∀ name rs, admitsRDecOf b name rs = true → (builtinsOf b S ms).admitsR name rs`。旧の命題では結論は上記の絶対形の存在を要求する | **型の構文は同一**。展開先を新しい `admitsR` に揃え、全ての範囲式を扱う `AdmitsEntry.admitsRDec_sound` を直接使う |
| `absoluteRanges_eq` | `absoluteRanges rs = some old → rs = old.map RangeExpr.absolute` | 変換そのものとともに削除。代わりに被覆判定を核へ接続する |
| `rangeExprCovers_spec` | なし | `∀ outer inner, rangeExprCovers outer inner = true ↔ outer.Covers inner`。前提を追加せず、両方向を証明する |

交換層の健全性以外の手書きの定理の型は変更していない。旧表の絶対範囲の四つの guard は、同じ値を `.absolute` で包んで保った。追加例は `formal/Benitoite/Exchange/RangeAdmissionExamples.lean` に分け、既定の `Benitoite` へ import した。本番の定義は27行追加・38行削除、既存例は4行追加・4行削除、新しい例は69行、既定 import は2行追加である。

### 交換の実入口と guard の検査

本節の `A/` は本書の `audits/`、`C/` は依頼で指定された控え、`J` は依頼のロック付き lake の入口（担当 `codex`、指定の `LAKE_LOCK_DIR`）を表す。全ての lake は J を通した。一ファイルの検査は `env lean -M 12288` とした。

R30.33 の absolute・based・secrets の三組の JSON と元の `.bnt` を [入力](audits/d4c-inputs/)へ保存した。三組の JSON は読み取った書き出しとバイト単位で同じである。`based` は依頼の最小入力である。`absolute` と `secrets` には成功値の射影もあり、この接続も同時に確認できる。追加の `secrets-minimal` は `based` のパターン文字列と二箇所の静的添字を `{secrets}` へ変更したもので、射影を含まない。元の書き出しと追加の入力を区別する。

[再現台本](audits/d4c-entry-check.py)は保存入力を既存の `surfaceCheck` 実行ファイルへ渡す。拒否の三行は based の表層・核の同じ二箇所の範囲列だけを置き換え、`call signature is invalid` と位置 `[0,0,1,0]`、終了1を要求する。準備・読者の失敗や別の診断では成功と数えない。

| 実入口の行 | 修正前 | 修正後 |
|---|---|---|
| absolute（射影あり） | 終了0、受理 | 終了0、受理 |
| based（最小入力） | 終了1、呼び出し署名の拒否 | 終了0、受理 |
| secrets（射影あり） | 終了1、呼び出し署名の拒否 | 終了0、受理 |
| secrets-minimal | 追加前のため未実施 | 終了0、受理 |
| path の位置に host | 終了1、呼び出し署名の拒否 | 同じ位置・理由で拒否 |
| 範囲引数0個 | 終了1、呼び出し署名の拒否 | 同じ位置・理由で拒否 |
| 範囲引数2個 | 終了1、呼び出し署名の拒否 | 同じ位置・理由で拒否 |

[修正前の六行](audits/d4c-before-entry/comparison.json)の比較台本は終了1であり、based・secrets の拒否を成功へ読み替えていない。[修正後の七行](audits/d4c-after-entry/comparison.json)は全行が期待と一致し、台本は終了0である。入力の大きさと SHA-256、各実行の所要・診断も同じ JSON に保存した。

既定ビルドの四つの新しい `#guard` は、At を含む全14行で、同じ `admitsRDecOf` と `CheckArguments.rangeAdmissible` を使う。path の九行は絶対形・起点付き・secrets と個数・種類の拒否、Http の三行は endpoint の受理と path の起点付き・secrets の拒否、拡大の二行は同一起点・secrets・Top の受理と逆向き・起点違い・形違い・種類・個数の拒否を確認する。

### test-audit の作成時の関門

1. 守る契約は、交換の実入口が記号付き範囲を核と同じ許容へ渡すことと、署名の種類・個数を保つことである。旧の絶対形への制限が戻ると、保存した based・secrets が実際に失敗する。
2. 既存の `RangeExamples` は絶対範囲だけ、`AtScopeEntryExamples` は核の標準模型を直接使うため、交換層の今回の退行を捕まえなかった。実入口の再現を主とし、小さい表の guard は同じ判定を共有する他の API と拡大の境界を補う。各 API の大型の具体値は作らない。
3. 実入口の準備・型検査・必須の受理を本物のまま接続した。新しい本番用の差し込み口、公開範囲の変更、入力を Top にする処置はない。guard は既存の公開判定を呼び、テスト用の関数は例のモジュール内で private とした。
4. 修正前の実行ファイルで、正例の二行が意図した署名検査で拒否されることを確認し、修正後の同じ入力で受理を確認した。既存の guard の削除・弱化はない。

### 完了条件の検査と公理・言明の監査

| 検査 | コマンドと範囲 | 結果と資料 |
|---|---|---|
| 開始版の全定理の型・主な言明・公理 | formal で `BENITOITE_TYPE_AUDIT_OUTPUT=C/D4c-before-types.jsonl J env lean -M 12288 tests/refinement_type_audit.lean` | 94,986件、終了0、31秒。[出力](audits/d4c-before-types.log) |
| 交換層と四つの新しい guard、実行ファイル | formal で `J build Benitoite.Exchange.RangeAdmissionExamples surfaceCheck` | `Build completed successfully (2089 jobs).`、終了0、21秒。[出力](audits/d4c-target-build.log) |
| 実入口の正負七行 | 根で `python3 A/d4c-entry-check.py <結果のディレクトリ>` | 全行一致、終了0。[比較](audits/d4c-after-entry/comparison.json) |
| 作業末の既定 build と禁止構文 | 根で `/usr/bin/time -l bash scripts/check.sh --level work --base a4b7f2511418d1cff82a1bd2197a82607cd3e3d5 --only formal_build`。lake への全引数を J に渡す shim を使用 | `Build completed successfully (2542 jobs).`、`wait=0s run=28s rc=0`、work は `selected checks passed`。[lake の要点](audits/d4c-build-summary.log)・[work と time](audits/d4c-final-work.log)・[内側の終了状態](audits/d4c-final-status.txt) |
| 最終環境の全定理の型・主な言明・公理 | 開始版と同じコマンドで保存先を `C/D4c-after-types.jsonl` にする | 94,996件、終了0、20秒。[出力](audits/d4c-after-types.log) |
| 保存した全件の比較 | `python3 A/d4c-type-compare.py <前の型> <後の型> <前の出力> <後の出力>` | 未分類の差分0件。[台本](audits/d4c-type-compare.py)・[比較結果](audits/d4c-type-compare.json) |
| 交換層の証明の公理依存 | formal で `J env lean -M 12288 ../改造/r30/lean-l1/audits/d4c-axioms.lean`。実際の相対パスに置換 | 終了0。`propext`・`Classical.choice`・`Quot.sound` の範囲。[台本](audits/d4c-axioms.lean)・[出力](audits/d4c-axioms.log) |
| 核・標準行・主な言明・信頼条件のソース | 根で `python3 A/d4c-source-audit.py` | 変更を許した四ファイル以外の既存1,520ファイルがバイト単位で同一。新規は guard 一ファイル。01-12 と07-04 も同一。[台本](audits/d4c-source-audit.py)・[結果](audits/d4c-source-audit.json) |
| 禁止構文・差分 | `rg` による `sorry`・`admit`・`axiom` の全 Lean の走査、`git diff --check` | 禁止構文0件。差分と保存資料の最終確認は下記 |

全件比較では **94,966件が保存した型・本体の DAG まで同一**であった。型が変わった手書きの定理は上表の二件だけである。残る既存の型の変更8件は `AdmitsRule` と `builtinsOf` の生成した等式であり、削除10件は `absoluteRanges_eq` と取り出しに付随する生成物である。追加20件は `rangeExprCovers_spec` とその生成物、証明内で具体化した既存の `Range.Covers` の match の等式のコピー5件、endpoint のポートの適格性を示す例の証明1件である。全ての完全名を比較結果に残し、宣言の除外やハッシュだけの型の保存は行っていない。

主な言明の本体と `*Assumptions`・`TargetAgreement` の構成子の型は同一である。既存72件の公理依存は全て同一、前後とも `project axioms: []` である。追加・変更した交換層の証明も許された三公理の範囲を超えない。`sorry`・`admit`・新しい `axiom` はない。核の標準行、既存の信頼条件、主な言明の前提・結論の変更や弱化はなく、依頼の停止条件には当たらない。

最初の一ファイル検査は、型の置換が範囲の JSON 書き出しの既存関数へ及んだため型エラーとなった。その箇所を元に戻し、範囲許容だけを変更した後の検査は成功した。最終の型保存の初回は、既定 build の完了前に起動して生成物がなく失敗したため、証拠には使っていない。既定 build の完了を確認してから逐次実行した最終の型保存・全件比較が上記の結果である。

### 所要と処理系への申し送り

作業末の検査は **29.095秒**、ロック待ち0秒、子プロセスの最大常駐量 **2,563,375,104バイト（約2.39 GiB）**、user 57.603881秒・system 22.822512秒であった。[資源統計](audits/d4c-final-resource.json)に保存した。開始版の生成物を再利用した増分 build の値である。`/usr/bin/time -l` は sandbox の `sysctl kern.clockrate: Operation not permitted` で終了1となったが、内側の lake と work は終了0である。最大常駐量は前段と同じ `resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` で補った。

200 KB を超える生の記録は依頼で指定された控えへ保持し、[大きさと SHA-256](audits/d4c-large-artifacts.json)を残した。開始版との差分の控えは `D4c-01.patch`・`D4c-02.patch` であり、git 未登録の新しい例は `D4c-02-RangeAdmissionExamples.lean` にも控えた。git の index・参照・履歴への書き込みはしていない。

処理系の書き出しに新しい欄・版・規則の追加は不要である。R30.33 が既に書き出す `pathBases` と absolute／based／secrets の範囲式を保ち、`BuiltinInput.admitsR` の `any`／`covers` をそのまま渡せばよい。今回の停止を起こした三組は、この形で Lean の実入口を通る。

R30.33 の再開では、AtDelta の核との対応、R・拡大列・式内・節と境界・予算・実行時上限・with の各入力群、旧六規則の接続、最終の関係状態での `scripts/check-formal.sh` の全比較を担当側で検査する。今回の受理七行と全14行の guard を、これらの全比較の成功として扱わない。新しい書き出しが必要で今回待っている箇所はない。追加の設計判断待ちもない。


[最終確認](audits/d4c-final-check.json)では、本節の相対リンク、入力のハッシュ、Python の構文、個人の絶対パスがないこと、formal の控えとの一致を確認し、`git diff --check` は終了0であった。開始版の型保存を始めた13:00から記録の確認を終えた13:10までの所要は約10分である（事前調査を除く）。Lean 側の D4c は完了し、R30.33 の再開へ申し送る。


## 段 D4d

### 先行する判断: custom 表の開いた範囲の許容

2026-11-18。開始版は `c469d98503f4c72f2b4090c0099632923843a29e`、作業ブランチは `m014/r30-lean` である。R30.33 の「続き」、局所 probe、二つの元ソースと交換出力を読んだ。対象の処理系の作業木は読み取り専用とし、git の書き込みをしない。依存・固定ツールチェーンは変更せず、改造全体の勧告照合を継承する。

任意の custom 表の経路が閉じた列を要求する理由は、`Check.Input.Sound.ranges` が閉じた `List RangeExpr` に対する判定の健全性だけを保証するためである。`RangeAdmitsSound` は `admits b rs = true → B.admitsR b rs` であり、一つの開いた列について全ての具体化で許容されるとは述べない。旧 `ranges_sound` は `closedRanges_eq_some` で固定列に戻し、`rangeAdmissible_sound` と `OpenLeafFormation.ranges_of_fixed` を使う。`typeArguments` も custom では範囲閉性を要求するが、今回の二入力の型引数は空であり、これを緩める必要はない。

標準表では構成の等号を持つ `BuiltinSource.standard` から `ScopeSignatures.admitsR` の意味が定まる。`standardRanges_sound` と `RangeStandard.ranges_of_check` は、`RangeArguments` が保証する個数・種類・範囲変数の番号を使い、囲む関数の適格な全具体化での `OpenSurface.RangesAdmit` を示す。単に名前だけを標準扱いする方法は custom 表には適用しない。

交換入口では `builtinsOf.admitsR` が既存の有限表 `AdmitsEntry` から構成される。その同じ `any`／`covers` の構成データから、開いた列の判定と、全具体化での許容の証明を作る。証明を伴う custom 表の構成元を追加し、実入口はこれを使う。任意の custom 表の既存の経路は保つ。証明は Lean の核で検査し、入力や処理系から新しい保証として受け取らない。`Check.Input.Sound`、`Builtins`、主な言明・信頼条件には欄や仮定を追加しない。

`any` は開いた列でも許し、`covers i j` は同じ二位置の `RangeIx.Covers` 又は外側 Top を検査する。適格な具体化では `ranges_close` と `RangeIx.Covers.inst` から同じ向きの `RangeExpr.Covers` を得る。個数・種類・番号の照合は従来どおり `rangeArguments` が行う。異なる範囲変数同士の被覆を仮定しない。閉じた列には既存の判定を保つ。

Rust の交換形式、版、欄の追加は不要である。関数 header の `rangeParams` と、型・呼び出しの同じ番号の `rvar` を保持し、`admitsR` の `any`／`covers` を従来どおり書く。範囲変数を Top に置き換えない。

### 検査の割り当て

`J` は依頼指定のロック付き lake（担当 `codex`、指定のロック置き場）、`A/` は本書の `audits/`、`C/` は依頼指定の控えの置き場を表す。全ての lake は J を通し、一ファイルは `env lean -M 12288` とする。途中は対象モジュールと `surfaceCheck` を build し、保存した実入力の正負の表を既存 CLI へ渡す。作業末は `/usr/bin/time -l` で包んだ `scripts/check.sh --level work --base c469d98503f4c72f2b4090c0099632923843a29e --only formal_build` を一度実行する。既定の全 Lean build と禁止構文の検査を含む。Rust の全 lib・処理系との全比較はこの作業では実行しない。型の全件保存・主な公理の出力を開始版と比較し、核・標準行・信頼条件のソースの同一性も確認する。

### test-audit の作成時の関門

1. 実入口の契約は、関数の範囲パラメータを保った At の呼び出しと直接射影を受理し、不正な範囲列を拒否することである。
2. custom の閉じた列への退行、header の種類・番号の照合の欠落、異なる変数の同一視を検出する。修正前の二つの受理入力が意図した診断で失敗することを先に保存する。
3. D4c の表は固定範囲だけであり、今回の二つの範囲変数の入力を通らない。同じ `surfaceCheck` を使う表形式の検査を追加し、下層ごとの重複した呼び出し試験は作らない。`covers` の全具体化の独立した境界だけは既存の guard のファイルへ行を加える。
4. テスト用のフラグ・公開範囲・検査回避の引数は加えない。Rust の保存出力と、そこから一箇所の契約を壊した対照を実入口へ渡す。


### 実装と健全性の旧・新の言明

`CheckBuiltinSource.lean` に、判定 `check` とその全具体化での健全性の証明 `sound` を持つ `RangeAdmission B`、および `BuiltinSource.checkedCustom B evidence` を加えた。この構成元の `builtins` は B そのものであり、`admitsR` を書き換えない。任意の `.custom B` の振る舞いも保つ。`CheckOpenArgumentLeaves.ranges` は、証拠付きの構成元で開いた列ならその `check` を使い、閉じた列なら既存の `rangeAdmissible` を使う。型引数については custom と同じ範囲閉性の検査を保つ。

[OpenRangeAdmission.lean](../../../../../formal/Benitoite/Exchange/OpenRangeAdmission.lean) は、既存の有限な交換表からこの証拠を構成する。`openRangeCovers_sound` は有限な判定から「外側 Top 又は既存の `RangeIx.Covers`」を得る。`AdmitsRule.checkOpen_sound` は全ての適格な具体化で同じ規則の `Holds` を示し、`AdmitsEntry.admitsOpen_sound` は同じ名前の表の項目へ接続する。`openRangeAdmissionOf` は個数・種類・WF・Canonical を `ranges_fit_close` から得て、同じ `builtinsOf` に対する証拠を完成させる。表の項目が無い名前や、異なる変数同士を覆う `covers` は許さない。

| 対象 | 開始版の言明・処理 | 変更後の言明・処理 |
|---|---|---|
| `CheckOpenArguments.ranges_sound` | `RangeAdmitsSound source.builtins admits → RangeArguments q.rangeKinds xs s.rkinds → ranges source admits b s xs = true → OpenSurface.RangesAdmit source.builtins q.rangeKinds b s xs`。custom では固定列へ戻す | **定理の型は同一**。証拠付き custom の開いた列には構成時の証明を適用する分岐を加える。旧 custom・標準・閉じた列の証明は保つ |
| `CheckOpenArguments.satAll_sound`・`primitive_leaf`・`admissible_leaf` | 標準構成では範囲具体化の保存、custom では範囲閉の型引数を使う | **定理の型は同一**。新しい構成元も custom と同じ範囲閉の型引数の分岐へ加える |
| `CheckInput.prepare_sound` | `prepare input b s operators = .ok p → p.input.Sound` | **定理の型と証明は同一**。構成時の許容の証明を別の入力の仮定へ移していない |
| `CheckInput.prepare_entry` | `prepare … = .ok p → CheckPreparation.prepare p.input program = ⟨p.input,program⟩ ∧ (…prepare…).input.Sound`。独自表の準備は本体を保つ | **定理の型は同一**。`prepare_checkedCustom` を使う。標準の公開名の解決は有効にしない |
| `CheckPreparation.prepare_checkedCustom`（新規） | なし | `q.builtinSource = .checkedCustom B evidence → prepare q p = ⟨q,p⟩`。旧 `prepare_custom` はそのまま残す |
| `AdmitsRule.checkOpen_sound`（新規） | なし | `RangeArguments ks xs kinds → a.checkOpen xs = true → ∀ σ : Instance ks, a.Holds (xs.map (closeRange σ.val))` |
| `AdmitsEntry.admitsOpen_sound`（新規） | なし | 同じ前提と全具体化について、同じ有限表の `admitsR entries b (xs.map (closeRange σ.val))` を示す |

`CheckInput.Parts` は構成途中の材料に `rangeAdmission` を保持し、`custom` の等号は旧 `.custom table` から `.checkedCustom table rangeAdmission` へ変わる。この証拠は `openRangeAdmissionOf` の証明済みの定義から作り、JSON の欄や仮定として読まない。追加の信頼条件ではない。`Check.Input.Sound` の六欄、`Builtins` の欄、`Builtins.Assumptions` と応答・対象・正常値の既存の信頼条件は変更していない。

新しい構成元は公開の標準名の意味を仮定しないため、`CheckPreparation.enabled`、`PredicateGeneratedNames.builtinNames` と、関連する四つのシミュレーションのファイルでは custom と同じ不活性な分岐を加えた。標準表の行・核の規則・At の解析と受理の規則を変更していない。

### 交換の実入口と拒否の対照

R30.33 が書き出した二組の JSON と元ソースを [保存入力](audits/d4d-inputs/)へ写した。元の作業木は変更していない。[実入口の台本](audits/d4d-entry-check.py)は既存の `surfaceCheck` を呼び、終了値・診断・位置まで照合する。番号の範囲外は読者の診断と終了2、個数・種類の誤りは呼び出しの署名の診断と終了1、異なる変数の取り違えは結果の型の照合の診断と終了1を要求する。

| 行 | 入力・対照 | 修正後 |
|---|---|---|
| range-minimal | R30.33 の射影なしの元入力 | 受理、終了0 |
| range-variable | R30.33 の R の At と成功値の直接射影 | 受理、終了0 |
| missing-range | 最小入力の表層・核の呼び出しから範囲引数を除く | `call signature is invalid`、位置 `[0,0,1,0,0]` |
| extra-range | 同じ二箇所を `[rvar 0,rvar 0]` にする | 同上 |
| outside-index | 一つの範囲パラメータに `[rvar 1]` を渡す | `range variable outside declaration`、終了2 |
| wrong-kind | header の範囲パラメータを endpoint とし、path を要求する At へ同じ番号を渡す | `call signature is invalid`、位置 `[0,0,1,0,0]` |
| two-variables-same | header は `[path,path]`、呼び出しと戻り値はともに rvar 0 | 受理、終了0 |
| different-variable | 直前の対照から戻り値の PathIn の添字だけを rvar 1 に変える | `type or certificate check failed`、位置 `[0,0,1]` |

[修正前の実入口](audits/d4d-before-entry/comparison.json)では、元の二入力が依頼どおりの位置の `call signature is invalid` で失敗した。[修正後の8行](audits/d4d-after-entry/comparison.json)は全行一致、台本は終了0である。異なる変数の対照を最初に呼び出し側の rvar 1 で作ったときは、有限な原子一覧の像を含める `rangeSupport` が先に拒否した。最終の対照は呼び出しを保ち、戻り値だけを変えるため、原子一覧の不足による拒否を成功と数えていない。二つの範囲パラメータの受理対照も同じ台本で確認する。

[既存の閉じた範囲の7行](audits/d4d-closed-entry/comparison.json)も今回の実行ファイルで全行一致した。`RangeAdmissionExamples.lean` へ追加した二つの guard は、個数・種類・番号の境界と、同じ変数の拡大・外側 Top の受理、異なる変数の双方向の拡大の拒否を確かめる。旧14行の guard は保つ。


### 全体 build・型・公理の監査

| 検査 | 実行と結果 |
|---|---|
| 開始版の全定理の型・主な言明・信頼条件・公理 | `BENITOITE_TYPE_AUDIT_OUTPUT=C/D4d-before-types.jsonl J env lean -M 12288 tests/refinement_type_audit.lean`。94,996件、25秒、終了0。[出力](audits/d4d-before-types.log) |
| 対象の証明・guard・実行ファイル | `J build Benitoite.Exchange.OpenRangeAdmission surfaceCheck Benitoite.Exchange.RangeAdmissionExamples`。2,091 jobs、66秒、終了0。[要点](audits/d4d-target-build.log) |
| 作業末の既定 build と禁止構文 | 上記の割り当てどおり work の `formal_build` を一度実行。2,544 jobs、lake の所要415秒、終了0。work は `selected checks passed`。[build の要点](audits/d4d-build-summary.log)・[work と time](audits/d4d-final-work.log)・[内側の終了状態](audits/d4d-final-status.txt) |
| 最終環境の全件保存 | 開始版と同じコマンドで出力先を `C/D4d-after-types.jsonl` とする。95,077件、21秒、終了0。[出力](audits/d4d-after-types.log) |
| 型・言明・公理の比較 | [比較台本](audits/d4d-type-compare.py)で保存した型の DAG 全体を比較し、差分の型自体は C の `D4d-type-differences.json` へ保存。[分類結果](audits/d4d-type-compare.json)は未分類0件 |
| 追加と接続の公理依存 | `J env lean -M 12288 ../改造/r30/lean-l1/audits/d4d-axioms.lean`（改造を実際のディレクトリ名にする）。8件、1秒、終了0。[台本](audits/d4d-axioms.lean)・[出力](audits/d4d-axioms.log) |
| 核・標準行・主な言明・信頼条件のソースと禁止構文 | [ソースの監査](audits/d4d-source-audit.py)。既存1,515ファイルがバイト単位で同一。変更した既存10ファイルと新規1ファイル以外に差分なし。01-12 と07-04 も同一。`sorry`・`admit`・新しい `axiom` なし。[結果](audits/d4d-source-audit.json) |

開始版94,996件のうち **94,723件が完全一致**した。既存の手書きの定理の型、主な言明の定義本体、既存の信頼条件の構成子の型の変更は0件である。生の差分270件は次のように分類した。

| 分類 | 件数 | 内容 |
|---|---:|---|
| 束縛名だけの差 | 16 | 束縛名を除いた型の DAG は一致する。`Parts.operators` と構成子の生成した単射性などを含む |
| 交換準備の内部証拠の射影 | 1 | `Parts.custom`。上記の旧 `.custom table` から新 `.checkedCustom table rangeAdmission` への等号 |
| 交換準備の構造の生成定理 | 3 | `Parts.mk` の単射性・同値・大きさ。証拠の欄の追加に伴うもの |
| 準備の生成した証明 | 2 | `prepareParts._proof_7/8`。型に埋め込まれた同じ入力の構成元が証拠付き custom へ変わる |
| 公開の定義等式 | 13 | `BuiltinSource.builtins`・`ranges`・`typeArguments`・`enabled`・`builtinNames` の新しい分岐 |
| 私有のマッチの等式 | 235 | 上の定義の展開と、新しい構成子を含む場合分けの生成物 |

別に、元ソースが同一の `AtScopeEntryExamples` の私有の生成名3件が `1762` から `1765` へ移った。生成名と束縛名だけを対応させ、型の構造が一致することを確かめた。新規84件のうち、この3件を除く81件は、手書きの新補題4件と、構造・射影・定義等式・証明の生成物77件である。既存の定理を削除・弱化したものはない。

主な言明・At の接続を含む **72件の公理依存は開始版と同一**である。新しい許容の証明と交換入口の接続8件も `propext`・`Classical.choice`・`Quot.sound` の範囲であり、プロジェクト固有の公理は0件である。標準表の意味と核の規則は保ち、停止条件に当たる変更はない。

最初の対象 build では、新しい構成子の tactic の場合分けを `..` と書いた構文の誤りを直した。最初の一ファイル検査と、全体 build 中の最初の型保存は、依存の `.olean` が未完成で失敗し、その出力を成功の証拠にはしていない。最終の対象 build・既定 build・型保存・公理監査は上表のとおり成功した。全体 build の後に Lean のソースは変更していない。

### 資源・控え・申し送り

作業末の検査の外側の所要は **416.044秒（約6分56秒）**、ロック待ち0秒、子プロセスの最大常駐量は **7,223,574,528バイト（約6.73 GiB）**、CPU 時間は user 2828.244292秒・system 227.197901秒であった。[資源統計](audits/d4d-final-resource.json)に保存した。開始版の生成物を再利用した増分 build の値である。`/usr/bin/time -l` は sandbox の `sysctl kern.clockrate: Operation not permitted` により終了1となったが、内側の lake と work は終了0である。最大常駐量は前段と同じ `resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` で補った。

大きな生の出力は C に保持し、[大きさと SHA-256 の一覧](audits/d4d-large-artifacts.json)を残した。型の比較はハッシュだけに置き換えず、保存した型の全構造で分類した。

| 保存物 | バイト | SHA-256 |
|---|---:|---|
| `D4d-before-types.jsonl` | 490,995,061 | `9c53e3a38e2c8e68eff1a4162bc1a5d2455a776f52616213bfaee8fd331fd1f4` |
| `D4d-after-types.jsonl` | 491,419,246 | `3ff76394fc96ba80334201628636deaed2876c0f2088003278e0b0c3fb5b292c` |
| `D4d-type-differences.json` | 3,001,652 | `878e9cae5c8c27ef61f75596b5676d083ef6fafcdf3d6ef135e92d4c7a7ca165` |

formal の控えは `D4d-01.patch`・`D4d-02.patch`・`D4d-03.patch` に保存した。git 未登録の新しい証明のファイルは、各控えの `D4d-<連番>-OpenRangeAdmission.lean` にも保存した。最終の控えと作業木の一致を確認し、git の index・参照・履歴への書き込みはしていない。本番の Lean は127行追加・19行削除、guard のファイルは23行追加・1行削除である。既存の試験の削除、ignore 化、期待の緩和、本番のテスト専用の差し込み口の追加はない。

処理系は、関数 header の `rangeParams`、型と呼び出しの同じ番号の `rvar`、および表の `admitsR` の既存の `any`／`covers` をそのまま書き出せばよい。新しい欄・交換形式の版・証明の JSON を追加する必要はない。`export_records_range_parameter_outside` の「R を持つ定義は対象外」という R10b からの旧期待は、処理系の担当側で、範囲パラメータと番号を保持して交換し実入口で受理される期待へ更新する対象となる。テストを削除して済ませず、個数・番号・種類・異なる変数の拒否の対照を保つ。今回、処理系のファイルやその期待は変更していない。

今回の局所の入口の一致と既定 build は、R30.33 の残りの入力群や `scripts/check-formal.sh` の全比較の成功を示すものではない。それらと外部レビュー・取り込みは取りまとめと処理系の担当へ申し送る。追加の設計判断待ちはない。

[最後の確認](audits/d4d-final-check.json)で、元の入力とのバイト一致、全ての保存入力のハッシュ、相対リンク、Python の構文、個人のパスがないこと、formal の最終の控えとの一致を確認した。`git diff --check` は終了0である。開始版の型保存を始めた13:28から記録の確認を終えた13:48までの所要は約20分である（事前調査を除く）。Lean 側の D4d は完了した。


## 段 D4e

### 範囲が現れる表層の位置の総点検（変更前）

2026-11-18。開始版は `ff7c44cd172facd5d39ff30763145581d6d0fe4e`、ブランチは `m014/r30-lean` である。依存・固定ツールチェーンは変更せず、改造全体の勧告照合を継承する。以下は実装に先立つ総点検であり、ラムダの別欄については独立レビューの追補を明記した。(a) は R30.33 続き3の処理系の交換器、(b) は開始版の Lean の交換の構文・読者・準備、(c) は既存の `Release.Refinement` の型・核と表層検査器を示す。「有」は経路があるという意味であり、処理系と核の一般の一致を結論しない。節の変数に対する (a) の共通の制限は、`Surface.range_index` が関数の範囲文脈に属さない剛な変数を拒否することである。

| 表層の位置 | (a) 処理系の書き出し | (b) Lean の交換 | (c) 既存の核・表層検査器 |
|---|---|---|---|
| 関数の範囲パラメータ | `range_signatures` から header を上書き | 有、`Header.rangeParams` → `Def.rangeParams` | 有、`FunDecl.rangeParams`・`Def.rkinds` |
| 実装のメソッドの範囲パラメータ | 同じ header の上書き経路 | **欠**、`SurfaceDef.toSurface` が非空列を拒否 | 有、メソッドの `BodyTyR`、`CheckMethodRangeExamples.program_checked` |
| 型クラスのメソッド宣言の範囲パラメータ | **欠**、`named_class_tables` は空の header のまま | **欠**、二つの変換で拒否し `MethSig.rkinds` に写さない | 有、`MethSig.rkinds` |
| 利用者操作の範囲パラメータ | **欠**、`named_operation_tables` は空の header のまま | **欠**、`OpEntry.toRelease` が拒否し `OpDecl.rkinds` に写さない | 有、`OpDecl.rkinds` |
| ハンドラの節の剛な範囲変数の束縛数 | **欠**、表層・期待核に `nranges` がない | **欠**、両 Clause の構文と本体の深さ、署名の個数照合 | 有、`Clauses.cons`・`Clause.mk` の `nranges` |
| 関数の参照・直接呼び出し・辞書付きの参照・部分適用・パイプの範囲実引数 | **欠**、表層は空列、核の非空 `fnRef` を拒否 | 有、`funName`・`funDicts`・`fnRef.ranges` | 有、各構成子と範囲具体化 |
| 操作の参照・辞書付きの参照・呼び出しの範囲実引数 | **欠**、表層に欄なし、核の非空 `op` を拒否 | **欠**、`opName`・`opDicts`・`Val.op` の `ranges` | 有、同じ三構成子の範囲列 |
| メソッドの参照・直接呼び出し・部分適用・パイプの範囲実引数 | **欠**、表層に欄なし、核の非空 `meth` を拒否 | **欠**、`methName`・`Comp.meth` の `ranges` | 有、同じ構成子の範囲列 |
| 組み込みの関数の範囲パラメータと実引数 | 有、`rkinds`・`primName/prim.ranges` | 有、`BuiltinEntry`・表層・期待核 | 有、`PrimSig.rkinds` と `RangeArguments` |
| 組み込みの操作のハンドラ節 | 有、範囲の束縛は0 | 束縛数の欄は上の共通の不足。非空の束縛を補わない | 有。非空の剛な範囲束縛は利用者操作だけ。組み込み節は `nranges=0` |
| 引数・結果・注釈・型引数・コレクション内の範囲付きの型 | 有、`ty` の再帰。節の変数だけは共通の拒否 | 有、`opaque/scoped.ix`、全型の再帰 | 有、`RangeIx`・`Ty` の形成・具体化 |
| 関数型・依存する関数型・継続型に含まれる範囲 | 有、型と効果の再帰 | 有、`Ty.fn/dependentFn/cont` | 有、`Ty`・`Tel` |
| ラムダの引数・結果の型、潜在効果 | 有、表層の型・効果と核の注釈 | 型本体は有。**平坦な `lambdaEffects` の節内の深さが欠**（独立レビューで追補） | 有。独立したラムダの範囲パラメータはなく、囲む束縛を参照 |
| 範囲付きの効果の原子・効果引数・Fail の型 | 有、`eff` と型の再帰。節の変数だけ共通の拒否 | 有、`Atom.name.ix`。**節へ移した原子の支持の準備は不足** | 有、`Atom`・`Eff`・`CheckRangeShift` |
| ADT/record の欄・構成子の型引数・辞書の型引数と引数・実装対象の型 | 型の共通経路。宣言固有の未交換箇所は範囲専用の欄とは別 | 型の共通経路で有、宣言の範囲束縛は各宣言の制限に従う | 有、型・制約・辞書・宣言の既存の規則 |
| 型の別名の範囲パラメータ・適用 | 宣言の独立交換は欠。展開済みの型は共通経路 | 有、`AliasEntry.rangeParams` → `AliasDecl`。適用は展開済み型 | 有、`AliasDecl`・`RangeAliases` |
| 定数の型と本体内の範囲 | 型と式の共通経路。範囲変数を独立に束縛しない | 有、`ConstantEntry` と閉性の検査 | 有、閉じた定数の規則 |
| At の静的添字・明示拡大の元と先 | 有、`call_ranges` と型。節の変数だけ共通の拒否 | 有、`primName/prim.ranges`・結果型の `ix` | 有、`AtScopeLower`・`AtScopeAccept`・`Comp.checkAt` |
| `Refinement.check` の計画に関わる範囲 | IR の `RefineCheck` 自体は未交換。計画の `Target(kind)` は型の範囲添字を別に保持せず、述語の `Member` は固定 `RangeExpr` | 型・述語・通常の `prim` の経路は有。Rust の計画の直列化はない | 有、通常の `prim checkName [t,u] [] []` と `RefinementCheck`。計画用の新しい範囲束縛はない |
| 隠れた範囲の値、起点・pattern・検査済みの値 | bytecode の `Hidden` の値は表層/IRの交換の外。生成する呼び出しと型は交換する | 型と生成呼び出しは有。実行時の値や snapshot の直列化は交換の外 | 有、`pathBases/scopePattern/checkedAt/checkedRequest` 等。型付きの範囲列の具体化を扱う |

書き出し側の根拠は `tests/desugar_export/exchange.rs` の `Surface.header`・`range_index`・`ty`・`eff`・`expr`、`Core.value/comp`、`named_operation_tables`・`named_class_tables` である。型検査側の `range_scopes`・`range_infer`・`range_constraints`・`scope/accept` と IR の範囲の具体化、`types/builtin.rs` の `RangeIndex` を照合した。R30.33 側の設計書 01-06 の範囲付きの型と範囲パラメータ、01-07 の範囲の具体化と節の剛な変数の規則を対象に含む。処理系の読み取り対象の版と各ファイルのハッシュは[総点検の入力](audits/d4e-inventory-sources.json)に保存した。

**交換の欄又はその転記が不足するのは6位置**（実装メソッドの宣言、型クラスのメソッド宣言、操作の宣言、節の束縛、操作の実引数、メソッドの実引数）である。独立レビューで、ラムダの潜在効果の別欄の範囲文脈の不足を1位置追加し、点検表の不足は計7位置となった。これらの (c) は全て既にある。節の字句的な深さと支持の移動も同じ束縛の接続に含める。実行時の隠れた値を新しい表層リテラルとして足さない。一般の check の計画の交換の不足は範囲専用の欄の不足と区別し、既存の通常呼び出しの模型との接続を R30.33 の担当へ申し送る。今回の総点検で、核の規則の追加を必要とする表層の範囲位置は見つからなかった。

### 交換の欄と版の判断

新しい必須欄を持つため、corpus を **17** に上げ、sidecar は **8** のままとする。旧 corpus 16 を暗黙に変換せず拒否する。追加するのは、表層の `opName/opDicts/methName` と期待核の `op/meth` の `ranges`、表層・期待核の節の `nranges` であり、空列と0も明示する。宣言の範囲パラメータは既存の `header.rangeParams` を使い、宣言順の種類の列を `OpDecl.rkinds`・`MethSig.rkinds` へ写す。実装メソッドも同じ列を保持する。独立した `proofSteps` の制限は緩めない。

節の本体では、番号 `0..nranges-1` が節で束縛した操作の範囲パラメータ、番号 `nranges` 以降が外側の範囲変数である。節の本体だけを外側の深さに `nranges` を加えて読む。`nranges` は利用者操作の宣言の範囲パラメータの数と一致させ、組み込みの節と Fail は0とする。範囲変数を関数のパラメータや Top に置き換えない。処理系の書き出し側の変更は R30.33 の再開時に担当が行う。

### 検査の割り当てと作成時の関門

`J` は依頼指定のロック付き lake、`C/` は依頼指定の checkpoints、`A/` は本書の audits を表す。開始版の既定 build 後、`BENITOITE_TYPE_AUDIT_OUTPUT=C/D4e-before-types.jsonl J env lean -M 12288 tests/refinement_type_audit.lean` で型・主な言明・公理を保存する。途中は交換の対象モジュールと実行ファイルを build し、実入口の正負の表を実行する。作業末は `/usr/bin/time -l` で包んだ `scripts/check.sh --level work --base ff7c44cd172facd5d39ff30763145581d6d0fe4e --only formal_build` を一度実行する。既定の全 Lean build と禁止構文を含む。最終環境の同じ型保存と開始版との全構造比較、公理依存・核・主な言明・信頼条件のソースの同一性を監査する。Rust の変更・全比較は今回の範囲に含めない。

1. 守る契約は、宣言と同じ範囲列と節の剛な束縛を失わず実入口で読み、型検査と At の必須の判定へ渡すことである。
2. 欄の欠落、空列への置換、節の内外の番号の混同、個数・種類の誤り、節からの漏出を検出する。受理形が修正前に欄の不足で拒否されることを保存する。
3. 既存の D4d の表は関数の範囲変数のみで、節・操作・メソッドの非空列を通らない。同じ実入口の表へ正負の行を加え、読者固有の必須欄の検査は小さな guard で補う。
4. 本番の差し込み口・テスト用の公開範囲は追加せず、既存の交換入口を使う。既存の検査を削除・ignore 化しない。


### 実装した接続と交換の文脈

`Syntax` は、上記の五構成子の `ranges` と二種類の節の `nranges` を読み書きする。JSON で欠けた欄を空列・0で補わない。`Convert` はその列と束縛数を既存の核の構成子へそのまま写し、操作宣言・メソッド宣言の `header.rangeParams` を既存の `rkinds` へ写す。実装メソッドは、`Input.validateMethodRanges` によって同じ実装が属するクラスの宣言の種類列と一致することを、表層検査と脱糖の共通の入口で確認する。脱糖の表層・核の双方の header にも列を保つ。操作・メソッドの `proofSteps` の拒否は維持した。

`validateRanges` は節の本体だけで深さを増やす。`validateClauses` は利用者操作の宣言の個数と `nranges` を照合し、組み込みの節は0とする。Fail の署名にも0を求める。組み込みの範囲付き操作の呼び出しは従来の `primName/prim.ranges` と `BuiltinEntry.rkinds` の経路を使い、組み込みの節へ新しい剛な範囲束縛を加えていない。

準備の `atomsFor` は、節で移した外側の効果原子も有限の支持一覧へ加える。`clauseRangeShiftsFrom` は祖先から現在の位置までの連続した束縛数の和だけを作る。束縛数そのものを長さとする列を作らず、離れた節の束縛数を組み合わせない。たとえば入れ子の個数が2・3・5なら、必要な移動量は0・2・3・5・8・10であり、2+5は作らない。これは原子の候補の追加であり、異なる変数同士の被覆や、操作の許可を新しい仮定にしない。

独立レビューで、期待コアの平坦な `lambdaEffects` の深さの不足も再現した。[修正前](audits/d4e-lambda-before/result.json)は `range variable outside declaration`、終了2であった。型の内部の範囲は既存の読者で保持していたが、節内のラムダの潜在効果をこの別欄へ書くと、関数 header の深さで再検査されていた。修正後は、期待コアのラムダを前順（ラムダ自身から本体、callee又は辞書から引数、照合対象から各 guard・本体）で辿り、各ラムダの範囲の深さを本体から求める。効果の列の個数を照合してから対応する深さで読む。深さを入力が自由に指定する欄は加えない。

核・表層の規則、主な言明、信頼条件は変更していない。変更した本番の Lean は交換層の `Syntax`・`Convert`・`Version`・`CheckInput` であり、版の定数は `Exchange.Refined` でも17へ揃えた。新しい手書きの定理は追加していない。

### 実入口の正負と既存入力の回帰

[実入口の台本](audits/d4e-entry-check.py)と[最終の32行](audits/d4e-after-entry/comparison.json)は、最終の既定 build が作った `surfaceCheck` で**全行一致、台本の終了0、合計5.275秒**であった。受理7行と拒否25行である。

| 受理の行 | 確認した契約 |
|---|---|
| `clause-variable` | 指定された元ソースの形。節の witness と同じRで新しい At を検査し、`expectChecked` へ渡し、Ok の成功値を直接射影して resume |
| `operation-dictionaries` | 実際に型パラメータの型クラス制約と辞書を持つ操作、辞書付きの参照の範囲列、節の型・辞書・範囲の束縛 |
| `method-ranges` | 型クラスのメソッド宣言、実装メソッドの header、メソッド呼び出しの同じ範囲列 |
| `outer-range-effect-shift` | 非空の節の下で外側の型と `File.Read[R]` の原子を移す |
| `nested-range-effect-shift` | 二重の節の下へ外側の範囲変数と原子を累積して移す |
| `clause-lambda-effect` | 節内のラムダの潜在効果に含まれる範囲変数と、その平坦な注釈の字句的な深さ |
| `sibling-scope-closed` | 先の節だけが範囲変数を束縛し、次の束縛なしの節も受理 |

負例は、新欄の欠落、節・操作・メソッドの範囲の個数と種類、範囲外の番号、クラス宣言と実装 header の範囲列の欠落・不一致、節の変数の結果型への漏出、兄弟節への漏出、ラムダ効果の列の不足・余剰・範囲外番号・兄弟節の文脈の取り違えを含む。構文の拒否は終了2、型の拒否は終了1とし、型の拒否では診断の位置も固定して照合する。

入力は独立して手書きした交換入力であり、Rust の正規の書き出しではない。[元ソースの写し](audits/d4e-clause-variable.bnt)と同じ束縛と呼び出しの形を検査する。表の準備には D4d の保存入力を使う。通常の期待コアの本体は、脱糖の期待値を主張しないことを示す `unsupported` とし、ラムダの行だけは位置・順序・数の検査に要る独立した核の骨格を置いた。これらの32行は脱糖結果の一致の証拠には数えない。

外側の原子の入力には、操作の Top への具体化のための Top の候補だけを追加した。移し先の rvar 1・2 は入力へ直接加えていない。非空の節の検査は既存の `CheckRangeShift.effectCheck` を通るため、この二行は交換準備が移し先の原子を作らなければ受理できない。

[開始版の7行](audits/d4e-before-entry/comparison.json)は、corpus の版だけ16へ戻し、保存した開始版の実行ファイルを使うと、全て旧読者の `opName`・`opDicts`・`methName` の範囲欄の拒否で失敗する。台本は7行一致、終了0である。別に、R30.33 の読者用 probe の `nranges` 拒否も[再現](audits/d4e-before-reader.json)した。この probe も正規の書き出しではなく、型付きソースの受理の不一致とは数えない。

既存の独立入力の検査は、named・batch2〜5・try・extensible・range・interval の9群が[全て終了0](audits/d4e-regression/summary.json)、幅付き数の[4件](audits/d4e-width.log)も終了0である。unittest の検査は合計94件で、別に interval の台本は144回のCLI呼び出しを確認した。これらは Rust を起動しない独立入力の比較である。[固定入力の監査](audits/d4e-fixture-audit.json)では、7組の corpus から版と新しい空列・0だけを戻すと、開始版の JSON と全件一致した。manifest2件の全ハッシュと Python18ファイルの構文も一致・成功した。

途中では、`opDicts` の許容欄一覧の更新漏れ、未知版の負例に17が残っていたこと、try の比較対照がラムダの個数を壊して新しい形式検査で先に拒否されたことを直した。try は個数を保った効果の変更と、ラムダの削除に対応する注釈の削除へ直し、従来の「終了1・比較不一致1件」の期待を維持した。新しい形式検査の拒否で元の脱糖の比較を代用していない。途中の[失敗](audits/d4e-regression-before/summary.json)と[版修正前](audits/d4e-regression/attempts-before-version-fix.json)、[個数修正前](audits/d4e-regression/attempts-before-count-fix.json)も区別して保存した。

`RangeExamples` には19の guard を追加し、核の非空の操作・メソッドの列と節の束縛数の書き出し、生JSONの新欄の読み込みと欠落の拒否、Fail の0の保持と1の拒否を確認した。既存の検査の削除・ignore化、期待の緩和、本番の試験専用の差し込み口の追加は0件である。

### 既定 build と型・公理・言明の監査

| 検査 | 結果と証拠 |
|---|---|
| 開始版の全体 build | `.lake` を作り直し、2,544 jobs、407秒、lake終了0。[要点](audits/d4e-initial-build-summary.log) |
| 開始版の型・主な言明・信頼条件・公理の保存 | 割り当てた `refinement_type_audit.lean`、95,077件、22秒、終了0。[出力](audits/d4e-before-types.log) |
| 途中の対象 build | 新構文・変換・guard・7実行ファイル。2,178 jobsと2,181 jobs、各22秒、両方終了0。[最初](audits/d4e-target-build-summary.log)・[二回目](audits/d4e-target-build-2-summary.log) |
| 作業末の work | 割り当てた `--only formal_build` を一回起動。最終の既定 build は2,544 jobs、内側のlake・workともに終了0。[work](audits/d4e-final-work.log)・[buildの要点](audits/d4e-final-build-summary.log)・[lakeの終了状態](audits/d4e-final-lake-status.txt) |
| 最終の全件保存 | 開始版と同じ入口、95,077件、20秒、終了0。[出力](audits/d4e-after-types.log) |
| 全型の構造比較 | [比較台本](audits/d4e-type-compare.py)・[結果](audits/d4e-type-compare.json)。未分類0件、保存対象の追加・削除0件 |
| 核・主な言明・信頼条件・禁止構文 | [ソースの監査](audits/d4e-source-audit.json)。既存1,483ファイル同一。`Release.Refinement` の規則・主定理・標準行・信頼条件と01-12がバイト単位で同一。`sorry`・`admit`・新しい `axiom` なし |

保存対象95,077件のうち、**94,963件が完全一致**した。残り114件は、束縛名だけの差93件と、新欄を持つ交換の七構成子について自動生成した単射性・同値・大きさの定理21件（各 `inj`・`injEq`・`sizeOf_spec`）である。束縛名の差は型のDAGの全構造を正規化して一致を確認し、21件は構成子の一覧を固定して分類した。既存の手書きの定理の型、主な言明の本体、信頼条件の型の変更は0件である。

主な言明・At の接続を含む**72件の公理依存は開始版と同一**である。依存する公理は `propext`・`Classical.choice`・`Quot.sound` の範囲で、プロジェクト固有の公理は0件であった。範囲の構成子・規則は追加していないため、核の規則の追加に関する停止条件には当たらない。

### 資源・控え・引き継ぐ契約

総作業の所要は約27分（14:12〜14:39 JST）であった。作業末の `/usr/bin/time -l` の外側は153.411秒、子プロセスの最大常駐量は2,566,193,152バイト（約2.39 GiB）、user 11.142276秒・system 8.002760秒であった。[資源統計](audits/d4e-final-resource.json)に保存した。`time -l` 自体は sandbox の `sysctl kern.clockrate: Operation not permitted` で終了1となったが、内側のlakeとworkは終了0である。常駐量は `resource.getrusage(resource.RUSAGE_CHILDREN)` で補った。

この153秒には、私が作った最終検査用の一時のlakeの包みの再帰呼び出しによる約146秒の待ち合いが含まれる。包みのPATHとロック内の呼び出し経路を直し、自分の一時のロックを控えへ移して解消した。待ち合い中の実lakeは未起動であり、修正後の実buildは約7秒であった。同一状態のbuildの再呼び出しも発生し、全て終了0であった。このため、外側の所要を単独buildの所要としては扱わない。[包みの記録](audits/d4e-final-wrapper.json)へ分けた。最終buildの後にLeanのソースは変更していない。

大きな型の出力と型の差分、途中の実入口の生の記録は C に保存し、改造の文書には[大きさとSHA-256](audits/d4e-large-artifacts.json)だけを残した。

| 保存物 | バイト | SHA-256 |
|---|---:|---|
| `D4e-before-types.jsonl` | 491,419,246 | `3ff76394fc96ba80334201628636deaed2876c0f2088003278e0b0c3fb5b292c` |
| `D4e-after-types.jsonl` | 491,426,604 | `cdc531f554917fcf4ebabede4337c2689cf266e6dfc6e8f1fddb00b07681c0d4` |
| `D4e-type-differences.json` | 330,955 | `95d43f765615ce6c2290977a80ceaa3b71250afceb3664038a83035b4004fa62` |
| `D4e-entry-attempts.tar.gz` | 252,096 | `b0b8262ac9928fe7ab93bc542dac681088325d2f0ff494e1ed5cc92f5ba99915` |

formal の控えを `D4e-01.patch`・`D4e-02.patch` に保存した。新しいformalのファイルはない。核・標準行・主な言明と信頼条件の同一性を保ち、書き換えは交換の層とその入力・文書に限った。最終の差分と控えの一致、27のリンク、追加したPython4ファイルの構文、`git diff --check` は全て成功した。gitのコミット・index・参照への書き込みは行っていない。

R30.33 の再開では、corpus17／sidecar8で上記の `ranges`・`nranges` を必ず書き、宣言の種類列と節の内側からの番号を全ての型・効果・呼び出しへ同じように反映する。通常関数の非空の範囲列も既存の交換欄へ書く。Atの静的添字、based・secrets、範囲変数をTopへ置き換えない。`Refinement.check` のRustの計画自体と通常のprimの模型との接続は、範囲専用の独立欄の追加とは別の未交換箇所として残る。実行時の隠れた範囲の値の直列化も、この表層の交換の範囲には含めない。

**本段の完了条件は満たした。** 核が扱わない表層の範囲位置は見つからず、独立した交換入力の受理と拒否・既定build・型・公理の監査は成功した。Rustの書き出し側の変更、R30.33のソースからの正規の再書き出し、Rust/Leanの最終の全比較は担当側の再開で確認するものであり、本段の成功には含めていない。


## 段 D4f

### 採用する形と開始時の照合

開始版は `62a48dc7764afc35ad91398aa734639da6b36f2f`、ブランチは `m014/r30-lean` である。開始時の差分はない。2026-11-18 の設計者の決定に従い、`Http.sendIn` の成功型を `.data "Http.Response" []` にする。利用者の構文と他の標準行は変えない。改造全体の勧告照合を引き継ぎ、依存・ツールチェーンは変更しない。

`ScopeDeclarations` の既存の `http`・`base` と、それを読む `program_hasHttp`・標準の合成宣言表を調べた。Response は未登録であった。`response` を型引数0、構成子 `Http.Response` 一つ、欄を `[Integer, List[Pair[String,String]], Bytes]` とする宣言として `base` に加え、`http` と標準の合成宣言表で共有する。成功値は同じ構成子と三欄から作り、headers の各要素を `Pair.Pair` の二文字列、body を各要素0〜255のバイト列とする。status は既存の `Integer64Value` で表す。HTTP のプロトコルによる status の制限を新しい型の制約にはしない。

根拠は処理系の `prelude/stdlib/Network/Http.bnt` の公開 record Response と、`builtins/funcs/http_client.rs` の `execute`・完了処理である。前者は三欄を上の順に宣言する。後者は応答の status を u16 として受け、各ヘッダの名前と UTF-8 の値を二文字列の Pair にし、リストと body の Bytes を割り当て、`[Value::Int(i64::from(output.status)), headers, body]` の record を `Result.Ok` に包む。隣の R30.33 の同じソースと続き5・`send-signature.lean` を読むだけで照合した。

送信は IO 応答の関係で表し、純粋な δ に新しい送信操作を加えない。成功 payload の型・Ground・全環境への適格性と範囲閉性を三欄の構造から証明する。ファイル IO 六行の HasFile の契約は保つ。送信と七行を束ねる型付き応答では、既存の HasHttp が追加宣言を供給する。不透明な Http.Response 定数の分類条件は不要になる。主な言明・公理・信頼条件の追加や変更が必要なら停止する。

### 検査の割り当て

`J` は依頼指定の `LAKE_LOCK_DIR` と `lake-locked.sh codex`、`C` は依頼指定の checkpoints、`A` は本節の audits を表す。全ての lake は J を通し、単独ファイルは `env lean -M 12288` とする。開始版と最終版で `tests/refinement_type_audit.lean` の全型・主な言明・信頼条件と公理依存を C へ保存し、型の全構造で差分を分類する。途中は変更したモジュールと `surfaceCheck` を build する。R30.33 の続き5が保存した legacy-request の四入力を読むだけで使い、署名十欄と既存の surfaceCheck 実入口を確認する。作業末は `/usr/bin/time -l` で包んだ `scripts/check.sh --level work --base 62a48dc7764afc35ad91398aa734639da6b36f2f --only formal_build` を一度実行する。既定の全 Lean build と禁止構文の検査を含む。Rust の変更・Rust/Lean の全比較は担当側に残す。


### 実装と旧・新の言明

`ScopeDeclarations.response` を追加し、`base`・`http`・合成宣言表の同じ構成子 lookup から読む。交換の名前の対応表を特別扱いで足していない。既存の `CanonicalNames.standardData` が標準の合成宣言表から Response の data 名と構成子名を対応付ける。処理系の宣言と完了処理は[二つの作業木で同一](audits/d4f-runtime-sources.json)である。

変更した手書きの型付き応答の言明は次のとおりである。`T` を `Outcome.Typed ∧ AdequateResult ∧ 非exit ∧ ShapeTargets`、`E` を同じ IO 関係の応答の存在と略記する。元の全量化、lookup、種類、BuiltinArgs、対象・内容型、Error の定数分類は、表に記した箇所以外は同じである。結論の構成要素は削っていない。結果の型と成功値における Http.Response の意味だけが、了承された record に変わる。

| 定理 | 旧 | 新 |
|---|---|---|
| `ScopedIOResponse.sendIn` | HasFile P と不透明な Http.Response の定数分類、元の送信入力から、全応答の T と E | HasFile P と `HasResponse P`（Pair と三欄の Response の宣言）、元の送信入力から、全応答の T と E。不透明な Response の分類は不要 |
| `ScopedIOResponse.response` | HasFile P、全七行の入力と Http.Response の定数分類から、全応答の T と E | HasFile P、同じ入力と「行名が Http.sendIn なら HasResponse P」から、全応答の T と E。ファイルの六行には追加宣言を要求しない |
| `ScopedIOResponse.io_typed` | HasFile P と共通表の型付き入力・実応答から、Outcome.Typed と AdequateResult | HasHttp P と同じ入力・実応答から、同じ二つの結論。追加した宣言は `hasResponse_of_http` が供給する |
| `ModelHttp.send_response` | HasFile P と Http の同じ型付き入力から、全応答の T と E | HasHttp P と同じ入力から、同じ T と E |
| `ModelHttp.io_typed` | HasFile P と Http の lookup・型付き入力・実応答から、Outcome.Typed と AdequateResult | HasHttp P と同じ入力・実応答から、同じ二つの結論 |

私有の `payload_safe` は旧来の不透明定数の分類を、Http の場合だけ読む `ResultKind.Declarations` に置き換えた。私有の `reply_safe` はその宣言を追加して同じ型・適格性・非exitを返す。`ResultKind.Constants` は IOError/NetworkError の分類だけを読む。`HttpResponse.typed`・`ground`・`adequate`・`rangesScoped` は、任意の status・headers・body から型・Ground・全環境への適格性・範囲閉性を構成する新しい補題である。型付けの補題だけが同じ宣言と body の各バイトの上限を読む。

`Payload.http` は、旧 `Nat` の id を持つ不透明定数から、新しい三欄と body のバイトの上限の証拠を持つ record に変えた。既存の送信の適用例はこの任意の三欄へ一般化した。`Payload.rangesScoped`・`Reply.rangesClosed`・`ioResponse_rangesClosed`・`ModelHttp.normalRanges` の言明は保ち、record の構造に対して証明する。応答存在だけの `ScopedIOResponse.io_exists` と `ModelHttp.io_exists` は、元の HasFile P の前提を維持した。`exists_response` が実際の保持対象に対する Result.Error の証人を作る。正常成功の存在は仮定しない。

ファイル IO 六行の各定理、他の共通署名、要求・At・射影・拡大の δ は同じである。合成宣言を列挙する `StandardModelDeclarations`・`StandardModelGeneral`・`StandardModelWellFormed` の証明には Response の一構成子を加え、言明は保った。R30 の交換入口が使う `Release.Refinement` を変更対象とし、旧 `Release` の独立のモデルは変更していない。

### 実入口の検査の作成時の関門

`test-audit` に従い、検査の契約は「保存した処理系の公開 record 宣言と sendIn の署名を、実際の交換入口が一致として受け取ること」とした。退行は opaque への復帰と欄の型の取り違えである。基準での失敗は R30.33 続き5の同じ保存入力・実入口の終了2で確認済みであり、本段もその入力を使う。既存の境界での検査を再利用し、Rust のテストや内部の段の重複したテストは増やしていない。署名十欄の台本は原因の欄を確認する診断用である。テスト用 API・フラグ・注入点は追加しない。既存の Lean の成功例は record の任意の三欄へ一般化し、削除・ignore・拒否例の緩和は行っていない。


### 検査の結果

| 検査 | 結果・所要 |
|---|---|
| 開始版の全型・主な言明・信頼条件・公理依存の保存 | 95,077件、25秒、終了0。[出力](audits/d4f-before-types.log)。保存物は D4e の最終保存物と大きさ・SHA-256 とも同一 |
| 宣言・署名と応答の局所 build | 宣言と署名は6秒で終了0。注釈の形成と宣言の列挙の修正を経て、応答は終了0。途中の失敗も[要点](audits/d4f-build-summary.log)と生出力のメタデータに残した |
| 最初の作業末の既定 build | 743.650秒、終了1。有限宣言を展開する `fields_support`・`standard_request_pair` と、成功 payload を定数として扱っていた `scoped_reply_noMint` の修正漏れ。[資源統計](audits/d4f-first-resource.json)。これを成功の証拠には使わない |
| 上記三対象の局所 build | 同じ言明のまま、前二つでは Response の定義を展開し、最後では三欄・ヘッダの Pair のリストを構造帰納で扱った。20秒、終了0 |
| 修正後の作業末の既定 build と未証明の宣言の検査 | 割り当てた work の formal_build を再実行。lake は待ち0秒・46秒・終了0、work も終了0で `selected checks passed`。[work](audits/d4f-final-work.log)・[資源統計](audits/d4f-final-resource.json) |
| 最終環境の全件保存 | 95,091件、20秒、終了0。[出力](audits/d4f-after-types.log) |
| 全型の構造比較・全差分の分類 | [台本](audits/d4f-type-compare.py)・[結果](audits/d4f-type-compare.json)。未分類0件、主な言明・信頼条件33宣言の構造の変更0件、公理依存72件の変更0件 |
| 送信の署名十欄と Result の二引数 | R30.33 と同じ名前の変換・比較を使う[台本](audits/d4f-send-signature.lean)、1秒、終了0。[十欄すべて true](audits/d4f-signature-fields.json)。Response の data 名と構成子名の対応も確認し、不一致なら台本を失敗させる |
| 最終実行ファイルでの実入口の三例 | [台本](audits/d4f-entry-check.py)・[結果](audits/d4f-entry/comparison.json)。計0.468秒、全行一致、終了0。下表のとおり |
| 追加の応答補題と正常値の範囲閉性・生成済み判定名を含まない性質の公理依存 | [台本](audits/d4f-axioms.lean)・[出力](audits/d4f-axioms.log)。12件、1秒、終了0。`propext`・`Classical.choice`・`Quot.sound` の範囲内 |
| ソースの監査 | [台本](audits/d4f-source-audit.py)・[結果](audits/d4f-source-audit.json)。主な言明と信頼条件の3ファイル、sendIn 以外の共通署名、8対象の意味の定義が同一。新しい axiom・sorry・admit は0。Rust の差分0 |

| 実入口の入力 | 終了 | 判定 |
|---|---:|---|
| [元の legacy-request](audits/d4f-inputs/legacy-request.bnt) の[保存入力](audits/d4f-inputs/manifest.json) | 0 | report の result は `ok=true`。data の宣言と sendIn の署名の照合を通り、表層の検査も受理 |
| Response の body の宣言だけを Bytes から String に変更 | 2 | `data declaration disagrees with the standard table: [Http.Response]` |
| sendIn の成功型だけを旧 opaque Http.Response に変更 | 2 | `builtin signature disagrees with the standard table: [Http.sendIn]` |

最終の作業末の所要は **46.019秒**、子プロセスの最大常駐量 **3,767,205,888バイト（約3.51 GiB）**、user 78.673511秒・system 11.629122秒であった。開始版の生成物を再利用した増分 build であり、全再作成の所要ではない。`/usr/bin/time -l` 自体は `sysctl kern.clockrate: Operation not permitted` により終了1となったが、[内側の終了0](audits/d4f-final-time.log)は別に保存した。常駐量は前段と同じ `resource.getrusage(resource.RUSAGE_CHILDREN)` で補った。最初の不成功の全体 build の最大常駐量は約6.71 GiBであった。

### 全差分の分類と控え

95,057件は保存した全構造まで同一であった。残る既存分は、束縛名だけ6件、上表の手書きの型付き応答5件、私有の応答補助2件、定義の等式5件、自動生成した simp の補題の番号ずれ2件である。番号ずれは旧 `_simp_1_10` と新 `_simp_1_11`、旧 `_simp_1_11` と新 `_simp_1_12` の型を全構造で照合したものであり、言明を捨てていない。実質的な追加14件は、応答の補助定理9件と生成した等式・補題5件である。全ての完全名と分類を比較結果に残した。上表以外の手書きの言明、主な言明とその本体、信頼条件の構成子は変更していない。公理依存は開始版の72件と同一で、project axioms は空である。

型そのものの書き出しと差分は指定の checkpoints に置き、[大きさと SHA-256](audits/d4f-artifacts.json)だけを記録した。途中の大きな生の build 出力も同じ扱いとする。

| 保存物 | バイト | SHA-256 |
|---|---:|---|
| `D4f-before-types.jsonl` | 491,426,604 | `cdc531f554917fcf4ebabede4337c2689cf266e6dfc6e8f1fddb00b07681c0d4` |
| `D4f-after-types.jsonl` | 491,445,856 | `30101c97cdf050e71eb3fa37f55722c93098a0cb1bdea702fbb132c37bd3c422` |
| `D4f-type-differences.json` | 128,856 | `a56e0afe3b5697b66a72f45d73c3d336ac4b51c18d9d63202462b42e9b3444ed` |

formal の控えは `D4f-01.patch`〜`D4f-04.patch` である。最後の控えは開始版からの最終の formal の差分と一致する。Rust の本番とテストの増減はともに0行、Lean の定義・証明は205行追加・59行削除、既存の例の三ファイルは14行追加・11行削除である（[集計](audits/d4f-change-counts.json)）。01-12・07-04 の写しは該当する説明だけを更新し、見出しと text ブロックの例は同一である。監査の Python の構文、追加した記録の相対リンク、`git diff --check` と禁止語の走査を最後に確認した。git のコミット・index・参照への書き込み操作は行っていない。

### 処理系の書き出しへの申し送り

R30.33 の元の書き出しの形を保てばよい。Response の型は `data "data:<番号>" []`、宣言は `package="stdlib"`・`typeName="Response"`・`isRecord=true`・`ntys=0` とする。一つの構成子の `constructorName` は `Response`、三引数は Integer・List[Pair[String,String]]・Bytes の順、fields は `status`・`headers`・`body` の順である。型の番号と構成子の番号を固定値536として契約にせず、同じ宣言への識別子として書く。既存の名前の対応が data と構成子をともに `Http.Response` に写す。Pair も同じ公開宣言を参照する。

sendIn の結果は Result の成功引数にこの data 型、失敗引数に既存の不透明な NetworkError を置く。他の九欄は元の書き出しと同じでよく、RequestIn の範囲変数0・endpoint の種類・Http.Connect・対象位置0を保持する。opaque への写し替え、対象外への分類、Top への丸めは要らない。利用者の書く record や呼出しの形は変わらない。

**本段の完了条件は満たした。** Response の宣言・成功値・型・範囲閉性・生成済み判定名を含まない性質を同じ record に接続し、既定 build、実入口、全型・公理・主な言明の監査を通した。R30.33 の37行と予算の境界、Rust/Lean の最終の全比較は取りまとめ側の再開で確認する。
