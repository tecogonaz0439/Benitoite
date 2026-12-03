# R40-L.13d: 値と非値が混ざる直接の呼び出し

2026-11-19。完了。実装・証明・実入口の例・01-12 の写しと途中の検査は Codex（GPT-6.1-Sol）が行い、利用の上限で止まった後の続き（計測付きの既定 build、それが示した四つの例の追随、A-L、最終の監査と本書の仕上げ）は Claude（Opus 5.5）が行った。続きの担当は前の担当の主張を写さず、ファイル・#guard・出力を読み直して確かめた（「続きの担当による検査と修正」）。以下の記録は実行済みの確認と未実施の確認を区別する。

## 前提と範囲

- B_WORK は `66181d52bf40aa34512b46d15e51ecead8dc492c`、作業場所は `<repo>`、ブランチは `m014/r40-lean` である。開始時の差分は空であった。
- L.13a・.13b・.13c・L.01c の記録、units-lean.md の共通段落と L.13d、judgments.md の設計者の回答、detail.md、関係する署名の欄を先に読んだ。作業木に private/AGENTS.md は存在しない。
- 依頼の「formal/.lake はまだ無い」と異なり、開始時点で生成物が存在した。開始版の既定 build は増分で成功した（2550 jobs、run=1s、wait=0s、rc=0）。依頼と計画の目的・完了条件に食い違いはない。
- 改造の security-advisories.md にある 2026-10-30 の照合と設計者の「更新を組み込まない」の判断を引き継ぎ、依存・ツールチェーンを変更しない。git の書き込み操作をしない。
- パイプ・部分適用・間接呼び出しの対象境界を保つ。標準表の署名・公開名・応答の接続自体は既存のものを用いる。

## 実装と証明

`Exprs.argPlan` は `valueOf?` の結果から、全引数をソース順の direct/evaluate にする。全値の `values?` も同じ計画から算出する。`Exprs.evaluated` は evaluate の式だけを元の順で取り出す。`compilePlan` はその計画と全式の脱糖列を対応させる。任意の長さの違う列では zipWith が短い方で止まるが、本番では `desugarExprs` の長さと元の計画の長さがともに元の引数数と等しく、全件の対応と値列の全長を証明する。切詰めを受理の根拠に使わない。

混在する直接の呼び出しの判断は、元の引数数と位置表の長さの一致、CallOk、評価する式だけの HasTypesQ、評価後の文脈における全値列の ValsTel、結果の部分型・効果の被覆・注釈を要求する。direct の値も ValsTel の再検査の対象である。推論での k は評価列の型列 ss.types.length であり、HasTypesQ.length・source_length・compilePlan_values によって argEvals の長さと一致する。独立した束縛数の数え上げを追加していない。

脱糖は、非値の計算だけを letChain に元の順で並べ、各計算をそれ以前に挿入した束縛数で改名する。最後に、元の値を総束縛数だけ移し、各評価結果の変数参照と合わせ、宣言の引数位置へ並べる。辞書・頭の改名も同じ総束縛数で行う。非値を先に宣言順へ並べ替えない。

閉じた側は既存の sequence_typed と CallHeadTy.glue、開いた側は sequence_instR と glue_core を用い、型・効果・R・局所文脈の結論を保つ。外部の許容条件・範囲の条件を変更しない。推論と両検査器の子の案内は評価列に対応させる。継続の再開要求を集める CheckInferRequests も同じ列を使い、値の引数を飛ばしたことで案内の位置がずれて要求を失うことを防ぐ。

評価順と一回性は、各非値の**ソース中の出現位置ごと**に述べる。同じ式を別位置に二度書けば各位置で評価する。例外・終了・非停止で後続へ到達しない場合に、全式が必ず実行されるという保証を加えない。

公開述語の名前解決には `Code.scalarPlanned`・`projectedPlanned` を追加した。`ScalarPlans` は評価する計算を `.ret v` の形で照合し、`ProjectionPlans` は既存の構造的な GetterCode を要求する。計画の値列を扱う PlanValues は会計の関係であり、「任意の計算がその値を返す」という意味関係にはしない。実際の返値との一致は、具体的な AdministrativePath と既存の getter の経路から別に示す。scalar の実際の app は新しい補助の状態関係 scalarApplication、射影は既存の projectedApplication を経て、既存の標準 δ の証明へ接続する。欄の等号を信頼条件へ追加しない。実 resolver の SourceCode と、PlannedRuntime を経由する Forward・Backward の接続は終了0となった。主な言明の結論は保つ。[接続の記録](predicate-notes.md)。

