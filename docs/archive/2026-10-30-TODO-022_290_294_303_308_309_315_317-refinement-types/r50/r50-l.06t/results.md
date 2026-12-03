# R50-L.06t の結果

ブランチは `m014/r50-l.06t`、基準 B_WORK は `f79428ffafbb364a37bb2ddade9bd2c53347db5c` である。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| [ScopeModels.lean](../../../../../formal/Benitoite/Release/Refinement/ScopeModels.lean) | L.06s の非資源 IO の持ち上げに、専用呼出しと自動解放の関係を組み合わせた。三つのモデルで登録済みの署名が資源操作に該当しないことを証明し、従来の Core・対象条件から状態付き応答の契約を得た |
| [ExternalModelTransport.lean](../../../../../formal/Benitoite/Release/Refinement/ExternalModelTransport.lean) | スカラー、パス、HTTP の各外部モデルの同じプログラム・組込み表について、`Builtins.StatefulCoreAssumptions` を構成した |
| 本記録 | 完了条件、検査の出力、局所例、後続への申し送りを記した |

## 編集の範囲の追加

なし。

## 応答と観測の対応

状態付きの非資源 IO は、従来の応答と同じ値または停止理由、同じ対象の列、始点と等しい終点の資源表を要求する。型付き引数と任意の整形式の始点について応答が存在し、すべての応答は区分、結果の型と適格性、対象条件、資源表の整形式を満たす。引数の範囲が閉じているとき、正常な結果も範囲閉である。外部応答は同じ表の `ExternalAssumptions` を保つ。外部の値は受信時に篩を検査し、生応答の対象の列は空である。

Reader・Writer・Listener・Exchange の正規鍵に対応する IO と専用呼出しは、渡された状態付き応答を読む。四資源の自動解放も、同じ始点・結果・終点について渡された応答と同値である。従来の抽象資源 `File.Handle` は、表が資源として登録している場合に従来の解放と同じ理由を返し、資源表を保持する。

## 検査コマンド

Lean は `<repo>/formal` で実行した。環境変数には依頼で指定されたロックディレクトリとラッパーのパスを入れる。既定ビルドは `lakefile.toml` の `-M 12288` を使い、一ファイルの検査にも同じ上限を指定する。

