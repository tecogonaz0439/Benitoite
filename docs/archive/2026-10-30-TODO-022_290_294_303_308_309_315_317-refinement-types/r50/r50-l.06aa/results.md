# R50-L.06aa の結果

ブランチは `m014/r50-l.06aa`、基準 B_WORK は `80174467ccec521aba5fed3f91d1f3c8be753e51`（L.06v の取り込み）である。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| [MainConfigTargets.lean](../../../../../formal/Benitoite/Release/Refinement/MainConfigTargets.lean)（新規） | 資源表を含む構成の一段・到達先の対象健全性、解放の事象の対象、旧規則の IO の段の持ち上げ |
| [SurfaceConfigMain.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceConfigMain.lean)（新規） | 表層の main の開始の構成と、構成のエフェクトの健全性・対象健全性の表層の系 |
| [SurfaceConfigTargetExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceConfigTargetExamples.lean)（新規） | 既存の対象の例（`SurfaceTargetObservedExamples`・`SurfaceTargetStepExamples`）を構成の遷移に移した例 |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | 新しい三つの章の import を、それぞれ `MainConfigEffects`・`SurfaceMain`・`SurfaceTargetStepExamples` の次に一行ずつ加えた |
| 本記録 | 新規 |

単位の行の `MainTargets`・`SurfaceMain` と既存の対象の例の章は変えていない。理由は「計画からのずれ」に書く。

## 編集の範囲の追加

| ファイル | 理由 |
|---|---|
| `SurfaceConfigTargetExamples.lean`（新規） | 単位の行の「対象の例」を、既存の例の章を書き換えずに構成へ移すため。既存の例の章は旧の言明を使い、その撤去は L.06ac の割り当てである |
| `Benitoite.lean` | 既定ビルドの対象に新しい章を含めるため。L.06z・ab・v と同じ扱いである |

後の単位の行の「編集」と重なる箇所はない。

## 加えた定義と定理

### 構成の対象健全性（`MainConfigTargets`、名前空間 `Benitoite.Release.Refinement`）

| 完全名 | 内容 |
|---|---|
| `Builtins.ShapeOk.obs_allowed` | IO の項目の形と、実引数と観測が署名の観測の形（`ShapeTargets`）に合うことから、観測の対象を呼出しの効果の操作の名前の原子が許す。観測の形をどの応答から得たかによらない |
| `ConfigTyE.io_target_sound` | 一段の対象健全性。末尾効果 Eb を固定した型付きの構成の IO の事象の観測の対象は、その操作の名前の Eb の原子が σ の下で許す |
| `ConfigTyE.event_target_sound` | 同じ一段の、事象の種類によらない形。対象を持つ事象は IO の事象である |
| `ConfigStep.release_targets_nil` | 解放の事象は対象を観測せず、その出どころは明示 close の呼出しか、自動解放で実際に解放を始めた応答である |
| `ConfigStepTargetStatement`・`config_step_target_sound` | 一段の対象健全性の言明と証明 |
| `ConfigReachableTargetStatement`・`config_reachable_target_sound` | 到達先の対象健全性の言明と証明。空の資源表の初期構成 `Config.initial q` から `ConfigSteps` で到達した構成の IO の事象の観測の対象を、開始の効果 ε が許す |
| `ConfigReachableTargetEventStatement`・`config_reachable_target_sound_event` | 到達先の、事象の種類によらない形 |
| `ConfigStep.of_io_step` | 旧規則の IO の一段は、同じ応答を資源表を保つ状態付きの応答として読む応答の表の下で、同じ事象と同じ資源表の構成の一段になる |

非公開の補助は、`shapeTable`（IO の関係だけを観測の形の条件に置き換えた表）と `shapeTable_fields`・`shapeTable_target`、`adequate_member`（`MainTargets` の非公開の同名・同内容の補題の写し）、`stateful_io_target`、`io_target_of_label` である。

### 表層の系（`SurfaceConfigMain`、名前空間 `Benitoite.Release.Refinement.Surface`）

