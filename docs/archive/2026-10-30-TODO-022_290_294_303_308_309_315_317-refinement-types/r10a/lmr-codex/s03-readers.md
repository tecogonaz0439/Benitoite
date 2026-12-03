# 段03の開始目録

基準: `0c55a9d0f4b23e76208e517262babdc6cbc0c430`。2026-11-13。公開代入の言明を変える前に保存した。広い検索は [参照行](s03-reader-hits.tsv)、import 下流は [一覧](s03-imports.json) に固定した。

`SubstTyping` の下流は711モジュール（自身を除く）。その閉包で `\.subst(_under_none)?\b|\bSubstOk\b|\bReturnFreeImages\b` を検索し、115ファイル811行を得た。型・構文・観測・シミュレーションの同名の代入を含む字句件数であり、公開型付き代入の直接読者数ではない。

## 直接の型付き代入と供給経路

| ファイル・補題 | 代入像 | 呼出し経路・供給源の確認先 |
|---|---|---|
| `ContextNormEq.comp/lambda` | `Val.var` | 束縛変数の構造。`Val.RangesScoped` の `var` は真 |
| `CaptureTransport.HasTypeVQ.normConts` | `Val.var` | 同上。`HasTypeCQ.normConts` は `Ctx.NormEq.comp` を読む |
| `ClosureTyping.HasTypeCQ.builderBody_image` | `builderValueSubst` | unit と束縛変数。`builderValueSubst_eq` と構造 |
| `DependentBeta.HasTypeCQ.open_one` | `openValue v` | 0番は呼出し元の `v.RangesScoped 0`、残りは変数。このhelper自体は閉性を受けていない。現時点で外部の呼出しなし |
| `CloseTyping.close_value_aux` | `cap.env` | helperは `CaptureOk` だけを持つ。閉性を足す場合は全再帰と `close_value_typed/close_values_typed/close_each_typed` から伝播が必要。実状態では `StateTyE.rangesClosed` の閉包・捕捉の射影が候補 |
| `CoverageRefinement.CaptureOk.variable_coverage` | `cap.env` | helperは任意の `CaptureOk`。`TypedCoverage.typed_variable_coverage`・`PatternBindingExamples.month_variable_coverage` まで追跡。helperへ閉性を明示する候補 |
| `MatchPaths.ClosureTy.ret_const` | `cap.env` | `ClosureTy.open_zero` の元の捕捉。`guard_true`・`LazyPreservation`・`HandlerPreservation` の状態閉性が候補 |
| `SubstTypingObstruction` の4例 | 固定した `σ` | `RawValueSubstCollision.σ` の具体的な像と構造 |

上表の直接の呼出しを起点に、追加の閉性を公開補題へ通す前に供給を追う。候補と型検査済みの供給を区別する。

## 表層・旧埋め込みを含む間接経路

| 対象 | 実在する入口・確認すること |
|---|---|
| `Surface/Property1`・`Rules` | 脱糖の証明は `Builtins.ValueAssumptions` を受け、一般の値代入の直接呼出しはない。`ArgVal/ValsTys` は構文の値。型の `Ty.subst` と取り違えない |
| `Surface/OpenSurface` | 開いた辞書と構文の型引数の代入。今回の公開値代入の直接呼出しはない。全具体化は既存の `RangeInstantiation` を通る |
| `Surface/PredicateSimulation` | `PredicateSimulationAt.at_inputs_equal` が `close_value_typed` と `AtCallAdmissible.closed_input` を読む。`forward_check_at/backward_check_at` の `typed : StateTyE` は実在する。捕捉の射影が供給候補。構文関係の `Value/Code/Clauses.subst` は別の補題 |
| `LegacyEmbedding/LegacyMethodEmbedding` | 型・行の代入と旧導出の埋め込み。公開値代入の直接呼出しはない。捕捉の間接経路が変わる場合は `LegacyStateInput` と `LegacyRangeClosure` の `legacy_value_ranges/legacy_capture_ranges/legacy_state_ranges` を使い、入力を増やさない |
| `CloseApplication/ClosureViewTyping/FunctionViewGeneral` と状態の葉 | `close_value_typed/close_values_typed` の間接読者。helperには捕捉閉性を明示し、状態から呼ぶ位置まで追跡する。旧埋め込みは空捕捉の構造から供給 |

