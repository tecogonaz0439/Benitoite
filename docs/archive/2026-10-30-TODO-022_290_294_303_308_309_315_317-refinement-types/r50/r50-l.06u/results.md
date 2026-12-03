# R50-L.06u の結果

ブランチは `m014/r50-l.06u`、基準 B_WORK は `548f0870d84a6535c0b9b62c095eaf585e28eabd` である。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| [BuiltinResponseTransport.lean](../../../../../formal/Benitoite/Release/Refinement/BuiltinResponseTransport.lean) | 静的な七射影の一致から、資源行と資源表の整形式、および状態付き応答の存在と全応答の条件を移す。従来の抽象解放を参照する条件には、解放関係の等式を使う |
| [StandardModelCompletion.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean) | 資源の正規鍵から署名の区分・操作所属・潜在効果を照合する。仮定側の応答契約の移送では、標準 δ の行の計算と従来の抽象解放の一致も要求する |
| [StandardModelComposedRows.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelComposedRows.lean) | 合成側の IO を従来の応答から持ち上げ、仮定側の IO および四資源の専用呼出しと解放に渡された応答を用いる。各側の証拠を組み合わせて同じ完成表の状態付き信頼条件と対象条件を得る |
| [StandardModelApplication.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelApplication.lean) | 結合済みのプログラムの整形式・型付け・効果の検査と、同じ完成表の状態付き信頼条件・対象条件をまとめる |
| 本記録 | 完了条件の証拠と後続への申し送りを記す |

## 編集の範囲の追加

なし。

## 検査コマンド

Lean は `<repo>/formal` で実行した。下の環境変数には依頼で指定されたロックのディレクトリと包みのパスを入れる。ビルド時は `lakefile.toml` が指定する `-M 12288` を用い、一ファイルの検査では同じ値を明示する。

