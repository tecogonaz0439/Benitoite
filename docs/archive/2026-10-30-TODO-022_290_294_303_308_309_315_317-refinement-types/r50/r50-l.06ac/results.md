# R50-L.06ac の結果

ブランチは `m014/r50-l.06ac`、基準 B_WORK は `28403c5712181c8f61dfd7ce19ef228371977707`（R50-L.06 の済んだ枝を合わせた試しの取り込み）である。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| [MainStatements.lean](../../../../../formal/Benitoite/Release/Refinement/MainStatements.lean) | 旧の公開言明 9 件（`ProgressStatement`・`PreservationStatement`・`StepsPreservationStatement`・`StepSoundStatement`・`InitialTypingStatement`・`EffectSoundnessStatement`・`StepTargetStatement`・`ReachableTargetStatement`・`ReachableTargetEventStatement`）を削除した。共有の定義（`State.Final`・`Event.targets`・`StartCondition`・`StepSelection`）と `ConfigProgressStatement` を残し、章の説明を構成の言明の配置に合わせた |
| [MainTheorems.lean](../../../../../formal/Benitoite/Release/Refinement/MainTheorems.lean) | 構成の保存の言明 `ConfigPreservationStatement`・`ConfigStepsPreservationStatement` と証明 `config_preservation`・`config_steps_preservation` を加えた。旧の公開の定理を、言明を本体に書いた旧の関係の補題へ改名した（下の「置き換えた言明」） |
| [MainEffects.lean](../../../../../formal/Benitoite/Release/Refinement/MainEffects.lean) | `effect_soundness`・`effect_soundness_noLamNames` を旧の関係の補題 `legacy_effect_soundness`・`legacy_effect_soundness_noLamNames` に改名した |
| [MainConfigTheorems.lean](../../../../../formal/Benitoite/Release/Refinement/MainConfigTheorems.lean)（新規） | 公開の言明の束 `ProgramGuarantees P B σ reply` と `program_guarantees`、`config_effect_soundness_noLamNames`、資源を扱わない旧の模型の埋込み（`Builtins.legacyResponses`・`ConfigStep.of_legacy`・`ConfigStep.to_legacy`・`ConfigSteps.of_legacy`・`ConfigSteps.to_legacy`・`Builtins.legacyStatefulCore`・`ProgramGuarantees.legacy_*` の6件・`nonresource_guarantees`）と三つの例 |
| [StandardModelApplication.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelApplication.lean) | 旧の束を `LegacyProgramGuarantees`・`legacy_program_guarantees`・`StandardModel.included_legacy_guarantees` に改名した。`StandardModel.included_guarantees` は、標準の名前の一覧と仮定側の応答の契約 `CompletedResponseContract` を加えて、完成表と完成した応答表の `ProgramGuarantees` を返す。三模型の例を `ExternalModels.*_stateful` からの構成の束に替えた |
| [StandardModelApplicationExamples.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelApplicationExamples.lean) | 仮定側の行の無い完成表の応答の契約 `noAssumptions_responses` を加え、`user_guarantees` を構成の束にした。旧の関係の束の同じ入力の例も置いた |
| [SurfaceMain.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceMain.lean) | `surface_effect_soundness`・`surface_target_sound` を `legacy_surface_effect_soundness`・`legacy_surface_target_sound` に改名した |
| [MainConfigEffects.lean](../../../../../formal/Benitoite/Release/Refinement/MainConfigEffects.lean)・[MainConfigTargets.lean](../../../../../formal/Benitoite/Release/Refinement/MainConfigTargets.lean)・[SurfaceConfigMain.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceConfigMain.lean) | 章の説明の「旧の言明の撤去は別の作業」の段落を、公開の主定理と旧の関係の補題の区別に書き換えた。定義と証明は変えていない |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | 新しい章の import を `MainConfigTargets` の次に一行加えた |
| 01-12・07-04 | 下の「設計書の写し」 |
| [formal/README.md](../../../../../formal/README.md)・[formal/tests/refinement_type_audit.lean](../../../../../formal/tests/refinement_type_audit.lean) | 公理の確かめの一覧を新しい完全名に替えた |
| 本記録 | 新規 |

## 編集の範囲の追加

