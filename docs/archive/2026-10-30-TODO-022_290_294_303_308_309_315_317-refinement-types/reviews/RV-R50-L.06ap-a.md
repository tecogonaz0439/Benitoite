# RV-R50-L.06ap-a 定理・言明・仮定の独立レビュー

対象は作業木の `m014/r50-l.06ap`、HEAD `d9b27306da4dafc5c7507b8ff58a4b37b783a754`（L.06aq を含む）である。基準は群 B の受け入れ `29802d4a8` とした。担当 a の範囲（主な定理の言明と旧の保証、応答の契約と信頼条件、実入口の四定理の前提、篩の模倣、資源の観測、01-12・07-04 の写し）を読んだ。手元では Lean・cargo・台本を走らせていない。別機の Lean も使っていない。以下の所見は、読めば確定するもの（「確定」）と、実行しないと分からない机上の判断（「机上」）を分けて書く。

## 判定

条件付きで可とする。重の所見はない。中の所見は四件である（中1〜中4）。条件は末尾の「受け入れの条件」に書く。

## 1. 主な定理の構成への移行と旧の保証

### 確かめたこと

基準の `MainStatements`・`MainTheorems`・`MainEffects` の公開言明（`ProgressStatement`〜`ReachableTargetEventStatement` の9言明と、`progress`・`preservation`・`steps_preservation`・`step_sound`・`initial_typing`・`effect_soundness`・`effect_soundness_noLamNames`・`step_target_sound`・`reachable_target_sound`・`reachable_target_sound_event`）を、HEAD の宣言と照合した（確定）。

| 基準の保証 | HEAD での対応 | 差 |
|---|---|---|
| 進行（任意の B、`CoreAssumptions`） | 構成は `config_progress`。旧の関係は `MainTheorems.legacy_progress` | 旧の関係の進行は `B.LegacyKinds` を前提に足した。`PrimKind` に `.resourceClose`・`.resourceRequest` を足したための制限であり、基準の時点で作れた表はすべてこの条件を満たす。失われた保証はない |
| 一段・列の保存 | `config_preservation`・`config_steps_preservation`。旧は `legacy_preservation`・`legacy_steps_preservation`（前提は基準と同じ） | なし |
| 実行関数の健全性 | `config_step_sound`。旧は `legacy_step_sound`（前提は基準と同じ） | なし |
| 開始の型付け | `config_initial_typing`。旧は `state_initial_typing` | なし |
| エフェクトの健全性・ラムダ名の形 | `config_effect_soundness`・`config_effect_soundness_noLamNames`、加えて `config_effect_soundness_resources`（事象列が空、資源表が空） | 構成の側は強まった。旧は `legacy_effect_soundness`（前提は基準と同じ） |
| 一段・到達先・事象一般の対象健全性 | `config_step_target_sound`・`config_reachable_target_sound`・`config_reachable_target_sound_event` | 構成の一段の形は `TargetAgreement` と `σ.Valid` を前提に取らない。強まった |
| 表層の効果・対象 | `surface_config_effect_soundness`・`surface_config_target_sound(_event)`。旧は `legacy_surface_effect_soundness`・`legacy_surface_target_sound` | なし |
| 脱糖の型の保存 | `Surface.desugar_typed`・`HasTypeQ.desugar`・`HasBlockQ.desugar` | 言明は変わっていない（`Surface/Theorems.lean:393`） |

`ProgramGuarantees`（`MainConfigTheorems.lean:46`）の欄は 11 で、上の構成の言明を一つずつ持つ。`program_guarantees` は各欄を対応する定理で埋めるだけであり、欄の言明を弱める変換はない（確定）。

`nonresource_guarantees`（`MainConfigTheorems.lean:310`）は、`legacyResponses` の下で `ConfigStep.of_legacy`・`to_legacy` を使い、構成の定理から旧の進行・保存・列の保存・エフェクトの健全性・到達先の対象健全性を導く。資源表を空に固定して旧の状態を構成に埋め、遷移を旧の関係へ戻している。証明は言明どおりに旧の命題を与える（確定）。前提には `CoreAssumptions`・`TargetAgreement` に加えて、署名を持つ名前が資源の正規鍵でないこと、`LegacyKinds`、資源の不透明型が四資源の型でないこと、の三つがある。旧の関係の定理は `MainTheorems`・`MainEffects` に、基準と同じ前提のまま残っている（進行だけが `LegacyKinds` を取る）。このため、埋め込みの三つの追加条件のために旧の保証を失う表はない。