```sh
lake_r50() {
  /usr/bin/time -p /usr/bin/timeout 1180s env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

## 完了条件

| 項目 | 証拠 |
|---|---|
| 合成済みの表の前提 | `completion_stateful_core` の型検査で、合成側の既存の行の証拠から、任意の始点での非資源 IO の存在と全応答の条件を得た。局所例の `File.readTextIn` は対象のパス一件と非空の資源表を保持した。同じ応答で資源表を空にする終点を否定した |
| 完成表への応答の取り込み | `included_stateful_premises` の型検査で、プログラムの三検査と同じ完成表に対し、移送した仮定側の応答契約を使える。局所例では `File.openReader` の ID の登録、`Console.write` の状態付き応答、明示 close の一事象と後続の自動解放の無事象、従来の `File.Handle` の解放と非空表の保持を確認した。別の局所例で close と要求取得の操作所属および潜在効果を確認した |

| コマンド | 終了と出力 |
|---|---|
| `lake_r50 build Benitoite.Release.Refinement.StandardModelCompletion` | 初回は終了1。資源行の内容を場合分けした際の型の不一致。 `[lake-locked] wait=0s run=632s rc=1`、`real 632.35`。資源行を分解してから内容で場合分けした |
| `lake_r50 build Benitoite.Release.Refinement.StandardModelApplication` | 初回は終了1。構造の欄の順と証明の順がずれ、`introN` が追加の束縛を導入できなかった。 `[lake-locked] wait=25s run=230s rc=1`、`real 254.87`。二回目は終了1。合成側の IO の二つの射影が `simpa only` で一致しなかった。 `[lake-locked] wait=5s run=16s rc=1`、`real 21.38`。合成側の IO に `withNonResourceIO` の射影を明示した |
| 同じ対象ビルドの三回目 | 終了0。 `Built Benitoite.Release.Refinement.StandardModelComposedRows (26s)`、`Built Benitoite.Release.Refinement.StandardModelApplication (821ms)`、`Build completed successfully (839 jobs).`、`[lake-locked] wait=0s run=27s rc=0`、`real 27.67` |
| `lake_r50 env lean -M 12288 <tmp>/R50L06uChecks.lean` | 初回と二回目は終了1（`real 6.92` と `real 6.53`）。局所例の空の型・効果引数の正規化と解放応答の暗黙引数を明示した。三回目は終了0、`"6 completed standard response checks"`、`[lake-locked] wait=0s run=7s rc=0`、`real 6.58`。 `rg -c '^example ' <tmp>/R50L06uChecks.lean` の出力は `6`。同じ実行で A-L の13件を出力した |
| `lake_r50 env lean -M 12288 <tmp>/R50L06uBaseline.lean` | 基準版の `StandardModelCompletion.lean` に下の静的分類の例を連結した。終了1、`close.kind = PrimKind.io ∨ close.kind = PrimKind.exit` と `request.kind = PrimKind.io ∨ request.kind = PrimKind.exit` の二箇所で型不一致を再現した。 `[lake-locked] wait=0s run=29s rc=1`、`real 28.92` |
| `lake_r50 build` | 増分で終了0。 `Built Benitoite (2.4s)`、`Build completed successfully (2587 jobs).`、`[lake-locked] wait=0s run=1049s rc=0`、`real 1048.82`。集約モジュールと既定の7実行ファイルが対象である |
| 既定の実行ファイルとメモリ上限 | `lakefile.toml` の指定と `.lake/build/bin` の実行権限を Python で照合した。終了0、`desugarDiff, builtinCheck, coverageDiff, coverageProgramDiff, surfaceCheck, surfaceCheckAll, intervalDiff`。初回は `ModuleNotFoundError: No module named 'tomllib'` となり、設定行を直接照合した |
| ビルドログとトレースの `sorry` の照合 | 下記の二つの `rg` は終了1、各0行 |
| `git diff --check 548f0870d84a6535c0b9b62c095eaf585e28eabd` | 終了0、該当0行 |

```sh
rg -n 'declaration uses .sorry.|sorryAx' <tmp>/r50-l06u-{completion-1,application-1,application-2,application-3,checks-1,checks-2,checks-3,baseline,default-1}.log
rg -l --hidden --no-ignore -g '*.trace' 'declaration uses .sorry.|sorryAx' .lake/build
```

作業中にロックの持ち主の PID を指定して `ps` を試したところ、`Operation not permitted` が返った。これは sandbox の既知の失敗である。ビルドの進行と終了は各起動のログで確認した。

指定の Rust の追加行を調べるコマンドは終了1、該当0行であった。

```sh
git diff 548f0870d84a6535c0b9b62c095eaf585e28eabd -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

| ログ | 大きさ（バイト） | SHA-256 |
|---|---:|---|
| `r50-l06u-completion-1.log` | 168842 | `9156b6fb552dcc8fa86e642fa25a5a609185611fce83d01be61132537f9c8070` |
| `r50-l06u-application-1.log` | 197887 | `6c3dd33b6c1c5c0edaae4d669c9071e92b65594357fc3425ac653d9f8737716d` |
| `r50-l06u-application-2.log` | 183498 | `86d25ff75b1ae02e4ccc55753c4f84000c7dfdbd18d6917806fb926568e06886` |
| `r50-l06u-application-3.log` | 181526 | `f85578ba90043f867801ae107d5864063dfbbe6be9f1ef0944854ca2b41b45e4` |
| `r50-l06u-checks-1.log` | 5083 | `7b986f9a2029e06b943e3c3255c00a3d744280ff9736ac9350239732e5eadaea` |
| `r50-l06u-checks-2.log` | 7858 | `985d5f04a7bcd4980d9ccdef0e40e3c6ca4260c4ada406bb4d2ffc12eaf5c610` |
| `r50-l06u-checks-3.log` | 1805 | `be45f52e84bef13e084d489cefb046c2b22b31d5e8e1900dc24b25cafd90eddf` |
| `r50-l06u-baseline.log` | 656 | `20b966101fef633ab7fd6b8fa1bf60f567bbdd875d3f1fcffcfd6b4640ecccd5` |
| `r50-l06u-default-1.log` | 422913 | `df2493a61942c00e8914b10eaa08d26b70139f145e25ff5371590a63476d78ac` |

## 試験の作成時の関門

局所例を一時ファイルで検査し、再現入力を本記録に収める。既定ビルドの試験ファイルの追加・変更は0件である。