| ファイル | 理由 |
|---|---|
| `MainEffects`・`SurfaceMain` | 旧の公開言明 `effect_soundness`・`surface_effect_soundness`・`surface_target_sound` の撤去は L.06z・L.06aa が本単位に申し送った |
| `MainConfigTheorems`（新規）・`Benitoite.lean` | 公開の束は `MainConfigTargets`・`MainConfigStepSound` の後に置く必要があり、`MainTheorems` からは import が循環する。`StandardModelApplication` が新しい章を import する |
| `MainConfigEffects`・`MainConfigTargets`・`SurfaceConfigMain` | 説明の段落だけを直した |
| `SurfaceLibrary`・`IntervalReport`・`SurfaceMainExamples`・`SurfaceCheckedMainExamples`・`Surface/PredicateMainExamples` | 旧の束の改名（`ProgramGuarantees` → `LegacyProgramGuarantees`、`StandardModel.included_guarantees` → `StandardModel.included_legacy_guarantees`）を使う所を直した。言明の内容は変えていない。`SurfaceLibrary` は L.06an の編集の範囲と重なる |
| `EffectSoundnessExamples`・`OperationRangeExamples`・`RangeProgramExamples`・`Surface/CheckInferExamples`・`SurfaceTarget{Reach,Observed,Clause,Step,Cover,Write}Examples` | 旧の定理の改名を使う所を直した。`Surface/CheckInferExamples` は L.06ap の確認の対象と重なる |
| `formal/README.md`・`formal/tests/refinement_type_audit.lean` | 公理の確かめの一覧が撤去した完全名を引いていた。`formal/` の直下と `formal/tests/` は依頼の追加の範囲（`formal/Benitoite/`）の外である |

## 旧の保証と新しい対応

旧の公開言明ごとに、新しい公開の言明と、資源を扱わない旧の模型での扱いを示す。旧の言明の内容は、どれも旧の関係 `Step`・`Steps` の補題として名前を改めて残した（`legacy_` で始まる。証明の本体は変えていない）。したがって旧の定理として証明されていた命題はどれも失われていない。新しい言明は、資源表を含む構成について同じ種類の結論を与え、資源を扱わない旧の模型では埋込みで旧の結論を構成の定理から取り出せる。

| 旧の保証（旧の完全名） | 新しい公開の言明 | 前提の違い | 資源を扱わない旧の模型 | 旧の命題の残り方 |
|---|---|---|---|---|
| 進行 `progress`（`ProgressStatement`） | `config_progress`（`ConfigProgressStatement`） | `CoreAssumptions`・`LegacyKinds` → `StatefulCoreAssumptions`。`LegacyKinds` は要らず、専用の二区分を持つ完成表にも適用できる | `ProgramGuarantees.legacy_progress`（`ConfigStep.to_legacy` で旧の一段へ戻す） | `legacy_progress` |
| 一段の保存 `preservation` | `config_preservation` | 同上（`LegacyKinds` は旧も要らない） | `ProgramGuarantees.legacy_preservation` | `legacy_preservation` |
| 列の保存 `steps_preservation` | `config_steps_preservation` | 同上 | `ProgramGuarantees.legacy_steps_preservation` | `legacy_steps_preservation` |
| 実行関数の健全性 `step_sound` | `config_step_sound`（`ConfigStepSoundStatement`）。同じ応答表から選ぶ版 `config_step_sound_selected` | `StepSelection` → `ConfigStepSelection` | 資源表に依らない状態では `configStep` が旧の `step` と一致する（`configStep_ordinary`） | `legacy_step_sound` |
| 開始の型付け `initial_typing` | `config_initial_typing`（空の資源表） | 同じ | 状態の成分 | `state_initial_typing` |
| エフェクトの健全性 `effect_soundness` | `config_effect_soundness`（`ConfigEffectSoundnessStatement`）と `config_effect_soundness_resources`（事象列は空、資源表は空のまま） | `StatefulCoreAssumptions` | `ProgramGuarantees.legacy_effect_soundness` | `legacy_effect_soundness` |
| ラムダ名を外した形 `effect_soundness_noLamNames` | `config_effect_soundness_noLamNames` | 同上 | 同じ開始の条件で上の行に帰着 | `legacy_effect_soundness_noLamNames` |
| 一段の対象健全性 `step_target_sound` | `config_step_target_sound`（`ConfigStepTargetStatement`） | `TargetAgreement` と `σ.Valid` が要らない | `ProgramGuarantees.legacy_step_target_sound`（`TargetAgreement`・`σ.Valid` なし） | `legacy_step_target_sound` |
| 到達先の対象健全性 `reachable_target_sound` | `config_reachable_target_sound` | `TargetAgreement` が要らない | `ProgramGuarantees.legacy_reachable_target_sound` | `legacy_reachable_target_sound` |
| 事象によらない形 `reachable_target_sound_event` | `config_reachable_target_sound_event` | 同上 | 到達先の行から IO の場合に帰着し、ほかの事象は対象を持たない | `legacy_reachable_target_sound_event` |
| 表層の `surface_effect_soundness` | `Surface.surface_config_effect_soundness` | `CoreAssumptions` → `StatefulCoreAssumptions` | 上のエフェクトの健全性の行 | `Surface.legacy_surface_effect_soundness` |
| 表層の `surface_target_sound` | `Surface.surface_config_target_sound`・`surface_config_target_sound_event` | `TargetAgreement` が要らない | 上の到達先の行 | `Surface.legacy_surface_target_sound` |
| 脱糖の型の保存 `Surface.desugar_typed` | 同じ言明（変更なし） | なし | — | — |
| 束 `ProgramGuarantees P B σ`・`program_guarantees` | `ProgramGuarantees P B σ reply`・`program_guarantees`（`MainConfigTheorems`。十一欄） | 上の各行 | `nonresource_guarantees` が束と旧の五つの結論を返す | `LegacyProgramGuarantees`・`legacy_program_guarantees` |
| 標準を含むプログラム `StandardModel.included_guarantees` | `StandardModel.included_guarantees`（完成した応答表 `completeResponses L T A reply` の構成の束） | 標準の名前の一覧の三つの等式と `CompletedResponseContract` を加える | — | `StandardModel.included_legacy_guarantees` |