`ConfigStep.E_Ordinary` が旧の関係の一段を流用する経路を確認した。`State.ResourceIndependent`（`Semantics.lean:374`）は、組み込みの呼び出しの位置と、継続の先頭が解放の枠の位置を除外する。旧の `E_IO`・解放の規則が `E_Ordinary` を通って資源表を素通りする経路はない（確定）。

### 消えた・弱まった保証の一覧

型と効果の保証で消えたもの、弱まったものはない。保証の範囲が変わった点は次の三つである。

1. 旧の関係の進行は、新しい二区分を持たない表に限る。旧の量化範囲との論理的同値を受け入れ条件にしないことは、再設計（`r50-l.06/redesign.md` 第5節）の決定どおりである。
2. 実入口の完成表では、`print`・`exit` の二行を合成側から仮定側へ移した（`StandardModelIOInputs.lean` の `IORow.Satisfiable.print/exit` の削除）。実入口の B では、この二行の応答の性質は Lean の証明ではなく `CompletedResponseContract` の信頼条件になる。旧模型 `ModelTargets` の証明は残る。07-04「篩を含む形式化の範囲」の「IO の8行」はこの変更と一致している。情報として記す。
3. 篩の模倣の実入口は、旧の `PredicateProgramObservations.observations_preserved` が持っていた効果の被覆の同値（四つ目の連言）を結論に持たない。後述の軽3。

## 2. 応答の契約と信頼条件

### 中1. 仮定側の行を持つ完成表で、応答の契約が空でないことを示す証人がない（机上）

- 場所: `StandardModelCompletion.lean:62` の `CompletedResponseContract`、`BuiltinResponse.lean:339` の `Builtins.StatefulResponseContract`、`PredicateSimulationConfigReplies.lean:130` の `CompletedSimulationResponseContract`。
- 問題: 契約を満たす応答表の証人は `StandardModelApplicationExamples.noAssumptions_responses`（142行）だけである。この表は仮定側の署名を一つも持たないので、契約の全欄が前提の偽で成り立つ。実入口の完成表（仮定側の δ 80 名・IO 47 名・資源関連 16 名を持つ）で、`resource_exists`・`resource_valid`・`io_exists`・`io_valid`・`release_exists`・`release_valid`・`delta_typed`・`delta_ranges` を同時に満たす `delta` と `reply` があることは、Lean では示していない。資源の 16 名の応答を実際に読む形での証人もない。`ResourceTraceCheck.responses` は資源の関係の一部を持つ応答表であるが、契約を満たすことは示していない。四定理はいずれも契約を前提に取るので、契約が充足不能なら結論が空になる。
- 根拠: 欄を読むと、充足できる見込みは高い。`Outcome.Typed` は `.err` を無条件に型付ける（`ExternalCheck.lean:16`）。δ はすべて `.err` を返せば `delta_typed` を満たす。IO は形 `shapeAt` に合わせた対象列と `.err` で `io_valid` の資源の関係（`Creation` の失敗枝、`InvalidUse`、`readReader` の停止枝）を満たす。明示 close は `ResourceState.Close` の三枝のどれかが常に成り立つ。`io_resolution`・`delta_resolution`・`delta_names` も、引数によらない `.err` なら等号で満たせる。ただし、これは机上の判断であり、`ShapeTargets` の単一対象の形で対象が取れない引数の扱いなどは実際に組んで確かめていない。
- 修正案: 正規名のカタログの仮定側を全行持つ完成表について、上の「すべて失敗を返す」δ と応答表で `CompletedSimulationResponseContract` を満たす例を一つ置く。可能なら、明示 close と自動解放を実際に開閉する応答（`ResourceFunction.Response` の `opened` 枝を使うもの）も一行は含める。群 C の締めまでに足すか、L.07a の前に小さな単位で足すことを推す。所要は 60〜90 分程度の見込みである（不確か）。

### 設計者が足した二つの信頼条件

