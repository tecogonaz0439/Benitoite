# R50-L.06y の結果

ブランチは `m014/r50-l.06y` である。単位の起点は `f211e412dc0bbfac366221311748c8833f4f9906`（L.06x の取り込み）である。前回の起動は、設計者の指示（手元の機械でビルドしない）で検査の途中に止まった。取りまとめはその変更を未検査のまま `4e4c487aefe19bbdaa5e278b202c8ce8eb7d9f8a` にコミットし、今回の起動の基準 B_WORK とした。今回は Lean の定義と証明を変えず、別機で検査をやり直して本記録を書き直した。

## 変更ファイル

- [FiniteStepPreservation.lean](../../../../../formal/Benitoite/Release/Refinement/FiniteStepPreservation.lean) に構成の一段・有限列の保存を加えた。一段を `ConfigStep` の構成子で場合分けする。有限列 `ConfigSteps` は一段の終点の構成を次の始点とし、ラベルに事象があれば実行順に連結する。
- [HandlerStoreExamples.lean](../../../../../formal/Benitoite/Release/Refinement/HandlerStoreExamples.lean) に、Reader の明示 close と同じ枠の自動解放からなる二段の例を加えた。
- 本記録を加えた。
- 単位の行の [ResourceReleaseLeaves.lean](../../../../../formal/Benitoite/Release/Refinement/ResourceReleaseLeaves.lean) は変えていない。この章は状態を持たない旧の解放の関係（`ResourceRelease.Table`）について八つの遷移を示すもので、資源表を持つ構成の保存はこの章の言明を使わずに閉じた。旧の言明の撤去は L.06ac の割り当てであり、本単位では既定のビルドで従前どおり通ることだけを確かめた。

## 編集の範囲の追加

[HandlerGeneral.lean](../../../../../formal/Benitoite/Release/Refinement/HandlerGeneral.lean) では、自動解放後の継続の型付けを既存の証明から取り出し、状態付きの遷移からも使えるようにした。解放の枠が保持する値の型は既存の `release_tail_all` で得る。これを現在の資源表と実際の応答とともに `release_valid` に渡す。従前の八補題の名前と言明を維持し、取り出した型付けの補題を使う。L.06w が置いた応答の存在の補題に続けて、終点表の整形式の補題を置いた。

`ResourceReleaseLeaves.lean` は `FiniteStepPreservation.lean` に推移的に依存する。import の循環を避けるため、同じ継続の反転を行う `HandlerGeneral.lean` に補題を置いた。以後の単位が `ConfigSteps` と保存定理を使う場合、`FiniteStepPreservation` を import する。

## 保存の範囲

`ConfigTyE.step_preserved` と `ConfigTyE.steps_preserved` は、プログラムの三つの検査、同じ応答表に対する `StatefulCoreAssumptions`、起点の妥当性を前提とする。`ConfigTy.step_preserved` と `ConfigTy.steps_preserved` は、起点の妥当性を始点の型付けから得る。

| 遷移 | 保存の根拠 |
|---|---|
| 資源を扱う IO | `io_valid` を実際の値・実行時エラー・終了の応答に適用する。正常値では型、適格性、範囲閉性を使う。資源を扱わない IO では従前どおり表の等式も得る |
| 明示 close と要求取得 | `resource_valid` から正常値の型、適格性、範囲閉性と応答後の表の整形式を得る。実行時エラーでも応答後の表の整形式を使う。専用関数の応答が終了を返す場合は、close と要求取得の各応答契約から矛盾を導く |
| 正常復帰・脱出・エラー・終了時の自動解放 | 解放枠に対する実際の応答から終点表の整形式を得る。成功、解放済み、失敗を規則が使う失敗理由の有無で分け、対応する継続を型付けする。失敗を伴うエラー・終了では元のエラー列への追記を含む終点を型付けする |
| 通常規則と有限列 | 従前の通常規則の表の同一性を同じ言明で維持した。列については一段の保存を帰納的に適用し、全段で末尾効果を固定する。`ConfigTy` の系は、始点の起点の妥当性と末尾効果の条件を引き継ぐ |

## 試験の作成時の関門

| 問い | 回答 |
|---|---|
| 守る契約 | 明示 close の終点にある閉じた資源表を、そのまま自動解放の始点に渡す。有限列は解放事象を一件含み、終点で閉じた行と型付けを得る |
| 検出する退行 | 有限列の合成が資源表を始点の表へ戻す、自動解放の無事象分を観測に加える、表を更新する一段を有限列の保存定理に渡せなくなる |
| 既存の例で届かない理由 | L.06w の局所例は明示 close と自動解放の各一段を確かめる。L.06x の局所例は通常規則の一段の保存を確かめる |
| 試験専用の差し込み口 | 不要。公開の遷移・有限列・保存定理を使い、同じ応答表の二つの応答を前提とする |