新しい言明が旧の量化の範囲を全部は覆わない点は、再設計の案 A のとおりである。旧の言明は任意の旧の模型と資源表のない状態を量化し、解放後の Reader を正常に読む抽象の応答列なども許した。新しい言明は資源表を含む構成を量化するので、そうした応答列は対象外になる。資源を扱わない旧の模型（署名を持つ名前が資源の正規鍵でなく、専用の二区分を持たず、資源の不透明型が四資源の型でない表）については、`nonresource_guarantees` が旧の進行・保存・列の保存・エフェクトの健全性・到達先の対象健全性を、旧と同じ前提（`CoreAssumptions`・`TargetAgreement`）と上の三つの条件から、構成の定理だけを通して導く。旧の模型 `ExternalModels.model`・`ExternalModels.targets` がこの条件を満たす例を置いた。

## 置き換えた言明

| 撤去・改名した完全名（`Benitoite.Release.Refinement.` を省く） | 扱い |
|---|---|
| `ProgressStatement`・`PreservationStatement`・`StepsPreservationStatement`・`StepSoundStatement`・`InitialTypingStatement`・`EffectSoundnessStatement`・`StepTargetStatement`・`ReachableTargetStatement`・`ReachableTargetEventStatement` | 削除。旧の関係の補題は言明を本体に書く |
| `progress`・`preservation`・`steps_preservation`・`step_sound`・`step_target_sound`・`reachable_target_sound`・`reachable_target_sound_event` | `legacy_` を付けて改名（`MainTheorems`） |
| `initial_typing` | `state_initial_typing`（`config_initial_typing` の状態の成分） |
| `effect_soundness`・`effect_soundness_noLamNames` | `legacy_` を付けて改名（`MainEffects`） |
| `Surface.surface_effect_soundness`・`Surface.surface_target_sound` | `Surface.legacy_surface_effect_soundness`・`Surface.legacy_surface_target_sound` |
| `ProgramGuarantees`（旧）・`program_guarantees`（旧） | `LegacyProgramGuarantees`・`legacy_program_guarantees`。同じ名前は構成の束が使う |
| `StandardModel.included_guarantees`（旧） | `StandardModel.included_legacy_guarantees`。同じ名前は構成の束を返す系が使う |

公開の言明は `ConfigProgressStatement`・`ConfigPreservationStatement`・`ConfigStepsPreservationStatement`・`ConfigStepSoundStatement`・`ConfigEffectSoundnessStatement`・`ConfigStepTargetStatement`・`ConfigReachableTargetStatement`・`ConfigReachableTargetEventStatement` と、その束 `ProgramGuarantees` である。`legacy_progress` は従前どおり `Builtins.LegacyKinds` を要求する。

## 設計書の写し

