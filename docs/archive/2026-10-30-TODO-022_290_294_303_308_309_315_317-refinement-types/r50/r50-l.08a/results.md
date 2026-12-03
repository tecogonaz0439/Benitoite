# R50-L.08a 予算付き解析の返却値

基準 B_WORK は `13e4be4ae6213dfbbb8c1bd5cb4f85d577836d40`、ブランチは `m014/r50-l.08a` である。

## 実装

- [Interval/Sound.lean](../../../../../formal/Benitoite/Interval/Sound.lean) は、正常値と同じ形の `BaseValueApprox` を `BaseApprox.returned` に追加した。return のオペランドの正常値を返却値へ加え、子が先に返却した値も保つ。順次では先行式に正常値がある間だけ後続の返却値を加える。分岐では条件自身と、枝入口が得られた枝の返却値を合流する。既存の `baseThen`・`baseJoin`・`baseMerge` がこの合成を担う。
- [Interval/BudgetAnalyze.lean](../../../../../formal/Benitoite/Interval/BudgetAnalyze.lean) は、同じ走査の `returnE` と `not` で返却値を保持する。独立入力の成功値は既存の保存列に入り、別本体は自身の `analyzeBody` で値を得る。未対応の親では既存の正常 Top と未対応の印を使い、独立入力の返却値はその入力に保つ。
- [01-12](../../../../design/01-spec/01-12-core-calculus.md#区間解析の土台の解析と健全性) の土台と予算付き解析の節、および [07-04](../../../../design/07-quality/07-04-formal-semantics.md) に返却値の保持、停止時の読出し、証明の範囲を写した。

本体の事前停止に対する既存の `analyzeBody_property` は、停止時の `BaseApprox` を `baseUnknown` とした上で任意の述語を量化する。停止時に `approx.returned` を直接全値域に設定する実装では、この補題の二つの事前停止分岐で型が一致しなかった。返却値の報告の入口を `Report.returned` とした。成功した走査では `approx.returned` を読み、停止した報告では `coverage` に記録した停止理由とともに各型の全値域を得る。既存の補題は同じ言明で使える。

## 追加した例と test-audit

1. 保つ契約は、全整数幅の return と正常 Bottom の区別、到達可能な経路だけの合成、返却値の所有、理由付き停止である。値域の両端を含む六幅と Integer64 を一つの表にした。
2. オペランドの正常値や既存の return を落とす、到達不能の後続・短絡・guard を混ぜる、親へ独立入力や別本体の値を持ち込む、停止を空の返却と扱うと、固定した区間・キー・停止理由との照合が失敗する。
3. 既存の予算付き解析例は正常値、候補、番号、停止、独立入力の保存を調べる。六幅の返却値とその所有の照合は、同じ公開の解析入口に追加した。07-04 の従来の返却所属は全値を含む近似に対する保証であり、一点区間の消失を検出できない。
4. `analyzeExpr` と `analyzeBody` の実出力を読む。試験専用の公開入口や差し込み口は設けていない。期待する区間の端点、キー、停止理由は入力から手で定めた。

## 検査

表の `locked` は依頼で指定した `LAKE_LOCK_DIR=<locks> <locked-lake> codex-r50` の包みを表す。一ファイルの検査は `-M 12288` を明示し、既定ビルドでは `lakefile.toml` の同じ指定を使った。

| 完了条件 | 実行したコマンド | 結果 |
|---|---|---|
| 全幅の一点、正常 Bottom、順次と分岐、返却値の所有、停止 | `cd formal` の後 `locked env lean -M 12288 Benitoite/Interval/BudgetAnalyze.lean` | 終了 0。五つの `#guard` が通った。六幅と Integer64 の計7行で、該当幅に一点、他の幅と正常成分に Bottom を確認した。深さ停止と本体の事前停止の両方で、理由と全値域を確認した。 `[lake-locked] wait=492s run=2s rc=0` |
| 旧の return 処理での失敗 | `locked env lean -M 12288 <tmp>/ReturnWithoutPromotion.lean` | 終了 1。上と同じファイルの一時コピーで、`expr` の `returnE` の子の処理だけを旧版の `.abrupt` に戻した。行 483・503・516・530 の四つの `#guard` が `error: Expression` と ``did not evaluate to `true` `` を出した。停止の検査は通った。 `[lake-locked] wait=0s run=1s rc=1` |
| 従来の正常値・失敗・到達と、番号・候補・保存順・予算 | 既定の `locked build` の区間解析モジュール | `Built Benitoite.Interval.BudgetBody (325ms)`、`Built Benitoite.Interval.BudgetAnalysisExamples (961ms)`、`Built Benitoite.Interval.BudgetIndependentExamples (592ms)`、`Built Benitoite.Interval.BudgetChildrenExamples (724ms)`、`Built Benitoite.Interval.BudgetWholeExamples (547ms)`、`Built Benitoite.Interval.Examples (2.8s)` |
| 既定ビルドと `sorry` | `cd formal` の後 `locked build`（増分から再開） | 終了 0。 `Build completed successfully (2749 jobs).`、`[lake-locked] wait=0s run=645s rc=0`。 `sorry` の警告 0 件。 |
| A-L の公理依存 | `locked env lean -M 12288 <tmp>/Axioms.lean`、`locked env lean -M 12288 --root=<tmp> <tmp>/Benitoite/Interval/BudgetAnalyze.lean` | 各終了 0。 `[lake-locked] wait=0s run=1s rc=0`（2本）。54宣言の依存は `propext`・`Classical.choice`・`Quot.sound` の範囲。 `sorryAx` 0 件。出力は下記。 |
| Rust 追加行 | 下記の連鎖 | 差分なし。該当行 0、`git diff` 終了 0、`grep` 終了 1 |
| 差分・文書 | `git diff --check` と `python3 -I -` で本書の相対リンク先を照合 | 終了 0。相対リンク先 5 件を確認した |

```sh
git diff 13e4be4ae6213dfbbb8c1bd5cb4f85d577836d40 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

途中の `locked build Benitoite.Interval.BudgetAnalyze` では、`BaseApprox` の位置指定のコンストラクタに返却欄が不足し、`rangeKind` の射影が従来の簡約で展開されなかった。返却欄を明示し、共通の幅の読出しを略記にすると、`Build completed successfully (90 jobs).` と `[lake-locked] wait=0s run=44s rc=0` を得た。

修正前の `locked build` では `BudgetBody.lean:59:4` と `BudgetBody.lean:61:6` に `Type mismatch` が出た。既存の事前停止の補題との不一致であり、前述の読出しに直した。失敗確定後も標準ライブラリの依存を構築していたため、約15分半で実行セッションに割り込みを送って終了 130 を得た。別プロセスからの `ps` と SIGINT は sandbox の既知の失敗（`Operation not permitted`）だった。中断後、残ったロックは所有者がそのビルドであることと、PID が存在しないことを確かめてから解放した。

修正後の一回目の `locked build` は、20分の上限で中断して終了 130 となった。最後に完了を表示したジョブは `✔ [2489/2749] Built Benitoite.Release.Refinement.Surface.CheckOperationRangeExamples (105s)` であり、中断までにエラーと `sorry` の警告はなかった。残留ロックを同じ手順で解放し、同一ソースと増分成果物で既定ビルドを再開した。

成功した既定ビルドのログは 400,241 バイト、SHA-256 は `251b1210470e5b1b5734cfe5ff38b0dd27fc0fd4b51a4a83a9fcb6e986dfa7e6` である。

### A-L の出力

公開の宣言51件は `import Benitoite` の後に完全名を `#print axioms` へ渡した。試験用の非公開の定義3件は、最初の試行では生成名の数値部分を直接書いたため Lean が解析できなかった。`BudgetAnalyze.lean` を同じモジュール名で一時ディレクトリへ写し、名前空間の末尾に `#print axioms intervalBounds`・`#print axioms returnExampleEnv`・`#print axioms returnExampleKey` を加えて検査した。

```text
'Benitoite.Interval.BaseValueApprox' does not depend on any axioms
'Benitoite.Interval.BaseValueApprox.empty' does not depend on any axioms
'Benitoite.Interval.BaseValueApprox.unknown' depends on axioms: [propext]
'Benitoite.Interval.BaseValueApprox.rangeKind' depends on axioms: [propext]
'Benitoite.Interval.BaseValueApprox.join' depends on axioms: [propext]
'Benitoite.Interval.BaseApprox' does not depend on any axioms
'Benitoite.Interval.BaseApprox.normalValue' does not depend on any axioms
'Benitoite.Interval.BaseApprox.rangeKind' depends on axioms: [propext]
'Benitoite.Interval.BaseApprox.abrupt' does not depend on any axioms
'Benitoite.Interval.BaseApprox.returnFrom' depends on axioms: [propext]
'Benitoite.Interval.BaseApprox.returnFrom_projection' depends on axioms: [propext]
'Benitoite.Interval.baseEmpty' does not depend on any axioms
'Benitoite.Interval.baseUnknown' depends on axioms: [propext]
'Benitoite.Interval.baseThen' depends on axioms: [propext]
'Benitoite.Interval.baseJoin' depends on axioms: [propext]
'Benitoite.Interval.baseMerge' depends on axioms: [propext]
'Benitoite.Interval.analyzeBaseExpr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.analyzeBaseBlock' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.analyzeBase_normal_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.analyzeBase_warning_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.analyzeBase_warning_located' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.expr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.block' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.shortCircuit' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.armListKind' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.arguments' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.resultArmList' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.IndependentInput.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.independent' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.report' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.Report.returned' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.report_ok_returned' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.report_stopped_returned' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.report_stopped' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.report_warnings' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.report_after' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.analyzeExpr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeBody' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analysis_walk_all' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analysis_located_all' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analysis_inputWalk_all' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analysis_savesInputs_all' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyze_normal_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyze_warning_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeBody_property' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeBody_normal' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeBody_warning_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeBody_independent_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Interval.BudgetAnalysis.CallExclusion.analysis_within_all' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Interval.ReportFlow.returned' depends on axioms: [propext]
'Benitoite.Release.Refinement.IntervalFailure.report_failure' depends on axioms: [propext]
'_private.Benitoite.Interval.BudgetAnalyze.0.Benitoite.Interval.BudgetAnalysis.intervalBounds' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalyze.0.Benitoite.Interval.BudgetAnalysis.returnExampleEnv' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalyze.0.Benitoite.Interval.BudgetAnalysis.returnExampleKey' does not depend on any axioms
```

## 申し送り

- O090・O091 のうち、L.08a は同じ走査による返却値の保持、親・独立入力・別本体への帰属、全幅の局所例を受け持つ。L.08b では `Report.returned` と、保存された独立入力の成功値の `BaseApprox.returned` を読み、対応する同一入力・環境・予算の評価関係から所属を導く。停止した独立入力には `Except.error` に理由がある。
- C11・C12 の交換への接続と値の比較は L.08 と R50.13 以降の範囲である。先行する群 C の区間交換の版差と P1 の引き渡しは [群 C の受け入れ](../results.md#群-c-完成表と実入口照会応答再検査の一巡束) に記録されている。本単位では Rust・Lean の受理を比較する入力を実行していない。
- 作業末の work、sandbox の外の試験、別機の実行、全比較、独立レビューは未実施。取りまとめが担当する。最大常駐量は未取得（計画上の非採取）。

## 作業末の work（取りまとめ）

基準は `13e4be4ae6213dfbbb8c1bd5cb4f85d577836d40`（群 C の受け入れ）。先に同じ指定の `--dry-run` で選択を確かめた。

| 項目 | 内容 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 13e4be4ae6213dfbbb8c1bd5cb4f85d577836d40` |
| 選んだ単位 | spec_tally、spec_examples（01-12 の変更による）、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 29 秒、`selected checks passed`。`spec_examples` は `7 passed; 0 failed` |
| 記録 | 生のログ 6,115 バイト、SHA-256 `8d3177786a0f46da13d1b11e707ce46bc181216b44cdeb74adfe691a8025ef19` |
