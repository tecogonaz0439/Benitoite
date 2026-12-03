# R50-L.06x の結果

ブランチは `m014/r50-l.06x`、基準 B_WORK は `43b50c191f3ce2b50714bc825b51f8a8b9bb542b` である。

## 変更ファイル

- [FiniteStepPreservation.lean](../../../../../formal/Benitoite/Release/Refinement/FiniteStepPreservation.lean) に、構成の通常遷移の保存 `ConfigTyE.ordinary_step_preserved` を加えた。遷移の前後で、継続の末尾効果を固定した型付けと外部の資源表の同一性を示す。
- 本記録を加えた。編集の範囲の追加はない。

通常の持ち上げと内部組込みでは、`ConfigStep` が前提に持つ `Step` に既存の核の保存補題を適用する。ハンドラへの操作の受け渡し、`with` の枠の追加、継続の再開と破棄では、既存の葉から終点の型付けを得て、同じ資源表の整形式を使う。継続を破棄した段で積んだ解放の枠は、後の段で取り除かれる。

状態付き IO は、`StatefulResponseContract.io_valid` を実際の応答に適用する。値、実行時エラー、終了の各終点を型付けし、非資源の鍵では表の等式も得る。値の場合には型、適格性、範囲閉性を同じ応答から取り出す。外部呼出しと起点発行の保存には、通常の持ち上げと内部組込みの各前提を用いる。

## 完了条件と検査

Lean は `<repo>/formal` から実行した。環境変数には依頼で指定されたロックのディレクトリと包みのパスを入れる。ビルド時の `-M 12288` は `lakefile.toml`、一ファイルの検査ではコマンドの引数で指定した。

```sh
lake_r50() {
  rtk proxy /usr/bin/time -p /usr/bin/timeout 1180s env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

| 完了条件 | 検査で確かめた内容 |
|---|---|
| 通常規則の型と資源表の保存 | `ConfigTyE.ordinary_step_preserved` の型検査を通した。局所例で参照の書込みと継続破棄によるストアの更新、非資源 IO の終点表の等式、資源操作を捕捉した後の継続の型付けを確かめた。資源 IO を実行する段と無事象の自動解放が通常規則の前提を満たさないことも確かめた |
| 既存例 | `NormalReplyExamples.lean` と `HandlerStoreExamples.lean` の既存例が通った。基準版から保存の節を加えたことを差分で確認した |
| 既定ビルドと公理依存 | 既定ビルドの増分再実行が通った。ビルドのログとトレースに `sorry` の該当行はなかった。追加した5宣言を A-L で監査し、許可外の公理と `sorryAx` は各0件であった |

| コマンド | 終了と出力 |
|---|---|
| `lake_r50 env lean -M 12288 Benitoite/Release/Refinement/FiniteStepPreservation.lean` | 最終実行は終了0。`[lake-locked] wait=0s run=1s rc=0`、`real 1.75` |
| `lake_r50 env lean -M 12288 <tmp>/R50L06xChecks.lean` | 最終実行は終了0。`"5 configuration preservation checks"`、`[lake-locked] wait=0s run=1s rc=0`、`real 0.94`。`rg -c '^example ' <tmp>/R50L06xChecks.lean` は `5`。同じ起動で下記の A-L の出力を得た |
| `lake_r50 env lean -M 12288 Benitoite/Release/Refinement/NormalReplyExamples.lean` | 終了0。`[lake-locked] wait=0s run=1s rc=0`、`real 1.52` |
| `lake_r50 env lean -M 12288 Benitoite/Release/Refinement/HandlerStoreExamples.lean` | 終了0。`[lake-locked] wait=0s run=1s rc=0`、`real 1.20` |
| `lake_r50 build` | 増分再実行は終了0。`[2586/2587] Built Benitoite (2.8s)`、`Build completed successfully (2587 jobs).`、`[lake-locked] wait=0s run=561s rc=0`、`real 560.84` |
| `git diff --check 43b50c191f3ce2b50714bc825b51f8a8b9bb542b` | 終了0、出力なし |

一ファイルの初回検査は終了1、`real 1.92` であった。範囲列の型推論、応答の葉へ渡す引数、使用済み継続の補題が返す連言の射影を直した。2回目は、実引数の適格性をすべての引数へ適用する箇所で `Application type mismatch` が出た。終了1、`real 1.82` であり、値を明示的に量化して修正した。

局所例の初回は `Console.write` の遷移を構成する箇所で `don't know how to synthesize implicit argument μ` が出た。終了1、`[lake-locked] wait=30s run=1s rc=1`、`real 31.03` であった。局所例に既存のストアを明示して再検査した。