- 01-12「実行の規則」: 観測できる振る舞いの列に解放の事象を加える数え方の参照を足した。
- 01-12「解放の枠と実行時エラーの継続：`with`」: 資源表と構成、明示の解放関数・要求の読取りの専用の規則、11 の IO の操作と自動解放の資源表の扱い、観測の列の規範（明示の呼出しは解放済みでも一件、自動解放は実際に解放を始めたときだけ一件）、一つのタスクの一回の呼出しの前後という対象の範囲、対応する Lean の構成子を書いた。δ が引数だけで決まる規範と「外部の状態の一部」の文は保った。自動解放の箇条は「自動解放」と明示した。
- 01-12「確かめる性質」: 言明の写しを `ConfigProgressStatement`・`ConfigEffectSoundnessStatement` に替え、状態付きの信頼条件、旧の関係の補題の地位、埋込み、`included_guarantees` の新しい前提と結論、旧の束を返す表層の系、表層の構成の系を書いた。性質 2・3 の読み替えに構成を足した。
- 07-04「証明する性質」「篩を含む形式化の範囲」「篩を含む形式化の信頼条件」「01-12 との対応」「形式化で仮定するもの」の該当の段落・表の行と、章の役割の表に、構成の言明・信頼条件・旧の関係の補題・埋込み・新しい章を写した。
- `formal/README.md` の説明と公理の確かめの一覧を新しい完全名に替えた。

## 完了条件と検査

Lean は作業木の `formal/` から、取りまとめの台本（作業木の `formal/` を別機へ送り、そこで `nice -n 10 lake <引数>` を走らせる）で実行した。下の表では台本の名前を `remote-lake` と書き、担当の名前の引数を省く。既定ビルドは `lakefile.toml` の `-M 12288` を使い、一つのファイルの検査にも `-M 12288` を付けた。`<tmp>` は担当の一時の置き場である。

| 完了条件 | 確かめた内容 |
|---|---|
| 旧言明を置換 | 旧の公開言明 9 件と旧の公開の定理名 12 件を環境から除いた（局所例1が 21 の完全名の不在を照合した）。公開の束 `ProgramGuarantees` の欄が構成の定理そのものであることを、局所例2が `rfl` で確かめた。`docs/archive` と改造の文書を除くリポジトリ全体で、撤去した完全名の参照は 0 件（`git grep`） |
| 新言明 | 上の「旧の保証と新しい対応」の表。束の進行は、資源表が空でない型付きの構成に `LegacyKinds` なしで適用できる（局所例3） |
| 非資源の埋込み | `ConfigStep.of_legacy`・`ConfigStep.to_legacy`・`ConfigSteps.of_legacy`・`ConfigSteps.to_legacy` で、旧の一段・列と構成の一段・列が、資源表を保って同じラベルで対応する。`Builtins.legacyStatefulCore` が状態付きの信頼条件を作り、`nonresource_guarantees` が構成の定理だけから旧の五つの結論を導く。`ExternalModels.model`・`ExternalModels.targets` への適用例を置いた。局所例4〜7で、埋込みの応答表が資源関数の応答を持たないこと、持ち上げて戻すと同じ終点になること、旧の自動解放が同じ解放の事象の構成の一段になること、専用の close の区分を持つ表が埋込みの条件を満たさないことを確かめた |
| 適用範囲 | 完成表への適用 `StandardModel.included_guarantees` は、標準の名前の一覧と `CompletedResponseContract` を前提に、完成した応答表の束を返す。仮定側の行の無い完成表で前提が同時に満たせる（`noAssumptions_responses`・`user_guarantees`。局所例8）。表層の検査の受理から完成表へ至る系は旧の関係の束のままである（「申し送り」） |
| 許可公理 | 下の A-L。許可外の公理と `sorryAx` は 0 件 |
| 01-12・07-04 の写し | 上の「設計書の写し」 |

| コマンド | 終了と出力 |
|---|---|
| `remote-lake build Benitoite.Release.Refinement.MainConfigTheorems` | 終了0。`Build completed successfully (865 jobs).`、`[remote-lake] sync=1s run=19s rc=0` |
| `remote-lake build`（1回目） | 終了1、`run=195s`。`StandardModelApplicationExamples.lean:167:88: unexpected identifier; expected '}'`。構造の値の欄を一行に並べた書き方の構文の誤りであり、欄を行ごとに分けて直した |
| `remote-lake build Benitoite.Release.Refinement.StandardModelApplicationExamples` | 終了0。`[remote-lake] sync=1s run=7s rc=0` |
| `remote-lake build`（2回目） | 終了0。`Build completed successfully (2627 jobs).`、`[remote-lake] sync=1s run=1879s rc=0`。記録の中の `declaration uses 'sorry'` と `sorryAx` は 0 件、`error` で始まる行と `✖` は 0 件である |
| `remote-lake env lean -M 12288 <tmp>/R50L06acChecks.lean`（2回目） | 終了0。`21 old public names absent`、`"8 main statement replacement checks"` と下記の A-L。`rg -c '^example ' <tmp>/R50L06acChecks.lean` は 7（ほかに `run_cmd` 一件）。誤りと警告は 0 件 |
| `git diff --check 28403c5712181c8f61dfd7ce19ef228371977707` | 終了0、出力なし。未追跡の新しい章と本記録の行末の空白は、`grep -c '[[:space:]]$'` で各 0 件 |