合同性の補助 Code.desugarCall と resolveCall_source_code は結論を保ち、direct/evaluate の位置の一致を前提に明示する。実 resolver の valueOf? 保存からその一致を供給し、外側の主な定理の条件を増やさない。全件 let の正確な形を述べる旧 source_call_desugar は、全件 evaluate の条件と位置数の条件を明示した系として、同じ結論を保つ。新しい混在形の正確な脱糖は別の補題で扱う。補完の証明は `completeExprs_compilePlan` を追加し、補完の前後で同じ計画となることを既存の valueOf? 保存から示した。`completeExpr_desugarCall` の結論は保つ。

評価位置の厳密増加・出現の一対一対応、最後の値列の全長と各参照位置、compilePlan の全長、範囲具体化と評価列・値列・letChain の可換性は `MixedCallPlanProperties.lean` に置き、単一ファイルの検査が終了0となった。[補題と読解レビューの記録](proof-notes.md)。

## 完了条件と検査

コマンド中の `<lake-locked>` と `<locks>` は依頼で指定した包みと共有ロックである。Lean の作業場所は `<repo>/formal`、単一ファイルの検査には `-M 12288` を付ける。

| 確認 | コマンド | 結果 |
|---|---|---|
| 開始版の既定 build | `LAKE_LOCK_DIR=<locks> <lake-locked> codex build` | 済み。`Build completed successfully (2550 jobs).`、`[lake-locked] wait=0s run=1s rc=0`。変更後の検査ではない |
| 閉じた・開いた型保存 | 同じ包みの `build Benitoite.Release.Refinement.Surface.Property1 Benitoite.Release.Refinement.Surface.OpenSurfaceProperty1` | 済み。`Build completed successfully (364 jobs).`、`[lake-locked] wait=0s run=32s rc=0`。最終の既定 build で再確認する |
| 検査器の健全性・有効範囲・両推論 | 同じ包みの `build Benitoite.Release.Refinement.Surface.CheckExprCallSound Benitoite.Release.Refinement.Surface.CheckOpenExprCallSound Benitoite.Release.Refinement.Surface.OpenSurfaceScoped Benitoite.Release.Refinement.Surface.CheckInfer Benitoite.Release.Refinement.Surface.CheckOpenInfer` | 済み。`Build completed successfully (952 jobs).`、`[lake-locked] wait=1374s run=1s rc=0`。[記録](checker-build.log)。依存再生成後の増分確認 |
| 補完と脱糖の一致 | 同じ包みの `env lean -M 12288 Benitoite/Release/Refinement/Surface/LetBindingSourceSound.lean` | 済み。`[lake-locked] wait=0s run=7s rc=0`。[記録](let-source.log) |
| 長さ・添字の直接の形の実入口と拒否の対照 | 同じ包みの `env lean -M 12288 Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean` | 済み。16 guard 全成功、`[lake-locked] wait=0s run=202s rc=0`。[入力と guard の前後](entry-notes.md)、[記録](checked-entry.log) |
| 名前付き・外部・辞書・範囲・逆変位置の混在形 | 同じ包みの `build Benitoite.Release.Refinement.Surface.ValueCallEntryExamples Benitoite.Release.Refinement.Surface.CheckedRangeEntryExamples` | ValueCallEntryExamples は39 guard全成功。`Built …ValueCallEntryExamples (1.3s)`。コマンド全体は後者の例の構文ミスで終了1。後者は上の単一ファイルで再検査し成功 |
| 行18の同じ交換入力 | 同じ包みの `build Benitoite.Exchange.CheckInput` の後、`env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.13d/line18.lean` | 済み。準備と表検査は成功し、typing.rejected と let の優先の推論型 Integer を確認。`[lake-locked] wait=0s run=1s rc=0`。入力と台本は [line18.lean](line18.lean)、[記録](line18.log) |
| 評価順・一回性・範囲具体化 | 同じ包みの `env lean -M 12288 Benitoite/Release/Refinement/Surface/MixedCallPlanProperties.lean` | 済み。`[lake-locked] wait=0s run=1s rc=0`。[記録](plan-properties-03.log) |
| 公開述語の計画の五つの変換 | 同じ包みの `env lean -M 12288 Benitoite/Release/Refinement/Surface/PredicateSimulationAlgebra.lean` | 済み。`[lake-locked] wait=924s run=34s rc=0`。[記録](predicate-algebra.log)。型置換の相互証明だけ局所400k |
| 閉じた・開いたパイプ安全性 | 同じ包みの `build Benitoite.Release.Refinement.Surface.PredicateSimulationOpenPipeSafety` | 済み。`Build completed successfully (1015 jobs).`、`[lake-locked] wait=844s run=907s rc=0`。[終了行と対象の記録](pipe-build-summary.log)。依存再生成を含む |
| 公開述語の実 resolver と実行の対応 | 同じ包みの `build Benitoite.Release.Refinement.Surface.PredicateSimulationSourceCode Benitoite.Release.Refinement.Surface.PredicateSimulationBackward` | 済み。`Build completed successfully (1112 jobs).`、`[lake-locked] wait=1304s run=9s rc=0`。[接続の記録](predicate-notes.md) |
| 最終の既定 build | `/usr/bin/time -l env LAKE_LOCK_DIR=<locks> <lake-locked> claude build` | 済み（4回目）。`Build completed successfully (2553 jobs).`、`[lake-locked] wait=0s run=9s rc=0`。1〜3回目は既存の例の追随の不足で終了1（下の節）。[記録](build.log) |
| A-L | `python3 …/r40-l.13d/prepare-axioms.py` の後、同じ包みの `env lean -M 12288 ../docs/…/r40-l.13d/axioms.lean` | 済み。`A-L PASS: 47 modules, 10045 declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]`、`#print axioms` の64件も同じ三つだけ。`[lake-locked] wait=25s run=2s rc=0`。[記録](axioms.log) |
| 主な言明の照合 | `python3 …/r40-l.13d/statements.py` | 済み。7ファイル完全一致、16言明一致、`PASS: main statements, core typing rules, desugar_typed, checkProgramAccepted_sound`。[記録](statements.log) |