既定ビルドの初回は1,180秒の上限で終了124、`real 1180.01` であった。停止までに Lean のエラーは0件で、最後の完了行は `[2436/2587] Built Benitoite.Exchange.ObserveExamples (1.6s)` であった。既存の成果物を使って、同じコマンドを再実行した。

共有ロックの持ち主の確認に使った `ps -p <pid> -o pid,etime,stat,comm` は `operation not permitted: ps` で終了した。これは sandbox の既知の失敗である。ビルドの進行と終了は起動のログで確認した。

指定の Rust の追加行の検査は終了1、該当0行であった。

```sh
git diff 43b50c191f3ce2b50714bc825b51f8a8b9bb542b -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

既定ターゲットとメモリ上限の設定を読み、七つの実行ファイルの実行権限を Python で照合した。終了0、出力は `desugarDiff, builtinCheck, coverageDiff, coverageProgramDiff, surfaceCheck, surfaceCheckAll, intervalDiff` であった。

ログとトレースの `sorry` の照合は、次の二コマンドで各終了1、該当0行であった。

```sh
rg -n 'declaration uses .sorry.|sorryAx' <tmp>/r50-l06x-{lean-3,checks-2,normal-reply,handler-store,build-1,build-2}.log
rg -l --hidden --no-ignore -g '*.trace' 'declaration uses .sorry.|sorryAx' .lake/build
```

| 既定ビルドのログ | バイト数 | SHA-256 |
|---|---:|---|
| 初回 | 301630 | `b8d88bad62c554cab11e0af1e0f60de139b0d55303f8dda554edd1084d6a4df0` |
| 増分再実行 | 390935 | `7b3ec94b6fb97aa6531b4680b117bde7de495593db998dc96ec1ce9fe6b509eb` |

## 試験の作成時の関門

局所で使った一時ファイルの入力を末尾に載せる。既定ビルドに含まれる試験ファイルの追加・変更は0件である。

| 局所例 | 守る境界 | 検出する退行 | 既存の例が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| `Reference.set` と継続破棄 | 同じ番号がストアと資源表の両方にあるときの終点の型付け、解放と入れ子の破棄の順序、開閉状態 | ストアの更新を資源表の更新と取り違える。破棄した段で解放する。積む枠の順を変える | 既存のストアの例は `StateTyE` を調べる。L.06r の継続の例は型付けを使わず遷移を導く | 不要。公開の遷移と保存補題に型付き構成を渡した |
| 非資源の `Console.write` | 実際の状態付き応答による値の型付けと、応答側が持つ終点表と始点表の等式 | 終点表を取り違える。状態付き応答の証拠から型付けを得られない | L.06u の例は応答の始点表と終点表をあらかじめ揃えて遷移を導く | 不要。任意の終点表を持つ状態付き応答と同じ表の契約を使った |
| `File.openReader` の捕捉と IO の対照、無事象の自動解放 | ハンドラへの移行時の捕捉された継続の型付け、実際に資源応答を読む段の区別 | 資源操作の名前だけを見て捕捉時の保存を除外する。事象がないことだけで自動解放を通常規則に含める | L.06r/w は実行規則と区分、既存のハンドラ例は核の状態の型付けを確かめる | 不要。実際の構成遷移と通常規則の前提を使った |

## 計画との差と申し送り

通常規則の終点では資源表の同一性を明示した。一段のうち、状態付き IO の応答から終点を型付けする `ConfigTyE.io_reply_preserved` は資源 IO にも適用できる。表の等式を得るのは `ResourceOperation.lookup b = none` の場合である。L.06y は同じ [FiniteStepPreservation.lean](../../../../../formal/Benitoite/Release/Refinement/FiniteStepPreservation.lean) でこの補題を使い、明示 close・要求取得・自動解放の応答を加えて、一段と列全体の保存に接続する。L.06ac が主定理と規範の切替を担当する。[単位表](../units.md#4-lean-先行と-r50-l06-の共同作業)

作業末の work、sandbox 外の試験、別機での実行、全比較、独立レビューは未実施である。Rust の変更がなく、Rust の clippy と統合試験は未実施である。最大常駐量は計画上の採取対象外であり、未取得である。

## A-L の出力

追加した定義と補題を完全名で検査した。

```text
'Benitoite.Release.Refinement.State.NoResourceReply' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.io_reply_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.ordinary_step_preserved' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.FiniteStepPreservation.0.Benitoite.Release.Refinement.adequate_argument' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.FiniteStepPreservation.0.Benitoite.Release.Refinement.no_resource_io_key' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

