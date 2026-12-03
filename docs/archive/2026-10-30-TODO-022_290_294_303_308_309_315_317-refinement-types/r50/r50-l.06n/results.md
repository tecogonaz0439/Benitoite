# R50-L.06n の結果

基準 B_WORK は `0c431daf299bd07f7a5100fe4b8cf5977583ec6a`、ブランチは `m014/r50-l.06n` である。

## 資源表と構成

- [RuntimeSyntax.lean](../../../../../formal/Benitoite/Release/Refinement/RuntimeSyntax.lean) に `ResourceState`、`Config`、`Config.initial` を定義した。表は不透明値の ID で引く。行の不在は未発行、行の `status` は発行済みの開閉を表す。Writer の先行書込失敗は `IOError` の不透明 ID と理由を保持する。Listener は割り当てられたポートを、Exchange は保持した要求と応答済みかどうかを記録する。送信を試みて失敗した後も、処理系が二度目の応答を拒否する場合は応答済みである。[File の書込みと解放](../../../../../crates/benitoite/src/builtins/funcs/file.rs#L1139)・[HTTP の応答](../../../../../crates/benitoite/src/runtime/io/http.rs#L717)
- [StateTyping.lean](../../../../../formal/Benitoite/Release/Refinement/StateTyping.lean) に `ResourceEntry.WellFormed` と `ResourceWF` を定義した。表の有限性、発行値の ID・内容の種別・組込み表の分類の一致、不透明定数の適格性を要求する。Listener の実ポートは1〜65,535、Exchange の保持値はストアなしで型が付き、値と範囲が閉じ、任意の有効な経路環境で適格な要求である。型の鍵 `Benitoite.Network.Http.Request` は受信した要求の既存の公開宣言名であり、追加対象の data に対する C7 の規則を使う。[HTTP の要求宣言](../../../../../crates/benitoite/src/prelude/stdlib/Network/Http.bnt#L35)・[C7](../signatures.md#c7-型パラメータdata標準表)
- `Config` は `State × ResourceState` であり、初期構成は `(.run q [] Store.empty, ResourceState.empty)` である。`ConfigTy` と `ConfigTyE` は元の型付けと `ResourceWF` の連言である。空表の整形式を `ResourceWF.empty` で証明した。

Writer の書込みは先行失敗のエラーを返す。明示解放は同じ理由を `IOErrorKind.Other` で返す。この二つの応答に必要な情報として不透明 ID と理由を別々に持つ。Exchange の応答段階は開閉と独立している。応答を完了しても、その後の解放まで要求を取り出せるためである。[Writer の宣言](../../../../../crates/benitoite/src/prelude/stdlib/IO/File.bnt#L86)・[Http の要求取得](../../../../../crates/benitoite/src/builtins/funcs/http_server.rs#L128)

## 影響候補の割り当て

[再設計時の一覧](../r50-l.06/resource-impact.md)の169パスは B_WORK でも元の検索式に一致し、新規候補・漏れ・重複は各0件であった。作業差分では、`ConfigTy` が `StateTy` を参照するため `StateTyping.lean` がその検索に加わる。既存一覧の担当は各パスで有効である。追加の検索で拾った旧ファイルと、一覧外の直接 import 元の確認先を下表に記す。各パスは `formal/Benitoite/Release/Refinement/` を起点とする。

| 主担当 | 今回追加で確認するファイル | 確認する境界 |
|---|---|---|
| n | `RuntimeSyntax`、`StateTyping` | 構成と構成の型付け |
| o | `Adequate`、`FunctionNameMap`、`Le`、`NumericRepresented`、`Subst` | `ResourceWF` が参照する値の適格性と定義順。核の構文を直接読む型付け・篩の境界 |
| s | `EmbeddedLocalRefs`、`LegacyFullEmbeddingExamples`、`LegacyStateEmbeddingExamples`、`LegacyStateInputs`、`LegacyStateTyping` | 旧 Release の型付き状態を空資源表に対応させる境界 |
| t | `ExternalRangeWitness` | 外部呼出しの事象・対象と資源表の保持 |
| u | `BooleanResult`、`BuiltinTypingTransport`、`CloseTyping`、`TypeShiftContracts`、`TypingShift` | 応答の前提を参照する型付けの移送 |
| v | `Surface/PredicateSimulationBackward`、`Surface/PredicateSimulationForward`、`Surface/PredicateSimulationProjectionDeclared`、`Surface/PredicateSimulationProjectionValidity`、`Surface/PredicateSimulationRuntime`、`Surface/PredicateSimulationScalarControl`、`Surface/Syntax` | 片側の一段や型付き状態を仮定するシミュレーションと表層構文 |
| w | `Preparation` | 開始時の経路環境の条件と空資源表 |
| x | `ApplicationInputs`、`CaptureRegularity`、`HiddenCaptureBoundary`、`IntervalRelationBoundary`、`LocalInvariant`、`MatchStateExamples`、`MatchStateLeaves`、`MethodRangeExamples`、`RangeState`、`ReferenceCalls` | 通常規則の保存に渡す状態の射影と、捕捉・範囲・局所の不変条件 |
| z | `EffectSoundnessExamples` | 末尾効果に対する公開事象の例 |
| aa | `PublicNames`、`ScopePublicTyping`、`SurfaceTargetStepExamples` | 範囲付きの実行の葉と対象の射影 |
| ac | `formal/Benitoite.lean` | 既定ビルドの集約入口 |
| am | `formal/Benitoite/Exchange/RefinedJson.lean` | 核の構文を直接参照する交換の読者 |
| ap | `OperationRangeExamples`、`RangeProgramExamples` | 範囲を持つ既存例の開始構成 |

`formal/` の Lean ソースから `import` を読み、逆向きに辿った数を示す。推移の件数は直接の import 元を含む。この数はビルドの依存範囲であり、改稿の件数は各単位の証明と実入口で確認する。

| 起点 | 直接 | 推移 | 推移のうち169ファイルの一覧外 |
|---|---:|---:|---:|
| `Syntax` | 6 | 1,030 | 875 |
| `RuntimeSyntax` | 4 | 873 | 718 |
| `StateTyping` | 4 | 743 | 599 |
| `BuiltinResponse` | 5 | 837 | 687 |
| `ConstraintAssumptions` | 8 | 834 | 686 |
| `Semantics` | 5 | 844 | 693 |

検索には以下の式を用いた。二つ目と三つ目の検索で拾った一覧外のファイルは各22件、和集合は43件である。このうち `StateTyping` は本単位の編集先であり、残る42件には後続の確認担当を付けた。

```sh
git grep -l -E 'ioResponse|releaseResponse|B\.delta|Step P B|Steps P B|StateTy P B' \
  0c431daf299bd07f7a5100fe4b8cf5977583ec6a -- 'formal/Benitoite/*.lean'
rg -l -g '*.lean' 'StateTyE|State\.Final|Step\.E_[A-Za-z]|StepSelection|step_sound|BeforeErrorSteps' \
  formal/Benitoite/Release/Refinement
rg -l -g '*.lean' '^import Benitoite\.Release\.Refinement\.(Syntax|RuntimeSyntax|StateTyping|BuiltinResponse|ConstraintAssumptions|Semantics)$' formal
```

## 代表三件の局所試行

一時の関係 `TrialStep` に、既存の三規則を選んで資源表を加えた。各規則で始点の表を終点へ渡す。元の `Step` は構成の状態を射影して得る。試行の保存では、既存の `StateTyE.step_preserved` にこの射影を渡し、終点の `ResourceWF` は表の等号で運ぶ。

| 旧ファイルと規則 | 一時モデルで必要になった変更 |
|---|---|
| `FiniteStepPreservation` の `E_Mark` | 始点・終点を同じ資源表との組にし、保存の前提を `ConfigTyE` にした。空の事象と継続枠を外す計算は従来の規則に委ねた |
| `ModelTargetsApplications` の `File.readTextIn` | `E_IO` に対応する試行で、元の IO 応答の値と対象 `.path ["data", "a"]` を渡した。範囲と対象の証拠は同じ応答を使い、資源表は始点と終点で同一である |
| `ResourceReleaseModel` と `ResourceReleaseLeaves` の `File.Handle` の自動解放失敗 | `ExternalModels.targets` が分類する `File.Handle` の応答で `E_RelErr` を構成し、解放事象とエラーの終点を得た。試行の解放規則はこの名前に限定する |

## 局所検査と A-L

Lean のコマンドは `<repo>/formal` で実行した。`R50_LOCK_DIR` と `R50_LOCKED_LAKE` は依頼にあるロックディレクトリと包みを指す。直接の型検査は `-M 12288`、既定ビルドは `lakefile.toml` の同じ上限を使った。

```sh
lake_r50() {
  LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

| 完了条件 | コマンドと結果 |
|---|---|
| 資源表と構成 | `lake_r50 env lean -M 12288 Benitoite/Release/Refinement/RuntimeSyntax.lean`。終了0、`[lake-locked] wait=0s run=0s rc=0` |
| 構成の型付け | `lake_r50 env lean -M 12288 Benitoite/Release/Refinement/StateTyping.lean`。終了0、`[lake-locked] wait=0s run=0s rc=0` |
| 表の整形式の正負例 | `lake_r50 env lean -M 12288 <tmp>/ResourceConfigWF.lean`。終了0、`[lake-locked] wait=0s run=1s rc=0`。7例を型検査した。四資源の行を持つ有限表、閉じた ID と未発行 ID の区別、未発行・種別違いの ID を指す値の型付けを示した。違う鍵の行、発行値と内容の種別の不一致、Listener のポート0は整形式でないことを示した |
| 旧ファイルの割り当て | 上記の `git grep` と `rg` の出力を集合で照合した。元の一覧169件、追加確認対象42件と今回の編集対象2件。追加の割り当て表の検査出力は `assigned 44` |
| 代表三件の持ち上げと保存 | `lake_r50 env lean -M 12288 <tmp>/ResourceConfigTrial.lean`。終了0、`[lake-locked] wait=0s run=1s rc=0`。三規則を元の `Step` へ射影し、`trial_preserves` が終点の `ConfigTyE P B σ Eb dst` を返すことを確かめた。試行の補題の公理は `[propext, Classical.choice, Quot.sound]` |
| 旧署名への直接の適用 | `lake_r50 env lean -M 12288 <tmp>/ResourceConfigLegacyFailure.lean`。終了1、`[lake-locked] wait=0s run=1s rc=1`。三件とも `State × ResourceState` を `Step` の `State` 引数に渡す箇所で失敗した |
| 既定ビルド | `lake_r50 build`。初回は20分の上限前に停止した。最後の進捗は `[2415/2586] Running Benitoite.Release.Refinement.Surface.SetSizeRelationEntryExamples (+ 9 more)`、終了1。その実行の PID が消えたことを確認して、残った自分のロックだけを除いた。増分で再開したビルドは終了0、`Build completed successfully (2586 jobs).`、`[lake-locked] wait=0s run=599s rc=0` |
| `sorry` の確認 | `rg -n 'declaration uses .sorry.\|sorryAx' <tmp>/build.log` と `rg -l --hidden --no-ignore -g '*.trace' 'declaration uses .sorry.\|sorryAx' .lake/build`。いずれも終了1、該当0行。初回の再構築で更新し、再開時に再利用した成果物の記録も含めて照合した |
| A-L | `lake_r50 env lean -M 12288 <tmp>/ResourceConfigAxioms.lean`。終了0、`[lake-locked] wait=0s run=1s rc=0`。出力22行のうち公理なし17行、許可された三公理だけを使うもの5行、`sorryAx` 0件 |
| 差分の空白 | `git diff --check 0c431daf299bd07f7a5100fe4b8cf5977583ec6a`。終了0、出力なし |

一時モデルの初回の型検査では、`E_IO` の効果引数の推論と、負例の異なる文字列の等号の消去に失敗した。効果と範囲の実引数を明示し、文字列の不一致を `decide` で証明した。旧署名への適用は、成功を確認する試行とは独立した負例ファイルで検査した。

旧署名への適用が拒否された箇所である。

```text
ResourceConfigLegacyFailure.lean:63:15: error: Application type mismatch: The argument
  (State.run unitBody [Frame.mark] Store.empty, R)
ResourceConfigLegacyFailure.lean:66:35: error: Application type mismatch: The argument
  (State.run readBody [] Store.empty, R)
ResourceConfigLegacyFailure.lean:71:40: error: Application type mismatch: The argument
  (State.run unitBody [Frame.release legacyHandle] Store.empty, R)
```

三件の診断に共通する型の差である。

```text
has type
  State × ResourceState
but is expected to have type
  State
```

A-L の出力である。`ResourceConfigAxioms.lean` は `Benitoite.Release.Refinement.StateTyping` を import し、以下の各宣言を `#print axioms` に渡した。

```text
'Benitoite.Release.Refinement.ResourceKind' does not depend on any axioms
'Benitoite.Release.Refinement.instDecidableEqResourceKind' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceKind.opaqueName' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceStatus' does not depend on any axioms
'Benitoite.Release.Refinement.instDecidableEqResourceStatus' does not depend on any axioms
'Benitoite.Release.Refinement.ExchangeResponsePhase' does not depend on any axioms
'Benitoite.Release.Refinement.instDecidableEqExchangeResponsePhase' does not depend on any axioms
'Benitoite.Release.Refinement.WriterFailure' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceContents' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceContents.kind' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceEntry' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceState' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceState.empty' does not depend on any axioms
'Benitoite.Release.Refinement.Config' does not depend on any axioms
'Benitoite.Release.Refinement.Config.state' does not depend on any axioms
'Benitoite.Release.Refinement.Config.resources' does not depend on any axioms
'Benitoite.Release.Refinement.Config.initial' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceEntry.WellFormed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ResourceWF' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ResourceWF.empty' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE' depends on axioms: [propext, Classical.choice, Quot.sound]
```

Rust の追加行に対する指定の検査は終了1、該当0行であった。

```sh
git diff 0c431daf299bd07f7a5100fe4b8cf5977583ec6a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 試験の作成時の関門

追加した試行は一時ファイルに置いた。リポジトリに加えた試験は0件である。

| 試行 | 守る境界 | 想定する退行 | 既存の試験が届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `TrialStep.mark` | 通常規則で状態の型と外部の資源表をともに保存する | 継続枠を外す際に表を初期化する | 既存の保存の例の実行構成は `State` だけである | 不要。既存の `E_Mark` と保存定理を使った |
| `TrialStep.read` | 同じ結果・対象の観測を伴う非資源 IO が表を保存する | 表を受け渡す変更で応答やパスの観測が失われる | 既存例は範囲と対象を確かめる。表の同一性は試行した構成で初めて照合する | 不要。既存の範囲付き IO 応答と `E_IO` を使った |
| `TrialStep.legacyRelease` | 旧の `File.Handle` の解放失敗を事象と停止に反映し、表を保存する | 解放事象やエラーを落とす。旧の関係を四資源に流用する | 既存例は状態なしの解放応答を使う。構成への持ち上げに伴う表と事象を一緒に確かめるのは今回の試行である | 不要。既存の `ExternalModels.targets` と `E_RelErr` を使った |
| `ResourceConfigWF.lean` | 表の有限性と発行値・種別・保持値、閉じた ID と未発行 ID の区別 | 表の鍵を取り違える。種別不一致や割り当て前のポート0を認める。型付きの値に発行済みであることまで求める | 既存の型付けと解放応答はこの表の整形式を取らない | 不要。`ResourceWF`、`ResourceEntry.WellFormed`、`HasTypeV` を直接使った |

## L.06o 以降への申し送り

- `CoreAssumptions` から `StateTyping` を import すると、`StateTyping → SubstTyping → TypingShift → ConstraintAssumptions` で循環する。`ResourceEntry.WellFormed` と `ResourceWF` は、応答の契約を加えるときに `BuiltinResponse` へ移せる。そこから `Adequate` と値の型付けを参照できる。移動時は `StateTyping` も L.06o の編集範囲に含める必要がある。
- 状態付き応答を `Syntax.Builtins` の欄に置く段では、`ResourceState` とその行の型を `Syntax.lean` の `Val` と `Builtins` の間に移す。`RuntimeSyntax → BuilderExec → Typing → Subst → Syntax` の依存があるためである。ここでも移動元の `RuntimeSyntax` を編集範囲に含める。構成とその型付けの署名はこの移動で保てる。
- 表の新規登録で未発行を要求し、解放した行を残して ID の再利用を防ぐのは、後続の状態付き応答の義務である。遷移と実行関数への接続、状態付きの進行・保存・エフェクトの健全性、01-12 と 07-04 の写しは、承認済みの割り当てどおり後続単位で行う。[再設計の実行規則と単位表](../r50-l.06/redesign.md#5-案-a-の実行の構成と定理)

計画で指定された構成の型、編集ファイル、交換の欄、台本の引数に変更はない。作業末の work、sandbox 外の試験、別機での実行、全比較、独立レビューは未実施である。プロセスの一覧を読む `ps` と `pgrep` は sandbox の既知の失敗であった。終了と所要はロック付き起動の出力から採った。

## 局所試行の再現

<details>
<summary>ResourceConfigTrial.lean</summary>

```lean
import Benitoite.Release.Refinement.FiniteStepPreservation
import Benitoite.Release.Refinement.ModelTargetsApplications
import Benitoite.Release.Refinement.ResourceReleaseLeaves

namespace Benitoite.Release.Refinement
noncomputable section

private def unitBody : Closure := Closure.pure (.ret (.const .unit))
private def readTarget : Scope.Domain.Target := .path ["data", "a"]
private def readArgs : List Val := [.checked readTarget]
private def readBody : Closure := Closure.pure
  (.app (.prim "File.readTextIn" [] [] [.fixed (.absolute (.path (.tree ["data"])))]) readArgs)
private def readValue : Val := ScopeDelta.resultValue false (.base .string) (.opaque "IOError" .top)
  (.const (.opaque "IOError" 0))
private def legacyHandle : Val := .const (.opaque "File.Handle" 0)

-- 三つの従来の規則についてだけ、同じ遷移と資源表を組にする。
private inductive TrialStep (P : Program) (B : Builtins) (σ : PathEnv) :
    Config → Option Event → Config → Prop where
  | mark (R : ResourceState) :
      TrialStep P B σ (.run unitBody [.mark] Store.empty, R) none ((Config.initial unitBody).state, R)
  | read (R : ResourceState) :
      B = ModelTargets.builtins →
      TrialStep P B σ (.run readBody [] Store.empty, R)
        (some (.io "File.readTextIn" readArgs (.val readValue) [readTarget]))
        (.run (Closure.pure (.ret readValue)) [] Store.empty, R)
  | legacyRelease (R : ResourceState) (r : Benitoite.Release.ErrKind) :
      B = ExternalModels.targets P →
      TrialStep P B σ (.run unitBody [.release legacyHandle] Store.empty, R)
        (some (.release legacyHandle (some r))) (.error [r] [] Store.empty, R)

private theorem trial_state {P B σ src ev dst} (h : TrialStep P B σ src ev dst) :
    Step P B σ src.state ev dst.state := by
  cases h with
  | mark R => exact .E_Mark rfl
  | read R hB =>
    subst B
    exact .E_IO (s := ScopeSignatures.readTextIn) (ts := []) (es := [])
      (rs := [.absolute (.path (.tree ["data"]))]) rfl rfl rfl
      (by intro _ _ h; cases h)
      (Or.inl ⟨.readText, by decide, rfl,
        ⟨.readText, rfl, rfl, rfl, .error 0, readTarget, rfl, rfl, rfl, by intro h; cases h⟩⟩)
  | legacyRelease R r hB =>
    subst B
    have typed : HasTypeV P (ExternalModels.targets P) StoreTy.empty [] [] [] legacyHandle
        (.opaque "File.Handle" .top) := .V_Const ⟨rfl, rfl⟩
    exact .E_RelErr rfl
      (ExternalModels.ModelCase.release_all .targets P StoreTy.empty legacyHandle "File.Handle" typed rfl (some r))

private theorem trial_preserves {P B σ Eb src ev dst}
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hdecl : P.EffectsOk B)
    (hB : B.CoreAssumptions P) (hσ : σ.Valid)
    (hty : ConfigTyE P B σ Eb src) (h : TrialStep P B σ src ev dst) :
    ConfigTyE P B σ Eb dst := by
  have same : dst.resources = src.resources := by cases h <;> rfl
  refine ⟨hty.1.step_preserved hP hPB hdecl hB hσ (trial_state h), ?_⟩
  rw [same]
  exact hty.2

#check trial_preserves
#print axioms trial_preserves
end
end Benitoite.Release.Refinement
```

</details>

<details>
<summary>ResourceConfigLegacyFailure.lean に加える三件</summary>

`ResourceConfigTrial.lean` の `#check trial_preserves` の前に置く。

```lean
-- 三つの旧規則に構成を直接渡すと、状態の型と合わない。
#check fun (P : Program) (B : Builtins) (σ : PathEnv) (R : ResourceState) =>
  (Step.E_Mark (P := P) (B := B) (σ := σ) (q := unitBody) (k := []) (μ := Store.empty) rfl :
    Step P B σ (State.run unitBody [.mark] Store.empty, R) none ((Config.initial unitBody).state, R))
#check fun (P : Program) (σ : PathEnv) (R : ResourceState) =>
  (trial_state (TrialStep.read (P := P) (σ := σ) R rfl) :
    Step P ModelTargets.builtins σ (State.run readBody [] Store.empty, R)
      (some (.io "File.readTextIn" readArgs (.val readValue) [readTarget]))
      (State.run (Closure.pure (.ret readValue)) [] Store.empty, R))
#check fun (P : Program) (σ : PathEnv) (r : Benitoite.Release.ErrKind) (R : ResourceState) =>
  (trial_state (TrialStep.legacyRelease (P := P) (σ := σ) R r rfl) :
    Step P (ExternalModels.targets P) σ (State.run unitBody [.release legacyHandle] Store.empty, R)
      (some (.release legacyHandle (some r))) (State.error [r] [] Store.empty, R))

```

</details>

<details>
<summary>ResourceConfigWF.lean</summary>

```lean
import Benitoite.Release.Refinement.ModelTargets
import Benitoite.Release.Refinement.StateTyping
import Benitoite.Release.Refinement.StandardModelNameLists

namespace Benitoite.Release.Refinement
noncomputable section

private def sampleB : Builtins :=
  { ModelTargets.builtins with isResource := fun n => StandardModel.resourceNames.contains n }

private def requestKey := "Benitoite.Network.Http.Request"
private def pairTy : Ty := .data "Pair" [.base .string, .base .string]
private def requestDecl : ConDecl :=
  ⟨requestKey, 0, [.base .string, .base .string, .list pairTy, .list pairTy, .bytes]⟩
private def pairDecl : ConDecl := ⟨"Pair", 2, [.tvar 0, .tvar 1]⟩
private def sampleP : Program where
  defs := fun _ => none
  cons := fun name => if name = requestKey then some requestDecl
    else if name = "Pair.Pair" then some pairDecl else none
  ops := fun _ => none
  effects := fun _ => none
  classes := fun _ => none
  impls := fun _ => none

private def getRequest : Val :=
  .con requestKey [] [.const (.string "GET"), .const (.string "/"), .list [], .list [], .bytesV []]

private theorem getRequest_typed :
    HasTypeV sampleP sampleB StoreTy.empty [] [] [] getRequest (.data requestKey []) := by
  apply HasTypeVQ.V_Con (cd := requestDecl) rfl rfl
  · refine ⟨rfl, ?_⟩
    intro i a k hi
    cases hi
  · intro t ht
    simp only [requestDecl, List.mem_cons, List.not_mem_nil, or_false] at ht
    rcases ht with rfl | rfl | rfl | rfl | rfl <;> simp [pairTy, Ty.WF, Ty.WFList]
  · have hpair : Ty.Declared sampleP [] [] pairTy := by
      refine ⟨⟨2, ⟨⟨"Pair.Pair", pairDecl, rfl, rfl⟩, ?_⟩, rfl⟩, by simp [Ty.Declared, declaredTys]⟩
      intro c cd hc hd
      simp only [sampleP] at hc
      split at hc
      · cases hc
        exact ((show requestKey ≠ "Pair" from by decide) hd).elim
      · split at hc
        · cases hc; rfl
        · cases hc
    have emptyPairs : HasTypeV sampleP sampleB StoreTy.empty [] [] [] (.list []) (.list pairTy) :=
      .V_List .nil (by simp [pairTy, Ty.WF, Ty.WFList]) (by simp [pairTy, Ty.Sorted, sortedTys]) hpair
    change HasTypeVs sampleP sampleB StoreTy.empty [] [] []
      [.const (.string "GET"), .const (.string "/"), .list [], .list [], .bytesV []]
      [.base .string, .base .string, .list pairTy, .list pairTy, .bytes]
    exact .cons (.V_Const trivial) (.cons (.V_Const trivial)
      (.cons emptyPairs (.cons emptyPairs (.cons (.V_Bytes (by simp)) .nil))))
  · refine ⟨by trivial, by trivial, ⟨⟨0, ⟨⟨requestKey, requestDecl, rfl, rfl⟩, ?_⟩, rfl⟩, by trivial⟩⟩
    intro c cd hc hd
    simp only [sampleP] at hc
    split at hc
    · cases hc; rfl
    · split at hc
      · cases hc
        exact ((show "Pair" ≠ requestKey from by decide) hd).elim
      · cases hc

private def sampleResources : ResourceState
  | 0 => some ⟨.opaque "File.Reader" 0, .closed, .reader⟩
  | 1 => some ⟨.opaque "File.Writer" 1, .open, .writer (some ⟨7, "write failed"⟩)⟩
  | 2 => some ⟨.opaque "Http.Listener" 2, .open, .listener 49152⟩
  | 3 => some ⟨.opaque "Http.Exchange" 3, .open, .exchange getRequest .responded⟩
  | _ + 4 => none

example : ResourceWF sampleP sampleB sampleResources := by
  refine ⟨⟨4, ?_⟩, ?_⟩
  · intro id h
    obtain ⟨rest, rfl⟩ := Nat.exists_eq_add_of_le h
    rw [Nat.add_comm]
    rfl
  · intro id entry hit
    cases id with
    | zero => cases hit; exact ⟨rfl, rfl, ⟨rfl, rfl⟩, trivial⟩
    | succ i =>
      cases i with
      | zero => cases hit; exact ⟨rfl, rfl, ⟨rfl, rfl⟩, ⟨rfl, rfl⟩⟩
      | succ i =>
        cases i with
        | zero => cases hit; exact ⟨rfl, rfl, ⟨rfl, rfl⟩, by decide⟩
        | succ i =>
          cases i with
          | zero =>
            cases hit
            exact ⟨rfl, rfl, ⟨rfl, rfl⟩, getRequest_typed,
              by simp [getRequest, Val.Ground, Val.ClosedAt, Val.ClosedList],
              by simp [getRequest, Val.RangesScoped, Val.RangesScopedList],
              by intros; simp [getRequest, Val.Adequate, adequateVals]⟩
          | succ i => cases hit

example : sampleResources 4 = none ∧
    sampleResources 0 = some ⟨.opaque "File.Reader" 0, .closed, .reader⟩ :=
  ⟨rfl, rfl⟩

example : HasTypeV sampleP sampleB StoreTy.empty [] [] [] (.const (.opaque "File.Reader" 4))
    (.opaque "File.Reader" .top) ∧ sampleResources 4 = none :=
  ⟨.V_Const ⟨rfl, rfl⟩, rfl⟩

example : HasTypeV sampleP sampleB StoreTy.empty [] [] [] (.const (.opaque "File.Writer" 0))
    (.opaque "File.Writer" .top) ∧ sampleResources 0 = some ⟨.opaque "File.Reader" 0, .closed, .reader⟩ :=
  ⟨.V_Const ⟨rfl, rfl⟩, rfl⟩

example : ¬ (ResourceEntry.mk (.opaque "File.Reader" 0) .closed .reader).WellFormed sampleP sampleB 1 := by
  intro h
  cases h.1

example : ¬ (ResourceEntry.mk (.opaque "File.Reader" 0) .closed (.writer none)).WellFormed sampleP sampleB 0 := by
  intro h
  exact (show "File.Reader" ≠ "File.Writer" from by decide) (Const.opaque.inj h.1).1

example : ¬ (ResourceEntry.mk (.opaque "Http.Listener" 0) .open (.listener 0)).WellFormed sampleP sampleB 0 := by
  intro h
  exact (show ¬ 0 < (0 : UInt16).toNat from by decide) h.2.2.2

end
end Benitoite.Release.Refinement
```

</details>
