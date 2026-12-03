# R50-L.06v の結果

ブランチは `m014/r50-l.06v`、基準 B_WORK は `0e32b58e35b6c80bfae3e93a703c330bf4ebb858`（L.06z の取り込み）である。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| [SafeCheckConfig.lean](../../../../../formal/Benitoite/Release/Refinement/SafeCheckConfig.lean)（新規） | 旧規則の一段と資源表を伴う構成の一段 `ConfigStep` の間の持ち上げと射影、成功した検査の消去（`CheckErasure`）と、プログラム全体の消去の対応（`SafeCheckErasure.StateRel`）の構成版 |
| [Surface/PredicateSimulationConfig.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationConfig.lean)（新規） | 篩の模倣の状態の対応を構成の対応へ持ち上げる枠と、`InvariantRel` の有限観測・効果の構成版 |
| [Surface/ScopeConnectionConfig.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ScopeConnectionConfig.lean)（新規） | 範囲の接続（`evalScope_core_step`・`scope_check_core`）の構成版と、純粋な組込みの呼出しからの構成の一段の一意性 |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | 新しい三つの章の import を、それぞれ元の章の近くに一行ずつ加えた |
| 本記録 | 新規 |

既存の章の定義・言明・証明は変えていない。影響の一覧が本単位に割り当てた26ファイルは、どれも旧の `Step`・`Steps` と旧の応答だけを読む。構成版は新しい章に置き、既存の章は既定ビルドで従前どおり通ることを確かめた（「計画からのずれと申し送り」）。

## 編集の範囲の追加

| ファイル | 理由 |
|---|---|
| `Surface/ScopeConnectionConfig.lean`（新規） | 単位の行の `ScopeConnection` を書き換えると、それを import する章が既定ビルドで作り直しになる。構成版を、`ScopeConnection` を import する新しい章に置き、既存の言明と証明はそのまま使う |
| `Benitoite.lean` | 既定ビルドの対象に新しい章を含めるため。L.06z が `MainConfigEffects` を加えたのと同じ扱いである |

ほかの二つの新しい章の名前は、単位の行の `SafeCheck*` と `Surface/PredicateSimulation*` の範囲にある。後の単位の行の「編集」と重なる箇所はない。並行する L.06ab の `Step`・`StepLeafSelection`・`MainStepSound` は触っていない。

## 加えた定義と定理

### 持ち上げと射影（`SafeCheckConfig`、名前空間 `Benitoite.Release.Refinement`）

| 完全名 | 内容 |
|---|---|
| `Builtins.PureResourceFree`・`Builtins.StatefulCoreAssumptions.pureResourceFree` | 純粋な区分の組込みは資源関連の正規鍵を持たない。状態付きの信頼条件の `resource_kind` から得る |
| `Event.Ordinary` | 資源表を読まない旧規則のラベル。事象なしと起点の発行に限り、IO と解放は含めない |
| `State.ReadsReply` | 状態付きの応答を読む位置。資源関数の呼出し、ハンドラのない IO と終了、先頭の解放の枠である |
| `Step.ordinary_of_independent`・`Step.ordinary_of_internal` | 資源に依らない状態と、ストア・起点を扱う組込みからの旧規則の段は、IO と解放の事象を出さない |
| `ConfigStep.of_step`・`ConfigSteps.of_steps` | IO と解放の事象を出さない旧規則の一段・有限列は、同じ事象列で資源表を保つ構成の一段・有限列になる |
| `ConfigStep.ordinary_of_not_reads` | 応答を読まない位置からの構成の一段は、同じラベルの旧規則の一段に射影され、資源表を保ち、ラベルは `Event.Ordinary` である |
| `ConfigSteps.single`・`ConfigSteps.append` | 構成の有限列の一段と連結 |
| `ConfigDescends`・`ConfigTransition`・`ConfigDescends.acc`・`config_descends_accessible`・`ConfigDiverges`・`InfiniteConfigExecution`・`config_diverges_iff_infinite` | 構成の遷移の少なくとも一段の到達、整礎性、非停止と無限の実行の同値 |

### 検査の消去（`CheckErasure`）

| 完全名 | 内容 |
|---|---|
| `checkName_lookup`・`call_not_reads` | 検査の組込みは資源の正規鍵ではなく、検査の呼出しの状態は応答を読む位置ではない |
| `config_erased_step` | 同じ値・継続・ストア・資源表のまま、事象のない一段だけを省く |
| `config_step_unique` | 検査の呼出しからの構成の一段は、どの応答の表でもこの一段だけであり、事象を出さず資源表を保つ |
| `ConfigExecution`・`config_observations_preserved` | 旧 `observations_preserved` の構成版。有限列の残り、終点が終端の事象列、無限列が一致する |