| 局所例 | 守る境界 | 検出する退行 | 従前の例が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| `File.readTextIn` の値と事象、空表を終点とする応答の拒否 | 完成表が選んだ範囲付き IO の結果・対象・資源表 | 仮定側の応答で合成側を上書きする。対象または既存の資源行を落とす | L.06s/t は完成表への合成前の表を使う | 不要。完成表の応答と `ConfigStep` を使う |
| `File.openReader` の登録 | 仮定側 IO の観測と、結果の ID を登録した終点 | 資源 IO を旧関係へ戻す。返った資源表を始点で上書きする | L.06q/t は完成表が合成側と仮定側を選ぶ箇所を通らない | 不要。既存の状態付き応答の引数を使う |
| `Console.write` の応答 | 仮定側の非資源 IO の観測と終点 | 非資源という理由で仮定側の状態付き応答を旧 IO に差し替える | L.06s/t の非資源 IO は既存の関係を持ち上げる側に限る | 不要。完成表が受け取る応答を使う |
| Reader の明示 close と後続の自動解放 | 二つの遷移の接続、解放済みの表、事象の一件とゼロ件 | 明示 close を δ に渡す。自動解放の応答を旧関係で差し替える | L.06r は遷移に応答を直接与える | 不要。明示と自動で同じ完成表の応答を使う |
| `File.Handle` の解放 | 従来の解放の結果・事象と非空の資源表 | 従来の抽象資源の解放を仮定側の状態付き応答へ送る。表を失う | L.06t の例は外部モデルの表を使う | 不要。完成表の既存の抽象解放関係を使う |
| `File.closeReader` と `Network.Http.requestOf` の静的な条件 | 操作所属の不在、close の State と要求取得の空効果 | 普通の資源関数を IO とする。要求取得に State を加える | 従前の `Completion.ioKind` は資源関連の名前に一律の区分を要求する | 不要。`Completion.ioKind` の結論を直接検査する |

## 計画との差と申し送り