全比較・Rust の検査・scripts/check.sh は依頼どおり未実施とする。

## 続きの担当による検査と修正

### 計測付きの既定 build

前の担当は対象を名指しした build と単一ファイルの検査までを行い、既定 build（全ての既定の対象）を変更後に走らせていなかった。続きの担当の一回目の既定 build で、差分に含まれない既存の例が、変えた規則 `E_CallDirect` の導出を手で組み立てていたため失敗した。lake は失敗したモジュールに依るモジュールを作らないので、一つ直すごとに次の失敗が現れた。四回の外側の時間・最大の常駐量・終了状態は次のとおりである。

| 回 | 外側の時間（`/usr/bin/time -l` の real） | 最大の常駐量 | 共有ロック | 結果 | 記録 |
|---|---:|---:|---|---|---|
| 1 | 905.80 秒 | 6,237,683,712 バイト | wait=341s run=565s | rc=1。`Surface/RangeFunctionExamples` | [build-first.log](build-first.log) |
| 2 | 126.75 秒 | 7,222,837,248 バイト | wait=0s run=127s | rc=1。`SurfaceCheckedMainExamples` | [build-second.log](build-second.log) |
| 3 | 47.43 秒 | 3,249,405,952 バイト | wait=20s run=28s | rc=1。`SurfaceTargetReachExamples` | [build-third.log](build-third.log) |
| 4 | 9.19 秒 | 2,554,331,136 バイト | wait=0s run=9s | rc=0。`Build completed successfully (2553 jobs).` | [build.log](build.log) |