局所例の1回目は終了1であった。局所例5の資源表の型が推論できず、`(s', R).resources` の射影を解決できなかった。`R : ResourceState` と `Config.resources` を明示して直した。定理の言明と章は変えていない。

既定ビルドの2回目は 1879 秒かかり、依頼の補足の「一つのコマンドが20分を超えたら止める」の目安を超えた。`MainStatements` を変えたので、その下の 159 の章が作り直しになった。注記の「長いコマンドは背景で走らせ、完了の通知を待つ」に従い、止めずに完了を待った。

| 記録（台本と ssh の行を除く） | バイト数 | SHA-256 |
|---|---:|---|
| 既定ビルドの2回目 | 386812 | `18ea67476a34c3142eb457d4ac3d38b10269c915b93580d48abcc47d163692ec` |
| 局所例と A-L の出力 | 6073 | `d90a9f281027d3d809347d3964a4bc6f82301684d9f4c625a8c3f09aa4ba9262` |
| 局所例の入力（末尾に全文） | — | `ca98073f068a2adfd9f05187390c17844d793d1f5b5cd390f667cb8ffd90ca49` |

```sh
git diff 28403c5712181c8f61dfd7ce19ef228371977707 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

Rust の追加行の検査は終了1、該当0行であった。基準からの Rust のファイルの変更は 0 件なので、Rust の clippy と統合試験は走らせていない。作業末の work、sandbox の外の試験、全比較、独立レビューは未実施である（取りまとめが行う）。`formal/tests/refinement_type_audit.lean` は一覧を直したが、型の書き出しの実行は未実施である。最大常駐量は採取の割り当てがなく未取得である。

## 試験の作成時の関門

リポジトリに加えた Lean の例は、`MainConfigTheorems` の三つの `example`（`ExternalModels.model`・`ExternalModels.targets` の埋込み、専用の close の区分を持つ表の排除）、`StandardModelApplication` の三模型の構成の束の例、`StandardModelApplicationExamples` の構成の束と旧の束の例である。局所例8件は一時のファイルに置き、本記録の末尾に載せる。

| 問い | 回答 |
|---|---|
| 守る契約 | 公開の束が構成の定理そのものを集めること。資源を扱わない旧の模型では、構成の定理から旧の結論を取り出せること。完成表と旧の模型で前提が同時に満たせること |
| 検出する退行 | 旧の公開言明が戻る。束の欄が構成の定理と食い違う。埋込みの応答表が資源関数の応答を持つか、資源表を変える。完成表の束の前提が空疎になる |
| 既存の例が届かない理由 | 既存の例は旧の束を旧の模型と完成表に当てるだけで、構成の束・埋込み・仮定側の応答の契約を同時に満たす入力を持たなかった |
| 試験専用の差し込み口 | 不要。`Builtins.legacyResponses` は公開の定義であり、埋込みの定理と旧の模型の例が使う |

## A-L の出力

`remote-lake env lean -M 12288 <tmp>/R50L06acChecks.lean` の出力である。50宣言のうち、公理依存なしは `Builtins.legacyResponses` の1件で、残る49件は `[propext, Classical.choice, Quot.sound]` である。下は、Lean が長い行で折り返した公理の列を一行に戻したものである。

<details>
<summary>出力</summary>

```text
21 old public names absent
"8 main statement replacement checks"
'Benitoite.Release.Refinement.ConfigPreservationStatement' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStepsPreservationStatement' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_steps_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_initial_typing' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_step_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_effect_soundness_resources' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_effect_soundness_noLamNames' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_step_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_reachable_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_reachable_target_sound_event' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.program_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Builtins.legacyResponses' does not depend on any axioms
'Benitoite.Release.Refinement.ConfigStep.of_legacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.to_legacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigSteps.of_legacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigSteps.to_legacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Builtins.legacyStatefulCore' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.legacy_progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.legacy_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.legacy_steps_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.legacy_effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.legacy_step_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ProgramGuarantees.legacy_reachable_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.nonresource_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_steps_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_step_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.state_initial_typing' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_step_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_reachable_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_reachable_target_sound_event' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_effect_soundness_noLamNames' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.LegacyProgramGuarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.legacy_program_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.included_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.included_legacy_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.ApplicationExamples.noAssumptions_responses' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.ApplicationExamples.user_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.legacy_surface_effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.legacy_surface_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_config_effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_config_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_config_target_sound_event' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.desugar_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>

