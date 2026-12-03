# R50.09a の結果

基準 B_WORK と HEAD は `d1a1fc436e6f2b8931b346bf3512a948c822a747`、ブランチは `m014/r50.09a` である。変更したファイルは本記録のみである。C2 が要求する義務の生成時点の来歴を渡すには、指定された三ファイルの外にある生成側の変更が要るため、Rust の実装を保留した。 [C2 と分岐する判断](../signatures.md#c2-観測される成功した問い合わせ)

## 来歴が途切れる箇所

| 義務 | 基準で保持する情報 | C2 に必要な変更 |
|---|---|---|
| `connection-proof.bnt` の明示 `return x` | `return_expr` は `&e.value` を `flow_value` に渡す。`flow_reason` が記録する式の位置は `Span` であり、`add_refine_obligation_value` が積む `RefineObligation` には値式の `NodeId` がない。値項の `Local` は参照先の束縛を表す。 [generate.rs](../../../../../crates/benitoite/src/typeck/generate.rs#L3212) [infer.rs](../../../../../crates/benitoite/src/typeck/infer.rs#L280) | 義務を生成する箇所で `e.value.id()` を取得し、`Expression` として判定まで渡す。 |
| 呼出しの引数 | `calls.rs` の引数のループには呼出しノードと並べ替え後の仮引数位置がある。`argument_flow_value` が作る義務に残る `ReasonKind::CallArg` は 1 始まりの仮引数位置である。`SlotValue` は値候補を保存する引数の経路でだけ作る。 [calls.rs](../../../../../crates/benitoite/src/typeck/calls.rs#L2415) | 辞書、パイプ、穴を含めた Lean の実引数列の位置を生成時に確定する。`SlotValue` がある場合に限った観測では、型だけを比較する引数を追跡できない。 |
| 枝の事実と合流 | `PendingFact` は文脈・条件の型・真偽を持つ。`JoinRecord` の `list_node` はリスト用で、通常の合流には `None` を入れる。`JoinSource` は出どころの型・文脈・値候補・診断理由を持つ。 [refine_ctx.rs](../../../../../crates/benitoite/src/typeck/refine_ctx.rs#L145) [generate.rs](../../../../../crates/benitoite/src/typeck/generate.rs#L1464) | 枝の生成時に条件ノードを、合流の生成時に合流式のノードと各出どころのノードを保持する。入れ子を展開した後の義務には出どころを引き継ぐ。 |

`finish_refine_obligations` は義務を確定してから前提の絞り込みと再試行を行う。ここで保存用の文脈や `Expr` の位置表を使って来歴を復元すると、C2 が求める義務の生成箇所からの伝達を満たさない。解き手の `decide` と `decide_recorded` は同じ `decide_with_sink` を呼ぶ。採用経路を選択する側で一時記録を保持できるが、先に生成から判定まで来歴を渡す範囲を決める必要がある。 [context.rs](../../../../../crates/benitoite/src/typeck/context.rs#L3332) [decide.rs](../../../../../crates/benitoite/src/proof/decide.rs#L48)

## 鍵と問い合わせ単位の調査

- K09 と K10 は、同じ実引数の値導入と型の比較を別の子に置く。実引数列の根を `p` とすると、位置 0 の値導入は `(p/1,0)`、型の比較の根は `(p/3,0)` である。C2 の `route` で値と型を表せるが、Rust で両方の採用葉を記録する試行は未実施である。 [鍵の割り当て](../certificate-keys.md#1-割り当ての規則)
- 前置と後置があるリスト展開では、Lean の `inferSpreadFuel` は同じ展開式の `p/22` と `p/23` から別々に実引数列を検査する。両列の同じ位置に同じ経路・葉番号の照会があれば、展開式のノードと列内の位置をそのまま C2 の `Argument` にした組は一致する。たとえば型の比較の根は、列内位置 1 なら `(p/22/2/3,0)` と `(p/23/2/3,0)` である。これは規則の位置の比較である。両キーで外部の証明書を要求し、Rust の採用葉が衝突する入力の実行は未実施である。R50-L.09 の固定例では前置の鍵で外部証明書を読み、二度目の呼出しは結果型の前提で証明できた。 [CheckInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L1225) [R50-L.09 の候補の照合](../r50-l.09/results.md#候補の照合と再照会)
- record 全体の篩は、Rust の `add_whole_obligation` が簡約した連言を分割し、自明な葉を除いた各葉を別の義務として判定する。既存の `whole_record_obligation_splits_conjuncts` は欄 10 件・12 件の例の受理と負例の診断を確かめる。Lean の `E_RecordRefined` は、その構築の `(p,0)` で全体の述語を開いた一つのゴールを `recordProof` に渡す。生成時のノードを持たせても、この箇所では問い合わせの単位に差が残る。現行の二つの規則を読んで確認した。Rust の証明・操作列と対応させた件数は未集計である。 [records.rs](../../../../../crates/benitoite/src/typeck/records.rs#L524) [CheckInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L542)

## 接続例の照会と採用葉

[R50.03b の再生台本](../r50.03b/replay.sh) を基準の作業木で実行した。Rust の書き出しと 9 個の JSON の確認は通った。Lean は corpus 17 の読取りを拒否した。基準の Lean の reader は corpus 18・補助表 9 を要求する。 [Refined.lean](../../../../../formal/Benitoite/Exchange/Refined.lean#L22)

版に依存しない局所確認では、`connection-proof.bnt` と同じ宣言と明示 `return` を Lean の `Surface.Def` として用意し、[ReplayInput.lean](../r50-l.01/ReplayInput.lean) の固定証明書を使った。`CheckInfer.inferBlockExpected` の採用案内に照会が 1 件あり、`checkProgramAccepted` はその鍵で受理した。旧パス・欠落・番号違いはいずれも `[0,0,1]` で拒否した。この局所確認には手書きの型付き入力を使った。

```text
{"actions":[],"goal":{"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}},"index":0,"path":[0,0,1,0,0],"premises":[{"le":{"left":{"integer":{"value":-9223372036854775808}},"right":{"var":{"index":0}}}},{"le":{"left":{"var":{"index":0}},"right":{"integer":{"value":9223372036854775807}}}},{"lt":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}}],"sorts":["integer"]}
accepted: accepted
old-key: [0, 0, 1] type or certificate check failed
missing: [0, 0, 1] type or certificate check failed
wrong-index: [0, 0, 1] type or certificate check failed
```

| 再生台本の入力 | Rust の書き出し | Rust の採用葉 | Lean の外部照会との対応 |
|---|---|---|---|
| `connection-proof.bnt` | 受理、`probe` 1 定義 | 未実施 | 版 17 の再生は読取りで停止。型付き対照の照会 1 件 `([0,0,1,0,0],0)`。Rust 側の対応行は未採取 |
| `connection-proof-rejected.bnt` | E0474、定義 0 件 | 未実施 | 未実施 |
| `connection-dependent.bnt` | 受理 | 未実施 | 未実施 |
| `connection-return-u64.bnt` | 受理 | 未実施 | 未実施 |
| `connection-at.bnt` | 受理 | 未実施 | 未実施 |
| `connection-external` | 外部照合まで受理、corpus は `external function` に分類 | 未実施 | 未実施 |

採用葉の実測件数、両側の未対応・重複・内容不一致は未集計である。型付き対照では Lean 側の照会 1 件に Rust の観測行がない。Lean の空の操作列は固定証明書に与えた値である。観測の有無による判定の同値、前提を絞り直す場合と無効な候補の一時記録、入れ子の義務への来歴の引継ぎ、採用葉の C4 変換と順序付き前提・ゴール・値スロット順の sort・操作列の比較はいずれも未実施である。

## 局所検査

Cargo は `<repo>` で `CARGO_NET_OFFLINE=true` を指定して実行した。時間はプロセスの起動を含む。最大 RSS は計画上の非採取である。

| 項目 | コマンド | 終了・時間・出力 |
|---|---|---|
| 計上の再生 | `cargo test -p benitoite --lib proof::steps::tests::recorded_actions_replay_to_the_same_state` | 0、7.12 秒。 `1 passed; 0 failed; 0 ignored; 0 measured; 2162 filtered out` |
| スタック | `cargo test -p benitoite --lib stages_fit_the_measured_stack_` | 0、1.62 秒。 `5 passed; 0 failed; 5 ignored; 0 measured; 2153 filtered out` |
| 篩の経路 | `cargo test -p benitoite --lib typeck::tests::refine_check::` | 0、12.89 秒。 `166 passed; 0 failed; 1 ignored; 0 measured; 1996 filtered out`。 `whole_record_obligation_splits_conjuncts ... ok` |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 0、15.41 秒。 `Finished dev profile [unoptimized + debuginfo] target(s) in 15.35s` |
| 全ターゲットの Clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、7.76 秒。 `Finished dev profile [unoptimized + debuginfo] target(s) in 7.67s` |
| 整形 | `cargo fmt --all -- --check` | 0、出力なし。時間は未計測 |
| 書き出しの既存試験 | `cargo test -p benitoite --test desugar_export` | 0、16.84 秒。 `78 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out` |
| 篩の統合試験 | `cargo test -p benitoite --test refinement_domains` | 0、14.19 秒。 `79 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| 接続の再生 | `bash <改造>/r50/r50.03b/replay.sh` | 1、18.72 秒。 `export_connection_examples ... ok`、`1 passed; 0 failed; 0 ignored; 0 measured; 78 filtered out`、`connection-corpus.json version=17 inputs=6`、`unsupported corpus exchange version: 17; regenerate with version 18` |
| Lean の型付き対照 | 下記の `lake env lean` 2 回 | 共用入力のコンパイルは終了 0。対照の検査は終了 0、0.81 秒。照会 1 件、受理 1 件、拒否 3 件 |
| lib 全件と sandbox の既知の失敗 | `cargo test -p benitoite --lib` | 未実施。Rust の差分は 0 行であるため、sandbox の既知の失敗 6 件の再確認も未実施 |

処理系のテストと共有 fixture の追加・変更は 0 件であり、test-audit の作成時の関門の記入対象はない。以下の差分走査の出力は 0 行である。`git diff` は終了 0、`grep` は終了 1。`git diff --check d1a1fc436e6f2b8931b346bf3512a948c822a747` は終了 0、出力なし。

```sh
git diff d1a1fc436e6f2b8931b346bf3512a948c822a747 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### 型付き対照の再現

`<repo>/formal` で実行する。`$unit` は `formal` から見た `<改造>/r50/r50-l.01`、`$scratch` は下のコードを `CheckTypedReturn.lean` として保存した一時ディレクトリである。初回は `Def`・`Program` の曖昧さと `inferBlockExpected` の引数の不足などで終了 1。名前を `Surface` で修飾し、空の `BuilderCtx` を渡し、呼び出される組込みを持たないこの例には空の組込み表を使った。

```sh
lake env lean -M 12288 --root="$unit" -o "$scratch/ReplayInput.olean" "$unit/ReplayInput.lean"
LEAN_PATH="$scratch" lake env lean -M 12288 "$scratch/CheckTypedReturn.lean"
```

<details>
<summary>CheckTypedReturn.lean</summary>

```lean
import SurfaceCheck.Main
import ReplayInput

open Lean Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
open Benitoite.Release.Refinement.Surface.CheckTables

private def argument : Ty := .refined (.base .integer) (.lt (.integer 0) (.var 0))
private def result : Ty := .refined (.base .integer) R50L01.goal
private def definition : Surface.Def :=
  { tparams := [], neffs := 0, names := ["x"], params := [argument], ret := result,
    eff := .empty, body := .last (.returnE result (.local 0)) }
private def program : Surface.Program :=
  ({defs := [("probe", definition)]} : Materials).program
private def builtins : Builtins :=
  { sig := fun _ => none, delta := fun _ _ _ _ _ => none,
    ioResponse := fun _ _ _ _ _ _ => False, releaseResponse := fun _ _ => False,
    isResource := fun _ => false, effects := fun _ => none, sat := fun _ _ _ => False,
    refGet := "get", refSet := "set" }
private def q : Check.Input :=
  { D := program.declarations, builtinSource := .custom builtins,
    opPrim := fun _ _ => none, formation := { atoms := [], ctors := fun _ => [] },
    proofSteps := 4096, defs := ["probe"] }
private def acceptance : CheckAccept.AcceptInput :=
  { ok := "Benitoite.Result.Result.Ok", rules := fun _ => none,
    limits := ⟨⟨100, 100⟩, ⟨100, 100⟩⟩, methodKey := fun i m => i ++ "." ++ m }
private def keyPath : List Nat := [0,0,1,0,0]

private def supply (key : Option (List Nat × Nat)) (p : List Nat) (i : Nat) :
    Option CheckSubtyping.ExchangeCertificate :=
  if key == some (p, i) then some { certificate := R50L01.certificate (-2), actions := [] }
  else none

private def checkQuery : IO Unit := do
  let certs := supply (some (keyPath, 0))
  let input := {q with logicCertificates := certs}
  let gamma := Ctx.extend [] argument
  let .ok synth := CheckInfer.inferBlockExpected input {logic := certs}
    [] [] [] gamma [] (some result) .tail [0,0,1] definition.body result .empty
    | throw (IO.userError "inference failed")
  let [c] := CheckDiagnostics.guideQueries synth.guide
    | throw (IO.userError "expected one certificate query")
  let some query := c.query
    | throw (IO.userError "missing query")
  let some expected := certs keyPath 0
    | throw (IO.userError "missing certificate at fixed key")
  unless query.path == keyPath && query.premises == R50L01.premises &&
      query.goal == R50L01.goal && argument.sort? == some .integer &&
      toJson c.certificate == toJson expected.certificate &&
      toJson c.actions == toJson expected.actions &&
      (c.result q.proofSteps query.premises query.goal).isProved do
    throw (IO.userError "unexpected certificate query")
  IO.println (Json.mkObj [
    ("path", toJson query.path), ("index", toJson (0 : Nat)),
    ("sorts", toJson [argument.sort?]), ("premises", toJson query.premises),
    ("goal", toJson query.goal), ("actions", toJson c.actions)
  ]).compress
  for (label, key, ok) in [
    ("accepted", some (keyPath, 0), true), ("old-key", some ([0,0,1,0], 0), false),
    ("missing", none, false), ("wrong-index", some (keyPath, 1), false)] do
    match CheckAccept.checkProgramAccepted {q with logicCertificates := supply key}
        acceptance program with
    | .ok () =>
        unless ok do throw (IO.userError s!"{label}: unexpected acceptance")
        IO.println s!"{label}: accepted"
    | .error (.typing e) =>
        unless !ok && e.path == [0,0,1] && e.kind == .rejected &&
            e.reason == "type or certificate check failed" do
          throw (IO.userError s!"{label}: {repr e}")
        IO.println s!"{label}: {e.path} {e.reason}"
    | .error e => throw (IO.userError s!"{label}: {repr e}")

#eval checkQuery
```

</details>

## 計画との差と申し送り

| 項目 | 状態・担当 | 所要の見込み |
|---|---|---|
| C2 の来歴を保持する範囲 | 未確定。取りまとめが `generate.rs`、`calls.rs`、`records.rs` 等の生成側から判定箇所まで来歴を渡す編集範囲と内部の形を指定する。実引数列が二つある規則は、列の開始位置を生成時点で区別できる形を候補とする | 未定 |
| J50-2 の方式 | 案 A の継続条件は未確認。取りまとめが、record の問い合わせ単位の差と、実引数列の識別を含む局所試行を材料に設計者へ諮る。案 B を検討する場合の追加起動と F-CONN の追加走査の見込みは未算定 | 未定 |
| 採用経路の観測と正負の照合 | 未実施。来歴と方式の指定後、値・型の切替、狭い前提と再試行、合流と別本体、複数列を同じ版で照合する。版 17 の再生には版 17 の読者が要る | 未定 |
| 作業末の work、sandbox 外、別機、全比較、取り込み直後の short、群 C の独立レビューと受け入れ | 未実施。取りまとめの担当 | 未定 |

## 再開

再開後の B_WORK と HEAD は `47a63896e357355b6763975a3021fb921ff86a97`、ブランチは `m014/r50.09a` である。案 A の継続条件を満たさないため、取りまとめが J50-2 を設計者に諮るところで止めた。

| ファイル | 変更 |
|---|---|
| [generate.rs](../../../../../crates/benitoite/src/typeck/generate.rs) | 式とリスト要素の義務、if・match の出どころの来歴を生成時に記録する。明示 `return` には値式の `NodeId` を使う。 |
| [context.rs](../../../../../crates/benitoite/src/typeck/context.rs) | if・match の展開で、生成時に登録した各出どころの来歴を対応する義務へ写す。狭い文脈、全文脈での再試行、手数超過後の試行から実際の問い合わせを渡す。 |
| [refine_check.rs](../../../../../crates/benitoite/src/typeck/refine_check.rs) | 通常の `NoRecord` と、局所試行用の `decide_recorded` が同じ分解・経路選択・判定を通る。失敗した試行の一時記録を破棄し、採用された全葉を記録する。来歴が届かない採用葉はその旨を付けて保持する。 |
| `results.md` | 再開後の入力・検査・J50-2 の判断の材料を追記した。 |

| 完了条件 | 結果 |
|---|---|
| 観測の有無で同じ問い合わせ・判定・診断・受理 | 新規の局所試験 1 件・入力 7 件で、名前解決から実際の型検査の出口までの全診断、`refine_obligations`、`refine_results` が一致。6 入力を受理し、引数の篩がない明示 `return` を E0474 で拒否した。段のスレッドを通る `pipeline` の全診断・`program.is_some()` の比較は未実施。局所観測は型検査を呼んだスレッドのテスト構成で有効にした。 |
| 採用経路の証明・操作と、その来歴 | `connection-proof.bnt` の採用葉 1 件。`BindingId(43), Expression(NodeId(11)), Value, 0`。宣言ノードと値式のノードをソース AST と照合した。K01〜K04 と Lean の案内の鍵 `([0,0,1,0,0],0)` が一致した。 |
| 前提の絞り直し、不採用の証明、入れ子の元のノード | `finish_refine_obligations` の三試行を同じ観測点に接続した。値経路から型経路へ進むときと義務が受理されないときは一時記録を破棄する。拒否対照の採用葉は 0 件であった。全文脈への再試行・手数超過後の試行・入れ子展開をそれぞれ観測ありで強制する試験は未実施。 `refine_ctx.rs` の合流の含意・枝の事実、`calls.rs` の実引数列と `records.rs` の全体の篩の生成時の来歴は未接続である。 |
| C4 の前提順・ゴール・sort・操作列 | 明示 `return` のゴール `0 ≤ var 0` と値スロット列 `[integer]` が一致した。Lean に供給した Rust の操作 1,055 件を同順に読み、同じ証明書を再生した。順序付き前提が Rust 4 件、Lean 3 件で不一致。 |
| 入力ごとの対応と J50-2 | 下の表に、対応の形と件数を記録した。 |

### J50-2 の材料

Lean 側はソースに対応する型付きの表層を与えた局所入力である。リスト展開の連結は、要素型を具体化した型付きの `join` を使った。通常の交換を通す再生は、基準の書き手が corpus 17・補助表 8、読者が 18・9 のため未実施（読取りで停止した前回の記録を上に残した）。「外部」は、採用候補の案内に現れ、証明書なしでは既定の候補で証明できない照会を数えた。明示 `return`、リスト実引数、同じ位置の展開の前置には証明書を供給して `checkProgramAccepted` の受理を確認した。record は外部照会に供給した合成候補を同入口が拒否した。

| 入力 | Rust 採用葉 | Lean 照会（案内内 / 外部） | 対応と内容 |
|---|---:|---:|---|
| `connection-proof.bnt` | 1 | 1 / 1 | 鍵で 1 対 1、内容不一致 1。先頭の整数の下限・上限・`0 < var 0` は順も一致する。Rust は最後に `True` を持つ。 |
| `connection-proof-rejected.bnt` | 0 | 採用なし / 0 | 両側が拒否。Rust は E0474 1 件、Lean は型付きの対照を拒否。 |
| `connection-dependent.bnt` | 1 | 2 / 0 | `same` の `n = n` は同じ位置の照会で Lean が自動で証明した。Rust 側だけに外部照会の相手がない葉 1 件。 |
| `connection-return-u64.bnt` | 0 | 2 / 0 | 両側が受理。Lean の 2 件は乗算の被演算子の自明な照会である。 |
| record `R(a: x, b: y)` | 2 | 3 / 1 | 全体の篩は 2 対 1。Rust の二葉はそれぞれ `0 < ArgSlot(30, 0)` と `0 < ArgSlot(30, 1)` で、前提は各 11 件。Lean は `dataValue R` の二つの欄の射影を含む連言を、14 前提の下で `([0,0,1,0,0],0)` に要求した。残る 2 件の自己等式は Lean が自動で証明した。 |
| `[x, ..xs, x]` | 2 | 4 / 0 | Rust は前置・後置のソース要素位置 0・2 に `Type` の葉 0 を持つ。Lean は二つの実引数列内に値と型の照会を作り、すべて自動で証明した。Rust 側だけに外部照会の相手がない葉 2 件。 |
| `need(xs: [x])` | 1 | 2 / 1 | Rust は `ListElement { list: NodeId(20), index: 0 }` の `Type` 葉 0 を採った。Lean の値の照会 `([0,1,1,0,0,1,0,0],0)` は外部証明書を要し、対応する Rust の `Value` 葉がない。型の照会 `([0,1,1,0,0,1,0,2],1)` は Lean が自動で証明した。外部照会に限ると Rust だけ 1、Lean だけ 1。 |

上表の採用葉は Rust 7 件、Lean の外部照会は 3 件である。対応の形は 1 対 1 が 1 組（内容不一致 1）、1 対多が 0 組、多対 1 が 1 組（前提とゴールの単位が異なる）、対応なしが Rust 4 件・Lean 1 件であった。C2 の来歴付きの Rust 5 件と、Lean の外部照会 3 件で、入力内の識別の重複は各 0 件。Rust の record の 2 件には生成時の来歴がないため、識別の重複は未判定である。

**同じ位置を持つ二つの実引数列。** R50-L.09 の `splitSpreadDefs` と同じ長さ 1 を求める型付き対照で、両列の実引数位置 0 の値導入の鍵 `([0,1,1,0,22,1],0)` と `([0,1,1,0,23,1],0)` が実際に現れた。前者だけが外部証明書を要し、後者は第一の呼出しの結果型で証明できた。後者に続く型の照会 `([0,1,1,0,23,3],0)` も自動で証明できた。同じ展開ノードを `call` とすると、最初の二件の `(definition, Argument { call, index: 0 }, Value, 0)` は同じ組になる。Rust の型検査はこれら二つの合成呼出しの実引数列を作らないため、この型付き対照には対応する Rust の採用葉がない。二つとも外部証明書を要する入力での Rust のキー衝突は未実施である。C2 の署名として両列を表す場合は、生成規則または列の識別を加える判断が要る。

**record の証明書。** `Certificate` にゴールの連言を直接組み立てる構成子はない。`consume` は前提の先頭の連言を展開し、`cases` は前提の先頭の選言を場合分けする。局所再生では Lean の 14 前提から、射影をスロットに簡約した二つのゴールを `use 6` と `use 2` がそれぞれ証明した。これを `Certificate.cases` へ入れて C4 で再読し、元の射影付き連言に渡すと、`Certificate.check` は偽を返し、`checkProgramAccepted` は `[0,0,1]` で型付けを拒否した。現行の Rust の二つの木をつなぐ直接の構成子はない。 [CertificateData.lean](../../../../../formal/Benitoite/Release/Refinement/CertificateData.lean#L7) [CertificateKernel.lean](../../../../../formal/Benitoite/Release/Refinement/CertificateKernel.lean#L9)

`refute` の内側なら、共有の前提の下で結論の否定 `¬(a ∧ b)` を選言として分けられる。整数の二つの葉の線形結合を各枝へ移し、共通の鍵列に合わせて係数の幅を 3 から 4 に直した局所例は、C4 の JSON の再読と `checkAccounted` を通った。実際の record へ適用するには、さらに射影とスロットの対応の証明、前提の番号と鍵の再割り当て、操作列の計上が要る。この例で Rust の採用した二つの証明と操作から、射影付きの連言に対して受理される一つの証明書を組み立てるところは未実施である。同じ 14 前提、4 整数スロット、射影付きゴールを Rust の `decide_recorded` に直接渡す別試行は、既定上限 100,000 で `Unproved(UnsupportedKey)`、11,750 操作であった。 [RefutationSyntax.lean](../../../../../formal/Benitoite/Release/Refinement/RefutationSyntax.lean#L14)

| 方式 | 残る作業と所要の見込み | P1 に対する今回の証拠 |
|---|---|---|
| A　Rust の証明を直接書き出す | 試算で 3〜5 単位、各 45〜80 分の能動時間。枝・引数・合流の来歴とキーを確定し、両側の前提の差に対する再生の規則、record の射影と証明の合成、異なる採用経路の扱いを局所例で詰める。交換への接続、群のレビュー、全比較の実行時間は別である。 | 明示 `return` は Rust の証明・操作で Lean が受理した。前提の一致、record の多対一、リスト実引数の値経路に対する直接の書き出しが残る。 |
| B　Lean の照会を出力して Rust で答える | 計画の概算は Lean 2〜3・Rust/台本 2〜3 単位、各 45〜80 分。照会の採否と収束、C4 の読取り、Rust の解き手と応答の検査、最終再検査を接続する。record の `UnsupportedKey` の処置はこの幅に含めて見積もれない。F-CONN の追加の走査は、少数入力で一巡が計測できてから見積もる。 | Lean のキーと前提をそのまま問い合わせられる。現行の解き手ではこの record の照会に答えられない。証明書を供給した上で全プログラムの実入口が受理することが必要である。 |

### 再開後の検査

Cargo は `<repo>` で `CARGO_NET_OFFLINE=true` を指定した。表の時間は外側時間である。最大 RSS は計画上の非採取である。

| 項目 | コマンド | 終了・時間・出力 |
|---|---|---|
| 観測の有無と採用葉 | `cargo test -p benitoite --lib refine_observation_preserves_verdicts_and_records_selected_return -- --nocapture` | 0。 `1 passed; 0 failed; 0 ignored; 0 measured; 2163 filtered out; finished in 1.08s`、`connection-proof: diagnostics=0 accepted=true leaves=1`、`record: diagnostics=0 accepted=true leaves=2`。 |
| Lean の局所照会・再生・連言 | `R50_TMP="$scratch" LEAN_PATH="$scratch" lake env lean -M 12288 "$scratch/Resumed.lean"` | 0、1.03 秒。 `return: key=([0,0,1,0,0],0) goal/sorts/actions=equal premises=rust4/lean3 rust-check=proved lean-entry=accepted`、`record: projected leaves pass, direct cases fails against whole record goal`、`scalar-conjunction: leaves=(true, true) direct-cases=false combined=true`。 |
| Lean 形の record 照会を Rust で解く | 下記の `rustc` と `"$scratch/lean-record-query"` | ともに 0、0.96 秒と 0.23 秒。 `Unproved`、`reason: UnsupportedKey`、`used=11750, actions=11750`。成功した証明は 0 件。 |
| 操作列の再生 | `cargo test -p benitoite --lib proof::steps::tests::recorded_actions_replay_to_the_same_state` | 0、0.16 秒。1 成功・0 失敗。 |
| 測定済みのスタック | `cargo test -p benitoite --lib stages_fit_the_measured_stack_` | 0、1.51 秒。5 成功・0 失敗・5 ignored。 |
| 篩の経路 | `cargo test -p benitoite --lib typeck::tests::refine_check::` | 0、12.88 秒。166 成功・0 失敗・1 ignored。 |
| 書き出し | `cargo test -p benitoite --test desugar_export` | 0、18.17 秒。78 成功・0 失敗・1 ignored。 |
| 篩の統合試験 | `cargo test -p benitoite --test refinement_domains` | 0、14.71 秒。79 成功・0 失敗。 |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 0、44.55 秒。 `Finished dev profile [unoptimized + debuginfo] target(s) in 44.49s`。 |
| 全ターゲットの Clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、17.40 秒。 `Finished dev profile [unoptimized + debuginfo] target(s) in 17.32s`。 |
| 整形 | `cargo fmt --all -- --check` | 0、3.82 秒、出力なし。 |
| lib 全件 | `cargo test -p benitoite --lib` | 101、112.55 秒。 `running 2164 tests`、`2125 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 112.43s`。失敗はすべて sandbox の既知の失敗。 |

lib 全件の sandbox の既知の失敗は、上に記録した `runtime::io::http::tests` の 6 件と同じであった。各件に `Operation not permitted`（OS エラー 1）が出た。

新規試験の初回は `ResolveOutput` に存在しない `reference` を呼んで E0599 になったため、宣言と参照それぞれの表を引いた。次の試行では Rust の前提を Lean の 3 件と同じと仮定したアサーションが失敗した。基準の `check_function` が値の文脈の根に `Fact(Pred::True)` を置くことを確認し、Rust 側の記録の試験では、この節を含む実際の 4 件を検査した。両側の照合には差を残した。Lean の局所台本の初回は型名の曖昧さと引数・字句の誤りを修正した。符号なし 64 ビット乗算では、選択する組込みの署名と許容判定を供給し、外部証明書が不要な案内内の 2 件も数えた。

差分走査は出力 0 行であった。 `git diff` は終了 0、`grep` は終了 1。`git diff --check 47a63896e357355b6763975a3021fb921ff86a97` は終了 0、出力なし。

```sh
git diff d1a1fc436e6f2b8931b346bf3512a948c822a747 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### test-audit の作成時の関門

1. `refine_observation_preserves_verdicts_and_records_selected_return` は、実際の名前解決と型検査の境界で、すべての診断・義務・判定の同値と、明示 `return` の値式ノード・採用葉・問い合わせを確認する。
2. 記録を有効にすると判定が変わる、拒否から採用葉が出る、値式の代わりに `return` や参照先のノードを記録する、前提を削る場合に失敗する。
3. 既存の操作列再生試験は、型検査器がどの問い合わせを採用したか確認しない。既存の書き出し試験も、採用葉の来歴を読まない。
4. 計上器と型検査器の実物を使う。局所の観測入口と来歴の表はテスト構成だけで有効にした。試験のための公開の呼出し口は加えていない。

### 再開後の局所再生の再現

`$scratch` は下の三つのコードを保存した一時ディレクトリである。 `$unit` は `formal` から見た `<改造>/r50/r50-l.01`。最初の二つと最後の二つのコマンドは `<repo>`、残りは `<repo>/formal` で実行する。

```sh
CARGO_NET_OFFLINE=true cargo test -p benitoite --lib refine_observation_preserves_verdicts_and_records_selected_return -- --nocapture > "$scratch/rust-observation.log" 2>&1
python3 -B "$scratch/encode_return.py" "$scratch"
lake env lean -M 12288 --root="$unit" -o "$scratch/ReplayInput.olean" "$unit/ReplayInput.lean"
R50_TMP="$scratch" LEAN_PATH="$scratch" lake env lean -M 12288 "$scratch/Resumed.lean"
rustc --edition=2024 -L dependency=target/debug/deps --extern benitoite=target/debug/libbenitoite.rlib "$scratch/lean-record-query.rs" -o "$scratch/lean-record-query"
"$scratch/lean-record-query"
```

C4 の行は固定例の鍵と、Rust が記録した木・前提・操作を検査して変換した。変換はこの例の構成子に限る。 `rust-return-row.json` は 48,240 バイト、SHA-256 は `71a674b3fd710098557888263b5c8124b93a97b7ae3aba8a4fe329974ed27d85`。 `rust-return-query.json` は 359 バイト、SHA-256 は `14bafd0e53182240d8c18ca53b280bb3f76f8b6402aee34b3964407f3c7d6e46`。Rust と Lean の生の記録はそれぞれ 47,237 バイト・`c4619f513303b02a8dfca75c25884672027cb4d9d615c5dae811749799e5edce`、12,164 バイト・`9f644faab2336d99dd4400aa959f256c6267feb17447abcddabe697c28393049` である。

<details>
<summary>encode_return.py</summary>

```python
import json
import re
import sys
from pathlib import Path

folder = Path(sys.argv[1])
lines = (folder / "rust-observation.log").read_text().splitlines()
[site] = [line for line in lines if line.startswith("SITE BindingId(43) Expression(NodeId(11)) Value 0 Return ")]
assert "premises: [Le(Integer(-9223372036854775808), Var(Local(BindingId(574)))), Le(Var(Local(BindingId(574))), Integer(9223372036854775807)), Lt(Integer(0), Var(Local(BindingId(574)))), True]" in site
assert "goal: Le(Integer(0), Var(Local(BindingId(574))))" in site
assert "VarSorts { entries: {Local(BindingId(574)): Integer} }" in site
[actions] = [line.removeprefix("RETURN_ACTIONS [").removesuffix("]") for line in lines if line.startswith("RETURN_ACTIONS [")]
[tree] = [line.removeprefix("RETURN_CERTIFICATE ") for line in lines if line.startswith("RETURN_CERTIFICATE ")]
prefix = "CertificateTree { refutations: [CloseLinear(4), Derive(Combine { terms: [(2, 1), (3, 1)], expected: Linear { coefficients: [0, 0, 0, 0], bound: -2 } }, RefIx(0)), "
suffix = "], certificates: [Refute(RefIx(8))], equalities: [], root: Some(CertIx(0)), reservations: [28, 29, 30, 31, 32, 33, 34, 35, 36, 37] }"
assert tree.startswith(prefix) and tree.endswith(suffix)
indices = [int(index) for index in re.findall(r"Consume\(RefIx\((\d+)\)\)", tree)]
assert indices == list(range(1, 8))
proof = {"derive": {"step": {"combine": {"terms": [[2, 1], [3, 1]], "expected": {"coefficients": [0, 0, 0, 0], "bound": -2}}}, "next": {"closeLinear": {"index": 4}}}}
for index in indices:
    proof = {"consume": {"next": proof}}
certificate = {"refute": {"proof": proof}}
phase = {"Input": "input", "Normalize": "normalize", "Search": "search", "Realize": "realize", "WriteCertificate": "writeCertificate", "CheckCertificate": "checkCertificate", "Cleanup": "cleanup"}
op = {"ReadByte": "readByte", "CompareByte": "compareByte", "Node": "node", "Edge": "edge", "Element": "element", "Add": "add", "Sub": "sub", "Mul": "mul", "Divide": "divide", "Negate": "negate", "CompareWord": "compareWord"}
cleanup = {"Handle": "handle", "Body": "body", "RollbackEntry": "rollbackEntry", "StackEntry": "stackEntry"}
pattern = re.compile(r"Work \{ phase: (\w+), op: (\w+) \}|Create\((\w+)\)|Destroy \{ id: (\d+), cleanup: (\w+) \}")
out = []
offset = 0
for m in pattern.finditer(actions):
    assert m.start() == offset or actions[offset:m.start()] == ", "
    offset = m.end()
    p, o, c, i, d = m.groups()
    if p:
        out.append({"work": {"phase": phase[p], "op": op[o]}})
    elif c:
        out.append({"create": {"cleanup": cleanup[c]}})
    else:
        out.append({"destroy": {"ticket": [int(i), cleanup[d]]}})
assert len(out) == 1055 and offset == len(actions)
term = {"var": {"index": 0}}
def integer(n):
    return {"integer": {"value": n}}
def le(a,b):
    return {"le": {"left": a, "right": b}}
query = {"premises": [le(integer(-9223372036854775808), term), le(term, integer(9223372036854775807)), {"lt": {"left": integer(0), "right": term}}, "truth"],
         "goal": le(integer(0), term), "sorts": ["integer"]}
row = {"path": [0, 0, 1, 0, 0], "index": 0, "certificate": certificate, "actions": out}
(folder / "rust-return-row.json").write_text(json.dumps(row, separators=(",", ":")) + "\n")
(folder / "rust-return-query.json").write_text(json.dumps(query, separators=(",", ":")) + "\n")
print("C4: one return certificate, 1055 actions, four premises, one integer slot")
```

</details>

<details>
<summary>Resumed.lean</summary>

```lean
import SurfaceCheck.Main
import ReplayInput
open Lean Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
open Benitoite.Release.Refinement.Surface.CheckTables

private def int : Ty := .base .integer
private def pos : Ty := .refined int (.lt (.integer 0) (.var 0))
private def nonneg : Ty := .refined int (.le (.integer 0) (.var 0))
private def mkDef (names : List String) (types : List Ty) (ret : Ty) (body : Surface.Expr) : Surface.Def :=
  { tparams := [], neffs := 0, names, params := types, ret, eff := .empty,
    body := .last (.returnE ret body) }
private def builtins : Builtins :=
  { sig := fun _ => none, delta := fun _ _ _ _ _ => none,
    ioResponse := fun _ _ _ _ _ _ => False, releaseResponse := fun _ _ => False,
    isResource := fun _ => false, effects := fun _ => none, sat := fun _ _ _ => False,
    refGet := "get", refSet := "set" }
private def acceptance : CheckAccept.AcceptInput :=
  { ok := "Benitoite.Result.Result.Ok", rules := fun _ => none,
    limits := ⟨⟨100, 100⟩, ⟨100, 100⟩⟩, methodKey := fun i m => i ++ "." ++ m }
private def q (m : Materials) (limit : Nat := 4096) : Check.Input :=
  m.input {
    D := m.program.declarations, builtinSource := .custom builtins
    opPrim := fun _ _ => none, formation := { atoms := [], ctors := m.constructors },
    proofSteps := limit, defs := m.defs.map Prod.fst }
private def ask (m : Materials) (d : Surface.Def) (pos : Nat)
    (certs : CheckInfer.Certificates := {}) : IO (List CheckSubtyping.LogicCertificate) := do
  let input := {q m with logicCertificates := certs.logic}
  let gamma := d.params.foldl Ctx.extend []
  let .ok synth := CheckInfer.inferBlockExpected input certs [] [] [] gamma []
      (some d.ret) .tail [0,pos,1] d.body d.ret .empty
    | throw (IO.userError "inference failed")
  return CheckDiagnostics.guideQueries synth.guide
private def dump (label : String) (cs : List CheckSubtyping.LogicCertificate) : IO Unit := do
  IO.println s!"{label}: queries={cs.length}"
  for c in cs do
    let some query := c.query | throw (IO.userError "missing query")
    IO.println (Json.mkObj [
      ("path", toJson query.path), ("premises", toJson query.premises),
      ("goal", toJson query.goal), ("provedWithoutExternal", toJson (c.result 4096 query.premises query.goal).isProved)
    ]).compress
private def evidence : IO Unit := do
  let some folder ← IO.getEnv "R50_TMP" | throw (IO.userError "R50_TMP is required")
  let json ← readJson (folder ++ "/rust-return-row.json")
  let row ← IO.ofExcept (fromJson? json : Except String Benitoite.Exchange.LogicCertificateEntry)
  let rust ← readJson (folder ++ "/rust-return-query.json")
  let premises ← IO.ofExcept (rust.getObjValAs? (List Pred) "premises")
  let goal ← IO.ofExcept (rust.getObjValAs? Pred "goal")
  let sorts ← IO.ofExcept (rust.getObjValAs? (List Benitoite.Release.Refinement.Sort) "sorts")
  let d := mkDef ["x"] [pos] nonneg (.local 0)
  let m : Materials := {defs := [("probe",d)]}
  let source p i : Option CheckSubtyping.ExchangeCertificate :=
    if p == row.path && i == row.index then some {certificate := row.certificate, actions := row.actions} else none
  let [c] ← ask m d 0 {logic := source} | throw (IO.userError "expected one accepted return query")
  let some query := c.query | throw (IO.userError "missing return query")
  unless query.path == row.path && row.path == [0,0,1,0,0] && row.index == 0 &&
      query.premises == R50L01.premises && query.goal == R50L01.goal &&
      goal == query.goal && sorts == [.integer] && pos.sort? == some .integer &&
      premises == query.premises ++ [.truth] && row.actions.length == 1055 &&
      toJson c.actions == toJson row.actions && toJson c.certificate == toJson row.certificate do
    throw (IO.userError "return comparison differed from fixed expected fields")
  unless (checkAccounted 100000 row.actions (Pred.ofConjuncts premises) goal row.certificate).isProved &&
      (c.result 4096 query.premises query.goal).isProved &&
      (CheckAccept.checkProgramAccepted {q m with logicCertificates := source} acceptance m.program).isOk do
    throw (IO.userError "recorded Rust certificate did not replay")
  IO.println "return: key=([0,0,1,0,0],0) goal/sorts/actions=equal premises=rust4/lean3 rust-check=proved lean-entry=accepted"
  let rejected := mkDef ["x"] [int] nonneg (.local 0)
  let neg : Materials := {defs := [("probe", rejected)]}
  unless !(CheckAccept.checkProgramAccepted (q neg) acceptance neg.program).isOk do
    throw (IO.userError "plain integer unexpectedly accepted")
  IO.println "return-rejected: entry=rejected"
  let rd : RecordDecl := ⟨"R", 0, [("a",pos),("b",pos)]⟩
  let ret := Ty.refined (.data "R" []) (rd.refinement "R")
  let recordBody := Surface.Expr.record "R" [] [0,1] (.cons (.local 1) (.cons (.local 0) .nil))
  let r := mkDef ["x","y"] [pos,pos] ret recordBody
  let rm : Materials := {
    defs := [("probe",r)], cons := [("R",rd.conDecl)]
    conFields := [("R",["a","b"])], records := [("R",rd)]
  }
  let cs ← ask rm r 0
  dump "record" cs
  let [whole, _, _] := cs | throw (IO.userError "expected whole record and both reflexive checks")
  let some recordQuery := whole.query | throw (IO.userError "missing record query")
  let a := Pred.lt (.integer 0) (.var 1)
  let b := Pred.lt (.integer 0) (.var 0)
  let left : Certificate := .use 6
  let right : Certificate := .use 2
  let direct : Certificate := .cases left right
  let cJson := toJson direct
  let decoded ← IO.ofExcept (fromJson? cJson : Except String Certificate)
  unless left.check recordQuery.premises a && right.check recordQuery.premises b &&
      !decoded.check recordQuery.premises recordQuery.goal do
    throw (IO.userError "record composition unexpectedly succeeded or component was invalid")
  let recordCert p i : Option CheckSubtyping.ExchangeCertificate :=
    if p == [0,0,1,0,0] && i == 0 then some {certificate := decoded, actions := []} else none
  match CheckAccept.checkProgramAccepted
      {q rm with logicCertificates := recordCert} acceptance rm.program with
  | .error (.typing err) =>
      unless err.path == [0,0,1] && err.kind == .rejected do
        throw (IO.userError s!"record was rejected for a different reason: {repr err}")
  | other => throw (IO.userError s!"expected a record type rejection: {repr other}")
  IO.println "record: projected leaves pass, direct cases fails against whole record goal"
  let sum := Ty.list pos
  let join := mkDef ["xs", "ys"] [sum,sum] sum (.local 1)
  let spread := mkDef ["x", "xs"] [pos,sum] sum
    (.listSpread pos (.funName "join" [] []) (.cons (.local 1) .nil) (.local 0) (.cons (.local 1) .nil))
  let sm : Materials := {defs := [("join",join),("probe",spread)]}
  dump "spread" (← ask sm spread 1)
  let un := Ty.base .unit
  let need := mkDef ["xs"] [.list nonneg] un .unit
  let l := mkDef ["x"] [pos] un (.call (.funName "need" [] []) [some "xs"] [0] (.cons (.list pos (.cons (.local 0) .nil)) .nil))
  let lm : Materials := {defs := [("need",need),("probe",l)]}
  dump "list" (← ask lm l 1)
  let listValuePath := [0,1,1,0,0,1,0,0]
  let listCert p i : Option CheckSubtyping.ExchangeCertificate :=
    if p == listValuePath && i == 0 then some {certificate := row.certificate, actions := row.actions}
    else none
  unless (CheckAccept.checkProgramAccepted
      {q lm with logicCertificates := listCert} acceptance lm.program).isOk do
    throw (IO.userError "list with value certificate was rejected")
  IO.println "list: value certificate accepted by full entry"
  let ints := Ty.list int
  let lengthOne := Ty.refined ints (.eq (.measure .listLength (.var 0)) (.integer 1))
  let joinLen := mkDef ["xs","ys"] [lengthOne,ints] lengthOne (.local 1)
  let probeLen : Surface.Def :=
    { (mkDef ["xs","x"] [ints,int] ints .unit) with
      body := .last (.listSpread int (.funName "join" [] [])
        (.cons (.local 0) .nil) (.local 1) (.cons (.local 0) .nil)) }
  let smLen : Materials := {defs := [("join",joinLen),("probe",probeLen)]}
  dump "spread-same-slot" (← ask smLen probeLen 1)
  let fixedKey := [0,1,1,0,22,1]
  let first := Term.listValue [some (.var 2)]
  let firstCert : Certificate := .leaf ⟨.eq (.measure .listLength first) (.integer 1),
    .listValueLength, [first], []⟩
  let spreadCert p i : Option CheckSubtyping.ExchangeCertificate :=
    if p == fixedKey && i == 0 then some {certificate := firstCert, actions := []} else none
  unless (CheckAccept.checkProgramAccepted
      {q smLen with logicCertificates := spreadCert} acceptance smLen.program).isOk do
    throw (IO.userError "spread with prefix certificate was rejected")
  IO.println "spread-same-slot: fixed first key accepted by full entry"
  let eqN := Ty.refined int (.eq (.var 0) (.var 1))
  let same := mkDef ["n"] [int] eqN (.local 0)
  let fnType := Ty.dependentFn (.param "n" int (.done eqN Eff.empty))
  let one := Surface.Expr.literal (.integer ⟨1, by decide⟩)
  let call := Surface.Expr.call (.local 0) [some "n"] [0] (.cons one .nil)
  let dependent := { (mkDef [] [] int call) with
    body := .bind .bind fnType (.funName "same" [] []) (.last (.returnE int call)) }
  let dm : Materials := {defs := [("same",same),("dependent",dependent)]}
  dump "dependent-same" (← ask dm same 0)
  dump "dependent-caller" (← ask dm dependent 1)
  unless (CheckAccept.checkProgramAccepted (q dm) acceptance dm.program).isOk do
    throw (IO.userError "dependent example was rejected")
  IO.println "dependent: accepted by full entry"
  let ty := Ty.base .unsignedInteger64
  let u := mkDef [] [] ty (.binary .mul ty (.literal (.unsignedInteger64 18446744073709551615))
    (.literal (.unsignedInteger64 1)))
  let um : Materials := {defs := [("returnMax",u)]}
  let prim := "%UnsignedInteger64.multiply"
  let uq := {q um with
    admitsDec := fun name _ ts => name == prim && ts.isEmpty
    builtinSource := .custom {builtins with sig := fun name =>
      if name == prim then StandardModel.signature "%UnsignedInteger64.multiply" else none}
    opPrim := fun op base => match op, base with
      | .binary .mul, .base .unsignedInteger64 => some (prim, [])
      | _, _ => none }
  let .ok us := CheckInfer.inferBlockExpected uq {} [] [] [] [] [] (some ty) .tail [0,0,1] u.body ty .empty
    | throw (IO.userError "unsigned inference failed")
  let queries := CheckDiagnostics.guideQueries us.guide
  dump "return-u64" queries
  let result := CheckAccept.checkProgramAccepted uq acceptance um.program
  unless result.isOk do
    throw (IO.userError s!"unsigned example rejected: {repr result}")
  IO.println "return-u64: accepted by full entry"



#eval evidence

private def consumeTimes (count : Nat) (proof : Refutation) : Refutation :=
  Nat.rec proof (fun _ next => .consume next) count
private def closeTwo (size positive negative : Nat) : Refutation :=
  .derive (.combine [(positive,1),(negative,1)] ⟨List.replicate size 0, -1⟩)
    (.closeLinear (negative + 1))

/-- The left and right branches preserve the two leaf combinations after moving to the
    shared premises. Adding the second goal increases the coefficient vector by one. -/
private def conjunctionExample : IO Unit := do
  let a := Pred.lt (.integer 0) (.var 0)
  let b := Pred.lt (.integer 0) (.var 1)
  let phi := [a,b]
  let goal := Pred.and a b
  let pa : Certificate := .refute (consumeTimes 5 (closeTwo 3 0 2))
  let pb : Certificate := .refute (consumeTimes 5 (closeTwo 3 1 2))
  let c : Certificate := .refute (consumeTimes 4 (.cases
    (.consume (closeTwo 4 0 2)) (.consume (closeTwo 4 1 2))))
  let actions : List StepAccounting.Action := []
  let encoded := toJson c
  let decoded ← IO.ofExcept (fromJson? encoded : Except String Certificate)
  let combined := (checkAccounted 4096 actions (Pred.ofConjuncts phi) goal decoded).isProved
  IO.println s!"scalar-conjunction: leaves=({pa.check phi a}, {pb.check phi b}) direct-cases={ (Certificate.cases pa pb).check phi goal } combined={combined}"
  unless pa.check phi a && pb.check phi b && !(Certificate.cases pa pb).check phi goal && combined do
    throw (IO.userError "conjunction result mismatch")

#eval conjunctionExample
```

</details>

<details>
<summary>lean-record-query.rs</summary>

```rust
use benitoite::base::BindingId;
use benitoite::proof::decide::decide_recorded;
use benitoite::proof::query::{LogicQuery, StepLimit, VarSorts};
use benitoite::proof::steps::ActionLog;
use benitoite::types::refine::{ConName, FieldRef, Pred, Sort, Term, TermVar};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut sorts = VarSorts::new();
    let mut premises = Vec::new();
    for index in 0..4 {
        let var = TermVar::Bound(index);
        sorts.insert(var.clone(), Sort::Integer).map_err(|e| format!("{e:?}"))?;
        let value = Term::Var(var);
        premises.extend([
            Pred::Le(Term::Integer(-9223372036854775808), value.clone()),
            Pred::Le(value.clone(), Term::Integer(9223372036854775807)),
            Pred::Lt(Term::Integer(0), value.clone()),
        ]);
        if index < 2 {
            premises.push(Pred::Eq(value, Term::Var(TermVar::Bound(index + 2))));
        }
    }
    let binding = BindingId(43);
    let receiver = Term::DataValue {
        constructor: ConName::declared(binding),
        fields: vec![Some(Term::Var(TermVar::Bound(1))), Some(Term::Var(TermVar::Bound(0)))],
    };
    let goal_for = |position| Pred::Lt(
        Term::Integer(0),
        Term::Field(
            FieldRef { owner: binding, constructor: binding, position, result: Sort::Integer },
            Box::new(receiver.clone()),
        ),
    );
    let goal = Pred::And(Box::new(goal_for(0)), Box::new(Pred::And(Box::new(goal_for(1)), Box::new(Pred::True))));
    let query = LogicQuery { premises, goal, sorts };
    let (outcome, trace) = decide_recorded(&query, StepLimit::default_limit(), ActionLog::default())
        .map_err(|e| format!("{e:?}"))?;
    println!("record lean-shaped query: {:?}, used={}, actions={}", outcome.decision, outcome.usage.used, trace.actions.len());
    Ok(())
}
```

</details>

### 取りまとめへの申し送り

| 残る項目 | 状態・担当 | 所要の見込み |
|---|---|---|
| J50-2 の決定 | 上の対応表・再生と、record の `UnsupportedKey` を取りまとめが設計者に渡す。R50.09 以降は未着手。 | 判断待ち |
| C2 の残り・C1 の同値・通常交換の接続 | 未実施。選んだ方式に合わせて来歴の生成箇所と担当を指定し、C1 を通した全診断・`program.is_some()` と同じ版の実入口を照合する。 | 方式決定後に更新 |
| 作業末の work、sandbox 外の試験、別機、全比較、取り込み直後の short、群 C のレビューと受け入れ | 未実施。取りまとめの担当。 | 未定 |