| 完全名 | 内容 |
|---|---|
| `main_config_start` | main の宣言の形と開始の条件から、宣言した効果 ε を末尾に持ち、資源表が空の開始の構成の型付けを得る |
| `surface_config_effect_soundness` | 空の効果を宣言した main を空の資源表から始めた構成の実行の到達先は、事象を伴う遷移をせず、未処理の操作を呼ばない。事象の列は空で、資源表は空のまま |
| `surface_config_target_sound`・`surface_config_target_sound_event` | main の宣言した効果 ε が、構成の実行の到達先での IO の対象を許す。事象の種類によらない形も置いた |

### 対象の例（`SurfaceConfigTargetExamples`、名前空間 `Benitoite.Release.Refinement.Surface.ConfigTargetExamples`）

応答の表は `ScopeModels.statefulResponses reply (table p)`（`replies`）である。資源に分類されない IO を実例の表の応答から資源表を保って持ち上げ、資源関数・資源の IO・四資源の解放は任意の `reply` に任せる。

| 完全名 | 内容 |
|---|---|
| `replies`・`stateful`・`lift_io`・`config_facts` | 応答の表、状態付きの信頼条件（`ExternalModels.targets_stateful`）、非資源の IO の応答の持ち上げ、プログラムの三検査と信頼条件の組 |
| `config_main_observed` | 表層の main を空の資源表から始めた構成の実行が、観測 `/data/a.txt` を含む読取りの事象へ到達し、その観測を main の宣言した効果が許す。前提が同時に満たせることの確認 |
| `config_narrow_rejected` | 本番の規則は `/etc/passwd` を読む main を上限 `{File.Read["/data/**"]}` で型付けない（構成の到達先の対象健全性から） |
| `config_no_write_event_passwd` | 末尾に `{File.Write["/data/**"], File.Read}` を持つ型付きの構成からは、観測に `/etc/passwd` を含む書き込みの事象の遷移はない |
| `config_readCall_no_passwd`・`config_readCall_observed`・`config_readCall_allowed` | 範囲付きの読取りの閉包を空の資源表から始めた実行の到達先の読取りは `/etc/passwd` を観測しない。開始の構成は一段で観測 `/data/a.txt` の事象へ進み、その観測を開始の効果が許す |

## 証明の分け方

| 構成の遷移 | 対象健全性の根拠 |
|---|---|
| `E_Ordinary`・`E_InternalPrim` | L.06v の `Step.ordinary_of_independent`・`Step.ordinary_of_internal` から、IO の事象を出さない |
| `E_IO`・`E_IOErr`・`E_Exit` | 閉じた view の型付き実引数（`primitive_view_inputs`）と、状態付きの応答の契約 `StatefulResponseContract.io_valid` が与える観測の形から `Builtins.ShapeOk.obs_allowed` で許可を得て、`ContTy.allows_end` で継続の末尾へ移す。始点の資源表の整形式は `ConfigTyE` の第二成分から得る |
| 明示 close・自動解放 | 事象は解放の事象であり、IO の事象でない。解放の事象の対象は空である |
| その他 | 事象を出さない |

`Builtins.ShapeOk.obs_allowed` は、既存の `Builtins.TargetAgreement.obs_allowed`（観測の形から許可を導く証明）を、IO の関係だけを観測の形の条件に置き換えた表に適用して得た。型付けと効果の欄が元の表と同じであることは `Builtins.TypingFieldsEq` の七欄の `rfl` で示し、`BuiltinArgs.of_fields` で実引数の型付けを移した。

旧の言明（`StepTargetStatement`・`ReachableTargetStatement`）を資源の区分を持つ表に当てはめる証明は書いていない。新しい言明は、状態を持たない応答の対象条件 `B.TargetAgreement P` を前提に置かない。構成の遷移の IO の事象は状態付きの応答だけから生じ、その観測の形は `StatefulCoreAssumptions` の応答の契約が要求するためである。旧の一段の言明が持つ `σ.Valid` の前提も、証明で使わないので置いていない。到達先の言明では、開始の条件から `σ.Valid` を得て `ConfigTyE.steps_preserved` に渡す。

脱糖の型の保存（`Surface.desugar_typed`）の言明と証明は変えていない（`Surface/Theorems.lean` の差分は0行）。表層の系は、状態付きの信頼条件が含む `CoreAssumptions` から同じ `desugar_typed` を適用し、資源表は開始の構成で初めて空の表として現れる。局所例5で、言明が従前の形のままであることを確かめた。