## 計画からのずれ

- 公開の束 `ProgramGuarantees` を、`MainConfigTargets`・`MainConfigStepSound` の後に置く新しい章 `MainConfigTheorems` に置いた。単位の行の `MainTheorems` は `MainEffects` 以降の章に import されるので、構成の章を import すると循環する。
- 旧の公開の定理は削除せず、言明を本体に書いて `legacy_` の名前の補題に改めた。構成の主定理の証明が資源表に依らない状態の一段にこれらを使い（L.06ab・L.06w の申し送り）、資源を扱わない旧の模型の埋込みも、これらと構成の定理の対応で述べるためである。旧の関係の進行の `LegacyKinds` の要求は変えていない。
- 旧の束を `LegacyProgramGuarantees` として残した。表層の検査の受理から完成表へ至る系（`Surface.surface_guarantees`・`linked_main`・`checkProgramAccepted_guarantees`・`checkProgramAccepted_main`）と区間の報告の接続（`IntervalReport.Connection`）が読むためである。これらを構成の束へ切り替えるには、仮定側の応答の契約 `CompletedResponseContract` と標準の名前の一覧の等式を前提に加える必要があり、実入口からその前提を供給するのは L.06an の割り当てである。
- 依頼の補足の「20分を超えたら止める」の目安を、既定ビルドの一回が超えた（上記）。

## 申し送り

- L.06an：`Surface.surface_guarantees`・`linked_main`・`MainGuarantees`・`checkProgramAccepted_guarantees`・`checkProgramAccepted_main`（`SurfaceLibrary`）は、旧の関係の束 `LegacyProgramGuarantees` を返す。本単位で触ったのは、型の名前、`StandardModel.included_legacy_guarantees` の呼出し、説明の一文だけである。`checkCanonical_complete_sound`・`checkCanonical_resource_sound` は、`StandardModel.included_guarantees`（完成した応答表の構成の束）へ接続できる。`Surface/PredicateProgramObservations` は `checkProgramAccepted_main` の旧の関係の結論を読む（L.06v・L.06v2 が申し送った、実入口の構成版と同じ論点である）。
- 区間（R50.13・R50.16b など）：`IntervalReport.Connection.normal` は `LegacyProgramGuarantees` と旧の `Steps` を読む。構成へ切り替えるときは、`ProgramGuarantees.steps_preservation` と `ConfigSteps` を使える。資源を扱わない入力なら、`ConfigSteps.of_legacy` で旧の列を持ち上げられる。
- L.06ap：公理監査の対象に、本記録の A-L の 50 宣言（特に `program_guarantees`・`nonresource_guarantees`・`StandardModel.included_guarantees`・`config_preservation`・`config_steps_preservation`・`config_effect_soundness_noLamNames`）を完全名で加える。`Surface/CheckInferExamples` は、旧の関係の `legacy_effect_soundness` を読むよう改名だけを直した。旧の模型の例の章（`EffectSoundnessExamples`・`RangeProgramExamples`・`OperationRangeExamples`・`SurfaceTarget*Examples`）は旧の関係の補題を使い続けており、構成の例へ移すかは決まっていない。移すときは `nonresource_guarantees` か `ExternalModels.*_stateful` を使える。
- L.06ao：観測の列の規範の文は、01-12「解放の枠と実行時エラーの継続：`with`」に写した。`resource-trace-v1` の比較はこの文を引ける。
- 取りまとめ：`formal/tests/refinement_type_audit.lean` は、旧の完全名の `#print axioms` を新しい完全名に替えたが、型の書き出しは実行していない。07-04「篩を含む形式化の範囲」には、旧の束を前提にした例の章の記述（`SurfaceMainExamples`・`SurfaceCheckedMainExamples` の「主定理の前提を満たす」など）が残る。L.06an で表層の系を切り替えるときに合わせて直す必要がある。

## 局所例と A-L の再現

次のコードを `R50L06acChecks.lean` に保存し、上記の `remote-lake env lean -M 12288` に渡す。

<details>
<summary>R50L06acChecks.lean</summary>