```sh
lake_r50() {
  /usr/bin/time -p /usr/bin/timeout 1180s env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

初回の `lake_r50 build Benitoite.Release.Refinement.ExternalModelTransport` は共有ロックの待機中に上限に達した。終了124、`real 1180.01`。ロックの持ち主の PID を指定した `ps` は `Operation not permitted` で終了した。これは sandbox の既知の失敗である。

続く `lake_r50 build Benitoite.Release.Refinement.ExternalModelExamples` は `ScopeModels.lean:37:65: Invalid field notation`、`[lake-locked] wait=966s run=2s rc=1`、`real 968.45` を出力した。解放の補題の `kind` に型 `ResourceKind` を明示した。同じ対象の再実行は終了0。 `Built Benitoite.Release.Refinement.ScopeModels (957ms)`、`Built Benitoite.Release.Refinement.ExternalModelTransport (689ms)`、`Built Benitoite.Release.Refinement.ExternalModelExamples (1.1s)`、`Build completed successfully (435 jobs).`、`[lake-locked] wait=0s run=3s rc=0`、`real 2.90` を出力した。

局所例の初回は、始点の資源表と HTTP の負例の暗黙引数の推論、HTTP 応答の補助名の衝突、非公開補題の公理を表示するときの完全名の構文で終了1となった。応答の型を明示し、補助名を `statusCode` に変更した。非公開補題の完全名は `mkPrivateNameCore` で生成する。

## 完了条件

`lake_r50 env lean -M 12288 <tmp>/R50L06tChecks.lean` の再実行は終了0で、`"9 stateful scope and external response checks"`、`[lake-locked] wait=997s run=1s rc=0`、`real 997.66` を出力した。 `rg -c '^example ' <tmp>/R50L06tChecks.lean` の出力は `9` であった。

| 完了条件 | コマンドと出力 |
|---|---|
| 外部応答の条件と観測 | 対象ビルドで三表の状態付き Core を型検査した。局所例は、一つの外部宣言で 1 の正常受信と 0 の `ExternalRefinement` を証明し、状態付き Core から両方の生応答の対象が空であることを得た |
| 範囲付き IO の条件と観測 | 局所例は、`File.readTextIn` でパス一件と非空の資源表を保つ遷移を証明した。同じ応答の型付き呼出しでは全応答の契約から範囲閉性と資源表の整形式を得た。対象が欠ける応答と資源表を消す応答は拒否した。 `Http.sendIn` は両保持形で同じ端点を一件観測し、成功応答の record は範囲閉であった。両保持形の端点不一致と要求なしは拒否した |
| 四資源の応答 | 局所例で、資源 IO と専用呼出しが各正規鍵について元の状態付き応答と同値であること、Reader・Writer・Listener・Exchange の自動解放も始点・結果・終点を一致させることを型検査した。別の例で `File.Handle` の解放失敗の理由と一件の解放事象、非空の表の保持を確かめた |
| 既定ビルド | `lake_r50 build` は終了0。 `Built Benitoite (2.5s)`、`Build completed successfully (2587 jobs).`、`[lake-locked] wait=0s run=1112s rc=0`、`real 1112.08`。集約モジュールと既定の7実行ファイルを検査した |
| A-L と `sorry` | 同じ局所コマンドの `#print axioms` で追加12宣言を監査した。 `12 distinct declarations; 1 without axioms; 0 unapproved axioms`。下記の二つの `rg` はともに終了1、該当0行 |
| 既存宣言 | `git show <基準>:<ファイル>` から得た基準の宣言と変更後の宣言を Python で照合した。終了0。 `ScopeModels.lean: existing declarations identical`、`ExternalModelTransport.lean: existing declarations identical` |
| 差分の空白 | `git diff --check f79428ffafbb364a37bb2ddade9bd2c53347db5c` は終了0、出力なし |

```sh
rg -n 'declaration uses .sorry.|sorryAx' <tmp>/benitoite-r50-l06t-{target-3,build,checks-2}.log
rg -l --hidden --no-ignore -g '*.trace' 'declaration uses .sorry.|sorryAx' .lake/build
```

指定の Rust の追加行の検査は終了1、該当0行であった。

