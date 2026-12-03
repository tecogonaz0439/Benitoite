# R50-L.06v2 の結果

ブランチは `m014/r50-l.06v2`、基準 B_WORK は `2550746238226dad1c3a2c26f41cf46ee05d1264`（L.06v の取り込み）である。担当は Claude（Opus）のサブエージェントである。Lean の検査は手元で走らせず、取りまとめの台本で推論サーバの写しの `formal/` で実行した。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| [Surface/PredicateSimulationTraces.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationTraces.lean) | 少なくとも一段を持つ旧規則の有限列 `Trace.StepsPlus` と、対応先の段の列を返す一段の模倣 `Trace.StrictForward`、`StrictForward.forward`（旧の `Trace.Forward` を与える）を加えた |
| [Surface/PredicateSimulationInvariant.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationInvariant.lean) | `ForwardResult` と `BackwardResult` の進みの欄を、到達 `Descends` から段の列 `Trace.StepsPlus` へ替えた。構成する側の証明を合わせて直した |
| [Surface/PredicateSimulationScalarSteps.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationScalarSteps.lean) | `ScalarPhase.forward` の進みの欄を同じく替えた |
| [Surface/PredicateSimulationForward.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationForward.lean)・[Backward.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationBackward.lean) | `Setting.strictForward`・`Setting.strictBackward` を加え、`Setting.forward`・`Setting.backward` はそれから得る形にした。両者の言明は変えていない |
| [Surface/PredicateSimulationConfig.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationConfig.lean) | 構成の一段の模倣 `ConfigTrace.Forward`、応答を読む段の進み `ReplyProgress`、旧規則の段の列からの持ち上げ `forward_of_strict`、停止・非停止・無限列の構成版（`accessible`・`divergence`・`infinite`・`diverging_prefixes`）と `InvariantRel.config_divergence` を加えた |
| [Surface/PredicateSimulationConfigReplies.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationConfigReplies.lean)（新規） | 実際の篩の設定での応答を読む段の両向きの対応、IO の正常値の生成名の条件と完成表からの供給、状態付きの解放の値の一致、設定の構成版の観測・効果・停止・非停止・無限列 |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | 新しい章の import を `PredicateSimulationConfig` の次に一行加えた |
| 本記録 | 新規 |

## 編集の範囲の追加

| ファイル | 理由 |
|---|---|
| `Surface/PredicateSimulationTraces.lean`・`Invariant.lean`・`ScalarSteps.lean`・`Forward.lean`・`Backward.lean` | 停止・非停止の構成版には、旧の一段の模倣が返す対応先の列が少なくとも一段を持つことを、段ごとのラベルとともに得る必要がある。旧の `Descends` は段のラベルを持たないので、資源表を読まない段に限るという条件を各段へ渡せない。進みの欄を段の列に替え、旧の `Trace.Forward` は `StrictForward.forward` で同じ言明のまま得る。判定・主な定理の言明・利用者が書ける形・交換の形は変えていない |
| `StandardModelComposedRows` の import（新しい章から） | 有効な表の署名の区分を、合成表の行の署名の補題（`Primitive.signatureWith_eq`）で読むため |

後の単位の行の「編集」と重なる箇所はない。並行する L.06aa・ad・i2・j2・R50.08d の対象（`MainTargets`・`SurfaceMain` など）は触っていない。

## 契約に足した欄と供給元

足した欄は一つである。`Builtins.StatefulResponseContract` には足さず、完成表の仮定側の契約 `CompletedResponseContract` を拡張した構造 `NamedCompletedResponseContract` の欄 `io_names` とした。

| 欄 | 内容 | 旧の対応 | 供給元 |
|---|---|---|---|
| `NamedCompletedResponseContract.io_names` | 仮定側の名前（`ioNames` か `stateNames`）の状態付きの IO 応答の正常値は、組込み名を含まない（`valueNames v = []`） | 旧の `active_io_noMint`（有効な表の IO 応答の正常値は、どの鍵の一覧も避ける）と同じ内容 | 仮定側の名前は欄そのもの。合成側の非資源 IO は合成表の行の応答から `fixed_io_noMint` で示した（`completeResponses_namesFree`） |

