# R50-L.06o の結果

2026-11-21。ブランチは `m014/r50-l.06o`、基準 B_WORK は `861940d97100cbb2e658e376fd1e393bd9be1544` である。今回の変更ファイルは本記録のみである。

## 編集範囲と import の循環

案 A の応答型は、`Builtins` の欄で既存の `ResourceState` を取り、信頼条件は同じ表の `ResourceWF P B R` を前提とする。現行の `ResourceState` は `RuntimeSyntax.lean` にあり、`ResourceWF` は `StateTyping.lean` にある。どちらも L.06o の編集欄の外にある。[案 A](../r50-l.06/redesign.md#5-案-a-の実行の構成と定理)・[L.06o の編集欄](../units.md#4-lean-先行と-r50-l06-の共同作業)

`<repo>/formal/Benitoite` 以下の Lean ソースから `import` 行を読み、`python3` の幅優先探索で import 先から import 元に戻る経路を調べた。終了0。次の出力の各行の最初の矢印が追加を検討した import であり、残りは基準版に存在する。モジュール名の共通接頭辞 `Benitoite.Release.Refinement.` は省いた。

```text
Syntax -> RuntimeSyntax -> BuilderExec -> Typing -> Subst -> Syntax
BuiltinResponse -> StateTyping -> SubstTyping -> TypingShift -> ConstraintAssumptions -> BuiltinResponse
ConstraintAssumptions -> StateTyping -> SubstTyping -> TypingShift -> ConstraintAssumptions
```

L.06n の申し送りで示された移動を行うには、`RuntimeSyntax.lean` と `StateTyping.lean` を編集範囲に加える必要がある。前者の `ResourceState` と関連型を `Syntax.lean` に、後者の `ResourceEntry.WellFormed`、`ResourceWF`、`ResourceWF.empty` を `BuiltinResponse.lean` に移す。これらの定義の完全名と `Config`、`ConfigTy`、`ConfigTyE` の署名は保てる。取りまとめによる編集範囲の更新を待つ。[L.06n の申し送り](../r50-l.06n/results.md#l06o-以降への申し送り)

## 完了条件と検査

| 項目 | 結果 |
|---|---|
| 任意の整形式の資源表と型付き引数での状態付き応答の存在 | 編集範囲の制約で未実装。局所の型検査は未実施 |
| 関係が許す全応答での資源表の保存、戻り値の型・適格性・範囲閉性、応答の区分と観測 | 編集範囲の制約で未実装。完成表の `CompletedResponseContract` の定義と局所の型検査は未実施 |
| ロック付きの既定 `lake build`、`sorry` の確認、A-L の `#print axioms` | 未実施。Lean の差分はない |
| `git diff --check 861940d97100cbb2e658e376fd1e393bd9be1544` | 終了0、出力なし |

Rust の追加行を調べる指定のコマンドは終了1、該当0行であった。

```sh
git diff 861940d97100cbb2e658e376fd1e393bd9be1544 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

試験の追加・変更は0件である。作業末の work、sandbox 外の試験、別機での実行、全比較、独立レビューは未実施である。

## 再開

取りまとめの2026-11-22の判断で `RuntimeSyntax.lean` と `StateTyping.lean` を編集範囲に加えた。再開時のブランチは `m014/r50-l.06o`、基準 B_WORK は `81b3490add1ad116538c8fc18677eb2c9e73d659` である。

### 変更ファイル

| ファイル | 変更 |
|---|---|
| [Syntax.lean](../../../../../formal/Benitoite/Release/Refinement/Syntax.lean)・[RuntimeSyntax.lean](../../../../../formal/Benitoite/Release/Refinement/RuntimeSyntax.lean) | 資源表と関連型の宣言を `Syntax` に移した。状態付きの専用呼出し・IO・自動解放の三つの関係を `Builtins.StatefulResponses` に置いた |
| [BuiltinResponse.lean](../../../../../formal/Benitoite/Release/Refinement/BuiltinResponse.lean)・[StateTyping.lean](../../../../../formal/Benitoite/Release/Refinement/StateTyping.lean) | `ResourceEntry.WellFormed`、`ResourceWF`、`ResourceWF.empty` を `BuiltinResponse` に移した。任意の始点に対する応答の存在と、関係が許す全応答の条件を `Builtins.StatefulResponseContract` に定めた |
| [ConstraintAssumptions.lean](../../../../../formal/Benitoite/Release/Refinement/ConstraintAssumptions.lean) | `Builtins.StatefulCoreAssumptions` に、全名・全資源型の状態付き応答の契約と、専用呼出しの操作所属および潜在効果の条件を置いた |
| [StandardModelCompletion.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean) | 同じ `P`・`B`・応答表を参照する `CompletedResponseContract P B reply` を定めた。仮定側の IO と資源の行に状態付きの条件を課し、δ の行に結果の型・適格性・範囲閉性を課す。静的な16行は実行時の応答契約と同じ名前の列から作る |
| 本記録 | 再開後の変更、検査結果と後続への申し送りを追記した |

基準から移した定義の完全名を保った。基準のソースと再開後のソースをブロック単位で比較し、資源表と関連型、整形式と空表の補題、`ConfigTy`・`ConfigTyE` の三ブロックで一致を確認した。

### 応答の契約

存在は、型付き引数と任意の整形式の始点 `R` ごとに、専用呼出し・IO・自動解放の各関係について量化する。正当性は関係が許すすべての応答について量化し、終点の `ResourceWF`、値を返す場合の型・適格性・範囲閉性、IO の区分と対象観測を要求する。

資源の作成で登録する行の ID は、成功結果が持つ未発行の ID である。登録の失敗と非資源 IO は表を保持する。書込みでは該当 Writer の先行失敗だけを更新でき、応答の送信では該当 Exchange の段階だけを更新できる。Listener の照会は保持したポートを返し、`requestOf` は開いた Exchange の保持値を表の変更なしで返す。

明示 close と自動解放は一行の開閉を同じ関係で定める。明示 close は既解放や停止でも一件を観測する。自動解放の事象は解放を開始した応答に限り、Exchange の解放失敗は自動解放の停止にしない。従前の抽象資源を自動解放する場合は、従前の応答と表の保持を要求する。

この取り込みでは状態付きの関係を必須の三欄として定義し、信頼条件がその関係を引数に取る。現行の状態なしの遷移とモデルは従来の `CoreAssumptions` を参照する。状態付きの遷移への接続は L.06p〜r、モデルの持ち上げは L.06s〜t、完成表との合成は L.06u、核の実行区分は L.06w、主定理の切替は L.06ac の割り当てである。

### 局所検査と A-L

Lean は `<repo>/formal` で実行した。`R50_LOCK_DIR` と `R50_LOCKED_LAKE` には依頼で指定されたロックディレクトリと実行スクリプトのパスを入れる。既定ビルドには `lakefile.toml` の `-M 12288` を使った。

```sh
lake_r50() {
  /usr/bin/timeout 1180s env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

`lake_r50 build Benitoite.Release.Refinement.BuiltinResponse` は終了0で、`Build completed successfully (162 jobs).` と `[lake-locked] wait=0s run=27s rc=0` を出力した。後で加えた自動解放の分岐を含む初回の既定ビルドでは、`BuiltinResponse.lean:191:26: unexpected identifier; expected ','` で終了1となった。解放結果の存在量化の束縛子を型付きに修正した。

2回目の既定ビルドは `StandardModelCompletion.lean:37:20: unexpected token '|'; expected ')', ',' or ':'` と `[lake-locked] wait=0s run=898s rc=1` を出力した。実行区分の分類を外側の選択パターンに直し、`lake_r50 build Benitoite.Release.Refinement.StandardModelCompletion` が `Build completed successfully (825 jobs).`、`[lake-locked] wait=0s run=11s rc=0` で通った。

| 完了条件 | コマンドと出力 |
|---|---|
| 全始点での状態付き応答の存在、すべての応答の正当性 | 上記の対象ビルドで三種の応答の契約と、完成表の仮定側の契約を型検査した |
| 資源表の更新・観測と標準の分類 | `lake_r50 env lean -M 12288 <tmp>/R50L06oContracts.lean`。終了0、`"9 response and classification checks"`、`[lake-locked] wait=0s run=1s rc=0` |
| 既定ビルド | `lake_r50 build`。終了0、`Build completed successfully (2586 jobs).`、`[lake-locked] wait=0s run=832s rc=0`。集約モジュールと既定の7実行ファイルをビルドした |
| `sorry` の確認 | `rg -n 'declaration uses .sorry.\|sorryAx' <tmp>/benitoite-r50-l06o-build-final.log <tmp>/benitoite-r50-l06o-axioms.log` と、`<repo>/formal` での `rg -l --hidden --no-ignore -g '*.trace' 'declaration uses .sorry.\|sorryAx' .lake/build`。ともに終了1、該当0行 |
| A-L | `lake_r50 env lean -M 12288 <tmp>/R50L06oAxioms.lean`。終了0、`[lake-locked] wait=0s run=1s rc=0`。47件のうち公理依存なし31件、許可された公理のみ16件、`sorryAx` と許可外の公理は各0件 |
| 定義内容と構成の型付けの保持 | `git show <基準>:<ファイル>` で得た基準の定義と作業木の定義を Python の文字列比較で照合した。終了0。出力は `RuntimeSyntax.lean -> Syntax.lean: identical block`、`StateTyping.lean -> BuiltinResponse.lean: identical block`、`StateTyping.lean -> StateTyping.lean: identical block` |
| 差分の空白 | `git diff --check 81b3490add1ad116538c8fc18677eb2c9e73d659`。終了0、出力なし |

局所例の初回は、作成の負例で結果から ID を取り出す式が簡約されず、二重応答の負例で `subst` が後で参照する等式を除いた。結果から ID の等式を順に取り出し、後者は対象の等式だけを書き換えて再検査した。

Rust の追加行を調べる指定のコマンドは終了1、該当0行であった。

```sh
git diff 81b3490add1ad116538c8fc18677eb2c9e73d659 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

進捗が止まって見えた時点で実行中のプロセスの一覧を調べた。PID を指定した `ps` は `operation not permitted: ps`、親 PID を指定した `pgrep` は `Cannot get process list` で終了した。いずれも sandbox の既知の失敗である。作業末の work、sandbox 外の試験、別機での実行、全比較、独立レビューは未実施である。

### 局所例の作成時の関門

局所例は一時ファイルに置いた。リポジトリに試験の追加・変更はない。

| 局所例 | 守る境界 | 検出する退行 | 既存の試験が届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| Reader の作成、閉じた ID の再登録拒否 | 成功値と一行の新規登録の対応、発行済み ID の保持 | 解放済み ID を未発行と扱う | 従前の応答は始点と終点の表を取らない | 不要。状態付き IO の契約を使った |
| Writer の明示 close、自動解放の再呼出し | 失敗の理由、明示の事象一件、自動の事象0件、無関係な行の保持 | 失敗した close を未解放のままにする。解放を再び観測する | 従前の自動解放は明示 close 後の表を取らない | 不要。専用呼出しと自動解放の契約を使った |
| 保持した要求の取得、送信後の表、二重応答の拒否 | 保持値の同一性と応答済みの段階 | 要求をすり替える。応答済みから成功する | 従前の HTTP の応答は保持した要求と段階を追跡しない | 不要。専用呼出しと状態付き IO の契約を使った |
| 対象なしの応答の観測拒否 | 始点から関係が許す各応答への対象条件 | 状態付き応答へ移すときに対象の条件を落とす | 従前の対象の条件は状態なしの関係に付く | 不要。新しい信頼条件の `io_valid` を使った |
| 標準の16行 | 正規鍵から得る実行区分、操作所属、潜在効果 | 同じ資源の別操作の効果や、普通の関数の操作所属を取り違える | 既存の名前列の等式は三欄の値を比較しない | 不要。静的な照合が読む一覧を使った |

### A-L の出力

`R50L06oAxioms.lean` は `Lean`、`Benitoite.Release.Refinement.StandardModelCompletion`、`Benitoite.Release.Refinement.StateTyping` を import した。公開宣言は下の完全名を直接 `#print axioms` に渡し、非公開宣言は `mkPrivateNameCore` で完全名を作って同じコマンドを実行した。

```text
'Benitoite.Release.Refinement.ResourceKind' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceKind.opaqueName' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceStatus' does not depend on any axioms
'Benitoite.Release.Refinement.ExchangeResponsePhase' does not depend on any axioms
'Benitoite.Release.Refinement.WriterFailure' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceContents' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceContents.kind' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceEntry' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceState' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceState.empty' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceEntry.WellFormed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ResourceWF' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ResourceWF.empty' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ReleaseOutcome' does not depend on any axioms
'Benitoite.Release.Refinement.Builtins.StatefulResponses' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceState.set' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceState.EntryFor' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceState.Close' does not depend on any axioms
'Benitoite.Release.Refinement.ReleaseOutcome.event' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceFunction' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceFunction.event' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceIO' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceOperation' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceOperation.entries' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceOperation.lookup' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceFunction.Response' depends on axioms: [propext]
'Benitoite.Release.Refinement.ResourceIO.Response' depends on axioms: [propext]
'Benitoite.Release.Refinement.Builtins.AutomaticRelease' depends on axioms: [propext]
'Benitoite.Release.Refinement.Outcome.RangesPreserved' depends on axioms: [propext]
'Benitoite.Release.Refinement.Builtins.StatefulResponseContract' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceFunction.effect' does not depend on any axioms
'Benitoite.Release.Refinement.Builtins.StatefulCoreAssumptions' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.resourceClassifications' does not depend on any axioms
'Benitoite.Release.Refinement.StandardModel.resourceClassifications_names' does not depend on any axioms
'Benitoite.Release.Refinement.CompletedResponseContract' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.BuiltinResponse.0.Benitoite.Release.Refinement.ResourceState.OpenEntry' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.BuiltinResponse.0.Benitoite.Release.Refinement.ResourceContents.CloseError' does not depend on any axioms
'_private.Benitoite.Release.Refinement.BuiltinResponse.0.Benitoite.Release.Refinement.Outcome.Stops' does not depend on any axioms
'_private.Benitoite.Release.Refinement.BuiltinResponse.0.Benitoite.Release.Refinement.Outcome.ResultError' does not depend on any axioms
'_private.Benitoite.Release.Refinement.BuiltinResponse.0.Benitoite.Release.Refinement.Outcome.CloseValue' does not depend on any axioms
'_private.Benitoite.Release.Refinement.BuiltinResponse.0.Benitoite.Release.Refinement.ResourceState.Creation' does not depend on any axioms
'_private.Benitoite.Release.Refinement.BuiltinResponse.0.Benitoite.Release.Refinement.ResourceState.InvalidUse' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.BuiltinResponse.0.Benitoite.Release.Refinement.ResourceState.WriterResponse' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.BuiltinResponse.0.Benitoite.Release.Refinement.ReleaseOutcome.automatic' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.StandardModelCompletion.0.Benitoite.Release.Refinement.StandardModel.classifyResource' does not depend on any axioms
```

### 局所例の再現

<details>
<summary>R50L06oContracts.lean</summary>

```lean
import Benitoite.Release.Refinement.StandardModelCompletion
import Benitoite.Release.Refinement.StateTyping

namespace Benitoite.Release.Refinement
noncomputable section

private def reader (id : Nat) : Val := .const (.opaque "File.Reader" id)
private def readerEntry (id : Nat) : ResourceEntry := ⟨.opaque "File.Reader" id, .open, .reader⟩
private def readerOk (id : Nat) : Outcome :=
  .val (.con "Result.Ok" [.opaque "File.Reader" (.fixed .top), .opaque "IOError" (.fixed .top)] [reader id])

-- 未発行の ID を返して登録する例と、発行済みの同じ ID を返す反例。
example : ResourceIO.openReader.Response [.const (.string "input.txt")] ResourceState.empty
    (readerOk 3) (ResourceState.empty.set 3 (readerEntry 3)) :=
  Or.inl ⟨3, .reader, _, rfl, rfl, rfl, rfl, rfl⟩

private def closedReaderTable : ResourceState :=
  ResourceState.empty.set 3 { readerEntry 3 with status := .closed }

example : ¬ ResourceIO.openReader.Response [.const (.string "input.txt")]
    closedReaderTable (readerOk 3) closedReaderTable := by
  rintro (⟨id, contents, ts, fresh, _, _, out, _⟩ | ⟨⟨ts, value, out⟩ | ⟨reason, out⟩, _⟩)
  · have identity : id = 3 := by
      have sameValue := Outcome.val.inj out
      have sameArgs := (Val.con.inj sameValue).2.2
      have sameResource := (List.cons.inj sameArgs).1
      exact (Const.opaque.inj (Val.const.inj sameResource)).2.symm
    subst id
    simp [closedReaderTable, ResourceState.set] at fresh
  · have tags : ("Result.Ok" : String) = "Result.Error" := by
      injection out with values
      injection values
    exact (by decide : ("Result.Ok" : String) ≠ "Result.Error") tags
  · cases out

private def writer : Val := .const (.opaque "File.Writer" 8)
private def writerOpen : ResourceEntry :=
  ⟨.opaque "File.Writer" 8, .open, .writer (some ⟨31, "buffered write failed"⟩)⟩
private def writerClosed : ResourceEntry :=
  ⟨.opaque "File.Writer" 8, .closed, .writer (some ⟨31, "buffered write failed"⟩)⟩
private def beforeClose : ResourceState := (ResourceState.empty.set 8 writerOpen).set 17 (readerEntry 17)
private def afterClose : ResourceState := beforeClose.set 8 writerClosed
private def closeError : Outcome :=
  .val (.con "Result.Error" [.base .unit, .opaque "IOError" (.fixed .top)]
    [.const (.opaque "IOError" 31)])

-- 明示 close は値の Error と一件の事象を返す。同じ行の自動解放の再実行には事象がない。
example : (ResourceFunction.close .writer).Response [writer] beforeClose closeError
      (some "buffered write failed") afterClose ∧
    (ResourceFunction.close .writer).event writer (some "buffered write failed") =
      some (.release writer (some "buffered write failed")) ∧
    afterClose 17 = some (readerEntry 17) := by
  refine ⟨⟨writer, .released (some "buffered write failed"), rfl, ?_, rfl, Or.inl ⟨_, _, rfl⟩⟩, rfl, rfl⟩
  exact .opened (id := 8) (entry := writerOpen) ⟨rfl, rfl, rfl⟩ rfl rfl

example (B : Builtins) : B.AutomaticRelease "File.Writer" writer afterClose .alreadyClosed afterClose ∧
    ReleaseOutcome.alreadyClosed.event writer = none := by
  exact ⟨Or.inl ⟨.writer, .alreadyClosed, rfl,
    .closed (id := 8) (entry := writerClosed) ⟨rfl, rfl, rfl⟩ rfl, rfl⟩, rfl⟩

private def exchange : Val := .const (.opaque "Http.Exchange" 4)
private def exchangeEntry (req : Val) (phase : ExchangeResponsePhase) : ResourceEntry :=
  ⟨.opaque "Http.Exchange" 4, .open, .exchange req phase⟩
private def exchanges (req : Val) (phase : ExchangeResponsePhase) : ResourceState :=
  ResourceState.empty.set 4 (exchangeEntry req phase)
private def responseOk : Outcome :=
  .val (.con "Result.Ok" [.base .unit, .opaque "NetworkError" (.fixed .top)] [.const .unit])

-- 要求を取り出す値の同一性と、二重応答で成功値を返せないこと。
example (req : Val) :
    (ResourceFunction.request).Response [exchange] (exchanges req .responded) (.val req) none
      (exchanges req .responded) ∧
    ResourceFunction.request.event exchange none = none := by
  exact ⟨⟨rfl, rfl, Or.inl ⟨4, exchangeEntry req .responded, req, .responded,
    ⟨exchange, rfl, ⟨rfl, rfl, rfl⟩, rfl⟩, rfl, rfl⟩⟩, rfl⟩

example (req response : Val) :
    ResourceIO.respond.Response [exchange, response] (exchanges req .awaitingResponse)
      responseOk (exchanges req .responded) :=
  Or.inr ⟨4, exchangeEntry req .awaitingResponse, req, ⟨exchange, rfl, ⟨rfl, rfl, rfl⟩, rfl⟩,
    rfl, by
      funext id
      by_cases h : id = 4
      · subst id; rfl
      · simp [exchanges, ResourceState.set, h], Or.inl ⟨_, rfl⟩⟩

example (req response : Val) (after : ResourceState) :
    ¬ ResourceIO.respond.Response [exchange, response] (exchanges req .responded) responseOk after := by
  rintro (⟨⟨error, impossible⟩, _⟩ | ⟨id, entry, stored, ⟨v, arg, ⟨identity, lookup, _⟩, _⟩, contents, _, _⟩)
  · cases impossible
  · have ev : v = exchange := by simpa using arg.symm
    rw [ev] at identity
    have eid : id = 4 := by
      change Val.const (.opaque "Http.Exchange" 4) = .const (.opaque "Http.Exchange" id) at identity
      simpa using identity.symm
    subst id
    change some (exchangeEntry req .responded) = some entry at lookup
    have ee := Option.some.inj lookup
    subst entry
    cases contents


-- 対象なしの署名に観測を付けた IO 応答は、全応答の契約と矛盾する。
example {P B reply Ψ b sg ts es rs ws a e R out obs R'}
    (core : Builtins.StatefulCoreAssumptions P B reply) (sig : B.sig b = some sg)
    (args : BuiltinArgs P B Ψ b sg ts es rs ws a e) (before : ResourceWF P B R)
    (shape : sg.shape = .untargeted) (observed : obs ≠ []) :
    ¬ reply.ioResponse b ts es ws R out obs R' := by
  intro response
  obtain ⟨_, _, _, _, targets, _⟩ :=
    core.statefulResponses.io_valid Ψ b sg ts es rs ws a e R out obs R' trivial sig args before response
  apply observed
  simpa [PrimSig.shapeAt, shape, Scope.Signature.ShapeTargets] using targets

-- 静的分類を読む側にも、元の実行区分・操作所属・潜在効果が届く。
private def staticRows :=
  StandardModel.resourceClassifications.map fun (name, row) =>
    (name, row.execution, row.opEff, row.latent)

example : staticRows =
    [("File.openReader", .existing .io, some "File.Read", some "File.Read"),
     ("File.readLine", .existing .io, some "File.Read", some "File.Read"),
     ("File.closeReader", .resourceClose, none, some "State"),
     ("File.readChunk", .existing .io, some "File.Read", some "File.Read"),
     ("File.openWriter", .existing .io, some "File.Write", some "File.Write"),
     ("File.write", .existing .io, some "File.Write", some "File.Write"),
     ("File.writeLine", .existing .io, some "File.Write", some "File.Write"),
     ("File.writeChunk", .existing .io, some "File.Write", some "File.Write"),
     ("File.closeWriter", .resourceClose, none, some "State"),
     ("Http.listen", .existing .io, some "Http.Listen", some "Http.Listen"),
     ("Http.listenerPort", .existing .io, some "Http.Listen", some "Http.Listen"),
     ("Http.accept", .existing .io, some "Http.Listen", some "Http.Listen"),
     ("Http.respond", .existing .io, some "Http.Listen", some "Http.Listen"),
     ("Network.Http.requestOf", .resourceRequest, none, none),
     ("Network.Http.closeListener", .resourceClose, none, some "State"),
     ("Network.Http.closeExchange", .resourceClose, none, some "State")] := by decide

#eval "9 response and classification checks"

end
end Benitoite.Release.Refinement
```

</details>