### プログラム全体の消去の対応（`SafeCheckErasure`）

構成の対応 `ConfigRel c d` は、計算の状態の `StateRel` と資源表の等しさである。前提は、旧の結果と同じ `Agreement B` に `B.PureResourceFree` を加えたものである。

| 完全名 | 旧の結果との対応 |
|---|---|
| `ConfigMatches`・`config_state_step` | `Matches`・`state_step`。応答を読む段（IO、明示 close、要求取得、自動解放）は、消去後も同じ応答・同じ事象・同じ終点の資源表の一段に対応する |
| `config_finite_forward` | `finite_forward` |
| `config_state_reflect` | `state_reflect`。元の構成の列は少なくとも一段を持つ（`ConfigDescends`） |
| `config_finite_backward` | `finite_backward` |
| `config_terminal_forward`・`config_terminal_backward` | `terminal_forward`・`terminal_backward`。終端の資源表も保つ |
| `config_observations_preserved` | `observations_preserved`。事象列・終端の観測に、終端の資源表の一致を加えた |
| `config_effects_preserved` | `effects_preserved` |
| `config_termination_forward`・`config_termination_backward`・`config_divergence_preserved` | `termination_forward`・`termination_backward`・`divergence_preserved` |
| `config_infinite_preserved`・`config_diverging_prefixes_preserved` | `infinite_preserved`・`diverging_prefixes_preserved` |
| `config_initial_relation` | `SafeCheckErasureExamples.initial_relation`。両側が同じ資源表から始める |

非公開の補助は `ordinary_matches`（応答を読まない元の段の模倣の持ち上げ）、`view_right`（純粋でない区分の適用の view の保存）、`release_head`・`release_head_right`（先頭の解放の枠の対応）、`nonrun_reflect`（計算の実行でない状態の一段の逆向きの対応）である。`nonrun_reflect` は、旧 `state_reflect` の該当部分を、一段を返す形に写した。

### 篩の模倣（`Surface.PredicateSimulation`）

| 完全名 | 内容 |
|---|---|
| `ConfigTrace.Lift` | 状態の対応に、資源表の等しさと資源表の不変条件 `Inv` を加えた構成の対応 |
| `ConfigTrace.FiniteForward`・`ConfigTrace.finite` | 構成の一段の模倣と、その有限列への延長 |
| `ConfigTrace.ReplyForward` | 応答を読む位置からの元の構成の段に、対応先の構成の有限列を与える条件 |
| `ConfigTrace.finiteForward_of_state` | 既存の `Trace.Forward` と `ReplyForward` から構成の模倣を得る。応答を読まない段は `ConfigStep.ordinary_of_not_reads` で旧規則の段に射影する |
| `ConfigTrace.observations`・`ConfigTrace.effects` | `Trace.observations`・`Trace.effects` の構成版。終端の資源表も一致する |
| `InvariantRel.config_observations`・`InvariantRel.config_effects` | `InvariantRel.observations`・`InvariantRel.effects` の構成版 |

### 範囲の接続（`Surface.ScopeSound`）

| 完全名 | 内容 |
|---|---|
| `config_pure_step_unique` | 純粋な組込みの呼出しの状態からの構成の一段は、資源表を保つ δ の一段だけである |
| `evalScope_config_step` | `evalScope_core_step` の構成版と一意性 |
| `scope_check_config` | `scope_check_core` の構成版。検査の呼出しは資源表を保つ一段で δ の値へ進み、この状態からほかの構成の一段はない。`Ok(w)` の範囲の事実は `scope_check_core` と同じ結論である |

`ScopeReach` の関係（局所解析の評価と到達）は実行の状態を読まないので、資源表を通す対象がない。その範囲の事実は、`scope_check_config` で構成の一段に結んだ。

## 完了条件と検査

Lean は作業木の `formal/` から、取りまとめの台本（作業木の `formal/` を別機へ送り、そこで `nice -n 10 lake <引数>` を走らせる）で実行した。下の表では台本の名前を `remote-lake` と書き、担当の名前の引数を省く。既定ビルドは `lakefile.toml` の `-M 12288` を使い、一つのファイルの検査にも `-M 12288` を付けた。`<tmp>` は担当の一時の置き場である。