合計は外側の時間 1,089.17 秒（うちロックの待ち 361 秒）、最大の常駐量は 2 回目の 7,222,837,248 バイト（約 6.7 GiB）である。4 回目は増分であり、全体を作り直した時間ではない。記録の大きさと SHA-256 は次のとおりである（手元の絶対パスを `<repo>`・`<elan>`・`<locks>`・`<lake-locked>` へ置換した後の値）。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| build-first.log | 275276 | `720384ae828d6e2f7540586cacffb92cbc59bdb7982d775f7a55622ba72eee20` |
| build-second.log | 263135 | `337b58ca20d83d27d2115f6f74c82d8d11d20b54c49d7a0e19fc5b72f40683f0` |
| build-third.log | 267246 | `248d30ca0766c6cc36824710de7a40272caad22a885579f1b9af23b0b553588e` |
| build.log | 294178 | `bbf48f7756bae426d0a57c555fa1a5d786376a63e3d4a984fa8c67268a2ec3cd` |
| axioms.log | 9043 | `8e2a71586411f7b38851b77ead8739cc111fd34597eedf5d45822bd38da4db48` |

### 既存の例の追随

四つの例は、いずれも新しい `E_CallDirect` の前提（元の引数数と位置数の一致、`args.evaluated` に対する `HasTypesQ`、`argValues` に対する `ValsTel`）か、`planValues?` を経る新しい `Exprs.values?` の定義に合わせて証明を付け替えただけである。定理の言明、公理、信頼条件、受理と拒否の期待は変えていない。依頼の補足（主な言明・公理・信頼条件・既存の定理の結論を変えない追随は、触るファイルの外でも直してよい）に従った。

| ファイル | 原因と直したこと | 単一ファイルの検査 |
|---|---|---|
| `Surface/RangeFunctionExamples.lean` の `source_call` | 引数 `.local 0` は値であり、評価列は空（k = 0）になる。`callValues? = none` の腕を、空の評価列、元の文脈の `ValsTel`、`liftMany 0 [] = []`（定義上の等式）で組み直した。 | rc=0、run=16s |
| `SurfaceCheckedMainExamples.lean` の二か所 | `simp only [Exprs.values?, …]` が `planValues? args.argPlan` で止まる。旧定義と同じ形を述べる `Exprs.values_cons`・`Exprs.values_nil` に置き換えた。 | rc=0、run=18s |
| `SurfaceTargetReachExamples.lean` の `print_typed` | 引数 `paren("hi")` は値でなく、従来どおり一度束縛する（k = 1、`argValues` は `[var 0]`）。位置数の前提、`evaluated` の簡約、`argValues` の展開を加えた。 | rc=0 |
| `SurfaceTargetObservedExamples.lean` の `read_typed` | 前行と同じ形（`paren` の文字列）で、同じ三点を加えた。 | 前行の .olean が要るので単独では検査できず、4 回目の既定 build で成功 |

既存の例のうち、ほかに旧規則の構成子を直接使う箇所は `git grep` で探し、差分に含まれるファイルか、`cases` で場合を捨てるだけの箇所であることを確かめた。4 回目の既定 build が全件の成功を示す。

### 完了条件の確かめ

前の担当の記録を写さず、ファイルと #guard と既定 build の出力を読み直した。

