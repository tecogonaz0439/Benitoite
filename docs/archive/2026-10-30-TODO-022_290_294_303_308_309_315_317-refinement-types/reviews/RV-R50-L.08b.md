# RV-R50-L.08b の報告（返却値の所属・実報告の接続と RV-R50-L.08a の処置の確認）

レビューアは Claude Opus（サブエージェント）である。対象はコミット `ba7737448`（ブランチ `m014/r50-l.08b`、親 `66e2a821d`）の差分で、`git show`・`git diff 66e2a821d ba7737448`・`git archive ba7737448` の写しで読んだ。作業木には触れていない。

## 判定

**可（条件なし）。申し送りを三点付ける。**

- RV-R50-L.08a の条件（中-1・中-2）と軽の所見は、すべて処置された。
- R50-L.08b の完了条件も満たしている。新しい所属の定理は、同じ入力・キー・予算の `EvalPartial` から `Report.returned` への所属を、仮定で空にせずに示す。
- 全値域の読出しは安全側である。未対応・停止の状態は `coverage` に残るので、黙って弱める形ではない。
- 重・中の所見はない。軽 3 件と情報 2 件を、L.08・R50.13 への申し送りとして挙げる。

## 確かめた範囲と方法

- `formal` の 13 ファイルの差分を読んだ。主なものは `BudgetReturned.lean`（新規）、`BudgetAnalyze.lean`、`BudgetIndependent*.lean`、`BudgetWhole.lean`、`ReportFlow.lean`、`IntervalReport.lean`、`Sound.lean`、`ApproxAdapter.lean`、例の 2 ファイルである。
- 01-12 と 07-04 の変更行、`r50-l.08b/results.md`、units.md の R50-L.08b の行も読んだ。
- `git archive ba7737448 formal` の写しを別機の包みで増分ビルドした。`BudgetIndependentSound`・`BudgetWhole`・`ReportFlow`・`BudgetAnalysisExamples`・`BudgetIndependentExamples`・`Release.Refinement.IntervalReport` の 903 ジョブが、`Build completed successfully` で終了 0 となった（1,442 秒）。記録の `error` の語は 6 か所あったが、すべて linter の提案文の中の識別子であり、誤りではない。
- その上で、探りのファイルを `env lean -M 12288` で評価した。出力は下の各節に写した。写しは使い終えた後に消した。

## (1) RV-R50-L.08a の処置

| 所見 | 処置 | 確認 |
|---|---|---|
| 中-1 未対応の照合の腕の return の欠落 | `BudgetAnalyze.lean` 212 行で、腕を読まない経路の返却成分を `.unknown` にした。`Report.returned`（377 行）は `.unsupported` と `.stopped` で全値域を返す。01-12 と 07-04 に、読出しの規則と、親と保存列の合併を書いた | **処置済み**。L.08a の探り `{ match b { _ => return 5 }; return 3 }` は、`(Coverage.unsupported, 返却域 Integer32 全域, approx.returned も全域)` になった。L.08b は、未認定の呼び出しを照合した整数の腕の return が `EvalPartial` 上でも反例になることを示した。この反例は、私の中-1 より強い。修正後は `expr_returned` の証明がこの場合を覆う（`.matchInteger` の `none` の分岐で `BaseValueApprox.unknown_contains`） |
| 中-2 順次の返却値の引き継ぎの試験 | 531 行と 540 行に二例を加えた。`baseThen` の返却値の合流を外した写しで、この二例だけが失敗した記録がある | **処置済み**。合流を外した対照（`returned := right.returned`）で、追加の二例だけが失敗し、他の `#guard` は通った。この記録は、変異が意図した箇所だけを捕まえることを示す |
| 軽-1 停止時の `approx.returned` | 01-12 と 07-04 に「停止報告の内部の `approx.returned` は未取得の値を含まず、読出しには `Report.returned` を使う」と書いた。results.md は、L.08・R50.13 の読者を指定した | 処置済み（文書による）。下の軽-1 も参照 |
| 軽-2 土台の返却値 | 01-12 の土台の節と 07-04 に、保証の対象外と書いた | 処置済み |
| 軽-3 試験の網羅 | Integer64 の両端、Boolean・Unit の返却、停止時の全成分を確かめる例を加えた | 処置済み |
| 情報-1 合併 | 01-12 2632 行と 07-04 に、親と保存列の合併、別本体の分離を書いた | 処置済み |

## (2) R50-L.08b の独立レビュー

### 完了条件と証拠の完全名