| 完了条件 | 確かめた内容 |
|---|---|
| 消去に資源表を通す | `CheckErasure.config_erased_step`・`config_step_unique`・`config_observations_preserved`。局所例1・2で、非空の資源表が保たれ、どの応答の表でも事象と表の変化がないことを確かめた |
| シミュレーションに資源表を通す | `SafeCheckErasure` の構成版で、旧の有限列・終端・効果・停止・非停止・無限列の結果を全て構成へ移した。局所例7は任意の表、局所例8は完成した標準表と完成表の応答で、プログラム全体の観測と非停止の同値を得た |
| 篩に資源表を通す | `ConfigTrace.finiteForward_of_state` と `InvariantRel.config_observations`・`config_effects`。応答を読む段の対応は `ReplyForward` の前提であり、実際の篩の設定での供給は未実施である（申し送り）。局所例9で、等しさの対応について両向きの条件を供給し、資源表を含む観測の同値まで組み立てられることを確かめた |
| 範囲の到達に資源表を通す | `evalScope_config_step`・`scope_check_config`。局所例10で、IO・資源関数・解放の応答をすべて許す応答の表でも、純粋な組込みの呼出しからは表を変える段がないことを確かめた |
| 既存の結果 | 既存の章は変えていない。既定ビルドで、影響の一覧の26ファイルを含む全章が通った |
| 事象の射影 | `ConfigStep.ordinary_of_not_reads`・`ConfigStep.of_step`・`ConfigSteps.of_steps`。局所例3・4で、解放と IO の事象を持つ段が消去の前後で同じ事象と同じ終点の資源表に対応すること、局所例5・6で応答を読む位置の分類を確かめた |
| 範囲の射影 | `scope_check_config` の最後の連言は `scope_check_core` と同じ範囲の事実であり、構成の一段の一意性と組にして返す |

| コマンド | 終了と出力 |
|---|---|
| `remote-lake build`（作業の開始時、基準版） | 終了0。`Build completed successfully (2588 jobs).` |
| `remote-lake env lean -M 12288 Benitoite/Release/Refinement/SafeCheckConfig.lean` | 最終の実行は終了0、出力なし（誤り・警告は0件） |
| `remote-lake build Benitoite.Release.Refinement.SafeCheckConfig` | 終了0。`✔ [834/834] Built Benitoite.Release.Refinement.SafeCheckConfig (3.6s)`、`Build completed successfully (834 jobs).` |
| `remote-lake env lean -M 12288 Benitoite/Release/Refinement/Surface/PredicateSimulationConfig.lean` | 最終の実行は終了0、出力なし |
| `remote-lake env lean -M 12288 Benitoite/Release/Refinement/Surface/ScopeConnectionConfig.lean` | 終了0、出力なし |
| `remote-lake build Benitoite.Release.Refinement.Surface.PredicateSimulationConfig` | 終了0。`Build completed successfully (1075 jobs).` |
| `remote-lake env lean -M 12288 <tmp>/R50L06vChecks.lean` | 終了0。`"10 configuration erasure, simulation and scope checks"` と下記の A-L の出力。`rg -c '^example ' <tmp>/R50L06vChecks.lean` は `10` |
| `remote-lake build` | 終了0。`✔ [2590/2591] Built Benitoite (2.5s)`、`Build completed successfully (2591 jobs).`。基準版の2588ジョブに新しい三つの章が加わった。記録の中の `declaration uses 'sorry'` と `sorryAx` は0件、`✖` と `error` で始まる行は0件、`⚠` の行は112件で基準版の記録と同数である |
| `git diff --check 0e32b58e35b6c80bfae3e93a703c330bf4ebb858` | 終了0、出力なし。未追跡の三つの新しい章の行末の空白は、`grep -c '[[:space:]]$'` で各0件 |

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| 最終の既定ビルド | 382526 | `de2033580cb7c1adb6129233c7fc1507620258e6e12a7c900a67c0ca372af212` |
| 局所例の入力（末尾に全文） | — | `3e986c0ebf25a05962586d3ee8920b44cb8b1cc8153289084e8579bb1417429b` |

新しい章の単独の検査は、初回に次の誤りで終了1となり、直して通した。定理の言明は変えていない。

- 暗黙の引数の型の不足（`pureResourceFree` の `P`・`B`・`reply`）と、`have` の型の推論の不足（`E_Release` の表、`E_IOErr` の区分）。型と名前を明示した。
- `Step.ordinary_of_internal` の `E_IOErr` の場合に、区分の選言が残った。内部の区分から `io`・`exit`・`pure` でないことを先に導いた。
- 先頭の解放の枠を取り出した後の継続の名前が、置換で古い仮定を指した。取り出した継続に別の名前を付けた。
- 篩の章で、置換により資源表の局所の名前が消えた。終点の資源表を推論に任せた。