## 完了条件と検査

Lean は作業木の `formal/` から、取りまとめの台本（作業木の `formal/` を別機へ送り、そこで `nice -n 10 lake <引数>` を走らせる）で実行した。下の表では台本の名前を `remote-lake` と書き、担当の名前の引数を省く。既定ビルドは `lakefile.toml` の `-M 12288` を使い、一つのファイルの検査にも `-M 12288` を付けた。`<tmp>` は担当の一時の置き場である。

| 完了条件 | 確かめた内容 |
|---|---|
| 一段の対象観測を保存 | `ConfigTyE.io_target_sound` と `config_step_target_sound`。構成のすべての遷移について場合分けし、IO の事象は状態付きの応答の観測の形から、継続の末尾の効果の許可を得た。例の章の `config_no_write_event_passwd` で、上限の外の対象を観測する書き込みの事象の遷移がないことを確かめた |
| 到達先の対象観測を保存 | `config_reachable_target_sound`・`config_reachable_target_sound_event` と表層の `surface_config_target_sound`・`surface_config_target_sound_event`。空の資源表の初期構成の型付け（`config_initial_typing`）を L.06y の `ConfigTyE.steps_preserved` で到達先へ移した。例の章の `config_main_observed`・`config_readCall_allowed` で前提が同時に満たせ、観測が空でない事象へ到達することを、`config_narrow_rejected`・`config_readCall_no_passwd` で上限の外の観測が排除されることを確かめた |
| 解放事象の対象は空 | `ConfigStep.release_targets_nil`。事象の種類によらない形の言明では、解放と起点の発行の事象に義務が生じない。局所例1・2で、明示 close の一段と自動解放の一段の事象を確かめた |
| 脱糖の型の保存は同じ言明 | `Surface/Theorems.lean` の基準からの差分は0行。表層の系は同じ `desugar_typed` を適用する。局所例5で言明の形を確かめた |
| 既定ビルドが `sorry` なしで通る | 下表のとおり |
| 公理依存の監査（A-L） | 公開の25宣言。許可外の公理と `sorryAx` は各0件 |

| コマンド | 終了と出力 |
|---|---|
| `remote-lake build Benitoite.Release.Refinement.SafeCheckConfig Benitoite.Release.Refinement.MainConfigEffects` | 終了0。`Build completed successfully (843 jobs).`、`[remote-lake] sync=1s run=5s rc=0`。別機の写しに L.06v の章が未ビルドだったため、新しい章の検査の前に走らせた |
| `remote-lake env lean -M 12288 Benitoite/Release/Refinement/MainConfigTargets.lean` | 終了0、出力なし（誤り・警告は0件）。`[remote-lake] sync=1s run=2s rc=0`。初回は上記の依存の未ビルドで終了1（`object file ... SafeCheckConfig.olean ... does not exist`）であり、Lean の誤りではない |
| `remote-lake build Benitoite.Release.Refinement.MainConfigTargets Benitoite.Release.Refinement.SurfaceMain Benitoite.Release.Refinement.SurfaceTargetStepExamples` | 終了0。`Build completed successfully (1061 jobs).`、`[remote-lake] sync=1s run=1330s rc=0`。所要の大半は、別機の写しの表層の章（L.06v の取り込みより前の版）の作り直しである |
| `remote-lake env lean -M 12288 Benitoite/Release/Refinement/SurfaceConfigMain.lean` | 終了0、出力なし。`[remote-lake] sync=1s run=2s rc=0` |
| `remote-lake build Benitoite.Release.Refinement.SurfaceConfigMain` | 終了0。`Build completed successfully (1042 jobs).`、`[remote-lake] sync=1s run=2s rc=0` |
| `remote-lake env lean -M 12288 Benitoite/Release/Refinement/SurfaceConfigTargetExamples.lean` | 終了0、出力なし。`[remote-lake] sync=1s run=2s rc=0` |
| `remote-lake build` | 終了0。`✔ [2592/2595] Built Benitoite.Release.Refinement.SurfaceConfigTargetExamples (2.5s)`、`✔ [2594/2595] Built Benitoite (1.7s)`、`Build completed successfully (2595 jobs).`、`[remote-lake] sync=1s run=5s rc=0`。記録の中の `declaration uses 'sorry'` と `sorryAx` は0件、`error` で始まる行と `✖` は0件、`⚠` の行は112件で、L.06v の記録と同数である。新しい三つの章の警告は0件である |
| `remote-lake env lean -M 12288 <tmp>/R50L06aaChecks.lean` | 終了0。`"7 configuration target checks"` と下記の A-L の出力。`[remote-lake] sync=1s run=2s rc=0`。`rg -c '^example ' <tmp>/R50L06aaChecks.lean` は `7`。誤りと警告は0件 |
| `git diff --check 80174467ccec521aba5fed3f91d1f3c8be753e51` | 終了0、出力なし。未追跡の三つの新しい章の行末の空白は、`grep -c '[[:space:]]$'` で各0件 |