篩の模倣が使う条件は `ReplyNamesFree reply`（どの名前の状態付きの IO 応答の正常値も組込み名を含まない）であり、`completeResponses_namesFree` が、完成表の応答 `completeResponses L T A reply` について、拡張した契約と `L.io = ioNames`・`L.state = stateNames` からこれを与える。`ReplyNamesFree` は「どの鍵の一覧も避ける」と同値であり、旧の条件より強くない。

`StatefulResponseContract` に足さなかった理由は次のとおりである。この契約は `StatefulCoreAssumptions` の欄として主な定理の仮定に入っており、欄を足すと主な定理の仮定が強くなる。また、任意の表 `B` から状態付きの応答を作る `ScopeModels.statefulCore` は、`B.ioResponse` の結果について何も知らないので欄を供給できない。

明示 close と要求取得の応答については欄を足していない。有効な表（篩の設定の両側の表）は普通の資源関数の区分を持たない（`active_resource_free`）ので、これらの段は両側で起きない。

## 加えた定義と定理

### 応答を読む段の対応（`Surface.PredicateSimulation`）

| 完全名 | 内容 |
|---|---|
| `Setting.replyForward` | 元の状態の応答を読む段（ハンドラのない IO・失敗・終了、先頭の解放の枠の四規則）は、対応先の同じ応答を読む一段に対応する。対応先の型付けは `ConfigTyE.step_preserved` で、資源表の整形式 `ResourceWF` は不変条件 `Inv` として保つ |
| `Setting.replyBackward` | 対応先の状態の応答を読む段は、元の状態の管理用の段の後の同じ応答を読む一段に対応する。元の側は少なくとも一段を進む |
| `ReplyNamesFree`・`ReplyNamesFree.avoid`・`names_nil_of_avoid` | IO の正常値の生成名の条件と、その生成名の不在への読み替え |
| `NamedCompletedResponseContract`・`completeResponses_namesFree` | 前節の契約の欄と、完成表からの供給 |
| `stateful_release_inputs_equal`・`run_release_value`・`stopped_release_value` | 対応先の解放の枠の資源値が資源の型に型付けられていれば、元の値も同じ値である。旧の `active_release_inputs_equal` に当たる |
| `reads_not_independent`・`reads_app_kind`・`reads_pure_app`・`reads_not_internal`・`reads_not_handled`・`SplitAt.not_noHandler` | 応答を読む位置の分類 |
| `active_resource_free`・`overlay_row_signature`・`overlay_row_pure` | 有効な表に普通の資源関数の区分がないこと、生成行の署名が純粋であること |

非公開の補助は、応答を読む位置の状態の対応の形（`StateRel.reads_plain`・`reads_run`・`reads_error`・`reads_exit` と、逆向きの `_back`）、閉包の対応と view（`ClosedCode.prim_view`・`ret_view`・`escape_view` と逆向き）、継続の先頭の解放の枠（`ContRel.release_left`・`release_right`）、公開判定と管理用の段が応答を読まないこと（`ScalarPhase.not_reads`・`AdministrativeStep.not_reads`）である。

### 停止・非停止・無限列の構成版（`Surface.PredicateSimulation.ConfigTrace`）

| 完全名 | 内容 |
|---|---|
| `Forward`・`Forward.finiteForward`・`Forward.mono`・`Forward.flip`・`Lift.flip`・`Lift.unflip` | 構成の一段の模倣。対応先は少なくとも一段の構成の到達 `ConfigDescends` を進むか、止まって元の順位が減る |
| `ReplyProgress`・`ReplyProgress.replyForward` | 応答を読む段の対応に、対応先の進みを加えた条件。L.06v の `ReplyForward` を与える |
| `descends_after`・`descends_of_plus` | 構成の段の後の有限列と、資源表を読まない事象の旧規則の段の列から、構成の到達を得る |
| `forward_of_strict` | 旧規則の段の列を返す模倣と応答を読む段の進みから、構成の模倣を得る |
| `accessible`・`divergence`・`infinite`・`diverging_prefixes` | 旧の `Trace.accessible`・`divergence`・`infinite`・`diverging_prefixes` の構成版 |

`InvariantRel.config_divergence` は、両向きの `StrictForward` と `ReplyProgress` から、同じ始点の資源表について非停止・無限の実行・同じ有限の事象列の後の非停止の同値を与える。