`Completion.ioKind` の引数は従前どおりである。結論は承認済みの静的分類を参照し、資源関連の行では区分・操作所属・潜在効果を照合する。現段階の `PrimKind` に専用構成子が入るまでは、普通の資源関数の静的な署名は従前の `.pure` を持ち、`ConfigStep` は正規鍵で専用応答を選ぶ。核の区分を導入する L.06w では `ResourceClassification.Matches` の専用二分岐と、旧 Core の δ の量化を照合する。新旧の主定理の切替は L.06ac に渡す。[案 A](../r50-l.06/redesign.md#5-案-a-の実行の構成と定理)・[単位表](../units.md#4-lean-先行と-r50-l06-の共同作業)

`completion_stateful_core` と `included_stateful_premises` は、IO と資源関連の名前、資源型名が標準の一覧と一致することを受ける。δ の名前の一覧は生成述語行で拡張でき、その行には既存の行の証明を用いる。既存の `CoreAssumptions` を内包する現段階の `StatefulCoreAssumptions` に対し、従来の条件は `Completion` から、仮定側の状態付き応答と標準 δ の条件は `CompletedResponseContract` から得る。実入口からの静的前提の供給は L.06an の割り当てである。

作業末の work、sandbox 外の試験、別機での実行、全比較、独立レビューは未実施である。Rust の clippy と統合試験は未実施である。最大常駐量は計画上の採取対象外のため未取得である。

## A-L の出力

変更した構造と欄、追加した公開・非公開の宣言の13件を監査した。公理依存なしは1件、許可された公理のみに依存する宣言は12件である。許可外の公理と `sorryAx` は各0件であった。

```text
'Benitoite.Release.Refinement.ResourceEntry.WellFormed.of_fields' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceWF.of_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Builtins.StatefulResponseContract.of_fields' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.ResourceClassification.Matches' does not depend on any axioms
'Benitoite.Release.Refinement.CompletedResponseContract.of_fields' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.Completion' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.Completion.ioKind' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.Completion.resource_shape' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.completeResponses' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.completion_stateful_core' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.included_stateful_premises' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.StandardModelComposedRows.0.Benitoite.Release.Refinement.StandardModel.resourceOperation_mem' depends on axioms: [propext,
 Quot.sound]
'_private.Benitoite.Release.Refinement.StandardModelComposedRows.0.Benitoite.Release.Refinement.StandardModel.resourceKind_of_name' depends on axioms: [propext]
```

## 局所例と A-L の再現

次のコードを `R50L06uChecks.lean` に保存し、上記の `lake_r50 env lean -M 12288` に渡す。基準版との対照では、`git show <B_WORK>:formal/Benitoite/Release/Refinement/StandardModelCompletion.lean` の末尾に、同じ名前空間と `open StandardModel` の下で静的分類の例だけを加える。

<details>
<summary>R50L06uChecks.lean</summary>

```lean
import Lean
import Benitoite.Release.Refinement.StandardModelApplication

namespace Benitoite.Release.Refinement
noncomputable section
open StandardModel

private abbrev table {P : Program} (T : DataTable P) (A : AssumedTable) :=
  complete nameLists T A

private abbrev replies {P : Program} (T : DataTable P) (A : AssumedTable)
    (reply : Builtins.StatefulResponses) :=
  completeResponses nameLists T A reply

private def entry : ResourceEntry :=
  ⟨.opaque "File.Reader" 7, .open, .reader⟩
private def active : ResourceState := ResourceState.empty.set 7 entry
private def closed : ResourceState := active.set 7 { entry with status := .closed }
private def reader : Val := .const (.opaque "File.Reader" 7)
private def unit : Val := .const .unit
private def filePath : Scope.Domain.Target := .path ["data", "a"]
private def readArgs : List Val := [.checked filePath]
private def fileValue : Val :=
  .con "Result.Ok" [.base .string, .opaque "IOError" (.fixed .top)] [.const (.string "sample")]

private theorem readComposed : "File.readTextIn" ∈ nameLists.composed :=
  nameLists_wf.composedAll _ (by rfl)

private theorem assumedNotComposed {b : PrimName} (name : b ∈ nameLists.assumed) :
    b ∉ nameLists.composed :=
  fun composed => nameLists_wf.disjoint b composed name

private def call (name : PrimName) (rs : List RangeExpr) (args : List Val) : State :=
  .run (.pure (.app (.prim name [] [] (rs.map RangeIx.fixed)) args)) [] Store.empty

private def returned (v : Val) : State := .run (.pure (.ret v)) [] Store.empty

-- 合成側の範囲付き IO は応答と対象を保ち、終点を空の表に差し替えられない。
example {P} (T : DataTable P) (A : AssumedTable) (reply : Builtins.StatefulResponses)
    (σ : PathEnv) (range : RangeExpr) :
    ConfigStep P (table T A) σ (replies T A reply)
      (call "File.readTextIn" [range] readArgs, active)
      (some (.io "File.readTextIn" readArgs (.val fileValue) [filePath]))
      (returned fileValue, active) ∧
    ¬ (replies T A reply).ioResponse "File.readTextIn" [] [] readArgs active
      (.val fileValue) [filePath] ResourceState.empty := by
  have agree := complete_agree nameLists T A
  have sig : (table T A).sig "File.readTextIn" = some ScopeSignatures.readTextIn := by
    rw [agree.sig _ readComposed]
    rfl
  have old : (table T A).ioResponse "File.readTextIn" [] [] readArgs (.val fileValue) [filePath] := by
    rw [agree.ioResponse _ readComposed]
    exact ⟨.p161, rfl, Or.inl ⟨.readText, by decide, rfl, .readText, rfl, rfl, rfl, .ok (.text "sample"),
      filePath, rfl, rfl, rfl, by intro h; cases h⟩⟩
  have lifted (after : ResourceState) :
      (replies T A reply).ioResponse "File.readTextIn" [] [] readArgs active
        (.val fileValue) [filePath] after ↔
      (table T A).ioResponse "File.readTextIn" [] [] readArgs (.val fileValue) [filePath] ∧
        after = active := by
    simpa only [replies, completeResponses, ite_eq_left readComposed] using
      (Builtins.StatefulResponses.withNonResourceIO_iff (reply := reply)
        (B := table T A) (b := "File.readTextIn") rfl)
  refine ⟨.E_IO (rs := [range]) rfl sig rfl (by simp [NoHandler]) ((lifted _).mpr ⟨old, rfl⟩), ?_⟩
  intro response
  cases congrFun (((lifted _).mp response).2) 7

-- 資源 IO の成功で、応答が指定した登録済み ID と公開事象が遷移に届く。
example {P} (T : DataTable P) (A : AssumedTable) (reply : Builtins.StatefulResponses)
    (σ : PathEnv) {sg : PrimSig}
    (sig : (table T A).sig "File.openReader" = some sg) (kind : sg.kind = .io)
    (response : let ws := [Val.const (.string "/data/a")]
      let out := Val.con "Result.Ok" [.opaque "File.Reader" (.fixed .top), .opaque "IOError" (.fixed .top)] [reader]
      reply.ioResponse "File.openReader" [] [] ws ResourceState.empty (.val out) [filePath] active) :
    let ws := [Val.const (.string "/data/a")]
    let out := Val.con "Result.Ok" [.opaque "File.Reader" (.fixed .top), .opaque "IOError" (.fixed .top)] [reader]
    ConfigStep P (table T A) σ (replies T A reply)
      (call "File.openReader" [] ws, ResourceState.empty)
      (some (.io "File.openReader" ws (.val out) [filePath])) (returned out, active) := by
  dsimp at response ⊢
  have name : "File.openReader" ∈ nameLists.state := by decide
  have assumed : "File.openReader" ∈ nameLists.assumed := by simp [NameLists.assumed, name]
  refine .E_IO (ts := []) (es := []) (rs := []) rfl sig kind (by simp [NoHandler]) ?_
  simpa only [replies, completeResponses, Ty.normTys_eq_map, List.map_nil,
    ite_eq_right (assumedNotComposed assumed)] using
    (And.intro (Or.inr name : "File.openReader" ∈ nameLists.io ∨ "File.openReader" ∈ nameLists.state) response)

-- 非資源でも仮定側の IO は渡された状態付き応答を用いる。
example {P} (T : DataTable P) (A : AssumedTable) (reply : Builtins.StatefulResponses)
    (σ : PathEnv) {sg : PrimSig}
    (sig : (table T A).sig "Console.write" = some sg) (kind : sg.kind = .io)
    (response : reply.ioResponse "Console.write" [] [] [.const (.string "sample")]
      active (.val unit) [] active) :
    let ws := [Val.const (.string "sample")]
    ConfigStep P (table T A) σ (replies T A reply)
      (call "Console.write" [] ws, active)
      (some (.io "Console.write" ws (.val unit) [])) (returned unit, active) := by
  dsimp at response ⊢
  have name : "Console.write" ∈ nameLists.io := by decide
  have assumed : "Console.write" ∈ nameLists.assumed := by simp [NameLists.assumed, name]
  refine .E_IO (ts := []) (es := []) (rs := []) rfl sig kind (by simp [NoHandler]) ?_
  simpa only [replies, completeResponses, Ty.normTys_eq_map, List.map_nil,
    ite_eq_right (assumedNotComposed assumed)] using
    (And.intro (Or.inl name : "Console.write" ∈ nameLists.io ∨ "Console.write" ∈ nameLists.state) response)

-- 明示 close とその後の自動解放は、同じ状態付き応答表と閉じた資源行を使う。
example {P} (T : DataTable P) (A : AssumedTable) (reply : Builtins.StatefulResponses)
    (σ : PathEnv) {sg : PrimSig}
    (sig : (table T A).sig "File.closeReader" = some sg)
    (explicit : let out := Val.con "Result.Ok" [.base .unit, .opaque "IOError" (.fixed .top)] [unit]
      reply.resourceResponse "File.closeReader" [] [] [] [reader] active (.val out) none closed)
    (automatic : reply.releaseResponse reader closed .alreadyClosed closed) :
    let out := Val.con "Result.Ok" [.base .unit, .opaque "IOError" (.fixed .top)] [unit]
    ConfigStep P (table T A) σ (replies T A reply)
      (call "File.closeReader" [] [reader], active) (some (.release reader none))
      (returned out, closed) ∧
    ConfigStep P (table T A) σ (replies T A reply)
      (.run (.pure (.ret out)) [.release reader] Store.empty, closed) none (returned out, closed) := by
  intro out
  exact ⟨.E_ResourceClose (rs := []) rfl sig rfl ⟨⟨.close .reader, rfl⟩, explicit⟩,
    .E_Release (reply := replies T A reply) (out := .alreadyClosed) rfl
      (ScopeModels.releaseResource_iff (reply := reply) (B := table T A) (kind := .reader).mpr automatic)⟩

-- 抽象の File.Handle は完成表の従来の解放を持ち上げる。
example {P} (T : DataTable P) (A : AssumedTable) (reply : Builtins.StatefulResponses) (σ : PathEnv) :
    let v := Val.const (.opaque "File.Handle" 8)
    ConfigStep P (table T A) σ (replies T A reply)
      (.run (.pure (.ret unit)) [.release v] Store.empty, active)
      (some (.release v none)) (returned unit, active) := by
  intro v
  have resource : (table T A).isResource "File.Handle" = true := rfl
  exact .E_Release (reply := replies T A reply) (out := .released none) rfl
    ((ScopeModels.releaseFileHandle_iff (reply := reply) resource).mpr
    ⟨rfl, none, rfl, Or.inl ⟨"File.Handle", 8, rfl, resource⟩⟩)

-- 同じ Completion は close と要求取得の操作所属を空に保ち、潜在効果を区別する。
example {P} (T : DataTable P) {A : AssumedTable} (h : Completion nameLists T A)
    {close request : PrimSig} (c : A.sig "File.closeReader" = some close)
    (r : A.sig "Network.Http.requestOf" = some request) :
    close.kind ≠ .io ∧ close.opEff = none ∧ close.eff = Eff.single Benitoite.Release.stateEff ∧
    request.kind ≠ .io ∧ request.opEff = none ∧ request.eff = Eff.empty := by
  have closeShape : close.kind = .pure ∧ close.opEff = none ∧ close.eff = Eff.single Benitoite.Release.stateEff :=
    h.ioKind _ _ c (Or.inr (by decide))
  have requestShape : request.kind = .pure ∧ request.opEff = none ∧ request.eff = Eff.empty :=
    h.ioKind _ _ r (Or.inr (by decide))
  exact ⟨by simp [closeShape.1], closeShape.2.1, closeShape.2.2,
    by simp [requestShape.1], requestShape.2.1, requestShape.2.2⟩

end
end Benitoite.Release.Refinement

#eval "6 completed standard response checks"
#print axioms Benitoite.Release.Refinement.ResourceEntry.WellFormed.of_fields
#print axioms Benitoite.Release.Refinement.ResourceWF.of_fields
#print axioms Benitoite.Release.Refinement.Builtins.StatefulResponseContract.of_fields
#print axioms Benitoite.Release.Refinement.StandardModel.ResourceClassification.Matches
#print axioms Benitoite.Release.Refinement.CompletedResponseContract.of_fields
#print axioms Benitoite.Release.Refinement.StandardModel.Completion
#print axioms Benitoite.Release.Refinement.StandardModel.Completion.ioKind
#print axioms Benitoite.Release.Refinement.StandardModel.Completion.resource_shape
#print axioms Benitoite.Release.Refinement.StandardModel.completeResponses
#print axioms Benitoite.Release.Refinement.StandardModel.completion_stateful_core
#print axioms Benitoite.Release.Refinement.StandardModel.included_stateful_premises

open Lean Elab Command in
run_cmd do
  for name in [`Benitoite.Release.Refinement.StandardModel.resourceOperation_mem,
      `Benitoite.Release.Refinement.StandardModel.resourceKind_of_name] do
    let helper := mkIdent (mkPrivateNameCore `Benitoite.Release.Refinement.StandardModelComposedRows name)
    elabCommand (← `(command| #print axioms $helper:ident))
```

</details>
