# R50-L.06r の結果

ブランチは `m014/r50-l.06r`、基準 B_WORK は `c6136b6f083a6f0821f47710599d0910870b9b23` である。

## 変更ファイル

[Semantics.lean](../../../../../formal/Benitoite/Release/Refinement/Semantics.lean) の `ConfigStep` に、自動解放と継続の15規則を加えた。解放の枠を取り除く四規則は、同じ `reply.releaseResponse` の応答から事象・計算の状態・資源表を定める。解放を開始した場合は一件を観測し、既解放の場合は無事象で先へ進む。不適合の場合は無事象のまま停止理由を残す。解放の失敗で実行時エラーへ移る場合は、その失敗を理由とする。すでに実行時エラーまたは終了の状態にある場合は、既存の理由の末尾に追加する。終了コードは保持する。

継続の再開では全枠を復元し、破棄では既存の `releases` で解放と入れ子の破棄の枠を元の順に積む。どちらも未使用の継続を `used` にする。解放の枠を積む段と、継続の再開・破棄の段は無事象で、資源表を保持する。資源表を更新するのは、積まれた解放の枠に対する応答である。[案 A の実行規則](../r50-l.06/redesign.md#5-案-a-の実行の構成と定理)

本記録を加えた。編集の範囲の追加はない。

## 完了条件と検査

Lean は `<repo>/formal` から実行した。二つの環境変数に依頼で指定されたパスを入れる。ビルド時のメモリ上限 `-M 12288` は `lakefile.toml` が指定する。

```sh
lake_r50() {
  /usr/bin/time -p /usr/bin/timeout 1180s env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

| 完了条件 | 局所例で確かめた結果 |
|---|---|
| 正常復帰と脱出 | `with` が同じ資源表で解放枠を積む。Reader の解放が該当行を閉じ、他行と復帰値を保つ。脱出時は解放後も脱出を続ける |
| 失敗と終了 | Writer の失敗を復帰・脱出時は実行時エラーとし、エラー・終了時は理由の末尾に加える。Exchange の実解放の失敗は割り込まず、元の理由を保つ。未発行の Reader は無事象で停止する |
| 継続破棄と再開 | 復帰・脱出・失敗・終了時の破棄で解放枠と入れ子の破棄枠を順に積む。入れ子の破棄と既解放の枠の除去までたどる。再開は全枠を戻し、二度目はエラーになる |
| 明示 close 後の自動解放 | Writer の明示 close は失敗を値で返して閉じ、事象を一件出す。同じ終点からの自動解放は無事象で資源表を保つ。既解放の Writer に対して事象が付いたり表が変わったりする遷移の導出を否定する |
| 従前の抽象解放 | `File.Handle` の従前の応答を持ち上げ、事象と資源表を保つ。Reader について状態付きの応答がなければ、従前の応答関係が成功を許しても `ConfigStep` を導けない |

| コマンド | 終了と出力 |
|---|---|
| `lake_r50 build Benitoite.Release.Refinement.Semantics` | 終了0。 `Built Benitoite.Release.Refinement.Semantics (624ms)`、`Build completed successfully (163 jobs).`、`[lake-locked] wait=0s run=1s rc=0`、`real 0.83` |
| `lake_r50 env lean -M 12288 <tmp>/R50L06rSteps.lean` | 最終実行は終了0。 `"11 automatic release and continuation checks"`、`[lake-locked] wait=341s run=1s rc=0`、`real 342.15`。 `rg -c '^example ' <tmp>/R50L06rSteps.lean` は `11`。同じ起動で A-L の17件を出力した |
| `lake_r50 build` | 増分の再試行は終了0。 `Build completed successfully (2586 jobs).`、`[lake-locked] wait=115s run=578s rc=0`、`real 692.97`。集約モジュールと既定の7実行ファイルを検査した |
| ビルドログとトレースの `sorry` の照合 | 下記の二コマンドは終了1、該当0行 |
| `git diff --check c6136b6f083a6f0821f47710599d0910870b9b23` | 終了0、出力なし |

```sh
rg -n 'declaration uses .sorry.|sorryAx' <tmp>/benitoite-r50-l06r-{semantics,build,build-2,steps-4}.log
rg -l --hidden --no-ignore -g '*.trace' 'declaration uses .sorry.|sorryAx' .lake/build
```

既定ビルドの初回は1,180秒の上限で終了124となった。最後の完了行は `[2415/2586] Built Benitoite.Release.Refinement.Surface.CheckOperationRangeExamples (103s)` であり、停止までの Lean のエラーは0件であった。停止した起動の PID に対する `kill -0` が `no such process` を返したため、その起動が持つロックだけを除去した。

局所例と A-L の初回は、共有ロックの待機中に `real 1180.01`、終了124となった。Lean は起動していない。別の起動が持つロックの PID を調べた `kill -0` は `operation not permitted` で終了した。これは sandbox の既知の失敗である。

局所検査の2回目では `maximum recursion depth has been reached`、`Invalid ⟨...⟩ notation`、`Application type mismatch` が出た。終了1。出力は `[lake-locked] wait=532s run=1s rc=1`、`real 532.82` であった。局所例で簡約する仮定を型名の等式に絞り、状態付きの応答表・解放結果・捕捉した枠列を明示した。

局所検査の3回目は終了1で、`ConfigStep.E_ExitDropRel` の捕捉列が推論されず `Application type mismatch` が残った。出力は `[lake-locked] wait=714s run=1s rc=1`、`real 715.07` であった。同じ例で捕捉列を指定した。

基準版のファイルを `git show` で読み、Python で従前の規則と作業木を照合した。終了0。出力は `Step, Steps and all 10 prior ConfigStep constructors: identical`、`Added ConfigStep constructors: 15` であった。

| 既定ビルドのログ | バイト数 | SHA-256 |
|---|---:|---|
| 初回 | 291414 | `1bce2e3d42a97b3e64eef206e11a0cb43f0937257febe8914dcf05480e46107c` |
| 増分の再試行 | 391846 | `e73948208e8e7f0183c244e19de1e932df86df40888f8fdc3572262fe013019e` |

Rust の追加行を調べる指定のコマンドは終了1、該当0行であった。

```sh
git diff c6136b6f083a6f0821f47710599d0910870b9b23 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 試験の作成時の関門

局所例は一時ファイルで検査し、同じ入力を本記録に収めた。既定ビルドに含める試験ファイルの追加・変更は0件である。

| 局所例 | 守る境界 | 検出する退行 | 既存の例が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| Reader の `with`、正常復帰・脱出・未発行の停止 | 枠を積む時点と解放する時点、着目した行の開閉、事象、停止 | 解放前に表を更新する。脱出を復帰にする。未発行を成功とする | 従前の遷移は資源表を受け取らず、L.06o は応答契約を検査する | 不要。公開の遷移と既存の応答関係を使った |
| Writer と Exchange の実解放 | 失敗理由の順序、終了コード、実解放時の事象 | 元の理由を上書きする。順序を逆にする。Exchange の失敗で停止理由を増やす | 従前の解放例は種別ごとの資源表付き応答を通らない | 不要。同じ応答関係を四つの開始状態に渡した |
| 明示 close と自動解放の対照 | 二段の間の資源表、公開事象の一件とゼロ件 | 失敗した明示 close の後に再度解放を始める。既解放時に他行を変更する | L.06p の局所例は明示 close の終点までである | 不要。明示 close と自動解放を同じ応答表で確かめた |
| 継続の破棄・再開と入れ子の破棄 | 枠の順序、使用済みの記録、資源を更新する段 | 破棄時に内側の枠を失う。再開と破棄で同じ枠を積む。破棄した段で先に解放する | L.06q の局所例はハンドラへの移行と継続の格納までである | 不要。継続のストア操作と既存の枠を使った |
| `File.Handle` と旧応答しかない Reader の対照 | 抽象資源に対する従前の観測の保持と、4資源の遷移に必須の応答 | 抽象資源で非空の表を捨てる。Reader が状態付き応答を迂回する | L.06o の応答契約の検査だけでは `ConfigStep` の迂回を検出できない | 不要。既存の抽象応答の仮定と状態付き応答の欄を使った |

## 計画との差と申し送り

遷移は型と署名を確定済みの `reply.releaseResponse` と `ReleaseOutcome.event` を参照する。応答の妥当性は L.06o の契約が `Builtins.AutomaticRelease` に結ぶ。この契約を再利用したため、実装の変更は `Semantics.lean` の一ファイルに収まった。復帰・脱出・失敗・終了の四規則は、非公開の `ReleaseOutcome.failure` を共用する。後続で終点を調べる場合は応答の構成子で場合分けできる。

L.06u は完成表への応答の取り込み、L.06w は進行、L.06x/y は継続と資源の保存、L.06z は公開観測、L.06ab は実行関数の接続、L.06ac は主定理と規範の切替を担当する。共有する編集箇所は `Semantics.lean` の末尾の `ConfigStep` である。[単位表](../units.md#4-lean-先行と-r50-l06-の共同作業)

作業末の work、sandbox 外の試験、別機での実行、全比較、独立レビューは未実施である。Rust の clippy と統合試験は未実施である。最大常駐量は計画上の採取対象外であり、未取得である。

## A-L の出力

対象は変更した関係、追加した15構成子、非公開の補助定義の17件である。公理依存なしは5件、`propext` のみは2件、許可された三公理は10件である。許可外の公理と `sorryAx` は各0件であった。

```text
'Benitoite.Release.Refinement.ConfigStep' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_Use' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_Release' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_EscRel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_ErrRel' does not depend on any axioms
'Benitoite.Release.Refinement.ConfigStep.E_ExitRel' does not depend on any axioms
'Benitoite.Release.Refinement.ConfigStep.E_Resume' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_ResumeErr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_Drop' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_DropRel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_EscDrop' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_EscDropRel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_ErrDrop' does not depend on any axioms
'Benitoite.Release.Refinement.ConfigStep.E_ErrDropRel' depends on axioms: [propext]
'Benitoite.Release.Refinement.ConfigStep.E_ExitDrop' does not depend on any axioms
'Benitoite.Release.Refinement.ConfigStep.E_ExitDropRel' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Semantics.0.Benitoite.Release.Refinement.ReleaseOutcome.failure' does not depend on any axioms
```

## 局所例と A-L の再現

次のコードを `R50L06rSteps.lean` に保存し、上記の `lake_r50 env lean -M 12288` に渡す。期待する事象・終点・枠の順序は例の言明に明記した。

<details>
<summary>R50L06rSteps.lean</summary>

```lean
import Lean
import Benitoite.Release.Refinement.Semantics

namespace Benitoite.Release.Refinement
noncomputable section

private def replies (B : Builtins) (base : Builtins.StatefulResponses) : Builtins.StatefulResponses :=
  { base with
    resourceResponse := fun b _ _ _ args before out err after =>
      ∃ fn, ResourceOperation.lookup b = some (.call fn) ∧ fn.Response args before out err after
    releaseResponse := fun v before out after =>
      ∃ o id, v = .const (.opaque o id) ∧ B.AutomaticRelease o v before out after }

private def opaqueValue (kind : ResourceKind) (id : Nat) : Val :=
  .const (.opaque kind.opaqueName id)

private def row (kind : ResourceKind) (id : Nat) (contents : ResourceContents) : ResourceEntry :=
  ⟨.opaque kind.opaqueName id, .open, contents⟩

private def reader := opaqueValue .reader 3
private def writer := opaqueValue .writer 8
private def readerRow := row .reader 3 .reader
private def writerRow := row .writer 8 (.writer (some ⟨31, "write failed"⟩))
private def before := (ResourceState.empty.set 3 readerRow).set 8 writerRow
private def readerClosed := before.set 3 { readerRow with status := .closed }
private def writerClosed := before.set 8 { writerRow with status := .closed }

private def unit : Val := .const .unit
private def ret : Closure := .pure (.ret unit)
private def esc : Closure := .pure (.escape unit)
private def closeWriter : Closure := .pure (.app (.prim "File.closeWriter" [] [] []) [writer])
private def closeError : Val :=
  .con "Result.Error" [.base .unit, .opaque "IOError" (.fixed .top)] [.const (.opaque "IOError" 31)]

private theorem readerRelease (B : Builtins) (base : Builtins.StatefulResponses) :
    (replies B base).releaseResponse reader before (.released none) readerClosed :=
  ⟨"File.Reader", 3, rfl, Or.inl ⟨.reader, .released none, rfl,
    .opened (id := 3) (entry := readerRow) ⟨rfl, rfl, rfl⟩ rfl rfl, rfl⟩⟩

private theorem writerRelease (B : Builtins) (base : Builtins.StatefulResponses) :
    (replies B base).releaseResponse writer before (.released (some "write failed")) writerClosed :=
  ⟨"File.Writer", 8, rfl, Or.inl ⟨.writer, .released (some "write failed"), rfl,
    .opened (id := 8) (entry := writerRow) ⟨rfl, rfl, rfl⟩ rfl rfl, rfl⟩⟩

example {P B σ base k μ} :
    ConfigStep P B σ (replies B base)
      (.run (.pure (.use reader (.ret unit))) k μ, before) none
      (.run ret (.release reader :: k) μ, before) :=
  .E_Use rfl

-- 正常復帰と脱出では戻り値と脱出の区分を保つ。別の行は保持する。
example {P B σ base k μ} :
    ConfigStep P B σ (replies B base) (.run ret (.release reader :: k) μ, before)
        (some (.release reader none)) (.run ret k μ, readerClosed) ∧
    ConfigStep P B σ (replies B base) (.run esc (.release reader :: k) μ, before)
        (some (.release reader none)) (.run esc k μ, readerClosed) ∧
    readerClosed 3 = some { readerRow with status := .closed } ∧
    readerClosed 8 = some writerRow :=
  ⟨.E_Release rfl (readerRelease B base), .E_EscRel rfl (readerRelease B base), rfl, rfl⟩

-- 失敗時は解放理由を残す。既存のエラー列と終了値も保持する。
example {P B σ base k μ n} :
    ConfigStep P B σ (replies B base) (.run ret (.release writer :: k) μ, before)
        (some (.release writer (some "write failed"))) (.error ["write failed"] k μ, writerClosed) ∧
    ConfigStep P B σ (replies B base) (.run esc (.release writer :: k) μ, before)
        (some (.release writer (some "write failed"))) (.error ["write failed"] k μ, writerClosed) ∧
    ConfigStep P B σ (replies B base) (.error ["body failed"] (.release writer :: k) μ, before)
        (some (.release writer (some "write failed")))
        (.error ["body failed", "write failed"] k μ, writerClosed) ∧
    ConfigStep P B σ (replies B base) (.exit n ["first cleanup"] (.release writer :: k) μ, before)
        (some (.release writer (some "write failed")))
        (.exit n ["first cleanup", "write failed"] k μ, writerClosed) :=
  ⟨.E_Release rfl (writerRelease B base), .E_EscRel rfl (writerRelease B base),
    .E_ErrRel (writerRelease B base), .E_ExitRel (writerRelease B base)⟩

private theorem closedWriterRelease (B : Builtins) (base : Builtins.StatefulResponses) :
    (replies B base).releaseResponse writer writerClosed .alreadyClosed writerClosed :=
  ⟨"File.Writer", 8, rfl, Or.inl ⟨.writer, .alreadyClosed, rfl,
    .closed (id := 8) (entry := { writerRow with status := .closed }) ⟨rfl, rfl, rfl⟩ rfl, rfl⟩⟩

-- 明示 close の失敗は値で受け取り、同じ表で後続の自動解放は無事象になる。
example {P B σ base k μ sg} (sig : B.sig "File.closeWriter" = some sg) :
    ConfigStep P B σ (replies B base) (.run closeWriter (.release writer :: k) μ, before)
        (some (.release writer (some "write failed")))
        (.run (.pure (.ret closeError)) (.release writer :: k) μ, writerClosed) ∧
    ConfigStep P B σ (replies B base)
        (.run (.pure (.ret closeError)) (.release writer :: k) μ, writerClosed)
        none (.run (.pure (.ret closeError)) k μ, writerClosed) := by
  refine ⟨.E_ResourceClose (rs := []) rfl sig rfl ⟨.close .writer, rfl, ?_⟩, ?_⟩
  · exact ⟨writer, .released (some "write failed"), rfl,
      .opened (id := 8) (entry := writerRow) ⟨rfl, rfl, rfl⟩ rfl rfl,
      rfl, Or.inl ⟨_, _, rfl⟩⟩
  · exact .E_Release rfl (closedWriterRelease B base)

private theorem closedWriterOnly {B base out after}
    (h : (replies B base).releaseResponse writer writerClosed out after) :
    out = .alreadyClosed ∧ after = writerClosed := by
  obtain ⟨o, id, same, valid⟩ := h
  have name : "File.Writer" = o := (Const.opaque.inj (Val.const.inj same)).1
  subst o
  rcases valid with ⟨kind, result, kindName, close, outcome⟩ | ⟨other, _, _⟩
  · have sameKind : kind = .writer := by
      cases kind <;> first | rfl | simp [ResourceKind.opaqueName] at kindName
    subst kind
    cases close with
    | @opened id entry error input status _ =>
      have sameId : 8 = id := (Const.opaque.inj (Val.const.inj input.1)).2
      subst id
      have found : some { writerRow with status := .closed } = some _ := input.2.1
      rw [← Option.some.inj found] at status
      cases status
    | closed _ _ => exact ⟨outcome, rfl⟩
    | invalid missing =>
      exact (missing 8 { writerRow with status := .closed } ⟨rfl, rfl, rfl⟩).elim
  · exact (other .writer rfl).elim

-- 既解放の Writer は実際の遷移でも、事象付きの再解放や別の終点を導けない。
example {P B σ base k μ label dest}
    (step : ConfigStep P B σ (replies B base)
      (.run ret (.release writer :: k) μ, writerClosed) label dest) :
    label = none ∧ dest = (.run ret k μ, writerClosed) := by
  cases step with
  | E_Release view response =>
    obtain ⟨rfl, rfl⟩ := closedWriterOnly response
    cases view
    exact ⟨rfl, rfl⟩
  | _ => contradiction

-- 未発行の値は解放を始めずに停止する。旧応答の成否によらない。
example {P B σ base k μ} :
    ConfigStep P B σ (replies B base)
      (.run ret (.release reader :: k) μ, ResourceState.empty) none
      (.error ["unissued"] k μ, ResourceState.empty) :=
  .E_Release (reply := replies B base) (out := .invalid "unissued") rfl
    ⟨"File.Reader", 3, rfl, Or.inl ⟨.reader, .invalid "unissued", rfl,
    .invalid (fun _ _ h => by cases h.2.1), rfl⟩⟩

-- Exchange では実際に解放を始めた場合も、その失敗を停止へ加えない。
example {P B σ base req k μ} :
    let v := opaqueValue .exchange 4
    let e := row .exchange 4 (.exchange req .responded)
    let table := before.set 4 e
    ConfigStep P B σ (replies B base) (.error ["body failed"] (.release v :: k) μ, table)
      (some (.release v none)) (.error ["body failed"] k μ, table.set 4 { e with status := .closed }) := by
  intro v e table
  exact .E_ErrRel (reply := replies B base) (out := .released none)
    ⟨"Http.Exchange", 4, rfl, Or.inl ⟨.exchange, .released (some "send failed"), rfl,
    .opened (id := 4) (entry := e) ⟨rfl, rfl, rfl⟩ rfl (Or.inr ⟨"send failed", rfl⟩), rfl⟩⟩

-- File.Handle は従前の応答とラベルを持ち上げ、非空の表を保持する。
example {P B σ base k μ err} (old : B.releaseResponse (.const (.opaque "File.Handle" 5)) (some err)) :
    ConfigStep P B σ (replies B base)
      (.run ret (.release (.const (.opaque "File.Handle" 5)) :: k) μ, before)
      (some (.release (.const (.opaque "File.Handle" 5)) (some err))) (.error [err] k μ, before) :=
  .E_Release (reply := replies B base) (out := .released (some err)) rfl
    ⟨"File.Handle", 5, rfl, Or.inr ⟨by intro kind; cases kind <;> decide, rfl, _, rfl, old⟩⟩

private def captured : Cont := [.release writer, .mark, .drop 2, .release reader]
private def pending : Cont := [.release writer, .drop 2, .release reader]
private def saved : Store := (Store.empty.set 2 (.cont [.mark, .release writer])).set 1 (.cont captured)
private def consumed : Store := saved.set 1 .used
private def nestedConsumed : Store := consumed.set 2 .used

-- 破棄の一段は内側からの順序と入れ子の drop 枠を保ち、表に手を加えない。
example {P B σ base k n} :
    ConfigStep P B σ (replies B base) (.run ret (.drop 1 :: k) saved, before)
        none (.run ret (pending ++ k) consumed, before) ∧
    ConfigStep P B σ (replies B base) (.run esc (.drop 1 :: k) saved, before)
        none (.run esc (pending ++ k) consumed, before) ∧
    ConfigStep P B σ (replies B base) (.error ["body failed"] (.drop 1 :: k) saved, before)
        none (.error ["body failed"] (pending ++ k) consumed, before) ∧
    ConfigStep P B σ (replies B base) (.exit n [] (.drop 1 :: k) saved, before)
        none (.exit n [] (pending ++ k) consumed, before) ∧
    ConfigStep P B σ (replies B base) (.run ret (pending ++ k) consumed, before)
        (some (.release writer (some "write failed")))
        (.error ["write failed"] (.drop 2 :: .release reader :: k) consumed, writerClosed) ∧
    ConfigStep P B σ (replies B base)
        (.error ["write failed"] (.drop 2 :: .release reader :: k) consumed, writerClosed)
        none (.error ["write failed"] (.release writer :: .release reader :: k) nestedConsumed, writerClosed) ∧
    ConfigStep P B σ (replies B base)
        (.error ["write failed"] (.release writer :: .release reader :: k) nestedConsumed, writerClosed)
        none (.error ["write failed"] (.release reader :: k) nestedConsumed, writerClosed) :=
  ⟨.E_DropRel (k' := captured) rfl rfl, .E_EscDropRel (k' := captured) rfl rfl,
    .E_ErrDropRel (k' := captured) rfl, .E_ExitDropRel (k' := captured) rfl,
    .E_Release rfl (writerRelease B base), .E_ErrDropRel (k' := [.mark, .release writer]) rfl,
    .E_ErrRel (closedWriterRelease B base)⟩

-- 再開は全枠を戻す。一度使った継続は再び再開せず、drop は枠を除くだけである。
example {P B σ base k n} :
    let resume := Closure.pure (.resume (.loc 1) unit)
    ConfigStep P B σ (replies B base) (.run resume k saved, before)
        none (.run ret (captured ++ k) consumed, before) ∧
    ConfigStep P B σ (replies B base) (.run resume k consumed, before)
        none (.error ["ResumeTwice"] k consumed, before) ∧
    ConfigStep P B σ (replies B base) (.run ret (.drop 1 :: k) consumed, before)
        none (.run ret k consumed, before) ∧
    ConfigStep P B σ (replies B base) (.run esc (.drop 1 :: k) consumed, before)
        none (.run esc k consumed, before) ∧
    ConfigStep P B σ (replies B base) (.error [] (.drop 1 :: k) consumed, before)
        none (.error [] k consumed, before) ∧
    ConfigStep P B σ (replies B base) (.exit n [] (.drop 1 :: k) consumed, before)
        none (.exit n [] k consumed, before) :=
  ⟨.E_Resume rfl rfl, .E_ResumeErr rfl rfl, .E_Drop rfl rfl, .E_EscDrop rfl rfl,
    .E_ErrDrop rfl, .E_ExitDrop rfl⟩

-- 状態付きの応答がなければ、従前の解放関係に成功があっても一段を導けない。
example {P B σ k μ label dest} {base : Builtins.StatefulResponses} (_old : B.releaseResponse reader none) :
    ¬ ConfigStep P B σ { base with releaseResponse := fun _ _ _ _ => False }
      (.run ret (.release reader :: k) μ, before) label dest := by
  intro step
  cases step <;> contradiction

#eval "11 automatic release and continuation checks"

end
end Benitoite.Release.Refinement

#print axioms Benitoite.Release.Refinement.ConfigStep
#print axioms Benitoite.Release.Refinement.ConfigStep.E_Use
#print axioms Benitoite.Release.Refinement.ConfigStep.E_Release
#print axioms Benitoite.Release.Refinement.ConfigStep.E_EscRel
#print axioms Benitoite.Release.Refinement.ConfigStep.E_ErrRel
#print axioms Benitoite.Release.Refinement.ConfigStep.E_ExitRel
#print axioms Benitoite.Release.Refinement.ConfigStep.E_Resume
#print axioms Benitoite.Release.Refinement.ConfigStep.E_ResumeErr
#print axioms Benitoite.Release.Refinement.ConfigStep.E_Drop
#print axioms Benitoite.Release.Refinement.ConfigStep.E_DropRel
#print axioms Benitoite.Release.Refinement.ConfigStep.E_EscDrop
#print axioms Benitoite.Release.Refinement.ConfigStep.E_EscDropRel
#print axioms Benitoite.Release.Refinement.ConfigStep.E_ErrDrop
#print axioms Benitoite.Release.Refinement.ConfigStep.E_ErrDropRel
#print axioms Benitoite.Release.Refinement.ConfigStep.E_ExitDrop
#print axioms Benitoite.Release.Refinement.ConfigStep.E_ExitDropRel

open Lean Elab Command in
run_cmd do
  let name := mkPrivateNameCore `Benitoite.Release.Refinement.Semantics
    `Benitoite.Release.Refinement.ReleaseOutcome.failure
  elabCommand (← `(#print axioms $(mkIdent name)))
```

</details>