### 篩の設定の構成版の結果

| 完全名 | 内容 |
|---|---|
| `Setting.config_observations` | 全事象列、正常値・失敗・終了の同じ観測、終端の資源表の同値 |
| `Setting.config_effects` | 前項に事象の効果の被覆を加えた同値 |
| `Setting.config_divergence` | 非停止、各段のラベルを持つ無限の実行、同じ有限の事象列の後の非停止の同値 |

三つの前提は、篩の設定、対応先の表の状態付きの信頼条件 `StatefulCoreAssumptions`、`ReplyNamesFree`、元の表の `PureResourceFree`、始点の対応と始点の資源表の整形式である。対応先の表の `PureResourceFree` は状態付きの信頼条件から得る。

## 旧の篩の模倣の結果と構成版の対応

| 旧の結果 | 構成版 | 追加の前提 |
|---|---|---|
| `Trace.finite`（有限列） | `ConfigTrace.finite`（L.06v）、`Forward.finiteForward` | なし |
| `Trace.observations`・`InvariantRel.observations`（観測） | `ConfigTrace.observations`・`InvariantRel.config_observations`（L.06v）、`Setting.config_observations` | 状態付きの信頼条件、`ReplyNamesFree`、元の表の `PureResourceFree`、始点の `ResourceWF` |
| `Trace.effects`・`InvariantRel.effects`（効果） | `ConfigTrace.effects`・`InvariantRel.config_effects`（L.06v）、`Setting.config_effects` | 同上 |
| `Trace.accessible`（停止） | `ConfigTrace.accessible` | なし（構成の模倣 `Forward` を受け取る） |
| `Trace.divergence`（非停止） | `ConfigTrace.divergence`、`InvariantRel.config_divergence`、`Setting.config_divergence` の第一項 | 観測と同じ |
| `Trace.infinite`（無限列） | `ConfigTrace.infinite`、`Setting.config_divergence` の第二項 | 同上 |
| `Trace.diverging_prefixes` | `ConfigTrace.diverging_prefixes`、`Setting.config_divergence` の第三項 | 同上 |
| `Setting.forward`・`Setting.backward` | 応答を読まない段は `Setting.strictForward`・`strictBackward` を `forward_of_strict` で持ち上げる。応答を読む段は `Setting.replyForward`・`replyBackward` | 同上 |
| `response_io`・`response_io_error`・`response_exit` と逆向き | `Setting.replyForward`・`replyBackward` の `E_IO`・`E_IOErr`・`E_Exit` の場合 | 同上 |
| `response_release` 系と逆向き（八規則ずつ） | 同じく `E_Release`・`E_EscRel`・`E_ErrRel`・`E_ExitRel` の場合。構成の規則は失敗の有無を応答の結果で分けるので四規則になる | 同上 |
| `active_io_noMint` | `ReplyNamesFree`（完成表では `completeResponses_namesFree`） | 仮定側の名前は契約の欄 `io_names` |
| `active_io_inputs_equal` | 同じ補題を対応先の型付けで使う | なし |
| `active_release_inputs_equal`・`_right` | `stateful_release_inputs_equal` | なし（対応先の型付けから得る） |
| `PredicateProgramSemantics.observations_preserved`（実入口） | 未実施（申し送り） | — |

## 完了条件と検査

| 完了条件 | 確かめた内容 |
|---|---|
| (a) 応答の後の対応先の型付け | `Inv` を対応先の `ResourceWF` とし、`Setting.replyForward`・`replyBackward` が `ConfigTyE.step_preserved` で対応先の終点の型付けと資源表の整形式を保つ |
| (b) 状態付きの応答の結果の生成名の不在 | `ReplyNamesFree` と `NamedCompletedResponseContract.io_names`。完成表からの供給は `completeResponses_namesFree` |
| (c) 状態付きの解放の値の一致 | `stateful_release_inputs_equal` |
| 2. 停止・非停止・無限列の構成版 | `ConfigTrace.accessible`・`divergence`・`infinite`・`diverging_prefixes`、`InvariantRel.config_divergence`、`Setting.config_divergence` |
| 3. 旧の結果の表 | 前節の表。実入口の一行を除き全て構成版がある |
| 既存の結果 | `Setting.forward`・`Setting.backward` と旧の観測・効果・無限列の言明は変えていない。既定ビルドで全章が通った |


