# R50-L.06p の結果

ブランチは `m014/r50-l.06p`、基準 B_WORK は `2adc8b6a100a7131cc75523b794291512e5e165f` である。

## 変更ファイル

[Semantics.lean](../../../../../formal/Benitoite/Release/Refinement/Semantics.lean) に `ConfigStep P B σ reply` と普通の組込み関数の六規則を加えた。資源関数は L.06o の `ResourceOperation.lookup` で識別し、型・行を正規化して同じ `reply.resourceResponse` を読む。明示 close のラベルには `ResourceFunction.event` を使う。値の `Result.Error` も閉じた行を持つ終点へ進み、既解放時の再呼出しと停止時にも一件を観測する。要求取得は値を返す場合も停止する場合も無事象で、始点の表を終点へ渡す。δ の二規則は正規鍵が資源関連の列にない純粋組込みに適用し、従来どおりの引数で `B.delta` を引いて資源表を保持する。

実装ファイルと本記録を更新した。編集の範囲の追加はない。

## 検査コマンド

Lean は `<repo>/formal` で実行した。下の二つの環境変数には依頼で指定された値を入れる。既定ビルドは `lakefile.toml` の `-M 12288` を使う。

```sh
lake_r50() {
  /usr/bin/timeout 1180s env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

| 完了条件・検査 | コマンドと結果 |
|---|---|
| 遷移の定義の型検査 | `lake_r50 env lean -M 12288 Benitoite/Release/Refinement/Semantics.lean`。終了0。`[lake-locked] wait=110s run=1s rc=0` |
| 要求取得の値・停止、型付き応答との接続 | 局所例3件。開いた行の保持値、閉じた行の停止、同じ応答から得た戻り値の型と終点の整形式を確認した |
| 明示 close の値・停止・再呼出し | 局所例4件。Writer の先行失敗の `Result.Error`、他行の保持、既解放の再呼出し、未発行の Exchange の停止、無事象の close の導出不能を確認した |
| 旧 δ の表の保持 | 局所例2件。値を返す場合と停止する場合に同じ非空の資源表を持つ |
| 局所例の実行 | `lake_r50 env lean -M 12288 <tmp>/R50L06pSteps.lean`。終了0、`"9 ordinary-call transition checks"`、`[lake-locked] wait=15s run=1s rc=0`。`rg -c '^example ' <tmp>/R50L06pSteps.lean` は `9` |
| 既定ビルド | `lake_r50 build` の増分再試行は終了0。`Build completed successfully (2586 jobs).`、`[lake-locked] wait=0s run=753s rc=0`。集約モジュールと既定の7実行ファイルを検査した |
| `sorry` の確認 | `rg -n 'declaration uses .sorry.\|sorryAx' <tmp>/benitoite-r50-l06p-build-final.log <tmp>/benitoite-r50-l06p-steps.log <tmp>/benitoite-r50-l06p-axioms.log` と `rg -l --hidden --no-ignore -g '*.trace' 'declaration uses .sorry.\|sorryAx' .lake/build` は、ともに終了1、該当0行 |
| A-L | `lake_r50 env lean -M 12288 <tmp>/R50L06pAxioms.lean`。終了0、`[lake-locked] wait=0s run=0s rc=0`。追加した関係と構成子の7件は、いずれも許可された三公理だけに依存する |
| 差分の空白 | `git diff --check 2adc8b6a100a7131cc75523b794291512e5e165f`。終了0、出力なし |

初回の `lake_r50 build` は共有ロックの待ちを含む1,180秒の上限に達し、終了124であった。区切りまでに `Built Benitoite.Release.Refinement.Semantics (592ms)`、`Built Benitoite.Release.Refinement.OperationStateExamples (1.1s)`、`Built Benitoite.Release.Refinement.NormalReplyExamples (2.2s)` が出力された。終了直前の記録は `[2361/2586] Built Benitoite.Release.Refinement.Surface.CheckPredicateFallbackExamples (32s)` で、Lean の誤りは0件であった。停止した包みの PID を指定した `kill -0` が `no such process` を返したため、その起動が残したロックだけを取り除き、増分で再試行した。進捗調査の PID を指定した `ps` は `operation not permitted: ps` で終了した。これは sandbox の既知の失敗である。

局所例の初回は `` error(lean.unknownIdentifier): Unknown identifier `hid` ``、`[lake-locked] wait=61s run=1s rc=1` であった。閉じた行の負例で `subst` が参照予定の等式を消していたため、その等式だけを書き換える形に直した。

指定された Rust の追加行の検査は終了1、該当0行であった。

```sh
git diff 2adc8b6a100a7131cc75523b794291512e5e165f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## A-L の出力