- **直接の二形の受理**: `lengthDef` は `requireLength(c: .local 0, xs: Range.lengthValues(.local 0))`、`indexDef` は `Range.getFrom(checked: .local 0, ys: Range.indexValues(.local 0))` を成功の腕の中で呼ぶ。c は `valueOf?` が成功する値、射影の呼び出しは値でない。既定 build の出力で `(b 直接) 依存する長さの受理: true`、`(c 直接) 同じ長さの List の受理: true`、実入口の結果は二つとも `Except.ok PUnit.unit` である。L.01c の拒否の #guard（直接の二件）を受理へ置き換えた前後の字面は [entry-notes.md](entry-notes.md) の「guard の前後と四件の経緯」のとおりであり、作業木のファイルと一致することを確かめた。局所束縛の二件は L.13b で受理へ更新済みで、今回も受理である。
- **拒否の対照**: 長さの違う List は `indexWrongDirectDef`（`.list int .nil` を直接渡す。`valueOf?` は List の字句を扱わないので混在の経路を通る）と既存の `indexWrongDef`（局所に束縛して渡す）、別の検査の値の List は `lengthOtherCheckedDef`・`indexOtherCheckedDef`（二つ目の検査の成功値の射影を一つ目の c と組み合わせる）である。四件とも `true`（拒否）で、新しい三件の実入口の結果は `EntryError.typing`（`type or certificate check failed`）、採取した長さの義務は ys の長さと一つ目の成功値の欄の等号である。拒否の理由が長さの義務であり、ほかの理由で落ちた拒否でないことを確かめた。
- **評価の順と一回性**: `MixedCallPlan.desugar` が、混在する直接の呼び出しの脱糖を「評価する式だけを元の順に並べた `letChain` に、総束縛数で移した頭と `argValues` の値列を適用する形」と等式で示す。`MixedCallPlanProperties.lean` が評価位置の厳密な増加・出現の一対一の対応・値列の全長と参照位置・範囲の具体化との可換性を示す。これらは脱糖の構文の性質であり、コアの `letChain` の意味を通じて、各非値をソースの出現ごとに一度、順に評価する。値の引数は束縛し直さない。
- **逆変の位置の探り**: `ValueCallEntryExamples` の `higherOrder` は、最初の値の引数 x のスロットを参照する篩を関数の引数型（逆変の位置）に置き、x を直接渡す形を受理し、0 を渡す形を拒否する。
- **行18**: [line18.lean](line18.lean) を最終の既定 build の後に実行し直し、出力は変わらず「準備と表検査に成功し、実入口は typing.rejected、let の推論型は Integer」だった（[記録](line18-final.log)）。`List.length(List.map(xs, f))` の外側の呼び出しは引数が一つの非値だけであり、混在の規則が変えるのは値と非値が混ざる場合なので、この単位で受理は広がらない。書き出しの let の注釈が篩のない Integer であることが、結果の篩を満たせない理由である。R40-L.11c の期待「今の Lean は断る」は、この単位の後も成り立つ。

### 共有ロックの古いロック

続きの担当は、一つ目の Edit が適用されないまま起動した単一ファイルの検査を止めた。そのとき包みの `lake-locked.sh` が持っていたロックが残り、持ち主のプロセスが無いのに、待っていた三つの起動（続きの担当の検査と、他の作業木の二つの起動）が約1時間進まなかった。包みは持ち主の無いロックを外す処理を持つが、この場合は外れなかった。持ち主のプロセスが存在しないことを `ps` で確かめてから、続きの担当がロックを外した。その後の待ちは通常どおりに進んだ。

## 試験の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 元の値を保持したまま、値でない引数だけをソース順に一度評価し、依存する契約を実入口で検査することを守る。検査済みの値の List と、長さ又は検査の異なる List を区別する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 元の値を再束縛する、評価順を宣言順へ並べ替える、束縛数を全引数数に戻す、値又は非値の引数の篩の義務を落とす変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の全値の受理だけでは、非値の引数と元の値を一つの依存列へ渡す形を確かめられない。L.01c の既存の直接の形を更新し、同じ実入口と準備を共有する。評価の順序と回数は、巨大な具体例でなく一般の計画の補題で示す。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。通常の実入口、標準の宣言・組込み、推論と独立の再検査を使う。

## 公理・言明の監査

主な言明の照合は済みである。`statements.py` は B_WORK と、主定理の一覧・主定理・エフェクトの主定理・核の型付け・意味論・実行規則・外部の信頼条件の7ファイルの全バイトが等しいことを確認した。型保存、実入口の健全性、前向き・後ろ向きの対応、有効範囲、既存の全値と外部の検査の健全性など16言明も、空白を正規化して一致した。[記録](statements.log)。続きの担当が最終の既定 build の後に同じ台本を実行し直し、同じ7ファイルの一致と16言明の一致、`PASS` を確かめた（続きの担当が直した四つの例は、この照合の対象に含まれない例のファイルである）。A-L は上の表のとおり、変更した47モジュールの全10,045宣言が許す三つの公理だけに依る。

## 変更したファイル・計画との差・申し送り

最終の既定 build と A-L は済んだ（上の表）。定義・言明・仮定の読解レビューは [proof-notes.md](proof-notes.md) に記録した。独立した取りまとめのレビュー・取り込みの受け入れは、この単位の後に残る。