Lean は作業木の `formal/` から、取りまとめの台本（`formal/` を推論サーバの写しへ送り、そこで `nice -n 10 lake <引数>` を走らせる）で実行した。下の表では台本の名前を `remote-lake` と書き、担当の名前の引数を省く。既定ビルドは `lakefile.toml` の `-M 12288` を使い、一つのファイルの検査にも `-M 12288` を付けた。`<tmp>` は担当の一時の置き場である。

| コマンド | 終了と出力 |
|---|---|
| `remote-lake build`（作業の開始時、基準版） | 終了0。`Build completed successfully (2591 jobs).`（所要 1379 秒、初回の増分ビルド） |
| `remote-lake build Benitoite.Release.Refinement.Surface.PredicateSimulationConfigReplies`（最終） | 終了0。`Build completed successfully (1113 jobs).`。この章の警告は0件 |
| `remote-lake env lean -M 12288 <tmp>/R50L06v2Checks.lean`（最終） | 終了0。`"7 predicate simulation configuration checks"` と下記の A-L の出力。`rg -c '^example ' <tmp>/R50L06v2Checks.lean` は `7` |
| `remote-lake build` | 終了0。`Build completed successfully (2592 jobs).`。基準版の2591ジョブに新しい章が一つ加わった。記録の中の `declaration uses 'sorry'` と `sorryAx` は0件、`✖` と `error` で始まる行は0件、`⚠` の行は112件で基準版の記録と同数である |
| `git diff --check` | 終了0、出力なし。未追跡の新しい章の行末の空白は `grep -c '[[:space:]]$'` で0件 |

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| 最終の既定ビルド | 382751 | `c963de43f51af337a2013c3f15086a677b64ff8424455d3ad2b5278119b0d30c` |
| 局所例の入力（末尾に全文） | — | `e9ee03b511a0bf07eb9257524786438f05229d6ae51b765c73f30dc10f14c1bd` |

新しい章の単独のビルドは、初回から三回、次の誤りで終了1となり、直して通した。定理の言明は変えていない。

- 戻り値の型が暗黙の引数を持つ全称（`Forward`・`StrictForward`・`ReplyProgress`）の定理を、型を書かずに `have` に置くか、適用の結果にドット記法を続けたため、暗黙の引数が展開された。型を明示し、`Trace.StrictForward.forward setting.strictForward` のように名前で呼ぶ形にした。
- `public` が予約語であった。補助の名前を `isPublic` に替えた。
- `injection` の結果に `Closure.capture` の射影が残り、書き換えが一致しなかった。`simp only [Closure.capture]` で簡約した。
- 構成の型付けの匿名構成子で、始点の構成を推論できなかった。`show ConfigTyE ... (t, R)` で型を与えた。
- 解放の結果で分岐する終点の生成名の不在を、分岐の前に匿名構成子で与えていた。解放の結果で場合分けしてから与えた。
- `if_pos` など三つの補題が非推奨であった。`ite_eq_left_of_eq_true`・`ite_eq_right_of_eq_false` に替えた。

Rust のファイルの変更は0件なので、Rust の clippy と統合試験は走らせていない。

## 試験の作成時の関門

リポジトリの試験の追加・変更は0件である。局所例は一時のファイルに置き、再現の入力を本記録の末尾に載せる。

| 局所例 | 守る境界 | 検出する退行 | 既存の例が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| 1 段の列 | 少なくとも一段の列が旧の到達と有限列を与える | 進みの欄の置き換えで旧の結果が得られなくなる | 新しい定義である | 不要 |
| 2 旧の模倣 | 旧の `Setting.forward` の言明が段の列を返す模倣から得られる | 既存の言明の変化 | 既存の例は言明だけを使う | 不要 |
| 3 応答を読む段 | 実際の設定で L.06v の `ReplyForward` を両向きに供給できる | 前提の形が実際の設定と合わない | L.06v では等しさの対応でしか供給していない | 不要 |
| 4 解放の値 | 資源の型の値の対応は等しさに限る | 対応先の型付けだけで値の一致を得られない | 新しい補題である | 不要 |
| 5 生成名の条件 | 正常値が定数だけの応答は条件を満たす | 条件が満たせない形で書かれる | 新しい条件である | 不要 |
| 6 資源関数の区分 | 有効な表に要求取得の区分がない | 明示 close・要求取得の段を見落とす | 新しい補題である | 不要 |
| 7 設定の構成版 | 空の資源表からの無限の実行と観測の同値 | 停止・非停止の構成版が実際の設定で閉じない | 新しい結果である | 不要 |

