# R50-L.06s の結果

ブランチは `m014/r50-l.06s`、基準 B_WORK は `c6136b6f083a6f0821f47710599d0910870b9b23` である。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| [Model.lean](../../../../../formal/Benitoite/Release/Refinement/Model.lean) | `Builtins.StatefulResponses.withNonResourceIO` を加えた。資源操作の正規鍵に該当しない IO では、旧の応答と同じ値または停止理由、同じ対象観測、同じ資源表を要求する。分類済みの鍵は渡された状態付きの関係を読む。旧の契約から、任意の始点での応答の存在と、すべての応答での型・適格性・範囲閉性・応答区分・対象・資源表の整形式を導いた |
| [StandardModelResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelResponse.lean) | 合成表を引いたときの δ が元の行の計算と一致し、非資源 IO の状態付き応答が元の行の結果・対象および資源表の等式に対応することを示した |
| [NormalReplyExamples.lean](../../../../../formal/Benitoite/Release/Refinement/NormalReplyExamples.lean) | 既存のスカラーモデルで、δ と非資源 IO の値と事象が従前の例と一致し、任意の資源表を保持する `ConfigStep` の導出を加えた |
| 本記録 | 完了条件、検査の出力、後続への申し送りを記した |

## 編集の範囲の追加

なし。

## 検査コマンド

Lean は `<repo>/formal` で実行した。下の二つの環境変数には依頼で指定された値を入れる。既定ビルドのメモリ上限は `lakefile.toml` の `-M 12288` であり、一ファイルの検査にも同じ値を明示した。

```sh
lake_r50() {
  /usr/bin/timeout 1180s env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

対象ビルドの初回は、`Model.lean:55:16: unexpected identifier` と `[lake-locked] wait=1141s run=1s rc=1` を出力した。証明中の束縛名 `scoped` が予約語であったため、`closed` に直して再試行した。ロック待ちの調査では PID を指定した `ps` が `Operation not permitted` で終了した。これは sandbox の既知の失敗である。

再試行の `lake_r50 build Benitoite.Release.Refinement.Model Benitoite.Release.Refinement.StandardModelResponse Benitoite.Release.Refinement.NormalReplyExamples` は終了0であった。出力は `Built Benitoite.Release.Refinement.Model (933ms)`、`Built Benitoite.Release.Refinement.NormalReplyExamples (1.9s)`、`Built Benitoite.Release.Refinement.StandardModelResponse (3.4s)`、`Build completed successfully (780 jobs).`、`[lake-locked] wait=160s run=489s rc=0` であった。

## 完了条件

| 項目 | 検査と結果 |
|---|---|
| 旧 δ の結果と資源表の保持 | 対象ビルドで、合成表の δ と選ばれた行の元の計算の等式を型検査した。局所例では、`%Integer.negate` の結果が `-7` となる場合と `IntegerOverflow` で停止する場合に、同じ非空の資源表と無事象の遷移を得た |
| 非資源 IO の存在と全応答の契約 | 対象ビルドで、任意の始点からの応答の存在と、全応答の型・適格性・範囲閉性・応答区分・対象・整形式の保存を型検査した。局所例で `File.readText` の値と停止、絶対パスの対象一件、`exit` の終了値を確認した。非資源 IO が非空の資源表を消す応答は導けず、資源の鍵では供給した状態付き応答の表の更新がそのまま届いた |
| スカラーモデルの旧結果と観測 | `Example.unit` と `Example.ioUnit` が従来の `Unit`、無事象と IO 事象を返すことを、任意の資源表について型検査した。局所例で空表と非空表に適用した |
| 局所例の件数と A-L | `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06s-checks.lean` は終了0で、`"9 scalar and non-resource response checks"` と `[lake-locked] wait=151s run=2s rc=0` を出力した。 `rg -c '^example ' <tmp>/benitoite-r50-l06s-checks.lean` は `9`。追加8件と既存の正常応答の定理1件を監査し、許可外の公理と `sorryAx` は各0件であった |
| 既定ビルド | 3回目の `lake_r50 build` は終了0で、`Built Benitoite (2.4s)`、`Build completed successfully (2586 jobs).`、`[lake-locked] wait=0s run=317s rc=0` を出力した。集約モジュールと既定の7実行ファイルを検査した |
| `sorry` と空白の確認 | 下記の二つの `rg` は終了1、該当0行。 `git diff --check c6136b6f083a6f0821f47710599d0910870b9b23` は終了0、出力なし |

局所例の初回は `readObs = ModelTargets.readObs readArgs` を `rfl` で示せず、終了1であった。固定した対象列と旧モデルの観測の等式を `decide +kernel` で証明し、値と停止の両例で共有した。標準行の遷移例は生の `ConfigStep` で非空表を使う。型付きかつ整形式の始点に対する応答の保証は、別に `nonResourceIO_valid` の前提と結論で検査した。

既定ビルドの初回と2回目は、ロック待ちを含む1,180秒の上限に達して終了124となった。最後の完了行は初回が `[2120/2586] Built Benitoite.Release.Refinement.StandardModelCoreBodies (33s)`、2回目が `[2583/2586] Built Benitoite.Release.Refinement.Surface.ExpectedBranchEntryExamples (420s)` で、Lean のエラーは各0件であった。停止した起動が残したロックは、持ち主の PID に対する `kill -0` が `No such process` を返すことを確かめてから除去した。3回目は増分で完了した。

```sh
rg -n 'declaration uses .sorry.|sorryAx' <tmp>/benitoite-r50-l06s-{target,checks-2,build,build-final,build-resume}.log
rg -l --hidden --no-ignore -g '*.trace' 'declaration uses .sorry.|sorryAx' .lake/build
```

| ログ | 大きさ（バイト） | SHA-256 |
|---|---:|---|
| `benitoite-r50-l06s-target.log` | 149658 | `aeaf7ffc99a969777c83caf30cdcb87dfe2035ca54ce195222178809293e8d99` |
| `benitoite-r50-l06s-checks-2.log` | 1311 | `19c81ca8d9d3c0f4f47405358da7b87e638b9e89bd02dd1f8b425e9284d576ec` |
| `benitoite-r50-l06s-build.log` | 230766 | `c5d6d325f48776a697491630e485f56bacf4c02c7ddec3d1af9d4c3b0bff3d9d` |
| `benitoite-r50-l06s-build-final.log` | 397146 | `4ccde88913eaee01b63c88557be5f4bdddef5fc935f09c131b97297d7a2e53c8` |
| `benitoite-r50-l06s-build-resume.log` | 381720 | `15b601710277e3e3b1dc33ac1d69149ac8d5112f65c2b447a76d206dcbd091f1` |

指定された Rust の追加行の検査は終了1、該当0行であった。

```sh
git diff c6136b6f083a6f0821f47710599d0910870b9b23 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 試験の作成時の関門