`R50L06pAxioms.lean` は `Benitoite.Release.Refinement.Semantics` を import し、下記の各完全名を `#print axioms` に渡した。

```text
'Benitoite.Release.Refinement.ConfigStep' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_Prim' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_Err' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_ResourceClose' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_ResourceCloseErr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_ResourceRequest' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_ResourceRequestErr' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

## 局所例の作成時の関門

試験ファイルの追加・変更はない。局所例で使う応答表の資源関数欄は、既存の正規鍵と `ResourceFunction.Response` から作った。

| 局所例 | 守る境界 | 検出する退行 | 既存の例が検出できない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| Writer の明示 close、同じ Writer の再呼出し、未発行 Exchange の停止 | `Result.Error` と実行時停止の区別、明示の事象一件、該当行だけの更新 | 先行失敗で行が開いたままになる。再呼出しや停止時に事象が消える | L.06o の例の検査境界は応答関係とラベルの定義までである | 不要。専用の遷移と既存の応答関係を使った |
| 開いた Exchange と閉じた Exchange の要求取得、型付き応答からの遷移 | 保持値と戻り値の一致、閉じた資源からの停止、無事象と表の保持 | 応答済みの Exchange を閉じたものとして扱う。要求取得で表を変える。遷移に使う応答と型付けに使う応答がずれる | 従来の遷移例の状態は資源表を持たず、L.06o の例は応答関係の判定までである | 不要。専用の遷移と型付き応答の契約を使った |
| δ の成功と停止、明示 close の無事象遷移の否定 | 非空の表の保持と資源関数の経路の分離 | δ の終点を空表にする。close が旧 δ 経由で無事象のまま進む | 従来の δ の例は資源表を持たない | 不要。構成上の遷移と正規鍵の判定を使った |

## 計画との差と申し送り

`ConfigStep` に普通の関数の六規則を置き、核の実行区分が加わるまで正規鍵で切り分ける。L.06q の IO と L.06r の自動解放は同じ `ConfigStep` に規則を加える。L.06w は `PrimKind` の専用区分と進行、L.06y は資源の保存、L.06ac は主定理と規範の切替を担当する。`Semantics.lean` の重複する編集箇所は末尾の `ConfigStep` である。[単位表](../units.md#4-lean-先行と-r50-l06-の共同作業)

作業末の work、sandbox 外の試験、別機での実行、全比較、独立レビューは未実施である。Rust を変更する単位向けの clippy と統合試験も未実施である。

## 局所例の再現

<details>
<summary>R50L06pSteps.lean</summary>

```lean
import Benitoite.Release.Refinement.Semantics

namespace Benitoite.Release.Refinement
noncomputable section