`CompletedSimulationResponseContract.io_resolution`（`ReplyRespectsResolution`、`IOResponsesCorrespond`）を読んだ（確定）。名前は仮定側の IO・状態の名前で区分が IO または終了のものに限る。呼出し名・型引数・効果引数・始点の資源表を固定し、篩の解決で対応する引数（`Values source rows xs ys`）の応答について、両方向に、同じ対象列・同じ終点の資源表・値の対応する結果を求める。「IO の応答は閉包の本体を読まない」は、任意の閉包の本体の差ではなく、篩の解決の対応に対する不変性として書かれている。一般の形より弱い仮定なので、決定の意図を越えない。「同じ終点の資源表」は `IOResponsesCorrespond` の両方向で `R'` を共有する形であり、決定どおりである。07-04「形式化で仮定するもの」の 767 行の記述も Lean の定義と一致する。

### 中2. 決定の記録にない信頼条件の欄がある（確定）

- 場所: `PredicateSimulationConfigReplies.lean:134-135` の `delta_resolution`・`delta_names`、38行の `NamedCompletedResponseContract.io_names`。
- 問題: 共通の条件に記された設計者の決定（2026-11-22）は、IO の二つの条件だけである。`delta_resolution`（仮定側の δ も閉包の本体を読まない）は、L.06an の記録の七回目の案の表で「設計者が決めた『IO と仮定側の純粋な応答は閉包の本体を読まない』」と引かれている。`delta_names`（仮定側の δ の正常値は、実引数にない組込み名を含まない）は L.06an の五回目に足した欄である。この欄の承認は、改造のディレクトリの `plan.md`・`decisions.md`・`README.md`・`r50/` の各文書のどこにも見つからなかった。`io_names` は旧の `valueNames v = []` より弱い形へ改めたもので（`of_namesFree` が旧形から導く）、信頼条件の追加ではない。計画の共通の停止の条件（`plan.md` 58行）は、未検査の信頼条件の追加を設計者に返すとしている。
- 修正案: `CompletedSimulationResponseContract` の欄のうち親の契約にないもの（`io_resolution`・`delta_resolution`・`delta_names`）と `io_names` を一覧にして、それぞれの承認の日付を改造の決定の記録に写す。`delta_names` の承認が未了なら、群 C の受け入れの前に設計者の了承を得る。2026-11-22 の P1 などの決定そのものも、改造の文書に記録がない（`閉包の本体を読まない` の語は L.06an の記録にしかない）。決定の記録へ写すことを合わせて推す。

## 3. 実入口の四定理の前提

`checkCanonical_complete_sound`・`checkCanonical_resource_sound`（`CheckInput.lean:3922`・`3948`）の前提は、`checkCanonical … = .ok entry`、任意の `delta`・`reply`（と `σ`）、`CompletedResponseContract P B reply` だけである（確定）。P は受理した材料から `linkProgram` で定まる。B は `checkCanonical_basis` が `Classical.choice` で選ぶ基盤から作る。選ばれる基盤は一意とは限らないが、`CanonicalBasis` の `fields`・`source`・`effectKinds` が静的な七射影・内部行・効果の区分を入力の表に固定する。このため、どの選び方でも結論の対象となる表の静的な欄は同じである。情報として記す。

`checkCanonical_simulation`（`CheckInputSimulation.lean:373`）は、受理と `CompletedSimulationResponseContract` に加えて、`p.materials.program.HasMain ε` と `σ.Ready P B (…)` を取る。`σ.Ready` は実行環境の開始条件である。`HasMain ε` は利用者のプログラムについての前提で、受理からは供給しない。main から始める実行の言明なので範囲の条件として妥当である。ただし、実入口が main の形を検査しているなら、その成功から導く補題を足せる。情報として記す。

### 軽1. `checkCanonical_linked_transfer` は受理以外の前提を多く持つ（確定）

- 場所: `CheckInput.lean:3717`。
- 問題: 前提に `defs`・`impls`・`members`・`extension`・`wellFormed`・`linked`・`realizes`・`values`・`wf`・`T`・`completion`・`includes`・`sourceLocal`・`targetLocal`・`agreement` があり、利用者のプログラムと表についての条件を受理から供給していない。供給済みの形は `checkCanonical_complete_sound` で、L.07 への署名（L.06an「R50-L.07 への署名」）もこちらを使う。一方、L.06ap の記録の完了条件の表と、本レビューの依頼は、この定理を実入口の「四定理」に並べている。
- 修正案: L.06ap の記録の表で、`linked_transfer` を移送の補題として区別するか、実入口の定理の一覧から外す。07-04 はこの定理を実入口の定理として挙げていないので、設計書の変更は要らない。