```lean
import Lean
import Benitoite.Release.Refinement.MainConfigTheorems
import Benitoite.Release.Refinement.StandardModelApplicationExamples
import Benitoite.Release.Refinement.SurfaceConfigMain

open Lean Elab Command

namespace Benitoite.Release.Refinement
noncomputable section

-- 1. 旧の公開言明と旧の公開の定理名は環境に無い。
run_cmd do
  let env ← getEnv
  let removed : List Name := [
    `Benitoite.Release.Refinement.ProgressStatement,
    `Benitoite.Release.Refinement.PreservationStatement,
    `Benitoite.Release.Refinement.StepsPreservationStatement,
    `Benitoite.Release.Refinement.StepSoundStatement,
    `Benitoite.Release.Refinement.InitialTypingStatement,
    `Benitoite.Release.Refinement.EffectSoundnessStatement,
    `Benitoite.Release.Refinement.StepTargetStatement,
    `Benitoite.Release.Refinement.ReachableTargetStatement,
    `Benitoite.Release.Refinement.ReachableTargetEventStatement,
    `Benitoite.Release.Refinement.progress,
    `Benitoite.Release.Refinement.preservation,
    `Benitoite.Release.Refinement.steps_preservation,
    `Benitoite.Release.Refinement.step_sound,
    `Benitoite.Release.Refinement.initial_typing,
    `Benitoite.Release.Refinement.effect_soundness,
    `Benitoite.Release.Refinement.effect_soundness_noLamNames,
    `Benitoite.Release.Refinement.step_target_sound,
    `Benitoite.Release.Refinement.reachable_target_sound,
    `Benitoite.Release.Refinement.reachable_target_sound_event,
    `Benitoite.Release.Refinement.Surface.surface_effect_soundness,
    `Benitoite.Release.Refinement.Surface.surface_target_sound]
  for n in removed do
    if env.contains n then throwError m!"old public name remains: {n}"
  logInfo m!"{removed.length} old public names absent"

-- 2. 公開の束の欄は、構成の言明そのものである。
example {P B σ reply} (hP : P.WellFormed) (hPB : P.WellTyped B) (hdecl : P.EffectsOk B)
    (hB : B.StatefulCoreAssumptions P reply) :
    (program_guarantees hP hPB hdecl hB σ).progress = config_progress P B σ reply hP hPB hdecl hB ∧
    (program_guarantees hP hPB hdecl hB σ).effect_soundness = config_effect_soundness P B σ reply hP hPB hdecl hB ∧
    (program_guarantees hP hPB hdecl hB σ).reachable_target_sound =
      config_reachable_target_sound P B σ reply hP hPB hdecl hB := ⟨rfl, rfl, rfl⟩

-- 3. 公開の束の進行は、資源表が空でない型付きの構成にも適用できる（旧進行の LegacyKinds を要求しない）。
example {P B σ reply} (g : ProgramGuarantees P B σ reply) (s : State) (R : ResourceState)
    (typed : ConfigTy P B σ (s, R)) :
    s.Final ∨ ∃ l c', ConfigStep P B σ reply (s, R) l c' := g.progress _ typed

-- 4. 埋込みの応答表は資源関数の応答を持たない。
example (B : Builtins) b ts es rs ws R out err R' :
    ¬ B.legacyResponses.resourceResponse b ts es rs ws R out err R' := id

-- 5. 旧の関係の一段を構成へ持ち上げて戻すと、同じ終点の状態と資源表を得る。
example {P B σ s label s'} {R : ResourceState} (pure : B.PureResourceFree) (step : Step P B σ s label s') :
    Step P B σ s label s' ∧ Config.resources (s', R) = R :=
  (ConfigStep.of_legacy (R := R) pure step).to_legacy

-- 6. 旧の自動解放の一段は、同じ解放の事象を持つ構成の一段になる。
example {P B σ q w v k μ R} (pure : B.PureResourceFree) (view : q.view = .ret w)
    (released : B.releaseResponse v none) :
    ConfigStep P B σ B.legacyResponses (.run q (.release v :: k) μ, R)
      (some (.release v none)) (.run (Closure.pure (.ret w)) k μ, R) :=
  ConfigStep.of_legacy pure (.E_Release view released)

-- 7. 専用の close の区分を持つ表は、埋込みの条件を満たさない。
example {B : Builtins} {sg : PrimSig} (sig : B.sig "Network.Http.closeExchange" = some sg)
    (kind : sg.kind = .resourceClose) : ¬ B.LegacyKinds :=
  fun legacy => (legacy _ _ sig).1 kind