- **旧の保守的な保証を保つ**: `Benitoite.Interval.ReportFlow.view` は変わっていない。新しい `withReturned` を並べて置き、`withReturned_projection` が正常値と `mayFail` の等号を `rfl` で示す。
- **実報告と同じ評価からの所属**: 次の三つの定理が示す。
  - `Benitoite.Interval.BudgetAnalysis.analyzeExpr_returned`。前提は `Models abstract concrete` と `EvalPartial concrete input outcome trace` で、上限・初期消費・深さは任意である。
  - `analyzeBody_returned`。前提は `Models (forget seed.initial) concrete` と、`bodyRootKey definition` での `EvalPartial` である。
  - 両者の中心は `expr_returned`・`block_returned` である。言明は `SuccessAt key work (fun a => ReturnedCovered a.returned outcome)` で、`SuccessAt` は `ctx.next = key` のもとで成功した値に事後条件を要求する。
  - 仮定は満たせる。`BudgetAnalysisExamples` と `IntervalReport` の例が具体の導出を与えている。結論も自明ではない。`.complete` の場合は、解析した区間への所属を要求する。
- **独立入力**: `IndependentResult.returned` は、入力自身の停止または未対応の印で全値域を返す。`IndependentResult.Sound` に三つ目の連言 `ReturnedCovered entry.returned outcome` を加え、`IndependentInput.run_contract` で証明した。`analyzeBody_independent_sound` は、言明の字面を変えずに、強めた `Sound` を全保存要素へ与える（`#check` で確かめた）。
- **別本体**: `Benitoite.Interval.BudgetWhole.runBody_returned` は、その本体自身の定義名・入口環境の評価から、その本体の出力への所属を与える。親の解析は別本体を `skipBlock` で番号だけ辿るので、別本体の return は親の返却域に入らない。
- **報告と実行の接続**: `Benitoite.Release.Refinement.IntervalReport.returned_body_mark` が、型付きの開始状態と `Runs` から、mark を外す一歩・型付きの行先・返却域への所属を導く。前提には、既存の `LegacyProgramGuarantees` とプログラム・組込みの仮定だけを使う。
- **正常・失敗・到達、停止・予算の射影を変えない**: 定義の変更は二か所だけである。照合の分岐の返却欄の更新（同じ位置で同じ `skipArms` と `unsupported` を呼ぶ）と、`Report.returned` の場合分けである。番号・予算・保存列・`after` は、同じ単子の実行の結果のままである。
- **既存の定理の言明**: 差分の削除行を全件確かめた。既存の定理で言明が変わったものは、L.08a で加えた補助等式 `report_ok_returned` だけである（新しい読出しの条件式に合わせた）。中心二命題・実入口の四定理・`analyze*_normal_sound`・警告の定理の言明に差分はない。`IndependentResult.Sound` は強めただけで、既存の利用箇所は `.2` を `.2.1` に直している。

### 公理と sorry

- 主な新定理 8 件の `#print axioms` を別機で確かめた。`expr_returned`・`analyzeExpr_returned`・`analyzeBody_returned`・`IndependentResult.Sound.returned`・`IndependentInput.run_contract`・`runBody_returned`・`ReportFlow.analyzeExpr_returned_member`・`IntervalReport.returned_body_mark` で、いずれも `propext`・`Classical.choice`・`Quot.sound` の範囲だった。
- 変更したファイルに `sorry`・`admit`・`native_decide`・`axiom` はない。
- results.md の 74 宣言の一覧と、既定ビルド（2,751 ジョブ、終了 0）、取りまとめの work（`formal_build` を含み終了 0）の記録とも整合する。

### 01-12・07-04 と Lean の一致

照合した箇所は次のとおりで、いずれも一致した。

- `Report.returned` の三つの場合。
- 照合の未認定の経路が、腕の番号だけを取得し、正常域と返却域を全値域にすること。
- `IndependentResult.returned`、`IndependentResult.Sound` の写し（`∧ ReturnedCovered entry.returned outcome`）。
- 合併と別本体の分離。
- 土台の保証の範囲、`withReturned` の射影、`returned_body_mark` の前提と結論。

`returned_body_mark` の前提の書き方だけは、軽-2 で挙げる。

## 所見

### 軽-1 Rust の未対応の返却域の書き出しが、Lean の読出しと異なる