依頼との既知の差は、開始時点で .lake が存在したことと、相互証明の構築に使う Lean の局所的な elaboration の上限を200,000から400,000へ調整することである。後者は Value/Code/Arms/Clauses.substTy の相互証明全体の累積計数が上限へ達することを確認したためであり、言語の検査器・証明書の探索・実行の予算を変更しない。定理の言明・公理・信頼条件を変えず、メモリ上限 -M 12288 も保つ。40万設定での検査は終了0、実行34秒、共有ロック待ちは924秒だった。待ちを証明の実行時間として数えない。後続の実行経路・実 resolver の接続も終了0となった。


<!-- files-begin -->
| ファイル | 変更と理由 |
|---|---|
| [01-12-core-calculus.md](../../../../../docs/design/01-spec/01-12-core-calculus.md) | 混在する直接呼び出しの規則・脱糖・推論の写しと、パイプ・部分適用の対象境界を更新。 |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | 計画の一般補題を既定の import に含める。 |
| [CheckExprCallSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckExprCallSound.lean) | 閉じた検査の成功から新しい混在規則を構成。既存の健全性の結論を維持。 |
| [CheckInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean) | 閉じた推論で評価する引数だけを束縛し、元の値を依存列へ保持。 |
| [CheckInferRequests.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInferRequests.lean) | 再開要求を評価列と同じ子の案内から集め、位置ずれによる欠落を防止。 |
| [CheckNoRangeClauses.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckNoRangeClauses.lean) | 閉じた独立検査で元の引数数、評価列、全値列と契約を再検査。 |
| [CheckOpen.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpen.lean) | 開いた独立検査を同じ計画へ接続し、範囲の条件も維持。 |
| [CheckOpenExprCallSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenExprCallSound.lean) | 開いた検査の成功から同じ種類列の混在規則を構成。既存の健全性の結論を維持。 |
| [CheckOpenInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean) | 開いた推論も同じ計画・束縛数・値列を使用。 |
| [CheckValueSupport.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckValueSupport.lean) | 評価列と、直接値を含む最後の全値列の有限支持を証明。 |
| [CheckedRangeEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean) | 直接二形を受理へ更新し、別の検査の List・空 List の拒否と実際の義務を確認。 |
| [Desugar.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Desugar.lean) | 共有するソース計画・評価列・最後の値列を定義し、非値だけの let 列との一致を証明。 |
| [LetBindingSourceSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingSourceSound.lean) | 補完が値の抽出と計画を保ち、同じ脱糖を返すことを証明。 |
| [MixedCallPlanProperties.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/MixedCallPlanProperties.lean) | 各評価位置の一対一対応と順序、全長、参照位置、範囲具体化の可換性の一般補題を追加。 |
| [OpenSurface.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean) | 同じ範囲の種類列を使う開いた混在規則と閉じた判断からの再構成。 |
| [OpenSurfaceCallExpr.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceCallExpr.lean) | 開いた直接呼び出しを、評価数 k の glue_core と sequence_instR へ接続。 |
| [OpenSurfaceExternal.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceExternal.lean) | 開いた外部の混在呼び出しも、許容条件を保って同じ評価列へ接続。 |
| [OpenSurfaceProperty1.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceProperty1.lean) | 新しい混在規則の前提から、同じ開いた型保存の結論へ接続。 |
| [OpenSurfaceScoped.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceScoped.lean) | 同じ有効範囲の結論を、開いた混在規則でも維持。 |
| [PredicateSimulationAlgebra.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationAlgebra.lean) | 新しい Code の二構成子の変換の対応を追加。既存の結論を保ち、型置換の相互証明だけ局所400k。 |
| [PredicateSimulationBackward.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationBackward.lean) | 新しい対応の構成子の場合を追加し、同じ後ろ向きの主な対応の結論を維持。 |
| [PredicateSimulationCongruence.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationCongruence.lean) | 各計画の対応から callArgs の合同性を使い、desugarCall の結論を維持。 |
| [PredicateSimulationForward.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationForward.lean) | 新しい対応の構成子の場合を追加し、同じ前向きの主な対応の結論を維持。 |
| [PredicateSimulationIdentification.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationIdentification.lean) | 元の入力の計画と解決後の入力の対応を、実 resolver の証明へ供給。 |
| [PredicateSimulationInvariant.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationInvariant.lean) | scalarApplication の同期を既存の標準応答と型保存から証明。 |
| [PredicateSimulationOpenPipeSafety.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationOpenPipeSafety.lean) | 開いた判断でも評価列の安全性と直接値の葉から全引数の安全性を構成し、既存の結論を維持。 |
| [PredicateSimulationPipeSafety.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationPipeSafety.lean) | 共有する全値抽出の等式を使い、評価列の安全性と直接値の葉から既存の全引数の安全性の結論を維持。 |
| [PredicateSimulationPlannedControl.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationPlannedControl.lean) | 計画に従う具体的な管理用経路と、最後の閉包の view の一致を証明。 |
| [PredicateSimulationPlannedRuntime.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationPlannedRuntime.lean) | 管理用経路を標準の δ の同期へ接続し、前向き・後ろ向きの実行の対応を証明。 |
| [PredicateSimulationProjectedSteps.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationProjectedSteps.lean) | 既存の scalar_subst の前提・結論を保ち、混在形の実行補題からも共有できるよう private を外す。 |
| [PredicateSimulationProjectionAlgebra.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationProjectionAlgebra.lean) | ScalarPlans・ProjectionPlans とその変換を定義し、会計と実行を区別。 |
| [PredicateSimulationProjectionInputs.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationProjectionInputs.lean) | 一引数の非値 getter の同じ脱糖の結論を、新しい分岐で証明。 |
| [PredicateSimulationRuntime.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationRuntime.lean) | 実際の q.view を読む補助の scalarApplication を追加。 |
| [PredicateSimulationScalarInputs.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationScalarInputs.lean) | 混在する公開呼び出し plannedCall と、五つの変換との可換性を証明。 |
| [PredicateSimulationScalarSource.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationScalarSource.lean) | 元の公開 scalar 入力を混在の Code へ接続。旧全件評価の正確形の補題も条件を明示して結論を維持。 |
| [PredicateSimulationSourceCode.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationSourceCode.lean) | ソース構文の帰納から混在計画の合同性へ接続し、既存の対応の結論を維持。 |
| [PredicateSimulationSourceRoots.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationSourceRoots.lean) | resolver の valueOf? 保存から、direct/evaluate の位置の一致を供給。 |
| [PredicateSimulationTerminal.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationTerminal.lean) | 新しい対応の場合にも、既存の終端の対応の結論を維持。 |
| [PredicateSimulationValues.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationValues.lean) | scalarPlanned・projectedPlanned の対応の構成子を追加。 |
| [Property1.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Property1.lean) | 閉じた型保存を、評価列の sequence と既存の頭の glue へ接続。結論を維持。 |
| [Property1Base.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Property1Base.lean) | 共通化した値抽出の等式で、既存の値の脱糖の補題を維持。 |
| [Rules.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Rules.lean) | 閉じた直接・外部の混在規則を、評価列と全値列の判断へ変更。 |
| [ScopedProof.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ScopedProof.lean) | 評価列と直接値の有効範囲から、同じ脱糖の有効範囲を証明。 |
| [ValueCallEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ValueCallEntryExamples.lean) | 共有の実入口に、混在する名前付き・外部・辞書・範囲・逆変位置の15対照行を追加。 |
| [RangeFunctionExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/RangeFunctionExamples.lean) | 続きの担当の追随。値の引数だけの `callValues? = none` の腕を、評価列が空の新しい `E_CallDirect` で組み直す。言明は不変。 |
| [SurfaceCheckedMainExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceCheckedMainExamples.lean) | 続きの担当の追随。`Exprs.values?` の展開を、旧定義と同じ形の `Exprs.values_cons`・`Exprs.values_nil` に置き換える。言明は不変。 |
| [SurfaceTargetObservedExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetObservedExamples.lean) | 続きの担当の追随。非値一つの呼び出しに、位置数の前提・`evaluated`・`argValues` の展開を加える。言明は不変。 |
| [SurfaceTargetReachExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetReachExamples.lean) | 続きの担当の追随。前行と同じ。言明は不変。 |
<!-- files-end -->