```sh
git diff f79428ffafbb364a37bb2ddade9bd2c53347db5c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

| ログ | 大きさ（バイト） | SHA-256 |
|---|---:|---|
| `benitoite-r50-l06t-target.log` | 110 | `cc1fbb5c8e713299abe3ae07beb0b95741d99ff05fe7a372e1b5158e7ea91e44` |
| `benitoite-r50-l06t-target-2.log` | 37694 | `19fdf05fb8c884d3e7eaac24123d0f37d9734cde8d4e76fadd41fa0e74897940` |
| `benitoite-r50-l06t-target-3.log` | 35761 | `71106e7fb20461dcc0fb734b9d39c5fb207a4cef1687827e9c89bdf736131aa9` |
| `benitoite-r50-l06t-checks-1.log` | 16510 | `1535a868ea68bc407729f48542d69cec43116b8fbbaa86c1aab3c5fdf65df0f6` |
| `benitoite-r50-l06t-checks-2.log` | 1567 | `7a5cdb4b0a139baf27856b2ac00783fccae368878e4887065a504264a2c1521a` |
| `benitoite-r50-l06t-build.log` | 408625 | `cc0258d5512be816c02d2b7f8310047d53ca9b8162bac0e7b523ebfc024983f9` |

## 試験の作成時の関門

局所例は一時ファイルで型検査する。下の表は各例が守る契約と、従来の例が扱う範囲を示す。

| 局所例 | 守る境界 | 検出する退行 | 既存の例が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| `File.readTextIn` の遷移、全応答の条件、対象欠落と表の消失の拒否 | 事象に現れるパス一件、正常値の範囲閉性、資源表の保持と整形式 | 範囲付きの読取りで対象を落とす。既存の資源行を消す | 従来の対象の例は資源表のない応答を検査する。L.06s の状態付きの例は範囲引数を取らない読取りを使う | 不要。実表の状態付き応答と `ConfigStep.E_IO` を使う |
| `Http.sendIn` の二つの保持形と拒否 | 保持した要求の固定端点一件、正常な応答 record の範囲閉性 | 状態付きの表で端点の一致や要求の存在を検査せず応答する | 従来の正負例は持ち上げ前の関係だけを読む | 不要。既存の送信の関係と今回の状態付き応答を使う |
| 資源 IO・専用呼出し・四資源の解放 | 元の応答関係との同値 | 旧のモデルの応答を選び、資源表の更新や解放結果を置き換える | L.06q の例は状態付き遷移に応答を直接渡す。旧の自動解放の関係は資源表を受け取らない | 不要。正規鍵と今回の応答表を使う |
| `File.Handle` の失敗 | 失敗理由を含む公開事象と資源表の保持 | 旧の抽象資源の失敗や事象を落とす | 従来の例は状態付きの解放結果と事象を同時に検査しない | 不要。従来の外部モデルの解放関係を使う |
| 外部の `0 < self` | 正値の受理、篩違反の拒否、どちらの生応答も対象なし | 外部モデルに状態付き条件を加えるとき、外部の受信条件や対象条件を落とす | 従来の受信の例は状態付き Core の外部条件を参照しない | 不要。従来の外部宣言と今回の状態付き Core を使う |

## 計画との差と申し送り

三つのモデルで共通の持ち上げを `ScopeModels` に置いた。従来のパスと HTTP の応答の結果、観測、範囲閉性は、既存の関係と証明を使った。既存宣言は基準と一致する。状態付きの外部呼出しの遷移と自動解放の遷移への接続には、後続で `ConfigStep` の規則がそろう必要がある。

L.06u の完成表への取り込みでは、正規鍵がある資源行に `CompletedResponseContract` が要求する応答を供給する。この単位の三モデルについては、`ExternalModels.model_stateful`、`ExternalModels.targets_stateful`、`ExternalModels.http_stateful` が同じ外部モデルの既存の前提と状態付き応答を与える。[案 A](../r50-l.06/redesign.md#5-案-a-の実行の構成と定理)・[単位表](../units.md#4-lean-先行と-r50-l06-の共同作業)

作業末の work、sandbox 外の試験、別機での実行、全比較、独立レビュー、Rust の clippy と統合試験は未実施である。最大常駐量は採取対象外のため未取得である。


## A-L の出力

```text
'Benitoite.Release.Refinement.ScopeModels.statefulResponses' depends on axioms: [propext]
'Benitoite.Release.Refinement.ScopeModels.releaseFileHandle_iff' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.ScopeModels.0.Benitoite.Release.Refinement.ScopeModels.fileHandle_ne_kind' does not depend on any axioms
'Benitoite.Release.Refinement.ScopeModels.releaseResource_iff' depends on axioms: [propext]
'Benitoite.Release.Refinement.ScopeModels.model_sig_unclassified' depends on axioms: [propext]
'Benitoite.Release.Refinement.ScopeModels.targets_sig_unclassified' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ScopeModels.http_sig_unclassified' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ScopeModels.targets_resource_name' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ScopeModels.statefulCore' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ExternalModels.model_stateful' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ExternalModels.targets_stateful' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ExternalModels.http_stateful' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 局所例と A-L の再現

<details>
<summary>R50L06tChecks.lean</summary>