## 局所例と A-L の再現

次のコードを `R50L06xChecks.lean` に保存し、上記の `lake_r50 env lean -M 12288` に渡す。

<details>
<summary>R50L06xChecks.lean</summary>

```lean
import Lean
import Benitoite.Release.Refinement.FiniteStepPreservation

namespace Benitoite.Release.Refinement
noncomputable section

private def resources : ResourceState :=
  (ResourceState.empty.set 7 ⟨.opaque "File.Reader" 7, .open, .reader⟩).set
    9 ⟨.opaque "File.Writer" 9, .closed, .writer none⟩

section
variable {P : Program} {B : Builtins} {σ : PathEnv} {Eb : Eff} {reply : Builtins.StatefulResponses}
variable (program : P.WellFormed) (definitions : P.WellTyped B) (effects : P.EffectsOk B)
variable (builtins : B.StatefulCoreAssumptions P reply) (valid : σ.Valid)

include program definitions effects builtins valid

-- 参照の書込みはストアを更新し、外部の資源の二行を保存する。
example {k μ sg}
    (sig : B.sig "Reference.set" = some sg) (kind : sg.kind = .refSet)
    (source : ConfigTyE P B σ Eb
      (.run (Closure.pure (.app (.prim "Reference.set" [.base .unit] [] []) [.loc 7, .const .unit])) k μ,
        resources)) :
    ConfigTyE P B σ Eb
      (.run (Closure.pure (.ret (.const .unit))) k (μ.set 7 (.val (.const .unit))), resources) ∧
      resources 7 = some ⟨.opaque "File.Reader" 7, .open, .reader⟩ ∧
      resources 9 = some ⟨.opaque "File.Writer" 9, .closed, .writer none⟩ := by
  have step : ConfigStep P B σ reply
      (.run (Closure.pure (.app (.prim "Reference.set" [.base .unit] [] []) [.loc 7, .const .unit])) k μ,
        resources) none
      (.run (Closure.pure (.ret (.const .unit))) k (μ.set 7 (.val (.const .unit))), resources) :=
    .E_InternalPrim rfl sig (by rw [kind]; trivial) (.E_RefSet (rs := []) rfl sig kind)
  exact ⟨(source.ordinary_step_preserved program definitions effects builtins valid step trivial).1,
    rfl, rfl⟩

-- 継続破棄は枠を元の順で積み、同じ場所を used にして表を保つ。
example {k μ}
    (saved : μ 7 = some (.cont [.mark, .release (.const (.opaque "File.Reader" 7)), .drop 4]))
    (source : ConfigTyE P B σ Eb
      (.run (Closure.pure (.ret (.const .unit))) (.drop 7 :: k) μ, resources)) :
    ConfigTyE P B σ Eb
      (.run (Closure.pure (.ret (.const .unit)))
        (.release (.const (.opaque "File.Reader" 7)) :: .drop 4 :: k) (μ.set 7 .used), resources) ∧
      resources 7 = some ⟨.opaque "File.Reader" 7, .open, .reader⟩ := by
  have step : ConfigStep P B σ reply
      (.run (Closure.pure (.ret (.const .unit))) (.drop 7 :: k) μ, resources) none
      (.run (Closure.pure (.ret (.const .unit)))
        (.release (.const (.opaque "File.Reader" 7)) :: .drop 4 :: k) (μ.set 7 .used), resources) :=
    .E_DropRel rfl saved
  exact ⟨(source.ordinary_step_preserved program definitions effects builtins valid step trivial).1, rfl⟩

-- 非資源 IO では、応答が返す表を任意に取っても始点の表との等式を得る。
example {q k μ R' sg ts es ws v obs}
    (view : q.view = .app (.prim "Console.write" ts es []) ws)
    (sig : B.sig "Console.write" = some sg) (kind : sg.kind = .io)
    (handler : NoHandler k (.prim "Console.write"))
    (response : reply.ioResponse "Console.write" (Ty.normTys ts) (es.map Eff.norm) ws
      resources (.val v) obs R')
    (source : ConfigTyE P B σ Eb (.run q k μ, resources)) :
    ConfigTyE P B σ Eb (.run (Closure.pure (.ret v)) k μ, R') ∧ R' = resources := by
  have step := ConfigStep.E_IO (P := P) (σ := σ) (μ := μ) (rs := []) view sig kind handler response
  have ordinary : (State.run q k μ).NoResourceReply (some (.io "Console.write" ws (.val v) obs)) := by
    rw [State.NoResourceReply, view]
    trivial
  exact source.ordinary_step_preserved program definitions effects builtins valid step ordinary

-- 資源操作をハンドラへ渡す段では、資源応答なしで継続を保存する。
example {q k μ sg ts es ws k1 cap cs k2 clause κ}
    (view : q.view = .app (.prim "File.openReader" ts es []) ws)
    (sig : B.sig "File.openReader" = some sg) (kind : sg.kind = .io)
    (split : SplitAt (.prim "File.openReader") k k1 cap cs k2)
    (found : findClause cs (.prim "File.openReader") = some clause) (fresh : μ κ = none)
    (source : ConfigTyE P B σ Eb (.run q k μ, resources)) :
    ConfigTyE P B σ Eb
      (.run (.mk (cap.extendMany (ws ++ [.loc κ])) (clause.body.substTy ts []))
        (.drop κ :: k2) (μ.set κ (.cont (k1 ++ [.handleF cap cs]))), resources) := by
  have step := ConfigStep.E_OpPrim (P := P) (σ := σ) (reply := reply) (R := resources) (rs := [])
    view sig (Or.inl kind) split found fresh
  have ordinary : (State.run q k μ).NoResourceReply none := by
    rw [State.NoResourceReply, view]
    rfl
  exact (source.ordinary_step_preserved program definitions effects builtins valid step ordinary).1

end

-- 同じ資源操作が実際に IO の応答を読む段と、無事象の自動解放は通常の保存補題の対象外である。
example {q k μ ts es ws out obs v}
    (view : q.view = .app (.prim "File.openReader" ts es []) ws) :
    ¬ (State.run q k μ).NoResourceReply (some (.io "File.openReader" ws out obs)) ∧
      ¬ (State.run (Closure.pure (.ret (.const .unit))) (.release v :: k) μ).NoResourceReply none := by
  constructor
  · rw [State.NoResourceReply, view]
    intro ordinary
    cases ordinary
  · exact id

#eval "5 configuration preservation checks"

end
end Benitoite.Release.Refinement

open Benitoite.Release.Refinement in
#print axioms State.NoResourceReply

#print axioms Benitoite.Release.Refinement.ConfigTyE.io_reply_preserved
#print axioms Benitoite.Release.Refinement.ConfigTyE.ordinary_step_preserved

open Lean Elab Command in
run_cmd do
  for suffix in [`Benitoite.Release.Refinement.adequate_argument,
      `Benitoite.Release.Refinement.no_resource_io_key] do
    let name := mkPrivateNameCore `Benitoite.Release.Refinement.FiniteStepPreservation suffix
    elabCommand (← `(#print axioms $(mkIdent name)))
```

</details>