## 4. 篩の模倣

`checkCanonical_simulation` の結論は、(a) 有限実行の両方向で、`EventsRel` で対応する事象列を持ち、終端の観測と終端の資源表が等しい実行があること、(b) 非停止の同値、(c) 有限の事象列の後の非停止の両方向の移送、である（確定）。`EventsRel` は IO の名前・対象・失敗理由・終了コード・解放・起点の発行を等号で、引数と正常応答を値の対応で比べる。「対応する事象の列」の決定どおりであり、有限・非停止の両方向を与える。

結論は、終端の観測に達する有限実行と非停止の実行だけを対応させる。元の側の、終端でもなく遷移もない途中の状態で止まる有限実行は扱わない。旧の `observations_preserved` も同じ範囲であり、後退ではない。元の側の進行は主張していないことを、07-04 の結論の記述に一文足すとよい。情報として記す。

### 軽2. L.06ap の申し送り 2（`originalTable B B₀` と `B₀` の同値）（机上）

- 場所: `CheckInputSimulation.lean:96`、07-04「篩を含む形式化の範囲」497行。
- 影響: `originalTable B B₀` と内部行のない完成表 `B₀` の差は、外部応答 `externalResponse` だけである（`StandardModel.complete` は `ExternalModel.builtins P (completeBase L T A)`、`ExternalModelResponse.lean:16`）。`ExternalModel.response` は、表の署名で型付けた実引数のすべての導出について carrier を要求する。元の実行は `InvariantRel` が生成名の不在を保つので、到達する実引数は内部行の名前を含まない。この実引数では、内部行を足した署名でも足さない署名でも、型付けの導出が一致する見込みが高い。よって、元の実行を `B₀` で述べ直しても観測は変わらないと判断する。ただし証明はない。定理は自己完結しており（元の側の表を明示している）、型・効果・資源の保証には影響しない。影響は、元の実行の意味を内部行のない表と同一視する説明の部分に限る。
- 推す処置: 了承を求め、後の単位で補題を足す。補題は「生成名を避ける実引数について、`originalTable B B₀` と `B₀` の外部応答が一致する」でよく、これと `InvariantRel` の不在から、元の実行の構成の遷移が両表で一致することを導く。07-04 の497行には、理由に続けて「`B₀` での元の実行との同値は示していない」と書き、docs/todo に項目を立てる。設計書の規約（未確認の事項を本文に置かない）に合わせるためである。

### 軽3. 実入口の模倣は効果の被覆の対応を結論に含めない（確定）

- 場所: `CheckInputSimulation.lean:373`。旧の言明は `Surface/PredicateProgramObservations.lean:74` の四つ目の連言。
- 問題: 旧の言明は、同じ事象列の各事象の `Event.Covered` の同値を結論に持っていた。新しい言明は持たない。07-04 489行は「事象ごとの効果の被覆は、対応する事象の間で、両表の被覆の一致から移せる」と書くが、実入口の B と `originalTable` の間でこの移送を行う定理はない。
- 修正案: `EventsRel.covered` と `originalTable` の効果の欄が B と等しいこと（定義から `effects`・`effKind` は B のもの）を使い、実入口の系として被覆の対応を一つ足す。足さないなら、07-04 の該当文を「補題 `EventsRel.covered` がある」程度に弱める。

### 軽4. L.06ap の申し送り 3（`BodyFormation.formedBlock` が `partial def`）（確定と机上）

