# R50-L.06q の結果

ブランチは `m014/r50-l.06q`、基準 B_WORK は `f14dd22a345076d1f7a546fe71f164d27ea7e7cd` である。

## 変更ファイル

[Semantics.lean](../../../../../formal/Benitoite/Release/Refinement/Semantics.lean) の `ConfigStep` に `E_IO`、`E_IOErr`、`E_Exit`、`E_OpPrim` を加えた。外部 IO の三規則は、正規化した型と効果の実引数、および始点の資源表で `reply.ioResponse` を読む。その応答が定める結果と対象を事象に記録し、応答の終点の表を次の構成に渡す。組込み操作を扱うハンドラがあるときは、`E_OpPrim` で継続をストアに格納して節を実行する。この一段は無事象で、資源表を保持する。

File・HTTP の11件の正規鍵と、表を更新できる行の条件は L.06o の `ResourceOperation.lookup` と `Builtins.StatefulResponseContract.io_valid` を用いる。後者は資源 IO を `ResourceIO.Response` に結び、非資源 IO の表の保持も要求する。この再利用により、実装の変更は `Semantics.lean` の一ファイルに収まった。本記録を加えた。[L.06o の応答契約](../r50-l.06o/results.md#応答の契約)・[案 A の実行規則](../r50-l.06/redesign.md#5-案-a-の実行の構成と定理)

## 編集の範囲の追加

なし。

## 完了条件と検査

Lean は `<repo>/formal` で実行した。二つの環境変数には依頼で指定されたロックディレクトリと包みのパスを入れる。既定ビルドは `lakefile.toml` の `-M 12288` を使う。

```sh
lake_r50() {
  /usr/bin/time -p /usr/bin/timeout 1180s env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

| 完了条件 | 局所例の結果 |
|---|---|
| File・HTTP の11操作 | Reader・Writer・Listener・Exchange の成功値が指す行を登録した。読み取り2操作と書き込み3操作は対応する開いた行を使った。Listener のポート照会は登録した実ポートを返した。応答の送信は保持した要求を保って段階を更新した |
| 作成失敗と二重応答 | Reader の作成失敗では `Result.Error` を値として返し、資源表の変更を許さないことを示した。応答済みの Exchange での成功の導出を否定し、同じ表を持つ停止への遷移を示した。最初の送信で段階を更新してから停止する場合は更新後の表が終点になった |
| ハンドラの枝 | 外部応答のない応答表でも、継続をストアに格納して節に移り、無事象で資源表が等しいことを確認した。同じハンドラの下で外部 IO の事象を伴う遷移の導出を否定した |
| 非資源 IO | 終了の規則に、応答契約が定めた対象と資源表が届くことを確認した |

| コマンド | 終了と出力 |
|---|---|
| `lake_r50 build Benitoite.Release.Refinement.Semantics` | 終了0。 `Built Benitoite.Release.Refinement.Semantics (604ms)`、`Build completed successfully (163 jobs).`、`[lake-locked] wait=0s run=0s rc=0`。対象ビルドは外側の `time -p` を付ける前に実行した |
| `lake_r50 env lean -M 12288 <tmp>/R50L06qSteps.lean` | 終了0。 `"19 IO transition checks (11 resource keys)"`、`[lake-locked] wait=0s run=1s rc=0`、`real 0.73`。同じ起動で A-L を実行した。 `rg -c '^example ' <tmp>/R50L06qSteps.lean` は `19` |
| `lake_r50 build` | 初回は終了124。最後の完了行は `[2414/2586] Built Benitoite.Release.Refinement.Surface.CheckOperationRangeExamples (103s)`。 `real 1180.00`。増分の再試行は終了0。 `Build completed successfully (2586 jobs).`、`[lake-locked] wait=51s run=574s rc=0`、`real 624.45`。集約モジュールと既定の7実行ファイルをビルドした |
| ビルドログとトレースの `sorry` の照合 | 下記の二コマンドはともに終了1、該当0行 |
| `git diff --check f14dd22a345076d1f7a546fe71f164d27ea7e7cd` | 終了0、出力なし |

対象ビルドの初回は `Invalid field notation` で終了1であった。新しい四規則では応答の引数から範囲列の型を推論できない。旧規則と同じ `List.map RangeIx.fixed rs` に直した。局所例の試行では、捕捉環境から読む実引数の等式とハンドラの暗黙引数の推論で誤りが出た。閉じた実引数についての等式を証明し、ハンドラの節と継続を明示して修正した。三回目は共有ロック待ちが760秒であった。待機中のロックの持ち主を PID で調べた `kill -0` は `operation not permitted` で終了した。これは sandbox の既知の失敗である。最大常駐量はこの単位の採取対象外であり、未取得である。

既定ビルドの初回は1,180秒の上限で停止した。停止までのログで Lean のエラーは0件であった。その起動が残したロックの持ち主を PID で確かめ、`no such process` を確認して残留ロックを除去した。同じ既定ビルドを増分で再実行した。

```sh
rg -n 'declaration uses .sorry.|sorryAx' <tmp>/benitoite-r50-l06q-{build,build-final,steps-4}.log
rg -l --hidden --no-ignore -g '*.trace' 'declaration uses .sorry.|sorryAx' .lake/build
```

指定の Rust の追加行の検査は終了1、該当0行であった。

```sh
git diff f14dd22a345076d1f7a546fe71f164d27ea7e7cd -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## A-L の出力

`#print axioms` で変更した関係と追加した構成子の計5件を監査した。許可外の公理と `sorryAx` は各0件であった。

```text
'Benitoite.Release.Refinement.ConfigStep' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_IO' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_IOErr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_Exit' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.E_OpPrim' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 試験の作成時の関門

局所例は一時ファイルで検査し、再現用のソースを本記録に収めた。既定ビルドが読む試験ファイルの追加・変更は0件である。

| 局所例 | 守る境界 | 検出する退行 | 既存の例が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| File・HTTP の11操作、作成の失敗、二重応答 | `ConfigStep` から観測される値と対象、および応答前後の資源表 | 正規鍵を取り違える。結果と別の表を渡す。失敗した作成で登録する。二重応答で成功する | L.06o の局所例は応答の契約を検査する。旧の IO 遷移は表を受け取らない | 不要。公開の遷移を既存の資源応答の関係と結んだ |
| 非資源 IO の終了 | 終了の事象と表の保持 | 終了で対象の列や表を失う | 旧の終了遷移は資源表を持たない | 不要。応答契約と終了の規則を使った |
| ハンドラの正例と外部事象の否定 | 最寄りのハンドラへの移行、継続の格納、無事象と表の保持 | ハンドラでも外部応答を要求する。外部 IO の規則がハンドラを迂回する | 既存のハンドラ例は資源表付きの遷移を検査しない | 不要。既存のハンドラの節と `ConfigStep` を使った |

## 計画との差と申し送り

L.06r は `Semantics.lean` 末尾の `ConfigStep` に自動解放の規則を加える。L.06t は File・HTTP と対象・範囲の具体モデルを状態付き応答へ接続する。L.06w、L.06y、L.06ab は、この四規則を進行・保存・実行関数の健全性に使う。規範と主定理の写しは L.06ac の割り当てである。[単位表](../units.md#4-lean-先行と-r50-l06-の共同作業)

作業末の work、sandbox 外の試験、別機での実行、全比較、独立レビューは未実施である。Rust を変更した単位に割り当てられる clippy と統合試験も未実施である。

## 局所例と A-L の再現

<details>
<summary>R50L06qSteps.lean</summary>

```lean
import Benitoite.Release.Refinement.Semantics

namespace Benitoite.Release.Refinement
noncomputable section

private def resourceReplies (base : Builtins.StatefulResponses) : Builtins.StatefulResponses :=
  { base with ioResponse := fun name _ _ ws before out _ after =>
      ∃ op, ResourceOperation.lookup name = some (.io op) ∧ op.Response ws before out after }

private def call (name : PrimName) (args : List Val) : Closure :=
  .pure (.app (.prim name [] [] []) args)

private theorem call_view {name args} (closed : closeVals Capture.empty args = args) :
    (call name args).view = .app (.prim name [] [] []) args := by
  change Comp.app (.prim name [] [] []) (closeVals Capture.empty args) = _
  exact congrArg (Comp.app (.prim name [] [] [])) closed

private def run (q : Closure) : State := .run q [] Store.empty

private def valueStep (P : Program) (B : Builtins) (σ : PathEnv) (base : Builtins.StatefulResponses)
    (name : PrimName) (args : List Val) (before : ResourceState) (value : Val)
    (obs : List Scope.Domain.Target) (after : ResourceState) : Prop :=
  ConfigStep P B σ (resourceReplies base) (run (call name args), before)
    (some (.io name args (.val value) obs)) (run (.pure (.ret value)), after)

private theorem resourceValue {P B σ base name args before value obs after signature op}
    (sig : B.sig name = some signature) (kind : signature.kind = .io)
    (key : ResourceOperation.lookup name = some (.io op))
    (closed : closeVals Capture.empty args = args)
    (response : op.Response args before (.val value) after) :
    valueStep P B σ base name args before value obs after :=
  .E_IO (ts := []) (es := []) (rs := []) (call_view closed)
    sig kind (by simp [NoHandler]) ⟨op, key, response⟩

private theorem valueResponse {P B σ base name args before value obs after op}
    (key : ResourceOperation.lookup name = some (.io op))
    (step : valueStep P B σ base name args before value obs after) :
    op.Response args before (.val value) after := by
  unfold valueStep at step
  cases step with
  | E_IO _ _ _ _ response =>
      obtain ⟨actual, found, valid⟩ := response
      cases ResourceOperation.io.inj (Option.some.inj (key.symm.trans found))
      exact valid

private def issued (kind : ResourceKind) (id : Nat) : Val := .const (.opaque kind.opaqueName id)
private def entry (kind : ResourceKind) (id : Nat) (contents : ResourceContents) : ResourceEntry :=
  ⟨.opaque kind.opaqueName id, .open, contents⟩

private def reader := issued .reader 1
private def writer := issued .writer 2
private def listener := issued .listener 3
private def exchange := issued .exchange 4

private theorem responseArgs_closed {response : Val} (closed : closeVal Capture.empty response = response) :
    closeVals Capture.empty [exchange, response] = [exchange, response] := by
  change [exchange, closeVal Capture.empty response] = [exchange, response]
  rw [closed]

private def readerRow := entry .reader 1 .reader
private def writerRow := entry .writer 2 (.writer none)
private def listenerRow := entry .listener 3 (.listener 8080)
private def exchangeRow (req : Val) (phase : ExchangeResponsePhase) :=
  entry .exchange 4 (.exchange req phase)

private def readers := ResourceState.empty.set 1 readerRow
private def files := readers.set 2 writerRow
private def listening := files.set 3 listenerRow
private def awaiting (req : Val) := listening.set 4 (exchangeRow req .awaitingResponse)
private def responded (req : Val) := listening.set 4 (exchangeRow req .responded)

private theorem responseUpdated (req : Val) :
    (awaiting req).set 4 (exchangeRow req .responded) = responded req := by
  funext id
  by_cases same : id = 4
  · subst id
    rfl
  · simp [awaiting, responded, ResourceState.set, same]

private def path : Val := .const (.string "input.txt")
private def target : List Scope.Domain.Target := [.path ["example", "input.txt"]]
private def text : Val := .const (.string "text")
private def port : Val := .const (.integer ⟨8080, by decide⟩)
private def writeMode : Val := .con "WriteMode.Replace" [] []
private def ioErrorTy : Ty := .opaque "IOError" (.fixed .top)
private def networkErrorTy : Ty := .opaque "NetworkError" (.fixed .top)
private def fileOk (result : Ty) (v : Val) : Val := .con "Result.Ok" [result, ioErrorTy] [v]
private def httpOk (result : Ty) (v : Val) : Val := .con "Result.Ok" [result, networkErrorTy] [v]
private def fileCreated (kind : ResourceKind) (v : Val) :=
  fileOk (.opaque kind.opaqueName (.fixed .top)) v
private def httpCreated (kind : ResourceKind) (v : Val) :=
  httpOk (.opaque kind.opaqueName (.fixed .top)) v
private def readOk (a : Ty) : Val := fileOk (.data "Option" [a]) (.con "Option.None" [a] [])
private def writeOk := fileOk (.base .unit) (.const .unit)
private def respondOk := httpOk (.base .unit) (.const .unit)

-- 作成で返した ID の行を登録し、既存の行を保持する。
example {P B σ base sg} (sig : B.sig "File.openReader" = some sg) (kind : sg.kind = .io) :
    valueStep P B σ base "File.openReader" [path] ResourceState.empty
      (fileCreated .reader reader) target readers :=
  resourceValue sig kind rfl rfl (Or.inl ⟨1, .reader, _, rfl, rfl, rfl, rfl, rfl⟩)

example {P B σ base sg} (sig : B.sig "File.openWriter" = some sg) (kind : sg.kind = .io) :
    valueStep P B σ base "File.openWriter" [path, writeMode] readers
      (fileCreated .writer writer) target files ∧
    files 1 = some readerRow :=
  ⟨resourceValue sig kind rfl rfl (Or.inl ⟨2, .writer none, _, rfl, rfl, rfl, rfl, rfl⟩), rfl⟩

example {P B σ base sg} (sig : B.sig "Http.listen" = some sg) (kind : sg.kind = .io) :
    valueStep P B σ base "Http.listen"
      [.const (.string "127.0.0.1"), .const (.integer ⟨0, by decide⟩)] files
      (httpCreated .listener listener) [] listening :=
  resourceValue sig kind rfl rfl (Or.inl ⟨3, .listener 8080, _, rfl, rfl, ⟨8080, rfl⟩, rfl, rfl⟩)

example {P B σ base sg} (sig : B.sig "Http.accept" = some sg) (kind : sg.kind = .io) (req : Val) :
    valueStep P B σ base "Http.accept" [listener] listening
      (httpCreated .exchange exchange) [] (awaiting req) :=
  resourceValue sig kind rfl rfl (Or.inr
    ⟨⟨3, listenerRow, listener, rfl, ⟨rfl, rfl, rfl⟩, rfl⟩,
      Or.inl ⟨4, .exchange req .awaitingResponse, _, rfl, rfl, ⟨req, rfl⟩, rfl, rfl⟩⟩)

-- File の読み取りと書き込みの正規鍵を、対応する開いた行で照合する。
example {P B σ base sg} (sig : B.sig "File.readLine" = some sg) (kind : sg.kind = .io) :
    valueStep P B σ base "File.readLine" [reader] files (readOk (.base .string)) [] files :=
  resourceValue sig kind rfl rfl ⟨rfl, Or.inl ⟨1, readerRow, reader, rfl, ⟨rfl, rfl, rfl⟩, rfl⟩⟩

example {P B σ base sg} (sig : B.sig "File.readChunk" = some sg) (kind : sg.kind = .io) :
    valueStep P B σ base "File.readChunk" [reader, port] files
      (readOk .bytes) [] files :=
  resourceValue sig kind rfl rfl ⟨rfl, Or.inl ⟨1, readerRow, reader, rfl, ⟨rfl, rfl, rfl⟩, rfl⟩⟩

private theorem writeValue {P B σ base name sg} (sig : B.sig name = some sg)
    (kind : sg.kind = .io) (key : ResourceOperation.lookup name = some (.io .writeWriter))
    (content : Val) (closed : closeVal Capture.empty content = content) :
    valueStep P B σ base name [writer, content] files writeOk [] files :=
  resourceValue sig kind key (by simp [closeVals, closeVal, closed, writer, issued])
    (Or.inr ⟨2, writerRow, none, ⟨writer, rfl, ⟨rfl, rfl, rfl⟩, rfl⟩, rfl,
      Or.inl ⟨rfl, Or.inl ⟨_, rfl⟩⟩⟩)

example {P B σ base sg} (sig : B.sig "File.write" = some sg) (kind : sg.kind = .io) :
    valueStep P B σ base "File.write" [writer, text] files writeOk [] files :=
  writeValue sig kind rfl text rfl

example {P B σ base sg} (sig : B.sig "File.writeLine" = some sg) (kind : sg.kind = .io) :
    valueStep P B σ base "File.writeLine" [writer, text] files writeOk [] files :=
  writeValue sig kind rfl text rfl

example {P B σ base sg} (sig : B.sig "File.writeChunk" = some sg) (kind : sg.kind = .io) :
    valueStep P B σ base "File.writeChunk" [writer, .bytesV []] files writeOk [] files :=
  writeValue sig kind rfl (.bytesV []) rfl

example {P B σ base sg} (sig : B.sig "Http.listenerPort" = some sg) (kind : sg.kind = .io) :
    valueStep P B σ base "Http.listenerPort" [listener] listening port [] listening :=
  resourceValue sig kind rfl rfl
    ⟨rfl, Or.inr ⟨3, listenerRow, 8080, ⟨8080, by decide⟩,
      ⟨listener, rfl, ⟨rfl, rfl, rfl⟩, rfl⟩, rfl, rfl, rfl⟩⟩

example {P B σ base sg} (sig : B.sig "Http.respond" = some sg) (kind : sg.kind = .io)
    (req response : Val) (closed : closeVal Capture.empty response = response) :
    valueStep P B σ base "Http.respond" [exchange, response] (awaiting req)
      respondOk [] (responded req) ∧ (responded req) 3 = some listenerRow := by
  exact ⟨resourceValue sig kind rfl (responseArgs_closed closed)
    (Or.inr ⟨4, exchangeRow req .awaitingResponse, req,
      ⟨exchange, rfl, ⟨rfl, rfl, rfl⟩, rfl⟩, rfl, (responseUpdated req).symm,
      Or.inl ⟨_, rfl⟩⟩), rfl⟩

-- 作成に失敗して返す Result.Error は値の枝に進み、同じ表を渡す。
private def openError : Val :=
  .con "Result.Error" [.opaque "File.Reader" (.fixed .top), ioErrorTy] [.const (.opaque "IOError" 9)]

example {P B σ base sg} (sig : B.sig "File.openReader" = some sg) (kind : sg.kind = .io) :
    valueStep P B σ base "File.openReader" [path] files openError target files :=
  resourceValue sig kind rfl rfl (Or.inr ⟨Or.inl ⟨_, _, rfl⟩, rfl⟩)

example {P B σ base after} :
    valueStep P B σ base "File.openReader" [path] files openError target after → after = files := by
  intro step
  have response := valueResponse (op := .openReader) rfl step
  rcases response with ⟨id, data, ts, _, _, _, out, _⟩ | ⟨_, same⟩
  · have tag := (Val.con.inj (Outcome.val.inj out)).1
    exact ((by decide : ("Result.Error" : String) ≠ "Result.Ok") tag).elim
  · exact same

-- 応答済みの Exchange で成功する一段は導けず、停止の事象と表を得る。
example {P B σ base after} (req response : Val) :
    ¬ valueStep P B σ base "Http.respond" [exchange, response] (responded req) respondOk [] after := by
  intro step
  have reply := valueResponse (op := .respond) rfl step
  rcases reply with ⟨⟨_, impossible⟩, _⟩ |
    ⟨id, row, stored, ⟨arg, first, ⟨identity, found, _⟩, _⟩, contents, _, _⟩
  · cases impossible
  · change some exchange = some arg at first
    rw [← Option.some.inj first] at identity
    change Val.const (.opaque "Http.Exchange" 4) = .const (.opaque "Http.Exchange" id) at identity
    have sameId := (Const.opaque.inj (Val.const.inj identity)).2.symm
    subst id
    change some (exchangeRow req .responded) = some row at found
    rw [← Option.some.inj found] at contents
    cases contents

example {P B σ base sg} (sig : B.sig "Http.respond" = some sg) (kind : sg.kind = .io)
    (req response : Val) (closed : closeVal Capture.empty response = response) :
    ConfigStep P B σ (resourceReplies base)
      (run (call "Http.respond" [exchange, response]), responded req)
      (some (.io "Http.respond" [exchange, response] (.err "already responded") []))
      (.error ["already responded"] [] Store.empty, responded req) :=
  .E_IOErr (ts := []) (es := []) (rs := [])
    (call_view (name := "Http.respond") (responseArgs_closed closed))
    sig (Or.inl kind) (by simp [NoHandler]) ⟨.respond, rfl, Or.inl ⟨⟨"already responded", rfl⟩, rfl⟩⟩

-- 送信段階を更新してから停止する応答でも、終点は応答が定める表である。
example {P B σ base sg} (sig : B.sig "Http.respond" = some sg) (kind : sg.kind = .io)
    (req response : Val) (closed : closeVal Capture.empty response = response) :
    ConfigStep P B σ (resourceReplies base)
      (run (call "Http.respond" [exchange, response]), awaiting req)
      (some (.io "Http.respond" [exchange, response] (.err "send stopped") []))
      (.error ["send stopped"] [] Store.empty, responded req) :=
  .E_IOErr (ts := []) (es := []) (rs := [])
    (call_view (name := "Http.respond") (responseArgs_closed closed))
    sig (Or.inl kind) (by simp [NoHandler]) ⟨.respond, rfl,
      Or.inr ⟨4, exchangeRow req .awaitingResponse, req,
        ⟨exchange, rfl, ⟨rfl, rfl, rfl⟩, rfl⟩, rfl, (responseUpdated req).symm,
        Or.inr (Or.inr ⟨"send stopped", rfl⟩)⟩⟩

-- 非資源 IO の終了では、同じ応答を信頼条件から実行の規則へ渡す。
example {P B σ base name sg n obs before after}
    (sig : B.sig name = some sg) (kind : sg.kind = .exit)
    (key : ResourceOperation.lookup name = none)
    (contract : Builtins.StatefulResponseContract (fun _ => True) (fun _ => True) P B base)
    (args : BuiltinArgs P B StoreTy.empty name sg [] [] [] [] (.base .unit) Eff.empty)
    (wf : ResourceWF P B before) (reply : base.ioResponse name [] [] [] before (.exit n) obs after) :
    ConfigStep P B σ base (run (call name []), before) (some (.io name [] (.exit n) obs))
      (.exit n [] [] Store.empty, before) := by
  have valid := contract.io_valid StoreTy.empty name sg [] [] [] [] (.base .unit) Eff.empty
    before (.exit n) obs after trivial sig args wf reply
  have same : after = before := by simpa only [key] using valid.2.2.2.2.2.2
  subst after
  exact .E_Exit (ts := []) (es := []) (rs := []) rfl sig kind (by simp [NoHandler]) reply

private def handlerBody : Comp := .ret (.const .unit)
private def handler : Clause := .mk (.prim "File.openReader") 0 1 handlerBody
private def frame : Frame := .handleF Capture.empty [handler]

-- 応答が一切ない場合でも、ハンドラへ移ってストアだけを更新する。
example {P B σ sg} {base : Builtins.StatefulResponses}
    (sig : B.sig "File.openReader" = some sg) (kind : sg.kind = .io) :
    ConfigStep P B σ { base with ioResponse := fun _ _ _ _ _ _ _ _ => False }
      (.run (call "File.openReader" [path]) [frame] Store.empty, files) none
      (.run (.mk (Capture.empty.extendMany [path, .loc 0]) handlerBody) [.drop 0]
        (Store.empty.set 0 (.cont [frame])), files) := by
  exact .E_OpPrim (ts := []) (es := []) (rs := []) (k1 := []) (k2 := [])
    (h := [handler]) (c := handler) (κ := 0) (μ := Store.empty) (hcap := Capture.empty)
    (call_view (name := "File.openReader") (args := [path]) rfl)
    sig (Or.inl kind) ⟨rfl, rfl, by simp [NoHandler]⟩ rfl rfl

-- ハンドラが対象の操作を扱うとき、その操作の外部 IO 事象は導けない。
example {P B σ base out obs after} :
    ¬ ConfigStep P B σ base (.run (call "File.openReader" [path]) [frame] Store.empty, files)
      (some (.io "File.openReader" [path] out obs)) after := by
  intro step
  cases step with
  | E_IO _ _ _ noHandler _ | E_IOErr _ _ _ noHandler _ | E_Exit _ _ _ noHandler _ =>
      have impossible := noHandler Capture.empty [handler] (List.mem_singleton_self frame)
      cases impossible

#eval "19 IO transition checks (11 resource keys)"

end
end Benitoite.Release.Refinement

#print axioms Benitoite.Release.Refinement.ConfigStep
#print axioms Benitoite.Release.Refinement.ConfigStep.E_IO
#print axioms Benitoite.Release.Refinement.ConfigStep.E_IOErr
#print axioms Benitoite.Release.Refinement.ConfigStep.E_Exit
#print axioms Benitoite.Release.Refinement.ConfigStep.E_OpPrim
```

</details>