## A-L の出力

`remote-lake env lean -M 12288 <tmp>/R50L06v2Checks.lean` の出力の要点である。30宣言のうち、`ReplyNamesFree` が `[propext]` のみ、残る29件が `[propext, Classical.choice, Quot.sound]` である。公理に依存しない宣言は0件、許可外の公理と `sorryAx` は各0件である。

## 計画からのずれと申し送り

- 旧の `ForwardResult`・`BackwardResult`・`ScalarPhase.forward` の進みの欄を、到達 `Descends` から段の列 `Trace.StepsPlus` に替えた（「編集の範囲の追加」）。L.06v は既存の章を書き換えない方針だったが、停止・非停止の構成版にはこの情報が要る。旧の `Setting.forward`・`Setting.backward` は同じ言明のまま `StrictForward.forward` で得る。
- 契約の欄は `StatefulResponseContract` ではなく、`CompletedResponseContract` を拡張した `NamedCompletedResponseContract` に置いた（「契約に足した欄と供給元」）。`CompletedResponseContract` そのものに欄を移すかは取りまとめの判断を要する。移す場合は、`valueNames` を核の章へ移す必要がある。
- 篩の設定の構成版の結果は、元の表の `PureResourceFree` を前提に取る（L.06v の `InvariantRel.config_observations` と同じ）。元の表が有効な表であることから導けるかは確かめていない。生成行の名前（`%Predicate.` で始まる）が資源の正規鍵でないことと、対応先の表の `PureResourceFree` から導ける見込みである。
- 実入口（`PredicateProgramSemantics.observations_preserved`）の構成版は置いていない。置くには、元の表の `PureResourceFree`、完成表の状態付きの信頼条件（`completion_stateful_core`。`L.io = ioNames` などの前提が加わる）と `NamedCompletedResponseContract`、始点の `ResourceWF` を実入口の前提へ足す。割り当てる単位は取りまとめの判断を要する。
- 作業末の work、全比較、独立レビューは未実施である。最大常駐量は採取の割り当てがなく未取得である。

## 局所例と A-L の再現

次のコードを `R50L06v2Checks.lean` に保存し、上記の `remote-lake env lean -M 12288` に渡す。

<details>
<summary>R50L06v2Checks.lean</summary>