private def replies (base : Builtins.StatefulResponses) : Builtins.StatefulResponses :=
  { base with resourceResponse := fun b _ _ _ ws R out err R' =>
      ∃ fn, ResourceOperation.lookup b = some (.call fn) ∧ fn.Response ws R out err R' }

private def call (b : PrimName) (arg : Val) : Closure :=
  Closure.pure (.app (.prim b [] [] []) [arg])

private def writer : Val := .const (.opaque "File.Writer" 8)
private def writerOpen : ResourceEntry :=
  ⟨.opaque "File.Writer" 8, .open, .writer (some ⟨31, "write failed"⟩)⟩
private def readerEntry : ResourceEntry := ⟨.opaque "File.Reader" 17, .open, .reader⟩
private def beforeClose : ResourceState := (ResourceState.empty.set 17 readerEntry).set 8 writerOpen
private def afterClose : ResourceState := beforeClose.set 8 { writerOpen with status := .closed }
private def closeError : Val :=
  .con "Result.Error" [.base .unit, .opaque "IOError" (.fixed .top)] [.const (.opaque "IOError" 31)]
private def closeOk : Val :=
  .con "Result.Ok" [.base .unit, .opaque "IOError" (.fixed .top)] [.const .unit]

-- 先行書込失敗を値で返す場合も閉じ、ほかの行を保持する。
example {P B σ k μ sg base} (sig : B.sig "File.closeWriter" = some sg) :
    ConfigStep P B σ (replies base) (.run (call "File.closeWriter" writer) k μ, beforeClose)
      (some (.release writer (some "write failed")))
      (.run (Closure.pure (.ret closeError)) k μ, afterClose) ∧
    afterClose 8 = some { writerOpen with status := .closed } ∧
    afterClose 17 = some readerEntry := by
  refine ⟨.E_ResourceClose (rs := []) rfl sig rfl ⟨.close .writer, rfl, ?_⟩, rfl, rfl⟩
  exact ⟨writer, .released (some "write failed"), rfl,
    .opened (id := 8) (entry := writerOpen) ⟨rfl, rfl, rfl⟩ rfl rfl,
    rfl, Or.inl ⟨_, _, rfl⟩⟩

-- 明示の再呼出しは状態を保ち、解放の事象を一件出す。
example {P B σ k μ sg base} (sig : B.sig "File.closeWriter" = some sg) :
    ConfigStep P B σ (replies base) (.run (call "File.closeWriter" writer) k μ, afterClose)
      (some (.release writer none)) (.run (Closure.pure (.ret closeOk)) k μ, afterClose) := by
  refine .E_ResourceClose (rs := []) rfl sig rfl ⟨.close .writer, rfl, ?_⟩
  exact ⟨writer, .alreadyClosed, rfl, .closed (id := 8) ⟨rfl, rfl, rfl⟩ rfl,
    rfl, Or.inl ⟨_, rfl⟩⟩

private def exchange : Val := .const (.opaque "Http.Exchange" 4)
private def exchangeEntry (req : Val) (status : ResourceStatus) : ResourceEntry :=
  ⟨.opaque "Http.Exchange" 4, status, .exchange req .responded⟩
private def exchanges (req : Val) (status : ResourceStatus) : ResourceState :=
  ResourceState.empty.set 4 (exchangeEntry req status)

-- 未発行の Exchange を閉じると状態を保って停止し、解放の事象を一件出す。
example {P B σ k μ sg base} (sig : B.sig "Network.Http.closeExchange" = some sg) :
    ConfigStep P B σ (replies base)
      (.run (call "Network.Http.closeExchange" exchange) k μ, ResourceState.empty)
      (some (.release exchange (some "unissued"))) (.error ["unissued"] k μ, ResourceState.empty) := by
  refine .E_ResourceCloseErr (rs := []) rfl sig rfl ⟨.close .exchange, rfl, ?_⟩
  exact ⟨exchange, .invalid "unissued", rfl, .invalid (fun _ _ h => by cases h.2.1), rfl, rfl⟩

-- 送信後も開いている Exchange は、保持した要求を無事象で返す。
example {P B σ k μ sg base} (sig : B.sig "Network.Http.requestOf" = some sg) (req : Val) :
    ConfigStep P B σ (replies base)
      (.run (call "Network.Http.requestOf" exchange) k μ, exchanges req .open)
      none (.run (Closure.pure (.ret req)) k μ, exchanges req .open) := by
  refine .E_ResourceRequest (rs := []) rfl sig rfl ⟨.request, rfl, ?_⟩
  exact ⟨rfl, rfl, Or.inl ⟨4, exchangeEntry req .open, req, .responded,
    ⟨exchange, rfl, ⟨rfl, rfl, rfl⟩, rfl⟩, rfl, rfl⟩⟩

-- 閉じた Exchange の要求取得は無事象で停止する。
example {P B σ k μ sg base} (sig : B.sig "Network.Http.requestOf" = some sg) (req : Val) :
    ConfigStep P B σ (replies base)
      (.run (call "Network.Http.requestOf" exchange) k μ, exchanges req .closed)
      none (.error ["closed"] k μ, exchanges req .closed) := by
  refine .E_ResourceRequestErr (rs := []) rfl sig rfl ⟨.request, rfl, rfl, rfl, Or.inr ⟨?_, ⟨"closed", rfl⟩, rfl⟩⟩
  rintro id entry ⟨arg, hv, ⟨hid, he, _⟩, openStatus⟩
  change some exchange = some arg at hv
  have sameArg := Option.some.inj hv
  rw [← sameArg] at hid
  change Val.const (.opaque "Http.Exchange" 4) = .const (.opaque "Http.Exchange" id) at hid
  have sameId : id = 4 := (Const.opaque.inj (Val.const.inj hid)).2.symm
  subst id
  change some (exchangeEntry req .closed) = some entry at he
  cases he
  cases openStatus

-- δ は結果と停止のどちらでも、空とは限らない同じ表を渡す。
example {P B σ k μ sg reply} (sig : B.sig "Example.negate" = some sg) (pure : sg.kind = .pure)
    (value : B.delta "Example.negate" [] [] [] [.const (.boolean true)] = some (.val (.const (.boolean false)))) :
    ConfigStep P B σ reply (.run (call "Example.negate" (.const (.boolean true))) k μ, beforeClose)
      none (.run (Closure.pure (.ret (.const (.boolean false)))) k μ, beforeClose) :=
  .E_Prim (rs := []) rfl sig pure rfl value

example {P B σ k μ sg reply} (sig : B.sig "Example.negate" = some sg) (pure : sg.kind = .pure)
    (error : B.delta "Example.negate" [] [] [] [.const (.boolean true)] = some (.err "stop")) :
    ConfigStep P B σ reply (.run (call "Example.negate" (.const (.boolean true))) k μ, beforeClose)
      none (.error ["stop"] k μ, beforeClose) :=
  .E_Err (rs := []) rfl sig pure rfl error

-- close の結果を事象なしで受け取る遷移は存在しない。
example {P B σ k μ reply c'} :
    ¬ ConfigStep P B σ reply (.run (call "File.closeWriter" writer) k μ, afterClose) none c' := by
  intro step
  cases step with
  | E_Prim view _ _ route _ | E_Err view _ _ route _ =>
      change Comp.app (.prim "File.closeWriter" [] [] []) [writer] = _ at view
      have name := (Val.prim.inj (Comp.app.inj view).1).1
      rw [← name] at route
      cases route
  | E_ResourceRequest view _ route _ | E_ResourceRequestErr view _ route _ =>
      change Comp.app (.prim "File.closeWriter" [] [] []) [writer] = _ at view
      have name := (Val.prim.inj (Comp.app.inj view).1).1
      rw [← name] at route
      cases route

-- 型付き呼出しと同じ応答を使って、要求の型と終点の整形式を取り出す。
example {P B Ψ σ R R' k μ sg reply req err}
    (contract : Builtins.StatefulResponseContract (fun _ => True) (fun _ => True) P B reply)
    (sig : B.sig "Network.Http.requestOf" = some sg)
    (args : BuiltinArgs P B Ψ "Network.Http.requestOf" sg [] [] [] [exchange]
      (.data "Benitoite.Network.Http.Request" []) Eff.empty)
    (wf : ResourceWF P B R)
    (response : reply.resourceResponse "Network.Http.requestOf" [] [] [] [exchange] R (.val req) err R') :
    ConfigStep P B σ reply (.run (call "Network.Http.requestOf" exchange) k μ, R)
      none (.run (Closure.pure (.ret req)) k μ, R') ∧
    Outcome.Typed P B Ψ (.val req) (.data "Benitoite.Network.Http.Request" []) ∧ ResourceWF P B R' := by
  obtain ⟨⟨fn, found, valid⟩, typed, _, _, after⟩ :=
    contract.resource_valid Ψ "Network.Http.requestOf" sg [] [] [] [exchange] _ _ R (.val req) err R'
      trivial sig args wf response
  have requestKey : ResourceOperation.lookup "Network.Http.requestOf" = some (.call .request) := rfl
  have sameFn := ResourceOperation.call.inj (Option.some.inj (found.symm.trans requestKey))
  subst fn
  obtain ⟨sameErr, sameTable, _⟩ := valid
  subst err
  subst R'
  exact ⟨.E_ResourceRequest (rs := []) rfl sig requestKey response, typed, after⟩

#eval "9 ordinary-call transition checks"

end
end Benitoite.Release.Refinement
```

</details>