- 場所: `BodyFormation.lean:548`、モジュールの冒頭の説明（8行）と `formedBlock` の説明（547行）。
- 影響: 四定理は `checkCanonical … = .ok entry` を前提にし、証明は `formedBlock` が返す部分型の支持の証拠だけを使う。`partial def` が停止しない入力では実入口が値を返さないだけで、健全性は損なわない（確定）。交換の JSON を辿る変換は従来から `partial def` であり（`Convert.lean` の `Ty.toRelease`・`Pattern.toSurface` など）、07-04「交換の形式の版」は「JSON の全体を辿る変換は `partial def` であり、証明しない」と定めている。`formedBlock` もこの範囲に入る。残るのは、変換の結果が Rust の書き出した本体の意味を保つことで、これは従来の変換と同じく、六入口の差分の比較で確かめる範囲である（机上）。
- 問題: 冒頭の説明は「変換の結果は `Convert` の本体の変換（`Block.toSurface`）と同じ構文である」と断定している。L.06ap の記録はこの一致を未証明としている。確認していない事実を断定している。
- 推す処置: 了承を求める。説明を「同じ構文を返すように書いた。一致は証明していない」に改める。必要なら、固定入力の全本体で `formedBlock` と `Block.toSurface` の結果を比べる `#eval` の照合を局所の検査に足す（一致の根拠を試験で示す）。停止の証明は、`formedDict` と同じ `termination_by sizeOf` の形に書き直せば得られる見込みだが、優先度は低い。

## 5. 資源の観測

### 中3. 資源の記録の照合と `checkResourceTrace_sound` が設計書に書かれていない（確定）

- 場所: `formal/Benitoite/Exchange/ResourceTraceCheck.lean`、`formal/tests/resource_trace.lean`・`test_resource_trace.py`、Rust の `crates/benitoite/src/runtime/io/resource_trace_test.rs`。
- 問題: `docs/design/` の全体で `resource-trace`・`ResourceTrace` の語は0件である。L.06ao が既定のビルドに組み込んだ照合と定理、記録の形式 `resource-trace-v1`、その対象の範囲が、07-04 の「01-12 との対応」にも「交換の形式の版」にもない。AGENTS.md の「設計書の規約」と「レビューの観点」の2（実装との対応）に反する。
- 修正案: 07-04 に段落を足し、次を書く。記録の形式と版、`checkResourceTrace_sound` の言明（整形式の始点の仮定のもとで、検査の成功から各行が `ResourceTraceCheck.responses` に属し、終点が次の始点になる）、`RowResponse.*ConfigStep` が同じ応答から構成の一段を作ること、対象の範囲、後述の中4の限界。

### 中4. 記録の観測の欄の一部は Rust の実行から採った値ではない（確定）

- 場所: `resource_trace_test.rs:59`（`event` を `kind` から計算）、`file/resource_tests.rs:1455`（`closeWriter` の行で `after.failure` を `before` の値で上書き）と1465行（`release_started: true` の定数）、各試験が `targets` に渡す文字列。
- 問題: `event` の欄は、書き手が `kind` と `release_started` から 01-12 と同じ規則で計算する。Lean の `RowResponse` も同じ規則で照合するので、この欄の一致は独立の証拠にならない。Writer の明示 close の行では、終点の `failure` を始点の値に書き換え、`release_started` を定数で与えている。IO の行の `targets` は試験が書いた文字列である。照合の成功が Rust の実行について示すのは、試験が実行から採った欄（発行した ID、始点と終点の開閉の多く、結果の値）についてだけである。共通の条件の弱め方の「期待を出力から作る」に当たる部分がある。
- 併せて: 照合の対象は、資源関連の16名のうち `File.openReader`・`File.closeReader`・`File.write`・`File.closeWriter`・`Http.respond` の5名と、Reader・Exchange の自動解放である。Listener の4名、`File.openWriter`・`readLine`・`readChunk`・`writeLine`・`writeChunk`、`requestOf`・`closeExchange`、Writer の自動解放は `infer` が拒否する（`ResourceTraceCheck.lean:327`）。再設計が挙げた事例（Writer の先行失敗と flush、HTTP の二重応答と解放後の使用、明示 close の後の自動解放）は含む。また `checkResourceTrace_sound` の結論の一つ目の連言は、前提の `ResourceWF` をそのまま返す。終点の表の整形式は結論にない（情報）。
- 修正案: Rust の側で、`event` を書き手が計算せず、VM・ランタイムが解放を始めたかどうかの記録（`ReleaseLog` や資源表の状態の変化）から採る。`closeWriter` の `failure` の上書きは、Rust の資源表が解放後に失敗を残さないことと、Lean の `Close` が内容を保つことの差である。上書きをやめ、Lean の側で解放済みの行の `failure` を比較から外すか、Rust の表に失敗を残すかを決める。どちらにするかは担当 b と取りまとめで決める。対象の名前の範囲は 07-04 に明記する（中3）。