## 束縛と低い依存

`RangeCommute` は `Surface.OpenRangeRename → RangeSourceProperties → … → SubstTyping` の上層依存を持つ。範囲写像と値移動の構文補題を同じ完全名で下層へ分け、その後で `RangeCommute` と `RangeScopedCode` を使う。`upSubst_rangesScoped` と `Val.shiftEAt_rangesScoped_iff` は `RangeScopeValueSubst` に実在する。捕捉の欠けた位置は `Capture.RangesClosed.env_scope` が unit も含めて量化している。

## 実装中に確認した供給と目録の補足

直接の型付き代入は9ファイル13箇所だった。初めの表で省いた `HandlerPreservation.resume_closed` は、開始時の広い参照行には含まれていたが、名前付き引数を挟む `.subst` の呼出しの分類で漏れた。公開入口を変更した後の対象buildで検出し、同じ段で補った。`q.RangesClosed` をhelperへ通し、`StateTyE.resume_const` の既存の `hranges.1` から供給する。初めから直接の表が全件を含んでいたとは扱わない。

最終候補の供給は次のとおりである。

| 経路 | 型検査した供給 |
|---|---|
| 恒等像・`builderValueSubst`・固定したσの4例 | 変数とunitの構造。新しい入力なし |
| `open_one` | 引数 `v.RangesScoped 0` をhelperへ明示。残りの像は変数。開始版でも一般の読者はない |
| `CloseTyping` の3相互判断と3公開入口 | `cap.RangesClosed` → `Capture.RangesClosed.env_scope`。全再帰へ同じ捕捉の閉性を通す |
| `CloseApplication/ClosureViewTyping/ReplyState/ExternalStateLeaves/BuilderStateLeaves` | 閉包から捕捉を射影。呼出し元の `StateTyE.rangesClosed` を明示して供給 |
| `MatchPaths.ret_const`・`HandlerPreservation.resume_closed` | 閉包を分解した後の捕捉から、全環境像の閉性を得る。状態の読者では既存の範囲不変条件を渡す |
| `SuperClosure` | `Capture.empty.extendMany vs`。`Capture.rangesClosed_empty_scope.extendMany_scope hranges.2` を使用 |
| `MainProgress/MatchStateLeaves` の照合状態 | `State.RangesClosed` の `matchRun` の捕捉の成分 `hstateRanges.2.1` |
| `AtStateLeaves/ScopePublicTyping` | `hstateRanges.1.capture`。抽象のqを対として射影せず、`Closure.RangesClosed.capture` を使う |
| `Surface.PredicateSimulationAt.at_inputs_equal` | `cap'.RangesClosed` をhelperへ明示。Forward/Backwardの `typed : StateTyE … (.run …)` から `hstateRanges.1.capture` を供給 |
| `CaptureOk.variable_coverage/typed_variable_coverage` | 捕捉閉性をhelperへ明示。既存の具体例は単一の整数値を持つ捕捉で構造的に供給 |
| 旧埋め込み | `LegacyEmbedding/LegacyMethodEmbedding/LegacyStateTyping` は変更なし。旧入力・`embedStateTyE` の言明・証明も開始版と同一であり、新しい入力を要する経路は生じなかった |

型付けの17公開入口と10相互判断に、全位置を量化する範囲閉性を別前提として通した。`SubstOk` と `Builtins.SubstitutionAssumptions` は変更していない。空の節や空の範囲であることから、任意の未閉な像を受ける旧の無条件の一般補題は復活させていない。既存の空構文の読者は、構造的に閉じた像で同じ結論を使う。

変更した全62署名の旧・新は [言明一覧](s03-statements.md) に、開始版との機械的な比較は [監査器](audit-s03-structure.py) に置く。表層の性質1・規則・開いた判断、旧埋め込みの入力、型付け規則の意味、主な言明と信頼条件は変えていない。