- 場所: results.md「Rust の観測」の表と「後続の比較への引き渡し」。
- 問題: Rust は、未対応の本体の `returnedInteger` に解析途中の値を書き出す。表の `probeUnknown` は Bottom、`probeBoolean` は `[3,3]` である。Lean の `Report.returned` は全値域を読む。L.08・R50.13 がこの差を一致と数えると、D65 の「欠落を Bottom にしない」に反する。results.md も判断が要ると記している。
- 修正案: L.08・R50.13 の依頼で、次のどちらかを明示する。一つは、Rust の書き出しを `coverage` に応じた読出し（未対応・停止で全値域）に揃える案である。もう一つは、交換の比較で未対応の報告の返却域を比較不能として個別に数え、一致に入れない案である。

### 軽-2 `returned_body_mark` の環境の対応の前提が使われていない

- 場所: `formal/Benitoite/Release/Refinement/IntervalReport.lean` 111 行。117 行の `(_environment : EnvRel concrete cap)` が証明で使われていない。
- 問題: 07-04 の新しい段落は、「環境の対応」を前提の一つとして挙げる。実際の結論は、`eval`（`EvalPartial`）と `run`（`Runs`）が同じ `value` を持つという、利用者が与える二つの独立の前提から導かれる。前提は結論を弱めないが、文書の読者には、環境の対応が `EvalPartial` と実行を結び付けているように読める。
- 修正案: 次のいずれかにする。
  - 前提を外す。
  - 07-04 の書き方を改める。たとえば「`EvalPartial` と `Runs` が同じ値を返すことは利用者が与え、本定理はその対応を導かない（A1 の信頼の範囲）」と書く。
  - 将来の接続のために置いているなら、その旨をコメントに書く。

  あわせて、結論の返却域を `value.type` で読む点を書く。宣言した返却型で読む利用者は、型の一致を別に示す必要がある。

### 軽-3 未対応の本体では、return がなくても返却域が全値域になる（精度の影響）

- 根拠（別機で確かめた）: return を含まない本体 `{ f(); 5 }`（`f` は標準束縛表にない呼び出し）を評価した。`analyzeBody` の結果は `(Coverage.unsupported, Report.returned = Integer32 全域, approx.returned = Bottom, returned.other = true)` だった。
- 問題: これは取りまとめの判断に沿った安全側の扱いであり、所見としての誤りではない。ただし、標準束縛表にない呼び出しを一つでも含む本体では、返却域が常に全値域になる。実際の関数本体の多くがこれに当たる。D65 の非 Top の件数や、宣言結果の検査の精度に影響する。
  - `expr_returned` は、未対応の走査でも `approx.returned` が `EvalPartial` の返却を覆うことをすでに示している。
  - したがって、全値域の読出しが必要なのは、`EvalPartial` が表さない return だけである。具体的には、境界（try など）と、非整数の照合の腕からの return である。
  - 構文上の精密化は将来の選択肢になる。たとえば、読み飛ばした部分と境界の中に、同じ本体の `returnE` がなければ `approx.returned` を読む。results.md はこの精密化を採用しないと明記している。
- 修正案: 設計者へこの精度の影響を報告する。必要なら、後の改造の検討項目として登録する（登録は取りまとめが判断する）。L.08・R50.13 の非 Top の件数の期待は、この扱いを前提に作る。

### 情報-1 `unknownChildren` の照合の腕

`BudgetChildren.lean` の `.matchE _ e arms => do visit e; skipArms` には、コメントだけを加えた。`expr` は照合を自分の分岐で扱うので、この経路は `expr` からは通らない。通った場合も、呼出し側が親に未対応の印を付けるので、`Report.returned` は全値域になる。安全側である。

### 情報-2 弱め方の点検

- 失敗を真として返す形、検査や試験を外す・弱める形、件数 0 を成功と数える形は見つからなかった。
- 例 4 の変更は、`Report.returned` の `(3,3)` を、`approx.returned` の `(3,3)` と `Report.returned` の全値域の二つの確認に置き換えたものであり、弱めていない。停止の例は、全種類の端点と非整数の成分を確かめる形に強めた。
- 全値域は、確定できない場合（未対応・停止・腕の読み飛ばし）にだけ使い、その状態は `coverage` と `IndependentResult` の印に残る。`.complete` では解析した区間を読む。L.08a の固定例の一点区間（3,7 など）はそのまま通る。

## L.08・R50.13 への申し送り

- 親と別本体は `Report.returned`、保存された独立入力は `IndependentResult.returned` から読む。`approx.returned` を直接読まない。
- 関数本体の早期 return の全体は、親と保存列の合併で覆う。
- Rust の未対応の書き出しの差は、軽-1 のとおり扱いを決めてから比較する。
- `returned_body_mark` の前提の書き方（軽-2）は、L.08 の文書の変更と同時に直してよい。