| 記録（台本と ssh の行を除く） | バイト数 | SHA-256 |
|---|---:|---|
| 最終の既定ビルド | 381901 | `4c3d46a0e0c270bb203f994dae618579c828d10be956cb1b7fb5f3f399ac5eaf` |
| 局所例の入力（末尾に全文） | — | `d2f68d7b672dea23b55c9b58a7cd488ff982d18bc8d9cd01c0f9cec5481e21b7` |
| 局所例と A-L の出力 | — | `2c8b3050a4eaffd3f5a2acbf6e96c472551e3251010ea379e6b53cb51ae0a38c` |

局所例の初回は終了1であった。例5の暗黙の引数 `op` の型を、核の `OpPrim` と取り違えたためである。`Surface.OpPrim` に直して通した。定理の言明と三つの章は変えていない。

```sh
git diff 80174467ccec521aba5fed3f91d1f3c8be753e51 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

Rust の追加行の検査は終了1、該当0行であった。基準からの Rust のファイルの変更は0件である。

## 試験の作成時の関門

Lean の例の章 `SurfaceConfigTargetExamples` を加えた。局所例7件は一時のファイルに置き、本記録の末尾に載せる。

| 問い | 回答 |
|---|---|
| 守る契約 | 構成の到達先の対象健全性が、具体の表層のプログラムと状態付きの信頼条件を満たす表の上で前提を同時に満たし（`config_main_observed`・`config_readCall_allowed`）、上限の外の観測を排除する（`config_narrow_rejected`・`config_readCall_no_passwd`・`config_no_write_event_passwd`） |
| 検出する退行 | 構成の対象健全性の前提が実例の表で満たせなくなる（空疎になる）。状態付きの応答の契約から観測の形が外れ、範囲を照合しない許可を認める。非資源の IO の持ち上げが事象や資源表を変える |
| 既存の例が届かない理由 | 既存の対象の例（`SurfaceTargetObservedExamples`・`SurfaceTargetStepExamples`）は旧の `Step`・`Steps` と旧の言明だけを使い、資源表と状態付きの応答を持たない。旧の言明は L.06ac で撤去するので、同じ契約の確認を構成の言明に移す必要がある。既存の例の準備（プログラム・表・型付け・開始の条件）は再利用し、写していない |
| 試験専用の差し込み口 | 不要。`ConfigStep.of_io_step` は公開の定理で、例の章のほか、旧規則の IO の段を構成へ移す後の単位でも使える。`replies`・`lift_io` は例の章の中の定義である |

局所例は、明示 close と自動解放の事象の対象（例1・2）、言明が `TargetAgreement` を前提に持たず空の資源表から始めること（例3・4）、`desugar_typed` の言明（例5）、非空の資源表での IO の段の持ち上げ（例6）、表層の main の開始の構成（例7）を確かめる。

## A-L の出力

`remote-lake env lean -M 12288 <tmp>/R50L06aaChecks.lean` の出力である。25宣言のすべてが `[propext, Classical.choice, Quot.sound]` である。非公開の補助（`shapeTable`・`stateful_io_target`・`io_target_of_label` など）は公開の宣言が使うので、その公理依存に含まれる。

```text
"7 configuration target checks"
'Benitoite.Release.Refinement.Builtins.ShapeOk.obs_allowed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.io_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.event_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.release_targets_nil' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStepTargetStatement' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigReachableTargetStatement' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigReachableTargetEventStatement' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.config_step_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_reachable_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_reachable_target_sound_event' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.of_io_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.main_config_start' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_config_effect_soundness' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_config_target_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_config_target_sound_event' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.ConfigTargetExamples.replies' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.ConfigTargetExamples.stateful' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.ConfigTargetExamples.lift_io' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_facts' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_main_observed' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_narrow_rejected' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_no_write_event_passwd' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_readCall_no_passwd' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_readCall_observed' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_readCall_allowed' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