```lean
import Lean
import Benitoite.Release.Refinement.Surface.PredicateSimulationConfigReplies

namespace Benitoite.Release.Refinement.Surface.PredicateSimulation
noncomputable section
open PredicateGeneratedNames

-- 1. 少なくとも一段の列は、旧の到達を与え、一段からも作れる。
example {P B σ s label t} (step : Step P B σ s label t) :
    SafeCheckErasure.Descends P B σ t s ∧ Steps P B σ s label.toList t :=
  ⟨(Trace.StepsPlus.one step).descends, (Trace.StepsPlus.one step).steps⟩

-- 2. 旧の篩の模倣は、段の列を返す模倣から得られ、同じ言明のままである。
example {source rows config P Q σ effect} [StandardModel.RowLookup config.builtins]
    [StandardModel.RowEnv Q (responseTable config rows)] (setting : Setting source rows config P Q σ) :
    Trace.Forward P config.builtins Q (responseTable config rows) σ
      (InvariantRel source rows Q (responseTable config rows) σ effect) (administrativeRank source) :=
  Trace.StrictForward.forward (setting.strictForward (effect := effect))

-- 3. 応答を読む段の両向きの進みは、L.06v の応答を読む段の対応を与える。
example {source rows config P Q σ effect reply} [StandardModel.RowLookup config.builtins]
    (setting : Setting source rows config P Q σ)
    (stateful : (responseTable config rows).StatefulCoreAssumptions Q reply) (names : ReplyNamesFree reply)
    (sourcePure : config.builtins.PureResourceFree) :
    ConfigTrace.ReplyForward P config.builtins Q (responseTable config rows) σ reply reply
        (InvariantRel source rows Q (responseTable config rows) σ effect) (ResourceWF Q (responseTable config rows)) ∧
      ConfigTrace.ReplyForward Q (responseTable config rows) P config.builtins σ reply reply
        (fun t s => InvariantRel source rows Q (responseTable config rows) σ effect s t)
        (ResourceWF Q (responseTable config rows)) :=
  ⟨ConfigTrace.ReplyProgress.replyForward (setting.replyForward stateful names),
    ConfigTrace.ReplyProgress.replyForward (setting.replyBackward stateful names sourcePure)⟩

-- 4. 解放の枠の資源値が資源の型なら、対応の両辺は同じ値である。
example {source rows P B Ψ v} (n : Nat)
    (typed : HasTypeV P B Ψ [] [] [] (.const (.opaque "File.Reader" n)) (.opaque "File.Reader" (.fixed .top)))
    (related : Value source rows v (.const (.opaque "File.Reader" n))) : v = .const (.opaque "File.Reader" n) :=
  stateful_release_inputs_equal typed related

-- 5. 正常値を返さない応答と、組込み名を含まない値だけを返す応答は、生成名の条件を満たす。
example : ReplyNamesFree ⟨fun _ _ _ _ _ _ _ _ _ => True,
    fun _ _ _ _ _ out _ _ => ∀ v, out = .val v → v = .const .unit, fun _ _ _ _ => True⟩ := by
  intro b ts es ws R v obs R' response
  rw [response v rfl]
  rfl

-- 6. 有効な表には普通の資源関数の区分がない。
example {config : Check.BuiltinSource} {name signature} (active : CheckPreparation.enabled config = true)
    (found : config.builtins.sig name = some signature) : signature.kind ≠ .resourceRequest :=
  (active_resource_free active found).2

-- 7. 篩の設定の構成版の停止・非停止・無限列と有限観測。
example {source rows config P Q σ effect reply first second} [StandardModel.RowLookup config.builtins]
    [StandardModel.RowEnv Q (responseTable config rows)] (setting : Setting source rows config P Q σ)
    (stateful : (responseTable config rows).StatefulCoreAssumptions Q reply) (names : ReplyNamesFree reply)
    (sourcePure : config.builtins.PureResourceFree)
    (related : InvariantRel source rows Q (responseTable config rows) σ effect first second) :
    ((∃ labels, InfiniteConfigExecution P config.builtins σ reply (first, ResourceState.empty) labels) ↔
      (∃ labels, InfiniteConfigExecution Q (responseTable config rows) σ reply (second, ResourceState.empty) labels)) ∧
    (∀ events observation final,
      (∃ last, ConfigSteps P config.builtins σ reply (first, ResourceState.empty) events last ∧
          terminal source rows last.state = some observation ∧ last.resources = final) ↔
        (∃ last, ConfigSteps Q (responseTable config rows) σ reply (second, ResourceState.empty) events last ∧
          terminal source rows last.state = some observation ∧ last.resources = final)) :=
  ⟨(setting.config_divergence stateful names sourcePure related _ (ResourceWF.empty _ _)).2.1,
    fun events observation final => setting.config_observations stateful names sourcePure related _
      (ResourceWF.empty _ _) events observation final⟩

#eval "7 predicate simulation configuration checks"

end
end Benitoite.Release.Refinement.Surface.PredicateSimulation

#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Trace.StepsPlus.prepend
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Trace.StepsPlus.descends
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Trace.StrictForward.forward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.strictForward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.strictBackward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.forward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.backward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.Forward.finiteForward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.ReplyProgress.replyForward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.descends_of_plus
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.forward_of_strict
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.accessible
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.divergence
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.infinite
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.diverging_prefixes
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.Forward.flip
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.InvariantRel.config_divergence
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ReplyNamesFree
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.NamedCompletedResponseContract
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.completeResponses_namesFree
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.reads_not_independent
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.active_resource_free
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.run_release_value
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.stopped_release_value
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.stateful_release_inputs_equal
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.replyForward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.replyBackward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.config_observations
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.config_effects
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.config_divergence
```

</details>