局所例の初回は、`erase` の名前の曖昧さ（検査の呼出しの消去とプログラム全体の消去）と、局所例9の暗黙の引数の推論で終了1となった。名前を完全な形で書き、対応と観測の関数を明示した。篩の枠に `Inv` を加えた後、局所例9の条件に `trivial` を渡して再検査した（上表の最終の実行）。

Rust の追加行を調べる指定のコマンドは終了1、該当0行であった。基準からの Rust のファイルの変更は0件である。

```sh
git diff 0e32b58e35b6c80bfae3e93a703c330bf4ebb858 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 試験の作成時の関門

リポジトリの試験の追加・変更は0件である。局所例は一時のファイルに置き、再現の入力を本記録の末尾に載せる。

| 局所例 | 守る境界 | 検出する退行 | 既存の例が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| 1・2 検査の消去の一段と一意性 | 非空の資源表の保持、どの応答の表でも事象のない一段だけ | 消去の段で表を落とす。応答を読む規則を通って別の終点へ進む | 既存の例は旧 `Step` だけを確かめる | 不要。公開の定理と既存の検査の具体値を使った |
| 3・4 解放と IO の事象の対応 | 消去の前後で同じ事象と同じ終点の資源表 | 応答を読む段を省略として扱い、事象を落とす。表の変化を片側だけに反映する | 旧の模倣は資源表と状態付きの応答を持たない | 不要 |
| 5・6 応答を読む位置の分類 | IO・解放のラベルの持ち上げからの除外、資源関数の呼出しと先頭の解放の枠の分類 | 状態付きの応答を迂回して旧規則の段に持ち上げる | 新しい分類であり、既存の例はない | 不要 |
| 7・8 プログラム全体の観測と非停止 | 任意の表と完成した標準表で、同じ資源表からの観測・終端の資源表・非停止の一致 | 完成表で純粋な行の資源鍵の不在を供給できない | 既存の具体の適用は旧 `Steps` で述べる | 不要。完成表の状態付きの信頼条件を使った |
| 9 篩の持ち上げの枠の組立て | 両向きの模倣と応答の条件から、資源表を含む観測の同値まで閉じること | 枠の前提の形が実際の関係で供給できない | 新しい枠であり、既存の例はない | 不要。等しさの対応を使った |
| 10 純粋な組込みの呼出し | 応答をすべて許す表でも、表を変える段がないこと | 純粋な行の段が応答を読む規則と重なる | 既存の範囲の接続は旧 `Step` の存在だけを述べる | 不要 |

## A-L の出力

`remote-lake env lean -M 12288 <tmp>/R50L06vChecks.lean` の出力である。59宣言のうち、公理依存なしが3件、`[propext]` のみが3件、残る53件が `[propext, Classical.choice, Quot.sound]` である。許可外の公理と `sorryAx` は各0件である。

```text
'Benitoite.Release.Refinement.Builtins.PureResourceFree' does not depend on any axioms
'Benitoite.Release.Refinement.Builtins.StatefulCoreAssumptions.pureResourceFree' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Event.Ordinary' does not depend on any axioms
'Benitoite.Release.Refinement.State.ReadsReply' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Step.ordinary_of_independent' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Step.ordinary_of_internal' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.of_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigSteps.single' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigSteps.append' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigSteps.of_steps' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigDescends' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTransition' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigDescends.acc' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_descends_accessible' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigDiverges' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.InfiniteConfigExecution' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_diverges_iff_infinite' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.ordinary_of_not_reads' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.CheckErasure.checkName_lookup' depends on axioms: [propext]
'Benitoite.Release.Refinement.CheckErasure.call_not_reads' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.CheckErasure.config_erased_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.CheckErasure.config_step_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.CheckErasure.ConfigExecution' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.CheckErasure.config_observations_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.ConfigRel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.ConfigMatches' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_state_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_finite_forward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_state_reflect' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_finite_backward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_terminal_forward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_terminal_backward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_observations_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_effects_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_termination_forward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_termination_backward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_divergence_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_infinite_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_diverging_prefixes_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.SafeCheckErasure.config_initial_relation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.Lift' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.FiniteForward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.ReplyForward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.ordinary_toList' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.finiteForward_of_state' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.finite' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.observations' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.effects' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.InvariantRel.config_observations' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.InvariantRel.config_effects' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.ScopeSound.config_pure_step_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.ScopeSound.evalScope_config_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.ScopeSound.scope_check_config' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.SafeCheckConfig.0.Benitoite.Release.Refinement.SafeCheckErasure.ordinary_matches' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.SafeCheckConfig.0.Benitoite.Release.Refinement.SafeCheckErasure.view_right' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.SafeCheckConfig.0.Benitoite.Release.Refinement.SafeCheckErasure.release_head' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.SafeCheckConfig.0.Benitoite.Release.Refinement.SafeCheckErasure.release_head_right' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.SafeCheckConfig.0.Benitoite.Release.Refinement.SafeCheckErasure.nonrun_reflect' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.ScopeConnectionConfig.0.Benitoite.Release.Refinement.Surface.ScopeSound.fixed_map_inj' depends on axioms: [propext]
```

## 計画からのずれと申し送り

- 構成版は既存の章を書き換えず、新しい三つの章に置いた。既存の章を書き換えると、依存する章が既定ビルドで作り直しになり、旧の言明も使えなくなる。旧の言明の撤去と公開の言明の切替は L.06ac の割り当てである。
- 篩の模倣の、応答を読む段の対応（`ConfigTrace.ReplyForward`）は、実際の篩の設定（`Setting`）について供給していない。供給には次の三点が要る。(1) 応答の後も対応先の型付けを保つため、`Inv` に対応先の資源表の整形式（`ResourceWF`）を置き、完成表の状態付きの信頼条件で `ConfigTyE` の保存を使う。(2) IO の実引数の一致は既存の `active_io_inputs_equal` で得られる。一方、状態付きの応答の結果が生成名を含まないこと（旧の `active_io_noMint` に当たる条件）は、今の応答の契約にない。(3) 自動解放の値の一致には、旧の `active_release_inputs_equal` に当たる補題を、状態付きの解放の応答について示す必要がある。この三点の扱いを決めた後で、`InvariantRel.config_observations` の前提を実入口（`PredicateProgramObservations`）の形で閉じられる。割り当てる単位は取りまとめの判断を要する。
- 篩の模倣の停止・非停止・無限列の構成版は置いていない。旧の `Trace.Forward` が返す少なくとも一段の到達は各段のラベルを持たないので、構成の到達へ持ち上げられない。構成版には、構成の一段の模倣を直接示す必要がある。消去の対応では、旧の一段の対応の補題（`run_reflect_core` と `nonrun_reflect`）を使ってこれを示した。
- 影響の一覧の26ファイルのうち、`CaptureReadBoundary`・`IntervalConnection`・`IntervalConnectionExamples`・`IntervalControlLeaves`・`IntervalReport` と、篩の模倣の個々の段の章は、旧の `Step`・`Steps` と旧の応答だけを読む。本単位では変えず、既定ビルドで通ることを確かめた。区間の接続の `Runs` を構成へ移す場合、事象が `Event.Ordinary` の範囲にあれば `ConfigSteps.of_steps` で持ち上げられる。
- L.06aa（対象健全性）は、応答を読まない段の事象と資源表について `ConfigStep.ordinary_of_not_reads` を使える。L.06ao の `resource-trace-v1` の比較では、消去の前後で応答を読む段が同じ応答を読むこと（`config_state_step`・`config_state_reflect`）を引ける。
- 作業末の work、sandbox の外の試験、全比較、独立レビューは未実施である。Rust のファイルを変えていないので、Rust の clippy と統合試験は未実施である。最大常駐量は採取の割り当てがなく未取得である。

## 局所例と A-L の再現

次のコードを `R50L06vChecks.lean` に保存し、上記の `remote-lake env lean -M 12288` に渡す。

<details>
<summary>R50L06vChecks.lean</summary>

```lean
import Lean
import Benitoite.Release.Refinement.SafeCheckConfig
import Benitoite.Release.Refinement.SafeCheckErasureExamples
import Benitoite.Release.Refinement.Surface.PredicateSimulationConfig
import Benitoite.Release.Refinement.Surface.ScopeConnectionConfig