## 計画からのずれ

単位の行は `MainTargets`・`SurfaceMain` と対象の例を編集先に挙げる。本単位は新しい言明と証明を、新しい三つの章に置いた。`MainTargets` は `MainTheorems` を通して `MainEffects` 以降の多くの章に import され、`SurfaceMain` も表層の例の章に import される。書き換えると既定ビルドの作り直しが広がり、旧の言明も使えなくなる。L.06z・ab・v と同じく、新しい章に置けば作り直しは新しい章と根の `Benitoite` だけになる。旧の言明（`StepTargetStatement`・`ReachableTargetStatement`・`ReachableTargetEventStatement`）、`MainTargets` の `StateTyE.io_target_sound`、`SurfaceMain` の `surface_effect_soundness`・`surface_target_sound` はそのまま残した。

新しい言明は、旧の言明の `B.TargetAgreement P` と、一段の言明の `σ.Valid` を前提に持たない。前者は「証明の分け方」に書いた理由で不要であり、後者は証明で使わない。前提を減らしたので、言明は旧の形より強い。

別機の写しの表層の章の作り直しを含むビルド一回が 1330 秒（約22分）かかり、依頼の「一つのコマンドが20分を超えたら止める」の目安を超えた。取りまとめの注記にある初回の増分ビルドに当たると判断し、止めずに完了を待った。以後のビルドは数秒で終わった。

## 申し送り

- L.06ac：新しい言明 `ConfigStepTargetStatement`・`ConfigReachableTargetStatement`・`ConfigReachableTargetEventStatement` と証明、表層の系 `main_config_start`・`surface_config_effect_soundness`・`surface_config_target_sound`・`surface_config_target_sound_event` を渡す。旧の言明と旧の表層の系、旧の対象の例の撤去、公開の言明の切替、01-12「確かめる性質」と 07-04 の写しは L.06ac の割り当てである。撤去のとき、`ConfigTargetExamples` が既存の例の章の準備（`TargetObservedExamples.reach`・`TargetStepExamples.readCall_observed` など）を使うので、旧の言明を使わない準備の部分は残す必要がある。`Builtins.ShapeOk.obs_allowed` は既存の `Builtins.TargetAgreement.obs_allowed` を使うので、後者を残すか、証明を前者へ移す必要がある。
- L.06ac：旧の `ProgramGuarantees`（`StandardModelApplication`）は `reachable_target_sound` を含む。完成表への新しい言明の適用は、`included_stateful_premises` が与える `StatefulCoreAssumptions` で `config_reachable_target_sound` を使える。
- L.06ap：公理監査の対象の対象健全性には、`ConfigTyE.io_target_sound`・`config_step_target_sound`・`config_reachable_target_sound`・`config_reachable_target_sound_event` と表層の系を完全名で加える。
- 取りまとめ：作業末の work、sandbox の外の試験、全比較、独立レビューは未実施である。Rust のファイルを変えていないので、Rust の clippy と統合試験は未実施である。最大常駐量は採取の割り当てがなく未取得である。

## 局所例と A-L の再現

次のコードを `R50L06aaChecks.lean` に保存し、上記の `remote-lake env lean -M 12288` に渡す。

<details>
<summary>R50L06aaChecks.lean</summary>

