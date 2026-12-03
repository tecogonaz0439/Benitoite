# R50-L.08b 返却値の所属と実報告

基準 B_WORK は `66e2a821d37a1ed9f9b3a4682b780c0b7c6d489f`、ブランチは `m014/r50-l.08b` である。変更したファイルは本記録のみである。O090・O091・O169 のうち、実報告からの新しい返却所属は、未対応の場合に反例があるため未完了である。

## 返却所属の反例

標準束縛表にない整数を返す呼び出しを `match` で照合し、一つのワイルドカードの腕で `return 7` を実行する本体を使った。具体側では、呼び出しが整数 1 を正常に返す `EvalPartial.unknownNormal` の導出を選び、`EvalPartial.matchInteger` で腕を実行する。抽象環境と具体環境は `Models` を満たす。解析には同じ本体と定義キー、空の初期消費、本体・全体とも操作数と保持数の上限 128、深さ 16 を渡した。この例は、依頼で指定された `EvalPartial` と実報告の関係を対象とする。

[BudgetAnalyze.lean](../../../../../formal/Benitoite/Interval/BudgetAnalyze.lean) の `expr` は、照合値を Range 由来の Result としても単一幅の整数としても認定できないと `skipArms` で腕の番号を取得し、`baseThen tested` に `unsupported` の結果を渡す。その結果の `baseUnknown.returned` は空である。報告は `.unsupported` になり、`Report.returned` はその返却域を読む。この入力では、評価した整数 7 が Integer64 の返却域に属さない。照合値を整数リテラル 1 に替え、同じ腕・予算・定義キーを使った対照では、報告は `.complete` となり、返却域は `[7, 7]` である。[01-12「区間解析の予算付きの式とフロー」](../../../../design/01-spec/01-12-core-calculus.md#区間解析の予算付きの式とフロー)

| 照合値 | `EvalPartial` | `analyzeBody` の `coverage` | Integer64 の `Report.returned` |
|---|---|---|---|
| 未認定の呼び出し | `returned 7` の導出あり | `.unsupported` | Bottom。7 の非所属を証明 |
| 整数リテラル 1 | 解析の対照 | `.complete` | `[7, 7]` |

[ReportFlow.lean](../../../../../formal/Benitoite/Interval/ReportFlow.lean) の `view` と `returned` は、任意の報告に対して従来の保守的な所属を与える。[IntervalReport.lean](../../../../../formal/Benitoite/Release/Refinement/IntervalReport.lean) の `connect` と `returned_mark` はその所属を使う。新しい所属を `Report.returned` について同じ仮定で一般化すると上の反例に当たる。腕の解析規則を変えるか、未対応の実報告を比較でどう扱うかを決める必要があるため、実装を停止した。

## 検査

`locked` は、`<repo>/formal` で依頼指定の `LAKE_LOCK_DIR=<locks> <locked-lake> codex-r50` を実行する略記である。単ファイル検査は `-M 12288` を明示した。既定ビルドでは `lakefile.toml` の同じ指定を使った。

| 完了条件 | 実行したコマンド | 結果 |
|---|---|---|
| 実報告と同じ評価からの返却所属 | `locked env lean -M 12288 <tmp>/ReturnedMatchKernel.lean` | 終了 0。報告の未対応、返却域の Bottom、7 の非所属と対照の `[7, 7]` がカーネルの検査を通った。 `[lake-locked] wait=0s run=1s rc=0` |
| 実報告の観測 | `locked env lean -M 12288 <tmp>/ReturnedMatchProbe.lean` | 終了 0。 `(Benitoite.Interval.BudgetAnalysis.Coverage.unsupported, none)` と `(Benitoite.Interval.BudgetAnalysis.Coverage.complete, some (7, 7))`。 `[lake-locked] wait=0s run=3s rc=0` |
| 旧の正常・失敗・到達、停止・予算の射影 | `git diff 66e2a821d37a1ed9f9b3a4682b780c0b7c6d489f -- formal`、既定ビルド | Lean ソースの差分 0。既存の報告・証明・例を含むビルドが通った |
| 独立入力・別本体の返却所属と型付き mark への接続 | 基準との差分を確認 | 未実施。上の反例は親の報告について成立する |
| 既定ビルドと `sorry` | `locked build` | 終了 0。 `Build completed successfully (2749 jobs).`、`[lake-locked] wait=0s run=0s rc=0`。 `sorry` の警告 0 件 |
| A-L | `locked env lean -M 12288 <tmp>/Axioms.lean` と上のカーネル検査 | 既存 11 宣言および反例・対照を検査。依存は `propext`・`Classical.choice`・`Quot.sound` の範囲。 `sorryAx` 0 件。既存宣言の検査は `[lake-locked] wait=0s run=5s rc=0` |
| Rust の追加行 | 下記の連鎖 | 該当行 0。 `git diff` 終了 0、`grep` 終了 1 |
| 差分と記録 | `git diff --check`、相対リンクの照合、`locked env lean -M 12288 <tmp>/ReturnedMatchFromResults.lean` | 終了 0。相対リンク 4 件と記録から抜いた反例を確認。 `[lake-locked] wait=0s run=1s rc=0` |

```sh
git diff 66e2a821d37a1ed9f9b3a4682b780c0b7c6d489f -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

初回の単ファイル検査は終了 130 で中断した。所有プロセスの消滅を確認して、自分の残留ロックを退避した。続く `locked env lean -M 12288 <tmp>/ReturnedMatch.lean` は、報告の等式に通常の `decide` を用いた。実行中の中断入力は承認設定で拒否され、再取得したログは `[lake-locked] wait=0s run=1936s rc=137` だった。20 分以内に中断できなかった。終了時点でロックの解放を確認した。別プロセスを `ps` で確認できなかったのは sandbox の既知の失敗（`Operation not permitted`）である。再試行では先に報告の値の計算と評価導出の検査を分け、次に `decide +kernel` で等式を検査した。

既定ビルドのログは 387,890 バイト、SHA-256 は `6f8c68fdc8240a4f1c5810d15a73c288466b9428bfb5fd6cc44ee25c38e710e6` である。最大常駐量は未取得（計画上の非採取）。

### A-L の出力

```text
'_private._stdin.0.counterexample' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.recognizedControl' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.ReportFlow.view' depends on axioms: [propext]
'Benitoite.Interval.ReportFlow.returned' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.Report.returned' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.report_stopped_returned' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.report_after' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.analyzeBody_normal' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeBody_warning_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeBody_warning_syntactic_reach' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeBody_independent_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.IntervalReport.connect' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.IntervalReport.returned_mark' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### 反例と対照の再現

以下を `<tmp>/ReturnedMatchKernel.lean` に保存し、上の表の単ファイル検査を実行する。製品の試験は加えていない。

```lean
import Benitoite.Interval.BudgetAnalyze

open Benitoite.Interval Benitoite.Interval.BudgetAnalysis Benitoite.Release Benitoite.Surface

private def abstract := AbstractEnv.ofLocals []
private def concrete : ConcreteEnv := ⟨[], [], fun _ => none⟩
private def key := bodyRootKey "Example.matchReturn"
private def one : Integer64Value := ⟨1, by decide⟩
private def seven : Integer64Value := ⟨7, by decide⟩
private def scrutinee : Expr := .call (.funName "Example.scrutinee" [] []) [] [] .nil
private def operand : Expr := .literal (.integer ⟨7, by decide⟩)
private def arm : Block := .last (.returnE (.base .integer) operand)
private def arms : Arms := .cons [⟨.wild, []⟩] none arm .nil
private def source (tested : Expr) : Expr := .matchE (.base .integer) tested arms
private def seed : BodySeed := startBody .function [] abstract (.last (source scrutinee))
private def limits : Budget.Limits := ⟨⟨128, 128⟩, ⟨128, 128⟩⟩
private def output := analyzeBody limits {} 16 key.definition seed

private theorem evalMatch :
    EvalPartial concrete ⟨source scrutinee, .base .integer, childKey key []⟩
      (.returned (.integer seven)) [] := by
  have pick : IntegerSelection [⟨.wild, []⟩] one [] :=
    ⟨[], ⟨.wild, []⟩, [], [], [], rfl, by simp, rfl, rfl, rfl, rfl⟩
  exact .matchInteger _ _ _ _ _ one _ [] _
    (.unknownNormal _ _ (.integer one) (Or.inr (Or.inr rfl)) rfl)
    (.body _ _ _ _ _ _ _ [] _ [] pick
      (.last _ _ _ _ _ _ (.returnE _ _ _ _ (.base .integer) _ _ (.integer _ _ ⟨7, by decide⟩))))

private theorem counterexample :
    Models (forget seed.initial) concrete ∧
    EvalPartial concrete ⟨bodyRoot seed.body, .base .integer, key⟩
      (.returned (.integer seven)) [] ∧
    output.coverage = .unsupported ∧ output.returned.rangeKind .integer64 = .bottom ∧
    ¬ Mem seven.toInt (output.returned.rangeKind .integer64) := by
  have classified : output.coverage = .unsupported := by decide +kernel
  have empty : output.returned.rangeKind .integer64 = .bottom := by decide +kernel
  exact ⟨⟨.nil, rfl, rfl⟩, .block _ _ _ _ _ _ (.last _ _ _ _ _ _ evalMatch),
    classified, empty, by rw [empty]; exact id⟩

private theorem recognizedControl :
    let report := analyzeBody limits {} 16 key.definition
      (startBody .function [] abstract (.last (source (.literal (.integer ⟨1, by decide⟩)))))
    report.coverage = .complete ∧
      report.returned.rangeKind .integer64 = normalize 7 7 := by
  dsimp only
  exact ⟨by decide +kernel, by decide +kernel⟩

#print axioms counterexample
#print axioms recognizedControl
```

## 申し送り

腕を解析する案では、型の認定、腕を読むための予算、候補と到達の扱いが変わり得る。先に 01-12 の規則と既存の会計との対応を確認する必要がある。未対応を明示して比較結果に残す案では、返却域が確定しない場合と、L.08a の対照のように未対応の印があっても返却値を取得した場合をどう識別するかを決める必要がある。`.unsupported` を一律に精密な所属の前提から外すと、後者の保証も失われる。

| 残る工程 | 見込み |
|---|---|
| 取りまとめと設計者による未対応時の返却域の扱いの決定 | 不明 |
| 対象を確定した後の証明、局所検査、既定ビルド・A-L | 不明。正常射影・返却所属・報告の接続の単位を再見積もりする |
| 群 D の独立レビュー・処置・受け入れ | 不明 |

作業末の work、sandbox の外の試験、別機の実行、全比較、独立レビューは未実施である。取りまとめが担当する。表層の推論・検査のソースには差分がなく、証明書走査の生成物の検査は未実施である。Rust の判定との比較と P1 の判定は未実施である。

## 再開後の実装

取りまとめの判断と [RV-R50-L.08a](../../reviews/RV-R50-L.08a.md) を受け、未対応と停止を報告に残したまま返却域を全値域にした。構文から return がないことを調べる精密化は採用していない。これにより、返却域の確定のための別の走査や計上が要らない。

| 変更先 | 内容 |
|---|---|
| [Sound](../../../../../formal/Benitoite/Interval/Sound.lean)・[ApproxAdapter](../../../../../formal/Benitoite/Interval/ApproxAdapter.lean) | 正常値と同じ値の種類に対する返却域の所属、合流、型に応じた共有近似への射影 |
| [BudgetAnalyze](../../../../../formal/Benitoite/Interval/BudgetAnalyze.lean)・[BudgetChildren](../../../../../formal/Benitoite/Interval/BudgetChildren.lean) | `Report.returned` は完走して未対応がない場合に解析済みの値を読み、未対応と停止では全値域を読む。未認定の腕は引き続き番号だけを取得する。腕を省略した箇所の返却成分だけを全値域にし、同じ本体の合成に渡す。未知の子の走査は、呼出し側が付ける未対応の印を報告で使う |
| [BudgetReturned](../../../../../formal/Benitoite/Interval/BudgetReturned.lean)・[BudgetAnalysisExamples](../../../../../formal/Benitoite/Interval/BudgetAnalysisExamples.lean) | 同じ `Models`、入力・キー・予算の `EvalPartial` に対して、返却成分の所属を証明。正常値の所属から後続・枝・腕への入口を求める。未対応と停止は報告の値域全体に含める |
| [BudgetIndependent](../../../../../formal/Benitoite/Interval/BudgetIndependent.lean)・[BudgetIndependentSound](../../../../../formal/Benitoite/Interval/BudgetIndependentSound.lean)・[BudgetIndependentExamples](../../../../../formal/Benitoite/Interval/BudgetIndependentExamples.lean) | 保存された入力自身の成功・停止・未対応の読出しと、記録された環境・キー・入力の評価に対する所属 |
| [BudgetWhole](../../../../../formal/Benitoite/Interval/BudgetWhole.lean) | 親とも別本体とも同じ本体入口を使う `runBody` の返却所属。別本体では自身の定義名と環境を使う |
| [ReportFlow](../../../../../formal/Benitoite/Interval/ReportFlow.lean)・[IntervalReport](../../../../../formal/Benitoite/Release/Refinement/IntervalReport.lean) | 旧の保守的な view と並べて、同じ報告の返却値を読む共有近似を追加。型付きの開始から同じ本体を実行して得た escape を、mark の一歩と型付きの通常状態に接続 |
| [01-12](../../../../design/01-spec/01-12-core-calculus.md)・[07-04](../../../../design/07-quality/07-04-formal-semantics.md) | 報告の読出し、土台の保証、同じ本体の親と独立入力の合併、別本体の所有、証明の範囲を記載 |

`Benitoite.Interval.ReportFlow.withReturned_projection` は、旧 view との正常値と失敗成分の等号を示す。未認定の腕の変更は `unsupported` の成功値の返却欄への更新であり、同じ位置で同じ `skipArms` と `unsupported` を呼ぶ。Context の次キー、識別列、警告・独立入力の保存列、停止理由、予算、`after` はそれらの実行結果を引き継ぐ。実行・評価の規則、中心二命題、実入口の四定理、交換の形に差分はない。`report_ok_returned` の補助等式は、新しい読出しの条件式に合わせた。

### 返却値が属する範囲

- `Benitoite.Interval.BudgetAnalysis.analyzeExpr_returned` と `analyzeBody_returned` は、具体環境と抽象環境の `Models` と同じ入力の `EvalPartial` から返却所属を得る。本体入口では、`forget seed.initial` を満たす具体環境と `bodyRootKey definition` を使う。上限、初期消費、深さは任意である。
- `Benitoite.Interval.BudgetAnalysis.IndependentResult.Sound.returned` は、同じ保存要素自身の `initial = some env`、`Models env concrete`、`entry.input.Evaluates concrete entry.key` を要求する。忘却前に停止した保存要素でも読出しは全値域であり、停止理由は `result` に残る。
- `Benitoite.Interval.BudgetWhole.runBody_returned` は、同じ `seed` と `definition` の評価から、その本体の出力への所属を得る。親と独立入力の返却域を合わせるときは同じ本体の保存列を用いる。
- `Benitoite.Release.Refinement.IntervalReport.returned_body_mark` は、同じ `seed.body` を使う `EvalPartial` と脱糖したコードの `Runs`、環境と捕捉の対応、型付きの開始を要求する。既存の `LegacyProgramGuarantees` とプログラム・組込みの仮定を用い、同じ有限実行で到達した escape から mark を外す一歩、型付きの通常状態と返却域への所属を導く。

### Rust の観測

作業木の外の Benitoite ソースを `pipeline::check_text` で確認し、`typecheck_with_interval_observations` で本体ごと一件の報告を読んだ。ヘルパーは基準版と Rust ソースの差分がない既存のライブラリへ `rustc --edition=2024 -L dependency=<cargo-target>/debug/deps --extern benitoite=<cargo-target>/debug/libbenitoite.rlib` で結合した。3 本体とも型検査の誤りは 0 件だった。実 VM は同じ入力を `<cargo-target>/debug/benitoite run <tmp>/match-return.bnt` で実行し、終了 0、標準出力は 5、7、7 の三行だった。

| 照合 | Rust の観測行 | Lean の返却域 | 実 VM の返却値 |
|---|---|---|---|
| 未認定の呼び出し | `probeUnknown "Prepared" true "bottom"` | Integer64 の全値域 | 7 |
| リテラル 1 | `probeLiteral "Prepared" false {"closed":["7","7"]}` | `[7, 7]` | 7 |
| Boolean | `probeBoolean "Prepared" true {"closed":["3","3"]}` | Integer64 の全値域 | 5 |

レビューのワイルドカード一腕に続けて `return 3` を置く形を Rust にそのまま渡すと `E0439`（後続が未到達）になる。実 VM の照合には、真の腕で 5 を返し、偽の腕は Unit を正常に返して後続の `return 3` に到達できる形を用いた。Lean の固定例はレビューのワイルドカード一腕の形を含む。Boolean の未認定の照合からの返却を `EvalPartial` は表さないため、この観測を所属定理の適用とは区別する。Rust の二つの未対応報告の返却域の差は、L.08・R50.13 の比較へ渡す。

### 固定例の作成時の関門

| 固定例 | 観察する契約 | 捕まえる退行 | 基準との差 | 差し込み口 |
|---|---|---|---|---|
| `BudgetAnalyze` の順次の二例 | 正常継続がある先行式の return を後続の結果へ合流 | `baseThen` が左の返却域を捨てる | L.08a の例には正常値と return を共に持つ左辺がなかった | 解析の入口を使う |
| `BudgetAnalyze` の全幅・Boolean・Unit・停止 | 両端と各成分、停止理由付きの全値域 | Integer64 の端点や非整数の成分を失う、停止を空の返却域と扱う | 既存は Integer64 の内部の一点、停止は Integer32 の一幅に限った | 解析の入口を使う |
| `BudgetAnalyze` と `BudgetAnalysisExamples` の未認定照合 | 腕を番号だけ読んだ報告で到達した 5・7 を覆い、認定済みの対照では一点を保つ | 未対応を Bottom や後続の一点にする、常に全値域を返す | 基準の具体反例を上に記録した。Boolean の腕は `EvalPartial` の返却導出に入らない | 解析・評価導出・実 VM を使う |
| `BudgetIndependentExamples` | 保存された未対応と完全な子が自身の値域を読み、親に未対応の印を伝えない | 親の印を子へ流用する、子の未対応を無視する、子の印を親に残す | 既存の保存例は候補と予算、L.08a は完走した独立入力の一点だけを確かめた | 既存の独立入力の入口を使う |
| `IntervalReport` の mark | 同じコードの有限実行で得た escape を、同じ本体の返却域から通常値へ結ぶ | 任意の報告に値を所属させる旧 view を新しい所属の根拠にする | 旧の例は既に得た escape と全値域を用いた | 既存の核の遷移規則と公開の定理を使う |

### 順次の退行の対照

`baseThen` の正常継続時の `returned := left.returned.join right.returned` を `returned := right.returned` に置き換えた `Sound.lean` の一時の写しを使った。既存の依存は読み取り専用のリンクでそろえ、変えたモジュールだけを別の olean にした。`locked env lean -M 12288 --root=<overlay> -o <overlay>/Benitoite/Interval/Sound.olean <overlay>/Benitoite/Interval/Sound.lean` は終了 0、`[lake-locked] wait=327s run=33s rc=0` だった。

続いて `locked env env LEAN_PATH=<overlay>:<repo>/formal/.lake/build/lib/lean lean -M 12288 Benitoite/Interval/BudgetAnalyze.lean` を実行した。終了 1 で、追加した次の二例が失敗した。他の `#guard` の失敗は 0 件だった。

```text
Benitoite/Interval/BudgetAnalyze.lean:531:0: error: Expression
did not evaluate to `true`
Benitoite/Interval/BudgetAnalyze.lean:540:0: error: Expression
did not evaluate to `true`
[lake-locked] wait=0s run=1s rc=1
```

通常の依存で同じ `BudgetAnalyze.lean` を検査すると終了 0 になった。初回の対照は一時のディレクトリに既存の依存が見つからず、`BudgetChildren.olean` がないというエラーで終了 1 だった。依存をそろえた再実行の二件を退行の証拠に用いた。

### 再開後の局所検査

各行は `locked env lean -M 12288 <対象>` の実行である。ここでの `locked` は前節と同じ包みを指す。再開後の長い実行は、ロック取得後 20 分の上限を置いた一時の実行器で監視した。

| 対象 | 確認した内容 | 包みの出力 |
|---|---|---|
| `Benitoite/Interval/BudgetAnalyze.lean` | 全幅、Boolean・Unit、順次の二例、Boolean 照合、所有、停止の全成分を含む 9 個の `#guard` | `[lake-locked] wait=0s run=1s rc=0` |
| `Benitoite/Interval/BudgetReturned.lean` | 式と本体の同じ評価・予算に対する返却所属 | `[lake-locked] wait=25s run=5s rc=0` |
| `Benitoite/Interval/BudgetAnalysisExamples.lean` | 同じ本体の `EvalPartial` の返却値 7 と未対応の全値域、対照の `[7, 7]` と 11 の非所属 | `[lake-locked] wait=0s run=1s rc=0` |
| `Benitoite/Interval/BudgetIndependentSound.lean` | 記録された環境・入力・開始キーごとの返却所属、既存の正常・警告原因・保存列 | `[lake-locked] wait=0s run=4s rc=0` |
| `Benitoite/Interval/BudgetIndependentExamples.lean` | 未対応の子と完全な子による返却域の違い、親への印の分離を含む 5 個の `#guard` | `[lake-locked] wait=0s run=1s rc=0` |
| `Benitoite/Interval/BudgetWhole.lean` | 別本体の名前・環境で読む返却域の所属 | `[lake-locked] wait=0s run=0s rc=0` |
| `Benitoite/Release/Refinement/IntervalReport.lean` | 旧の接続、実報告の返却域、実際の二つの遷移から mark に達する Unit の固定例 | `[lake-locked] wait=0s run=1s rc=0` |
| `<tmp>/ReturnedBoolean.lean` | 実 VM に与えた真偽の二腕と同じ形の `.unsupported` と全値域、5 の所属 | `[lake-locked] wait=0s run=0s rc=0` |

途中の失敗は、固定域の呼び出しの補助等式、引数を飛ばす `NormalWalk` の供給、予算と保存された返却域の射影、mark の二歩の脱糖等式を明示して解消した。mark の最初の対象ビルドは `[lake-locked] wait=0s run=750s rc=1` で、固定例の中間状態を推論できなかった。中間状態を指定した後も脱糖の等式が必要だったため、脱糖の既存の等式を明示して再確認した。

返却証明と深い計算を一ファイルに置いた単ファイル検査二回は、`[lake-locked] wait=0s run=182s rc=137` と `[lake-locked] wait=0s run=170s rc=137` だった。終了 137 の原因は確認していない。別セッションから現行の実行だけを指定した中断は sandbox の既知の失敗（`Operation not permitted`）だった。具体導出と数値の固定例を `BudgetAnalysisExamples` に置き、数値の照合を `#guard` にして、証明本体と固定例をそれぞれ実行した。

### 後続の比較への引き渡し

L.08・R50.13 では、親と別本体の報告からは `Report.returned`、保存された独立入力からは `IndependentResult.returned` を読む。全幅の比較には各返却域の `rangeKind` を用い、正常域、未対応、停止理由と対応付ける。上の Rust の Bottom と `[3, 3]` を Lean の全値域へ読み替えて一致と数える場合には、未対応の報告を比較でどう扱うかの判断が要る。今回の変更で Rust のその値は変わっていない。

作業末の work、sandbox の外の試験、別機の実行、全比較、独立レビューと受け入れは未実施。今回の差分は表層の推論・検査の生成元を含まず、証明書走査の生成物の検査は未実施である。最大常駐量は計画上の非採取である。

### 既定ビルドと A-L

`locked build` は終了 0、`Build completed successfully (2751 jobs).`、`[lake-locked] wait=0s run=937s rc=0` だった。既定の `-M 12288` を使い、`sorry`・`admit` の警告は 0 件だった。加えた定義と補題は既定 import に含まれる。

`locked env lean -M 12288 <tmp>/AxiomsFinal.lean` で公開 35 宣言を確認した。変更したモジュールの非公開宣言は、同じモジュール名で写したファイルの末尾に `#print axioms` を加え、`locked env lean -M 12288 --root=<tmp>/axioms-private <対応するファイル>` で検査した。内訳は `BudgetAnalyze` 3、`BudgetReturned` 22、`BudgetAnalysisExamples` 14。包みの実行は公開、各モジュールの順に 1 秒、1 秒、5 秒、1 秒、すべて待ち 0 秒、終了 0 だった。74 宣言の依存は `propext`・`Classical.choice`・`Quot.sound` の範囲で、`sorryAx` は 0 件だった。

```text
'Benitoite.Interval.BaseValueApprox.Contains' depends on axioms: [propext]
'Benitoite.Interval.BaseValueApprox.normal_contains' depends on axioms: [propext]
'Benitoite.Interval.BaseValueApprox.unknown_contains' depends on axioms: [propext, Quot.sound]
'Benitoite.Interval.BaseValueApprox.join_contains' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BaseValueApprox.toShared' depends on axioms: [propext]
'Benitoite.Interval.BaseValueApprox.toShared_mem' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.unknownChildren' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.expr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.Report.returned' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.report_ok_returned' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.report_stopped_returned' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.report_after' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.ReturnedCovered' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.expr_returned' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.block_returned' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.report_returned' depends on axioms: [propext, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeExpr_returned' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeBody_returned' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.IndependentResult.returned' depends on axioms: [propext]
'Benitoite.Interval.BudgetAnalysis.IndependentResult.Sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.IndependentResult.Sound.normal' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Interval.BudgetAnalysis.IndependentResult.Sound.cause' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Interval.BudgetAnalysis.IndependentResult.Sound.returned' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Interval.BudgetAnalysis.IndependentInput.run_contract' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeBody_independent_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Interval.BudgetWhole.runBody_returned' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.ReportFlow.view' depends on axioms: [propext]
'Benitoite.Interval.ReportFlow.returned' depends on axioms: [propext]
'Benitoite.Interval.ReportFlow.withReturned' depends on axioms: [propext]
'Benitoite.Interval.ReportFlow.withReturned_projection' depends on axioms: [propext]
'Benitoite.Interval.ReportFlow.withReturned_member' depends on axioms: [propext]
'Benitoite.Interval.ReportFlow.analyzeExpr_returned_member' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.IntervalReport.connect' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.IntervalReport.returned_mark' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.IntervalReport.returned_body_mark' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetAnalyze.0.Benitoite.Interval.BudgetAnalysis.intervalBounds' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalyze.0.Benitoite.Interval.BudgetAnalysis.returnExampleEnv' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalyze.0.Benitoite.Interval.BudgetAnalysis.returnExampleKey' does not depend on any axioms
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.then_left' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.then_right' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.join_left' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.join_right' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.merge_tested' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.merge_yes' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.merge_no' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.returned_returnFrom' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.success_unreturned' depends on axioms: [propext]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.operation_not_returned' depends on axioms: [propext]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.standard_not_returned' depends on axioms: [propext]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.binary_left_returned' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.binary_right_returned' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.walk_normal' depends on axioms: [propext]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.select_returned' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.shortCircuit_right_returned' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.shortCircuit_abrupt_returned' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.armList_returned' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.armListKind_returned' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.resultArmList_returned' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.typed_arguments_returned' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetReturned.0.Benitoite.Interval.BudgetAnalysis.bodyWork_returned' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnKey' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnEnv' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnConcrete' depends on axioms: [propext]
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnLimits' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnOne' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnSeven' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnCall' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnOperand' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnArm' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnArms' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnSource' does not depend on any axioms
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnSeed' depends on axioms: [propext]
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.matchReturnReport' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Interval.BudgetAnalysisExamples.0.Benitoite.Interval.BudgetAnalysis.evalMatchReturn' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

`git diff --check` は終了 0。基準コミットからの Rust 本体への差分を前節と同じ連鎖で再確認し、該当行は 0、`git diff` 終了 0、`grep` 終了 1 だった。結果の相対リンクは 19 件を確認した。

O090・O091・O169 のうち、本単位の返却読出し、所属、報告と実行の接続、局所の正負例を確認した。交換形式での全幅の照合と、Rust の未対応時に残る差は L.08・R50.13 が受け持つ。

### 一時資料

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| 既定ビルドの生のログ | 417,760 | `657b86c248f3ca39a7d7a6cd15ae86f2f94a6ab9e18f3ca6cfb0a0e187de288a` |
| 対象ビルドの生のログ | 195,660 | `e209eab77f42a20d7950665ece1d3b7316937f73a530042bdc114d3f2715e7bd` |
| 合流を外した Sound.lean | 247,635 | `d84fa1320201a4fe65e57a03267f7947dd5e4ddbf2a9c64bc461ff3d284ea058` |
| 合流を外した対照の生のログ | 2,275 | `9863382ed6382aa77e2f4dad941a2d199a18c05bfb05fafc12aa15a0dfa91109` |
| Rust の観測に使った Benitoite 入力 | 709 | `e1cd1bcc4b61e864689a5159ba16dea371433b16493628649139d93fffdf2815` |
| Rust の観測ヘルパーのソース | 1,150 | `1282d9473818f5e8884da6f9d219068022736e0b0ddb66139f7bc72959fe933a` |
| 二腕の Boolean の Lean 入力 | 927 | `ec521d9bf6967d9041d7aba65b699183d3da2f1d7219c054fb55c9439fd8a374` |
| A-L 公開の生のログ | 3,530 | `8b51d7541f730684227d7a32b95a94133c6aa4165fa12ae1cc3e1c2d03ee15e7` |
| A-L BudgetAnalyze の生のログ | 1,419 | `e4272d481725931847538ec5ab44b2f86a0d4722a24463d5c6b7e7c6185f1fca` |
| A-L BudgetReturned の生のログ | 3,420 | `3a90872ac7e3b35781b21ea06bf84f74b8cbcc373d8a1268ce693f71458235e3` |
| A-L BudgetAnalysisExamples の生のログ | 1,994 | `9b693531e5d0ddce8fcaddfd3fa1a7d71bb130498c79731af80da21e5ec0e023` |

作業木の外に作ったこの単位の一時ディレクトリを削除し、該当する置き場が残っていないことを確認した。

## 作業末の work（取りまとめ）

基準は `66e2a821d37a1ed9f9b3a4682b780c0b7c6d489f`（R50-L.08a）。

| 項目 | 内容 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 66e2a821d37a1ed9f9b3a4682b780c0b7c6d489f` |
| 選んだ単位 | spec_tally、spec_examples、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 75 秒、`selected checks passed`。`spec_examples` は `7 passed; 0 failed` |
| 記録 | 生のログ 6,116 バイト、SHA-256 `ae8bdd21f5acd299ccd2bb868cddf4d8c5004f7c729e263bce006983460b12b7` |

取りまとめの判断: 返却域を確定できない（未対応・停止・腕の読み飛ばし）場合は、そのことを報告に示し、返却の読み出しを全値域にする（R50-L.08a の停止の扱いと揃える）。[RV-R50-L.08a](../../reviews/RV-R50-L.08a.md) の中-1・中-2・軽もこの単位で処置した。