| 試験 | 守る境界 | 検出する退行 | 従前の例が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| `concrete_stateful_scalar_replies` | 同じスカラーモデルでの応答値、公開事象、任意の資源表の保持 | IO の事象を失う。δ や IO で表を空にする | 従前の `concrete_normal_replies` は資源表のない `Step` を検査する | 不要。既存のモデルの表と `ConfigStep` を使った |
| 一時ファイルの整数の否定、読み取りと終了 | 合成表が選ぶ応答と `ConfigStep` の事象・終点 | 算術の停止、IO の停止・終了、読み取った対象を失う。非空の資源表を消す応答を許す | 従前の合成表の例は応答の計算と対象までを扱い、資源表を受け取らない | 不要。既存の標準の行と状態付きの規則を使った |
| 一時ファイルの資源鍵の対照 | 資源操作には渡された状態付きの応答を使う | 旧の IO を資源操作に適用して表の更新を失う | 合成表の従前の IO の検査は応答の新旧の選択を扱わない | 不要。既存の正規鍵と状態付き応答を使った |

## 計画との差と申し送り

従前の δ を状態なしの関数として使う L.06p の規則を用いた。非資源 IO の全応答に対する契約は `Builtins.ResponseAssumptions.nonResourceIO_valid` から得られる。この補題は元の応答と対象を使うため、L.06t の対象・範囲のモデルにも適用できる。L.06u では合成側の非資源 IO にこの持ち上げを使い、仮定側には `CompletedResponseContract` の応答を移送する。資源 IO に渡す応答と自動解放は L.06t と L.06r の割り当てである。[案 A](../r50-l.06/redesign.md#5-案-a-の実行の構成と定理)・[単位表](../units.md#4-lean-先行と-r50-l06-の共同作業)

作業末の work、sandbox 外の試験、別機での実行、全比較、独立レビューは未実施である。Rust を変更した単位向けの clippy と統合試験も未実施である。最大常駐量は未取得（計画上の非採取）である。

## A-L の出力

```text
'Benitoite.Release.Refinement.Builtins.StatefulResponses.withNonResourceIO' does not depend on any axioms
'Benitoite.Release.Refinement.Builtins.StatefulResponses.withNonResourceIO_iff' depends on axioms: [propext]
'Benitoite.Release.Refinement.Builtins.StatefulResponses.withNonResourceIO_classified' depends on axioms: [propext]
'Benitoite.Release.Refinement.Builtins.ResponseAssumptions.nonResourceIO_exists' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Builtins.ResponseAssumptions.nonResourceIO_valid' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.delta_of_primitive' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.nonResourceIO_of_primitive' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.NormalReplyExamples.concrete_stateful_scalar_replies' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.NormalReplyExamples.concrete_normal_replies' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

## 局所例と A-L の再現

<details>
<summary>benitoite-r50-l06s-checks.lean</summary>

```lean
import Benitoite.Release.Refinement.NormalReplyExamples
import Benitoite.Release.Refinement.StandardModelResponse

namespace Benitoite.Release.Refinement
noncomputable section

private def active : ResourceState :=
  ResourceState.empty.set 7 ⟨.opaque "File.Reader" 7, .open, .reader⟩

private def call (name : PrimName) (args : List Val) : State :=
  .run (.pure (.app (.prim name [] [] []) args)) [] Store.empty

private def returned (v : Val) : State :=
  .run (.pure (.ret v)) [] Store.empty

-- 異なる始点でもスカラー模型の結果と事象が同じである。
example (σ : PathEnv) (reply : Builtins.StatefulResponses) :=
  NormalReplyExamples.concrete_stateful_scalar_replies σ reply ResourceState.empty

example (σ : PathEnv) (reply : Builtins.StatefulResponses) :=
  NormalReplyExamples.concrete_stateful_scalar_replies σ reply active

private def seven : Val := .const (.integer ⟨7, by decide⟩)
private def minusSeven : Val := .const (.integer ⟨-7, by decide⟩)
private def minimum : Val := .const (.integer ⟨-9223372036854775808, by decide⟩)

-- 合成表の実際の δ を使って、値と算術の停止を同じ非空表に返す。
example (P : Program) (σ : PathEnv) (reply : Builtins.StatefulResponses) :
    ConfigStep P (StandardModel.builtins P) σ reply
      (call "%Integer.negate" [seven], active) none (returned minusSeven, active) :=
  .E_Prim (rs := []) (s := StandardModel.Primitive.p044.signature) rfl rfl rfl rfl
    ((StandardModel.delta_of_primitive P (b := "%Integer.negate") (row := .p044) rfl [] [] [] [seven]).trans rfl)

example (P : Program) (σ : PathEnv) (reply : Builtins.StatefulResponses) :
    ConfigStep P (StandardModel.builtins P) σ reply
      (call "%Integer.negate" [minimum], active) none (.error ["IntegerOverflow"] [] Store.empty, active) :=
  .E_Err (rs := []) (s := StandardModel.Primitive.p044.signature) rfl rfl rfl rfl
    ((StandardModel.delta_of_primitive P (b := "%Integer.negate") (row := .p044) rfl [] [] [] [minimum]).trans rfl)

private def readArgs : List Val := [.const (.string "/example/input.txt")]
private def readObs : List Scope.Domain.Target := [.path ["example", "input.txt"]]
private theorem readObs_matches : readObs = ModelTargets.readObs readArgs := by decide +kernel

private def textValue : Val :=
  .con "Result.Ok" [.base .string, .opaque "IOError" (.fixed .top)] [.const (.string "sample")]

-- 非空の対象観測が値の応答と停止の事象の両方に届く。
example (P : Program) (σ : PathEnv) (reply : Builtins.StatefulResponses) :
    ConfigStep P (StandardModel.builtins P) σ (reply.withNonResourceIO (StandardModel.builtins P))
      (call "File.readText" readArgs, active) (some (.io "File.readText" readArgs (.val textValue) readObs))
      (returned textValue, active) := by
  refine .E_IO (rs := []) (s := StandardModel.Primitive.p160.signature) rfl rfl rfl (by simp [NoHandler]) ?_
  apply (StandardModel.nonResourceIO_of_primitive P reply (row := .p160) rfl rfl).mpr
  exact ⟨Or.inr (Or.inr (Or.inr ⟨rfl, .ok (.text "sample"), readObs_matches⟩)), rfl⟩

example (P : Program) (σ : PathEnv) (reply : Builtins.StatefulResponses) :
    ConfigStep P (StandardModel.builtins P) σ (reply.withNonResourceIO (StandardModel.builtins P))
      (call "File.readText" readArgs, active) (some (.io "File.readText" readArgs (.err "stopped") readObs))
      (.error ["stopped"] [] Store.empty, active) := by
  refine .E_IOErr (rs := []) (s := StandardModel.Primitive.p160.signature) rfl rfl (Or.inl rfl) (by simp [NoHandler]) ?_
  apply (StandardModel.nonResourceIO_of_primitive P reply (row := .p160) rfl rfl).mpr
  exact ⟨Or.inr (Or.inr (Or.inr ⟨rfl, .err "stopped", readObs_matches⟩)), rfl⟩

example (P : Program) (σ : PathEnv) (reply : Builtins.StatefulResponses) :
    ConfigStep P (StandardModel.builtins P) σ (reply.withNonResourceIO (StandardModel.builtins P))
      (call "exit" [seven], active) (some (.io "exit" [seven] (.exit 7) []))
      (.exit 7 [] [] Store.empty, active) := by
  refine .E_Exit (rs := []) (s := StandardModel.Primitive.p372.signature) rfl rfl rfl (by simp [NoHandler]) ?_
  apply (StandardModel.nonResourceIO_of_primitive P reply (row := .p372) rfl rfl).mpr
  exact ⟨Or.inr (Or.inr (Or.inl ⟨rfl, rfl, rfl⟩)), rfl⟩

-- 同じ読み取り結果と観測でも、資源表を消す応答は存在しない。
example (P : Program) (reply : Builtins.StatefulResponses) :
    ¬ (reply.withNonResourceIO (StandardModel.builtins P)).ioResponse
      "File.readText" [] [] readArgs active (.val textValue) readObs ResourceState.empty := by
  intro h
  have same := ((StandardModel.nonResourceIO_of_primitive P reply (row := .p160) rfl rfl).mp h).2
  have entry := congrFun same 7
  cases entry

-- 資源を分類する鍵の応答には、状態付き関係が定める更新をそのまま渡す。
example (B : Builtins) (reply : Builtins.StatefulResponses) (ws : List Val) (out : Outcome)
    (obs : List Scope.Domain.Target) (h : reply.ioResponse "File.openReader" [] [] ws ResourceState.empty out obs active) :
    (reply.withNonResourceIO B).ioResponse "File.openReader" [] [] ws ResourceState.empty out obs active :=
  (Builtins.StatefulResponses.withNonResourceIO_classified rfl).mpr h

end
end Benitoite.Release.Refinement

#eval "9 scalar and non-resource response checks"
#print axioms Benitoite.Release.Refinement.Builtins.StatefulResponses.withNonResourceIO
#print axioms Benitoite.Release.Refinement.Builtins.StatefulResponses.withNonResourceIO_iff
#print axioms Benitoite.Release.Refinement.Builtins.StatefulResponses.withNonResourceIO_classified
#print axioms Benitoite.Release.Refinement.Builtins.ResponseAssumptions.nonResourceIO_exists
#print axioms Benitoite.Release.Refinement.Builtins.ResponseAssumptions.nonResourceIO_valid
#print axioms Benitoite.Release.Refinement.StandardModel.delta_of_primitive
#print axioms Benitoite.Release.Refinement.StandardModel.nonResourceIO_of_primitive
#print axioms Benitoite.Release.Refinement.NormalReplyExamples.concrete_stateful_scalar_replies
#print axioms Benitoite.Release.Refinement.NormalReplyExamples.concrete_normal_replies
```

</details>