```lean
import Benitoite.Release.Refinement.SurfaceConfigTargetExamples

namespace Benitoite.Release.Refinement
noncomputable section

private def replies (base : Builtins.StatefulResponses) : Builtins.StatefulResponses :=
  { base with resourceResponse := fun b _ _ _ ws R out err R' =>
      ∃ fn, ResourceOperation.lookup b = some (.call fn) ∧ fn.Response ws R out err R' }

private def call (b : PrimName) (arg : Val) : Closure :=
  Closure.pure (.app (.prim b [] [] []) [arg])

private def reader : Val := .const (.opaque "File.Reader" 17)
private def readerOpen : ResourceEntry := ⟨.opaque "File.Reader" 17, .open, .reader⟩
private def readerClosed : ResourceEntry := { readerOpen with status := .closed }
private def before : ResourceState := ResourceState.empty.set 17 readerOpen
private def after : ResourceState := before.set 17 readerClosed
private def ok : Val := .con "Result.Ok" [.base .unit, .opaque "IOError" (.fixed .top)] [.const .unit]

private theorem close_step {P B σ k μ sg base}
    (sig : B.sig "File.closeReader" = some sg) (kind : sg.kind = .resourceClose) :
    ConfigStep P B σ (replies base) (.run (call "File.closeReader" reader) k μ, before)
      (some (.release reader none)) (.run (Closure.pure (.ret ok)) k μ, after) := by
  refine .E_ResourceClose (rs := []) rfl sig kind rfl ⟨.close .reader, rfl, ?_⟩
  exact ⟨reader, .released none, rfl,
    .opened (id := 17) (entry := readerOpen) ⟨rfl, rfl, rfl⟩ rfl rfl, rfl, Or.inl ⟨_, rfl⟩⟩

-- 1. 明示 close の一段の解放の事象は対象を持たない。
example {P : Program} {B : Builtins} {σ : PathEnv} {k : Cont} {μ : Store} {sg : PrimSig}
    {base : Builtins.StatefulResponses}
    (sig : B.sig "File.closeReader" = some sg) (kind : sg.kind = .resourceClose) :
    (Event.release reader none).targets = [] :=
  (close_step (P := P) (σ := σ) (k := k) (μ := μ) (base := base) sig kind).release_targets_nil.1

-- 2. 自動解放の一段（解放を始めた応答）の事象も対象を持たず、事象によらない形の言明の義務は空である。
example {P B σ reply c c' v} (step : ConfigStep P B σ reply c (some (.release v none)) c') :
    ∀ t ∈ (Event.release v none).targets, False := by
  intro t ht
  rw [step.release_targets_nil.1] at ht
  cases ht

-- 3. 一段の対象健全性の言明は、状態を持たない応答の対象条件 `TargetAgreement` を前提に持たない。
example (P : Program) (B : Builtins) (σ : PathEnv) (reply : Builtins.StatefulResponses) :
    ConfigStepTargetStatement P B σ reply =
      (P.WellFormed → P.WellTyped B → P.EffectsOk B → B.StatefulCoreAssumptions P reply →
        ∀ Eb c c' b ws o obs, ConfigTyE P B σ Eb c → ConfigStep P B σ reply c (some (.io b ws o obs)) c' →
          ∃ e l, B.sig b = some e ∧ e.opEff = some l ∧ ∀ t ∈ obs, Eff.Allows σ B.effKind Eb l t) := rfl

-- 4. 到達先の言明は、空の資源表の初期構成から始める。
example (P : Program) (B : Builtins) (σ : PathEnv) (reply : Builtins.StatefulResponses) :
    ConfigReachableTargetStatement P B σ reply =
      (P.WellFormed → P.WellTyped B → P.EffectsOk B → B.StatefulCoreAssumptions P reply →
        ∀ q a ε, ClosureTy P B StoreTy.empty [] none q a ε → StartCondition P B σ q →
          ∀ evs c c' b ws o obs,
            ConfigSteps P B σ reply (.run q [] Store.empty, ResourceState.empty) evs c →
            ConfigStep P B σ reply c (some (.io b ws o obs)) c' →
            ∃ e l, B.sig b = some e ∧ e.opEff = some l ∧ ∀ t ∈ obs, Eff.Allows σ B.effKind ε l t) := rfl

-- 5. 脱糖の型の保存は、資源表を含まない従前の言明のままである。
example {p : Surface.Program} {B : Builtins} {op : Surface.OpPrim}
    (hwf : p.WellFormed) (hwt : p.WellTyped B op)
    (hA : Builtins.ValueAssumptions (Surface.desugarProgram op p) B) :
    (Surface.desugarProgram op p).WellFormed ∧ (Surface.desugarProgram op p).WellTyped B ∧
      (Surface.desugarProgram op p).EffectsOk B :=
  Surface.desugar_typed hwf hwt hA

-- 6. 旧規則の IO の段を持ち上げた構成の一段は、元の事象と資源表を保つ（非空の資源表でも）。
example (p : String) (reply : Builtins.StatefulResponses) :
    ConfigStep (Surface.TargetObservedExamples.core p) (Surface.TargetObservedExamples.table p)
      Surface.TargetStepExamples.σ0 (Surface.ConfigTargetExamples.replies p reply)
      (.run Surface.TargetStepExamples.readClosure [] Store.empty, before)
      (some (.io "File.readTextIn" [.checked Surface.TargetStepExamples.dataTarget] (.err "IO")
        [Surface.TargetStepExamples.dataTarget]))
      (.error ["IO"] [] Store.empty, before) :=
  ConfigStep.of_io_step (Surface.ConfigTargetExamples.lift_io p reply before (by rfl))
    (Surface.TargetStepExamples.readCall_observed p)

-- 7. 表層の main を空の資源表から始める開始の構成は、宣言した効果を末尾に持って型が付く。
example (p : String) (reply : Builtins.StatefulResponses) :
    ∃ a, Surface.MainReturn a ∧
      ConfigTyE (Surface.TargetObservedExamples.core p) (Surface.TargetObservedExamples.table p)
        Surface.TargetStepExamples.σ0 Surface.TargetObservedExamples.readEff (Config.initial Surface.mainClosure) := by
  obtain ⟨a, hret, _, _, h, _⟩ := Surface.main_config_start (Surface.TargetObservedExamples.wellFormed p)
    (Surface.TargetObservedExamples.wellTyped p)
    (Surface.ConfigTargetExamples.stateful p reply).toCoreAssumptions
    (Surface.TargetObservedExamples.hasMain p) (Surface.TargetObservedExamples.ready p)
  exact ⟨a, hret, h⟩

#eval "7 configuration target checks"

end
end Benitoite.Release.Refinement

#print axioms Benitoite.Release.Refinement.Builtins.ShapeOk.obs_allowed
#print axioms Benitoite.Release.Refinement.ConfigTyE.io_target_sound
#print axioms Benitoite.Release.Refinement.ConfigTyE.event_target_sound
#print axioms Benitoite.Release.Refinement.ConfigStep.release_targets_nil
#print axioms Benitoite.Release.Refinement.ConfigStepTargetStatement
#print axioms Benitoite.Release.Refinement.ConfigReachableTargetStatement
#print axioms Benitoite.Release.Refinement.ConfigReachableTargetEventStatement
#print axioms Benitoite.Release.Refinement.config_step_target_sound
#print axioms Benitoite.Release.Refinement.config_reachable_target_sound
#print axioms Benitoite.Release.Refinement.config_reachable_target_sound_event
#print axioms Benitoite.Release.Refinement.ConfigStep.of_io_step
#print axioms Benitoite.Release.Refinement.Surface.main_config_start
#print axioms Benitoite.Release.Refinement.Surface.surface_config_effect_soundness
#print axioms Benitoite.Release.Refinement.Surface.surface_config_target_sound
#print axioms Benitoite.Release.Refinement.Surface.surface_config_target_sound_event
#print axioms Benitoite.Release.Refinement.Surface.ConfigTargetExamples.replies
#print axioms Benitoite.Release.Refinement.Surface.ConfigTargetExamples.stateful
#print axioms Benitoite.Release.Refinement.Surface.ConfigTargetExamples.lift_io
#print axioms Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_facts
#print axioms Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_main_observed
#print axioms Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_narrow_rejected
#print axioms Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_no_write_event_passwd
#print axioms Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_readCall_no_passwd
#print axioms Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_readCall_observed
#print axioms Benitoite.Release.Refinement.Surface.ConfigTargetExamples.config_readCall_allowed
```

</details>