```lean
import Lean
import Benitoite.Release.Refinement.ExternalModelExamples

namespace Benitoite.Release.Refinement
noncomputable section

open Scope.Domain ScopeDeclarations ScopeSignatures

private def active : ResourceState :=
  ResourceState.empty.set 7 ⟨.opaque "File.Reader" 7, .open, .reader⟩

private def path : Target := .path ["data", "a"]
private def fileValue : Val :=
  .con "Result.Ok" [.base .string, .opaque "IOError" (.fixed .top)] [.const (.string "sample")]
private theorem fileRaw : ModelTargets.ioResponse "File.readTextIn" [] [] [.checked path] (.val fileValue) [path] :=
  Or.inl ⟨.readText, by decide, rfl, .readText, rfl, rfl, rfl, .ok (.text "sample"),
    path, rfl, rfl, rfl, by intro h; cases h⟩

private def call (name : PrimName) (rs : List RangeExpr) (arg : Val) : State :=
  .run (.pure (.app (.prim name [] [] (rs.map RangeIx.fixed)) [arg])) [] Store.empty

-- 固定のパスを観測し、外部の表の同じ非空資源表を保持する。
example (σ : PathEnv) (reply : Builtins.StatefulResponses) (range : RangeExpr) :
    ConfigStep program (ExternalModels.targets program) σ
      (ScopeModels.statefulResponses reply (ExternalModels.targets program))
      (call "File.readTextIn" [range] (.checked path), active)
      (some (.io "File.readTextIn" [.checked path] (.val fileValue) [path]))
      (.run (.pure (.ret fileValue)) [] Store.empty, active) :=
  .E_IO (ts := []) (es := []) (rs := [range]) (s := readTextIn) rfl rfl rfl
    (by simp [NoHandler]) ((Builtins.StatefulResponses.withNonResourceIO_iff
      (reply := reply) (B := ExternalModels.targets program) (b := "File.readTextIn") rfl).mpr ⟨fileRaw, rfl⟩)

-- 同じ表の型付き呼出しで、全応答の契約から結果の範囲閉性と表の整形式を得る。
example (reply : Builtins.StatefulResponses) {Ψ range a e}
    (args : BuiltinArgs program (ExternalModels.targets program) Ψ "File.readTextIn" readTextIn
      [] [] [range] [.checked path] a e) :
    fileValue.RangesScoped 0 ∧ ResourceWF program (ExternalModels.targets program) ResourceState.empty := by
  have wf := ResourceWF.empty program (ExternalModels.targets program)
  have response : (ScopeModels.statefulResponses reply (ExternalModels.targets program)).ioResponse
      "File.readTextIn" [] [] [.checked path] ResourceState.empty (.val fileValue) [path] ResourceState.empty :=
    (Builtins.StatefulResponses.withNonResourceIO_iff
      (reply := reply) (B := ExternalModels.targets program) (b := "File.readTextIn") rfl).mpr ⟨fileRaw, rfl⟩
  have valid := (ExternalModels.targets_stateful program program_hasHttp.file reply).statefulResponses.io_valid
    Ψ "File.readTextIn" readTextIn [] [] [range] [.checked path] a e
    ResourceState.empty (.val fileValue) [path] ResourceState.empty trivial rfl args wf response
  exact ⟨valid.2.2.2.1 fileValue ⟨trivial, trivial⟩ rfl, valid.2.2.2.2.2.1⟩

-- 引数が同じでも対象が異なる応答や、始点の行が消える応答は受理しない。
example (reply : Builtins.StatefulResponses) :
    (¬ (ScopeModels.statefulResponses reply (ExternalModels.targets program)).ioResponse
      "File.readTextIn" [] [] [.checked path] active (.val fileValue) [] active) ∧
    (¬ (ScopeModels.statefulResponses reply (ExternalModels.targets program)).ioResponse
      "File.readTextIn" [] [] [.checked path] active (.val fileValue) [path] ResourceState.empty) := by
  constructor
  · intro response
    have old := ((Builtins.StatefulResponses.withNonResourceIO_iff (reply := reply) (B := ExternalModels.targets program) (b := "File.readTextIn") rfl).mp response).1
    rcases old with ⟨_, _, _, _, _, _, _, _, t, _, _, obs, _⟩ |
      ⟨name, _, _⟩ | ⟨name, _, _⟩ | ⟨name, _, _⟩
    · cases obs
    all_goals simp at name
  · intro response
    have same := ((Builtins.StatefulResponses.withNonResourceIO_iff (reply := reply) (B := ExternalModels.targets program) (b := "File.readTextIn") rfl).mp response).2
    cases congrFun same 7

private def statusCode : Integer64Value := ⟨200, by decide⟩
private def httpValue : Val :=
  .con "Result.Ok" [.data "Http.Response" [], .opaque "NetworkError" (.fixed .top)]
    [ScopedIOResponse.HttpResponse.value statusCode [("Content-Type", "text/plain")] [65]]
private theorem httpOK : ScopedIOResponse.Reply .http (.val httpValue) :=
  .ok (.http statusCode [("Content-Type", "text/plain")] [65] (by simp))

-- 両方の保持形で同一の要求の固定端点を一件観測し、応答 record は範囲閉である。
example {req t} (ground : groundVal req = true) (endpoint : req.reqTarget = some t)
    (reply : Builtins.StatefulResponses) (range : RangeExpr) (snap : Option PathEnv) :
    let io := (ScopeModels.statefulResponses reply (ExternalModels.http program)).ioResponse
    io "Http.sendIn" [] [] [.checkedRequest t req] active (.val httpValue) [t] active ∧
    io "Http.sendIn" [] [] [.checkedAt range snap t (some req)] active (.val httpValue) [t] active ∧
    httpValue.RangesScoped 0 := by
  obtain ⟨plain, atRange⟩ := ModelHttp.send_held ground endpoint httpOK range snap
  exact ⟨(Builtins.StatefulResponses.withNonResourceIO_iff
      (reply := reply) (B := ExternalModels.http program) (b := "Http.sendIn") rfl).mpr ⟨plain, rfl⟩,
    (Builtins.StatefulResponses.withNonResourceIO_iff
      (reply := reply) (B := ExternalModels.http program) (b := "Http.sendIn") rfl).mpr ⟨atRange, rfl⟩,
    httpOK.rangesClosed⟩

-- 端点が異なる場合と要求がない場合を、状態付きの同じ送信関係で拒否する。
example {req t other} (ground : groundVal req = true) (endpoint : req.reqTarget = some t) (different : t ≠ other)
    (reply : Builtins.StatefulResponses) (range : RangeExpr) (snap : Option PathEnv)
    (ts : List Ty) (es : List Eff) (out : Outcome) (obs : List Target) (after : ResourceState) :
    let io := (ScopeModels.statefulResponses reply (ExternalModels.http program)).ioResponse "Http.sendIn" ts es
    (¬ io [.checkedRequest other req] active out obs after) ∧
    (¬ io [.checkedAt range snap other (some req)] active out obs after) ∧
    (¬ io [.checked t] active out obs after) ∧
    (¬ io [.checkedAt range snap t none] active out obs after) := by
  have mismatch := ModelHttp.send_mismatch ground endpoint different range snap ts es out obs
  have missing := ModelHttp.send_without_request t range snap ts es out obs
  have old {ws} (h : (ScopeModels.statefulResponses reply (ExternalModels.http program)).ioResponse
      "Http.sendIn" ts es ws active out obs after) :
      ModelHttp.builtins.ioResponse "Http.sendIn" ts es ws out obs :=
    ((Builtins.StatefulResponses.withNonResourceIO_iff
      (reply := reply) (B := ExternalModels.http program) (b := "Http.sendIn") rfl).mp h).1
  exact ⟨fun h => mismatch.1 (old h), fun h => mismatch.2 (old h),
    fun h => missing.1 (old h), fun h => missing.2 (old h)⟩

-- 専用の分類を持つ全 IO と普通の資源関数は、渡した関係に両方向で一致する。
example {b ts es rs ws before out err obs after}
    (reply : Builtins.StatefulResponses) :
    (∀ op, ResourceOperation.lookup b = some (.io op) →
      ((ScopeModels.statefulResponses reply (ExternalModels.targets program)).ioResponse b ts es ws before out obs after ↔
      reply.ioResponse b ts es ws before out obs after)) ∧
    (∀ fn, ResourceOperation.lookup b = some (.call fn) →
      ((ScopeModels.statefulResponses reply (ExternalModels.targets program)).resourceResponse b ts es rs ws before out err after ↔
      reply.resourceResponse b ts es rs ws before out err after)) :=
  ⟨fun _ key => Builtins.StatefulResponses.withNonResourceIO_classified key,
    fun fn key => ⟨And.right, fun h => ⟨⟨fn, key⟩, h⟩⟩⟩

-- 新しい四資源は、従来の解放応答が成功を許す表でも、渡した解放関係を読む。
example (reply : Builtins.StatefulResponses) (kind : ResourceKind) (id : Nat)
    (before : ResourceState) (out : ReleaseOutcome) (after : ResourceState) :
    let v := Val.const (.opaque kind.opaqueName id)
    ModelTargets.builtins.releaseResponse v none ∧
    ((ScopeModels.statefulResponses reply ModelTargets.builtins).releaseResponse v before out after ↔
      reply.releaseResponse v before out after) :=
  ⟨rfl, ScopeModels.releaseResource_iff⟩

-- File.Handle の失敗理由と公開事象を保ち、無関係な表を保持する。
example (reply : Builtins.StatefulResponses) :
    let v := Val.const (.opaque "File.Handle" 9)
    let out := ReleaseOutcome.released (some "close failed")
    (ScopeModels.statefulResponses reply (ExternalModels.targets program)).releaseResponse v active out active ∧
      out.event v = some (.release v (some "close failed")) :=
  ⟨(ScopeModels.releaseFileHandle_iff rfl).mpr ⟨rfl, some "close failed", rfl, "File.Handle", 9, rfl, rfl⟩, rfl⟩

-- 外部の正値を受理し、同じ宣言を満たさない 0 は篩で拒否する。どちらも対象は空である。
open ExternalModelExamples in
example (reply : Builtins.StatefulResponses) (σ : PathEnv) (Ψ : StoreTy) :
    let B := ExternalModels.model positiveProgram
    let one := Val.const (.integer ⟨1, by decide⟩)
    let zero := Val.const (.integer ⟨0, by decide⟩)
    (externalReceive positiveProgram positiveSignature [] [] (.val one) = some (.val one)) ∧
    (externalReceive positiveProgram positiveSignature [] [] (.val zero) = some (.err "ExternalRefinement")) ∧
    (∀ obs, B.externalResponse ⟨0⟩ [] [] (.val one) obs → obs = []) ∧
    (∀ obs, B.externalResponse ⟨0⟩ [] [] (.val zero) obs → obs = []) := by
  obtain ⟨wf, args, _, _, accepted, rejected⟩ := positive_receive_pair Model.builtins
    (ResourceRelease.response Model.builtins.isResource) Ψ σ
  have core := ExternalModels.model_stateful positiveProgram reply
  exact ⟨accepted.1, rejected.1,
    fun _ => core.toCoreAssumptions.toExternalAssumptions.external_no_targets _ _ _ _ _ _ _ _ _ wf rfl args,
    fun _ => core.toCoreAssumptions.toExternalAssumptions.external_no_targets _ _ _ _ _ _ _ _ _ wf rfl args⟩

#eval "9 stateful scope and external response checks"

end
end Benitoite.Release.Refinement

#print axioms Benitoite.Release.Refinement.ScopeModels.statefulResponses
#print axioms Benitoite.Release.Refinement.ScopeModels.releaseFileHandle_iff
open Lean Elab Command in
run_cmd do
  let helper := mkIdent (mkPrivateNameCore `Benitoite.Release.Refinement.ScopeModels
    `Benitoite.Release.Refinement.ScopeModels.fileHandle_ne_kind)
  elabCommand (← `(command| #print axioms $helper:ident))
#print axioms Benitoite.Release.Refinement.ScopeModels.releaseResource_iff
#print axioms Benitoite.Release.Refinement.ScopeModels.model_sig_unclassified
#print axioms Benitoite.Release.Refinement.ScopeModels.targets_sig_unclassified
#print axioms Benitoite.Release.Refinement.ScopeModels.http_sig_unclassified
#print axioms Benitoite.Release.Refinement.ScopeModels.targets_resource_name
#print axioms Benitoite.Release.Refinement.ScopeModels.statefulCore
#print axioms Benitoite.Release.Refinement.ExternalModels.model_stateful
#print axioms Benitoite.Release.Refinement.ExternalModels.targets_stateful
#print axioms Benitoite.Release.Refinement.ExternalModels.http_stateful
```

</details>