-- 8. 仮定側の行の無い完成表で、構成の束と旧の関係の束を同時に得る。
example (reply : Builtins.StatefulResponses) (σ : PathEnv) :
    ProgramGuarantees (StandardModel.ApplicationExamples.userProgram StandardModel.positiveExternals)
      (StandardModel.complete StandardModel.nameLists
        (StandardModel.ApplicationExamples.userData StandardModel.positiveExternals)
        StandardModel.ApplicationExamples.noAssumptions) σ
      (StandardModel.completeResponses StandardModel.nameLists
        (StandardModel.ApplicationExamples.userData StandardModel.positiveExternals)
        StandardModel.ApplicationExamples.noAssumptions reply) :=
  StandardModel.ApplicationExamples.user_guarantees _ StandardModel.positive_wf reply σ

#eval "8 main statement replacement checks"

end
end Benitoite.Release.Refinement

#print axioms Benitoite.Release.Refinement.ConfigPreservationStatement
#print axioms Benitoite.Release.Refinement.ConfigStepsPreservationStatement
#print axioms Benitoite.Release.Refinement.config_preservation
#print axioms Benitoite.Release.Refinement.config_steps_preservation
#print axioms Benitoite.Release.Refinement.config_initial_typing
#print axioms Benitoite.Release.Refinement.config_progress
#print axioms Benitoite.Release.Refinement.config_step_sound
#print axioms Benitoite.Release.Refinement.config_effect_soundness
#print axioms Benitoite.Release.Refinement.config_effect_soundness_resources
#print axioms Benitoite.Release.Refinement.config_effect_soundness_noLamNames
#print axioms Benitoite.Release.Refinement.config_step_target_sound
#print axioms Benitoite.Release.Refinement.config_reachable_target_sound
#print axioms Benitoite.Release.Refinement.config_reachable_target_sound_event
#print axioms Benitoite.Release.Refinement.ProgramGuarantees
#print axioms Benitoite.Release.Refinement.program_guarantees
#print axioms Benitoite.Release.Refinement.Builtins.legacyResponses
#print axioms Benitoite.Release.Refinement.ConfigStep.of_legacy
#print axioms Benitoite.Release.Refinement.ConfigStep.to_legacy
#print axioms Benitoite.Release.Refinement.ConfigSteps.of_legacy
#print axioms Benitoite.Release.Refinement.ConfigSteps.to_legacy
#print axioms Benitoite.Release.Refinement.Builtins.legacyStatefulCore
#print axioms Benitoite.Release.Refinement.ProgramGuarantees.legacy_progress
#print axioms Benitoite.Release.Refinement.ProgramGuarantees.legacy_preservation
#print axioms Benitoite.Release.Refinement.ProgramGuarantees.legacy_steps_preservation
#print axioms Benitoite.Release.Refinement.ProgramGuarantees.legacy_effect_soundness
#print axioms Benitoite.Release.Refinement.ProgramGuarantees.legacy_step_target_sound
#print axioms Benitoite.Release.Refinement.ProgramGuarantees.legacy_reachable_target_sound
#print axioms Benitoite.Release.Refinement.nonresource_guarantees
#print axioms Benitoite.Release.Refinement.legacy_progress
#print axioms Benitoite.Release.Refinement.legacy_preservation
#print axioms Benitoite.Release.Refinement.legacy_steps_preservation
#print axioms Benitoite.Release.Refinement.legacy_step_sound
#print axioms Benitoite.Release.Refinement.state_initial_typing
#print axioms Benitoite.Release.Refinement.legacy_step_target_sound
#print axioms Benitoite.Release.Refinement.legacy_reachable_target_sound
#print axioms Benitoite.Release.Refinement.legacy_reachable_target_sound_event
#print axioms Benitoite.Release.Refinement.legacy_effect_soundness
#print axioms Benitoite.Release.Refinement.legacy_effect_soundness_noLamNames
#print axioms Benitoite.Release.Refinement.LegacyProgramGuarantees
#print axioms Benitoite.Release.Refinement.legacy_program_guarantees
#print axioms Benitoite.Release.Refinement.StandardModel.included_guarantees
#print axioms Benitoite.Release.Refinement.StandardModel.included_legacy_guarantees
#print axioms Benitoite.Release.Refinement.StandardModel.ApplicationExamples.noAssumptions_responses
#print axioms Benitoite.Release.Refinement.StandardModel.ApplicationExamples.user_guarantees
#print axioms Benitoite.Release.Refinement.Surface.legacy_surface_effect_soundness
#print axioms Benitoite.Release.Refinement.Surface.legacy_surface_target_sound
#print axioms Benitoite.Release.Refinement.Surface.surface_config_effect_soundness
#print axioms Benitoite.Release.Refinement.Surface.surface_config_target_sound
#print axioms Benitoite.Release.Refinement.Surface.surface_config_target_sound_event
#print axioms Benitoite.Release.Refinement.Surface.desugar_typed
```

</details>