namespace Benitoite.Release.Refinement
noncomputable section
open SafeCheckErasure CheckErasure RefinementCheck StandardModel

private def reader : Val := .const (.opaque "File.Reader" 7)
private def active : ResourceState :=
  (ResourceState.empty.set 7 ⟨.opaque "File.Reader" 7, .open, .reader⟩).set
    9 ⟨.opaque "File.Writer" 9, .closed, .writer none⟩

private def checked : Comp := call (.base .integer) nonnegative successfulValue

-- 1. 成功した検査の消去の一段は、非空の資源表をそのまま保つ。
example {P B σ reply k μ} (ha : Agreement B) :
    ConfigStep P B σ reply (.run (Closure.pure checked) k μ, active) none
      (.run (Closure.pure (CheckErasure.erase checked)) k μ, active) :=
  config_erased_step (successfulSite.stable.view Capture.empty).1 ha.signature (ha.delta _ _ _)
    (successfulSite.stable.view Capture.empty).1 successfulSite.normalSource successfulSite.normalExpected
    successfulSite.core successfulSite.accepts

-- 2. どの応答の表でも、検査の呼出しからの構成の一段は事象を出さず資源表を変えない。
example {P B σ reply k μ label dest} (ha : Agreement B)
    (step : ConfigStep P B σ reply (.run (Closure.pure checked) k μ, active) label dest) :
    label = none ∧ dest.resources = active := by
  obtain ⟨rfl, rfl⟩ := config_step_unique (successfulSite.stable.view Capture.empty).1 ha.signature
    (ha.delta _ _ _) (successfulSite.stable.view Capture.empty).1 successfulSite.normalSource
    successfulSite.normalExpected successfulSite.core successfulSite.accepts step
  exact ⟨rfl, rfl⟩