## 検査

Lean は作業木の `formal/` から、取りまとめの台本（作業木の `formal/` を別機へ送り、そこで `nice -n 10 lake <引数>` を走らせる）で実行した。下の表では台本の名前を `remote-lake`、担当の名前の引数を省いて書く。既定ビルドは `lakefile.toml` の `-M 12288` を使い、一つのファイルの検査にも `-M 12288` を付けた。

| 完了条件 | コマンド | 終了と出力 |
|---|---|---|
| 既定ビルドが `sorry` なしで通る。資源の全応答の一段・有限列の保存（`FiniteStepPreservation`）、自動解放後の継続の型付けと資源表の整形式（`HandlerGeneral`）、明示 close 後の自動解放の例（`HandlerStoreExamples`）、旧の解放の章（`ResourceReleaseLeaves`）を含む | `remote-lake build` | 終了0、`Build completed successfully (2587 jobs).`、`[remote-lake] sync=4s run=3845s rc=0`。記録の中の `declaration uses 'sorry'` は0件、`sorryAx` は0件、`✖` と `error` で始まる行は0件。四つの章はそれぞれ `Built Benitoite.Release.Refinement.HandlerGeneral (13s)`（警告あり）、`Built Benitoite.Release.Refinement.FiniteStepPreservation (7.5s)`、`Built Benitoite.Release.Refinement.HandlerStoreExamples (3.0s)`、`Built Benitoite.Release.Refinement.ResourceReleaseLeaves (22s)` |
| 公理依存の監査（A-L） | `remote-lake env lean -M 12288 <tmp>/R50L06yAxioms.lean` | 終了0、`[remote-lake] sync=1s run=1s rc=0`。23宣言の出力は下記のとおりで、いずれも `[propext, Classical.choice, Quot.sound]`。許可外の公理と `sorryAx` は各0件 |

`HandlerGeneral` の警告は317・318行の `simp` の未使用引数の4件である。本単位の差分は1931行以降と2064行以降に限られ、警告は基準版の既存の証明から出ている。

A-L の入力は、次の章を import し、本単位で加えた・本体を書き換えた公開の宣言23件に `#print axioms` を当てる。

```lean
import Benitoite.Release.Refinement.FiniteStepPreservation
import Benitoite.Release.Refinement.HandlerStoreExamples
import Benitoite.Release.Refinement.ResourceReleaseLeaves
```

私的な補題 `resource_reply_preserved` と `config_step_preserved` は、名前に数の成分を含むので、別のファイルの `#print axioms` から名指しできなかった（`Unknown constant` で終了1）。二つの補題は公開の `ConfigTyE.step_preserved` が使うので、その公理依存に含まれる。

基準版（L.06x の取り込み）と作業木の定理宣言を差分で比べ、`HandlerGeneral.lean` の旧解放の8件と `FiniteStepPreservation.lean` の `ConfigTyE.ordinary_step_preserved` の言明が変わっていないことを確かめた。差分の該当箇所は証明の本体だけである。

## A-L の出力

```text
'Benitoite.Release.Refinement.StateTyE.error_release_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.exit_release_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.run_release_error_typed' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StateTyE.return_release_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.escape_release_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.error_release' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.error_release_failure' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.exit_release' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.exit_release_failure' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.return_release' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.return_release_failure' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StateTyE.escape_release' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.escape_release_failure' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ContTy.stateful_release_response_wf' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.ordinary_step_preserved' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.step_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigSteps' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigSteps.nil' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigSteps.cons' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.steps_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTy.step_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTy.steps_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.HandlerStoreExamples.stateful_close_then_release' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

## 差分と申し送り

```sh
git diff --check 4e4c487aefe19bbdaa5e278b202c8ce8eb7d9f8a
git diff --check f211e412dc0bbfac366221311748c8833f4f9906
git diff 4e4c487aefe19bbdaa5e278b202c8ce8eb7d9f8a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

二つの空白検査は終了0、出力なしであった。Rust の追加行の検査は終了1、該当0行であった。単位の起点からの Rust のファイルの変更は0件である。

計画からのずれは二つである。一つは「編集の範囲の追加」に記した補題の配置である。もう一つは、前回の起動が検査の途中で止まり、今回の起動で検査をやり直したことである。前回の手元での検査の記録は、今回の別機での検査に置き換えた。

L.06z と L.06aa は、実行列の到達点の型付けに `ConfigTyE.steps_preserved` を使える。L.06ac に資源付きの `ConfigTy.step_preserved` と `ConfigTy.steps_preserved` を渡す。旧の公開言明と規範の切替は L.06ac の割り当てである。

作業末の work、sandbox 外の試験、全比較、独立レビューは未実施である。Rust のファイルを変えていないので、Rust の clippy と統合試験は未実施である。最大常駐量は採取の割り当てがなく未取得である。