## 6. 01-12・07-04 の写しと記述

確定したこと:

- 01-12「確かめる性質」の `ConfigProgressStatement`・`ConfigEffectSoundnessStatement` の写し（5094・5103行）は、`MainStatements.lean` と `MainConfigEffects.lean:298` の定義と字句まで一致する。
- 07-04「証明する性質」の構成の主定理、`ProgramGuarantees`、旧の関係の補題と埋め込み、`TargetAgreement` が構成の主定理の前提に入らないことの記述は、Lean と一致する。
- 版は `Refined.lean` の `corpusVersion = 19`・`tableVersion = 10`・`coverageVersion = 8`、区間の埋め込み Surface は Lean が 18（`Interval/Exchange.lean:663`）で、07-04「交換の形式の版」と `formal/README.md` 42行に一致する。
- 07-04 の 602 鍵（対象内 583、精密な整数演算の内部 18、核の `Map.replaceValues`）は、L.06ap の記録のカタログの照合と一致する。
- 信頼条件の記述（07-04 の 617〜644行の `StatefulCoreAssumptions` の三追加と、765〜771行の `io_resolution`・`delta_resolution`・`io_names`・`delta_names`）は、Lean の欄と一致する。

食い違いと抜けは、中3（資源の記録の照合の記述がない）、軽2（`originalTable` と `B₀` の同値が未証明であることを書いていない）、軽3（被覆の移送の記述が実入口の定理と合わない）、軽4（`BodyFormation` の説明の断定。07-04 は `BodyFormation` の名前を挙げていない）である。

## L.06ap の申し送り 9 点の判定

| # | 判定 | 理由 |
|---:|---|---|
| 1 | 後の単位で可 | 証明書を待つ22行と束7の固定証明書2件は、L.07a・L.07b・R50.09 の後に再検査する計画である。四定理の健全性には影響しない。処理系が受理する標準本体を Lean が拒否する間は P1 の未達が残るので、群 C の締めで未受理0を条件にすることに同意する |
| 2 | 了承を求め、後の単位で補題を足す | 軽2 |
| 3 | 了承を求める。説明の断定は今直す | 軽4 |
| 4 | 後の単位で可 | 区間の版の差（Lean 18、Rust 17）は版の検査で拒否する形であり、黙って読む経路はない。R50.13・R50.16b で揃える |
| 5 | 解けた | HEAD の L.06aq の変更で `formal/README.md` の「状態」を corpus 19・table 10・coverage 8 と区間の版の差に改めた |
| 6 | 解けた（担当 b の確認に委ねる） | L.06aq が `request-in` と `ranged-valid` の受理、`ranged-rejected` の拒否を記録した。言明は変えていない。閉じた操作の頭の照合の緩めの健全性（`rangeImageTel_sound`・`head_sound`）は担当 b の範囲である |
| 7 | 解けた | 07-04「道具と置き場所」に `sha256sum` の依存がある |
| 8 | 解けた | table 10 の範囲の規則はカタログから復元し、入力の `admitsR` を拒否する |
| 9 | 解けた | 本レビューの 6 の確認と同じ |

## 受け入れの条件

1. 中1: 仮定側の行を持つ完成表で、契約を満たす `delta`・`reply` の証人を Lean に置く。群 C の締めまでに置かない場合は、設計者の了承を得て、L.07a の前の単位に割り当てる。
2. 中2: `delta_names` と `delta_resolution` の承認を改造の決定の記録に写す。`delta_names` の承認が未了なら、群 C の受け入れの前に了承を得る。2026-11-22 の決定も同じ記録に写す。
3. 中3・中4: 07-04 に資源の記録の照合とその範囲・限界を書く。記録の `event`・`closeWriter` の終点の扱いは、群 C の締めまでに直すか、限界として 07-04 に書いて了承を得る。
4. 軽2〜軽4: 07-04 と `BodyFormation` の説明を改め、未証明の二点を docs/todo に登録する。
5. 申し送り 1 の22行の未受理は、計画どおり群 C の締めで0を確かめる。