-- 3. 元の構成の解放の事象を持つ段は、消去後も同じ事象と同じ終点の資源表の一段に対応する。
example {P B σ reply c d c'} (ha : Agreement B) (pure : B.PureResourceFree) (hr : ConfigRel c d)
    (step : ConfigStep P B σ reply c (some (.release reader none)) c') :
    ∃ d', ConfigStep (eraseProgram P) B σ reply d (some (.release reader none)) d' ∧
      d'.resources = c'.resources := by
  obtain ⟨d', hm, rel⟩ := config_state_step ha pure hr step
  rcases hm with target | ⟨silent, _, _⟩
  · exact ⟨d', target, rel.2.symm⟩
  · cases silent

-- 4. 消去後の IO の段も、元の構成の同じ事象の有限列と同じ資源表に戻る。
example {P B σ reply c d d' b ws out obs} (ha : Agreement B) (pure : B.PureResourceFree)
    (hr : ConfigRel c d) (step : ConfigStep (eraseProgram P) B σ reply d (some (.io b ws out obs)) d') :
    ∃ c', ConfigSteps P B σ reply c [.io b ws out obs] c' ∧ c'.resources = d'.resources := by
  obtain ⟨c', steps, _, rel⟩ := config_state_reflect ha pure hr step
  exact ⟨c', steps, rel.2⟩

-- 5. IO と解放のラベルは旧規則への持ち上げの対象外であり、資源関数の呼出しは応答を読む位置である。
example {B q k μ b ws out obs v err sg} (view : q.view = .app (.prim b [] [] []) [v])
    (sig : B.sig b = some sg) (kind : sg.kind = .resourceClose) :
    ¬ Event.Ordinary (some (.io b ws out obs)) ∧ ¬ Event.Ordinary (some (.release v err)) ∧
      Event.Ordinary none ∧ (State.run q k μ).ReadsReply B := by
  refine ⟨id, id, trivial, ?_⟩
  simp only [State.ReadsReply, view]
  exact ⟨sg, sig, .inl kind⟩

-- 6. 先頭の解放の枠は応答を読む位置であり、検査の呼出しは読まない。
example {B : Builtins} {q k μ w v} (view : q.view = .ret w) (ha : Agreement B) :
    (State.run q (.release v :: k) μ).ReadsReply B ∧
      ¬ (State.run (Closure.pure checked) k μ).ReadsReply B := by
  refine ⟨?_, call_not_reads (successfulSite.stable.view Capture.empty).1 ha.signature⟩
  simp [State.ReadsReply, view, Cont.NoReleaseHead]

-- 7. プログラム全体と main の消去で、事象列・終端の観測・終端の資源表と非停止の選択が一致する。
example (P : Program) (B : Builtins) (σ : PathEnv) (reply : Builtins.StatefulResponses) (main : Comp)
    (ha : Agreement B) (hc : B.StatefulCoreAssumptions P reply) :
    (∀ evs obs R, (∃ z, ConfigSteps P B σ reply (.run (Closure.pure main) [] Store.empty, active) evs z ∧
        terminal z.state = some obs ∧ z.resources = R) ↔
      (∃ z, ConfigSteps (eraseProgram P) B σ reply (.run (Closure.pure (SafeCheckErasure.erase main)) [] Store.empty, active)
        evs z ∧ terminal z.state = some obs ∧ z.resources = R)) ∧
    ((∃ labels, InfiniteConfigExecution P B σ reply (.run (Closure.pure main) [] Store.empty, active) labels) ↔
      (∃ labels, InfiniteConfigExecution (eraseProgram P) B σ reply
        (.run (Closure.pure (SafeCheckErasure.erase main)) [] Store.empty, active) labels)) :=
  ⟨config_observations_preserved ha hc.pureResourceFree (config_initial_relation main active),
    config_infinite_preserved ha hc.pureResourceFree (config_initial_relation main active)⟩

-- 8. 完成した標準表と完成表の応答で、同じ結論を得る。純粋な行の資源鍵の不在は状態付きの信頼条件から得る。
example {externals P} (T : DataTable P) {A : AssumedTable} (hI : Includes externals P)
    (hc : Completion nameLists T A) {reply : Builtins.StatefulResponses}
    (responses : CompletedResponseContract P (complete nameLists T A) reply) (σ : PathEnv) (main : Comp)
    (R : ResourceState) :
    ∀ evs obs R', (∃ z, ConfigSteps P (complete nameLists T A) σ (completeResponses nameLists T A reply)
        (.run (Closure.pure main) [] Store.empty, R) evs z ∧ terminal z.state = some obs ∧ z.resources = R') ↔
      (∃ z, ConfigSteps (eraseProgram P) (complete nameLists T A) σ (completeResponses nameLists T A reply)
        (.run (Closure.pure (SafeCheckErasure.erase main)) [] Store.empty, R) evs z ∧ terminal z.state = some obs ∧
          z.resources = R') :=
  config_observations_preserved (Agreement.complete nameLists_wf T A)
    (completion_stateful_core nameLists_wf T hI hc rfl rfl rfl responses).1.pureResourceFree
    (config_initial_relation main R)

-- 9. 状態の等しさの模倣は、応答を読む段を同じ一段で受ければ、資源表を含む観測の同値へ持ち上がる。
open Surface.PredicateSimulation in
example {P B σ reply s} (pure : B.PureResourceFree) (R final : ResourceState) (events : List Event) (v : Val) :
    (∃ z, ConfigSteps P B σ reply (s, R) events z ∧ (fun x o => x = .run (Closure.pure (.ret o)) [] Store.empty) z.state v ∧
        z.resources = final) ↔
      (∃ z, ConfigSteps P B σ reply (s, R) events z ∧ (fun x o => x = .run (Closure.pure (.ret o)) [] Store.empty) z.state v ∧
        z.resources = final) := by
  have forward : Trace.Forward P B P B σ (· = ·) (fun _ => 0) := by
    rintro s t label s' rfl step
    exact ⟨s', SafeCheckErasure.step_steps step, rfl, .inl (.one step)⟩
  have replies : ConfigTrace.ReplyForward P B P B σ reply reply (· = ·) (fun _ => True) := by
    rintro s t R label c' rfl _ _ step
    exact ⟨c', ConfigSteps.single step, rfl, rfl, trivial⟩
  have backward : Trace.Forward P B P B σ (fun t s => s = t) (fun _ => 0) := by
    rintro t s label t' rfl step
    exact ⟨t', SafeCheckErasure.step_steps step, rfl, .inl (.one step)⟩
  have repliesBack : ConfigTrace.ReplyForward P B P B σ reply reply (fun t s => s = t) (fun _ => True) := by
    rintro t s R label c' rfl _ _ step
    exact ⟨c', ConfigSteps.single step, rfl, rfl, trivial⟩
  exact ConfigTrace.observations (Rel := (· = ·)) (Inv := fun _ => True) (s := s) (t := s)
    (left := fun x o => x = .run (Closure.pure (.ret o)) [] Store.empty)
    (right := fun x o => x = .run (Closure.pure (.ret o)) [] Store.empty)
    (ConfigTrace.finiteForward_of_state forward replies pure)
    (ConfigTrace.finiteForward_of_state backward repliesBack pure)
    (fun {s t o} same obs => ⟨t, .nil, same ▸ obs⟩) (fun {t s o} same obs => ⟨s, .nil, same ▸ obs⟩)
    pure pure rfl R trivial events v final

-- 10. 純粋な組込みの呼出しからは、IO・資源関数・解放の応答をすべて許す表でも資源表を変える段がない。
private def permissive : Builtins.StatefulResponses :=
  ⟨fun _ _ _ _ _ _ _ _ _ => True, fun _ _ _ _ _ _ _ _ => True, fun _ _ _ _ => True⟩

example {P B σ q k μ b ts es rs ws s v label dest}
    (hq : q.view = .app (.prim b ts es (List.map RangeIx.fixed rs)) ws)
    (hs : B.sig b = some s) (hpure : s.kind = .pure)
    (hδ : B.delta b (Ty.normTys ts) (es.map Eff.norm) rs ws = some (.val v))
    (step : ConfigStep P B σ permissive (.run q k μ, active) label dest) :
    label = none ∧ dest = (.run (Closure.pure (.ret v)) k μ, active) :=
  Surface.ScopeSound.config_pure_step_unique hq hs hpure hδ step

#eval "10 configuration erasure, simulation and scope checks"

end
end Benitoite.Release.Refinement

#print axioms Benitoite.Release.Refinement.Builtins.PureResourceFree
#print axioms Benitoite.Release.Refinement.Builtins.StatefulCoreAssumptions.pureResourceFree
#print axioms Benitoite.Release.Refinement.Event.Ordinary
#print axioms Benitoite.Release.Refinement.State.ReadsReply
#print axioms Benitoite.Release.Refinement.Step.ordinary_of_independent
#print axioms Benitoite.Release.Refinement.Step.ordinary_of_internal
#print axioms Benitoite.Release.Refinement.ConfigStep.of_step
#print axioms Benitoite.Release.Refinement.ConfigSteps.single
#print axioms Benitoite.Release.Refinement.ConfigSteps.append
#print axioms Benitoite.Release.Refinement.ConfigSteps.of_steps
#print axioms Benitoite.Release.Refinement.ConfigDescends
#print axioms Benitoite.Release.Refinement.ConfigTransition
#print axioms Benitoite.Release.Refinement.ConfigDescends.acc
#print axioms Benitoite.Release.Refinement.config_descends_accessible
#print axioms Benitoite.Release.Refinement.ConfigDiverges
#print axioms Benitoite.Release.Refinement.InfiniteConfigExecution
#print axioms Benitoite.Release.Refinement.config_diverges_iff_infinite
#print axioms Benitoite.Release.Refinement.ConfigStep.ordinary_of_not_reads
#print axioms Benitoite.Release.Refinement.CheckErasure.checkName_lookup
#print axioms Benitoite.Release.Refinement.CheckErasure.call_not_reads
#print axioms Benitoite.Release.Refinement.CheckErasure.config_erased_step
#print axioms Benitoite.Release.Refinement.CheckErasure.config_step_unique
#print axioms Benitoite.Release.Refinement.CheckErasure.ConfigExecution
#print axioms Benitoite.Release.Refinement.CheckErasure.config_observations_preserved
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.ConfigRel
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.ConfigMatches
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_state_step
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_finite_forward
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_state_reflect
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_finite_backward
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_terminal_forward
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_terminal_backward
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_observations_preserved
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_effects_preserved
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_termination_forward
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_termination_backward
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_divergence_preserved
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_infinite_preserved
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_diverging_prefixes_preserved
#print axioms Benitoite.Release.Refinement.SafeCheckErasure.config_initial_relation
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.Lift
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.FiniteForward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.ReplyForward
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.ordinary_toList
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.finiteForward_of_state
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.finite
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.observations
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.effects
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.InvariantRel.config_observations
#print axioms Benitoite.Release.Refinement.Surface.PredicateSimulation.InvariantRel.config_effects
#print axioms Benitoite.Release.Refinement.Surface.ScopeSound.config_pure_step_unique
#print axioms Benitoite.Release.Refinement.Surface.ScopeSound.evalScope_config_step
#print axioms Benitoite.Release.Refinement.Surface.ScopeSound.scope_check_config

open Lean Elab Command in
run_cmd do
  for (m, n) in [
      (`Benitoite.Release.Refinement.SafeCheckConfig, `Benitoite.Release.Refinement.SafeCheckErasure.ordinary_matches),
      (`Benitoite.Release.Refinement.SafeCheckConfig, `Benitoite.Release.Refinement.SafeCheckErasure.view_right),
      (`Benitoite.Release.Refinement.SafeCheckConfig, `Benitoite.Release.Refinement.SafeCheckErasure.release_head),
      (`Benitoite.Release.Refinement.SafeCheckConfig, `Benitoite.Release.Refinement.SafeCheckErasure.release_head_right),
      (`Benitoite.Release.Refinement.SafeCheckConfig, `Benitoite.Release.Refinement.SafeCheckErasure.nonrun_reflect),
      (`Benitoite.Release.Refinement.Surface.ScopeConnectionConfig, `Benitoite.Release.Refinement.Surface.ScopeSound.fixed_map_inj)] do
    let name := mkPrivateNameCore m n
    elabCommand (← `(#print axioms $(mkIdent name)))
```

</details>
