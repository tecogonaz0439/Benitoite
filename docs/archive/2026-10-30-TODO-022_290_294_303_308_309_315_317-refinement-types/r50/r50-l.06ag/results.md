# R50-L.06ag の結果

基準 B_WORK は `e4e2eaffd67b0c151f0f279c1be12b26c4eb685c`、ブランチは `m014/r50-l.06ag` である。担当は Claude（Opus）である。設計者の指示（2026-11-22）により、Lean は `<repo>/formal` で `remote-lake.sh claude-r50 <lake の引数>`、Rust は `<repo>` で `remote-run.sh claude-r50 '<コマンド>'` の包みを通して別機で走らせ、手元ではビルドも試験も走らせていない。

**単位は完了していない。** 束4 の 75 行はすべて採取・実現でき、受理を待つ 5 行を除く 70 行を実入口が受理した。しかし、共有の検査 `Check.lean` の二つの制約と、旧核の 12 行の署名の差のため、束の検査 `check` が通らない。`Check.lean` の変更は依頼で止める条件に当たるので、作業を止めて報告する（下の「止めた理由」）。取得関数の照合の不具合（「止めた理由」の 1）は束2 でも見つかり、取りまとめの指示（2026-11-22）に従って `Check.lean` を直さず、当たった行を記録し、ほかの行の実現と受理は同じ確かめ方の診断の台本で確かめた。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| [Bundle4.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle4.lean)（新規） | 束4 の 75 行、旧核の行 20 件、親辞書の位置の数 0、受理を待つ行 5 件と、それらの `#guard` |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | `Bundle4` の import を `Bundle1` の直後に 1 行加えた |
| 本記録 | |

`Check.lean`・`CoreLinks.lean`・旧核のファイル・Rust のファイルは変えていない。編集の範囲の追加はない。

## 完了条件

束4 の対象は R50-L.06g の割り当て表の L.06ag の行（Log の `ToLogValue` の実装 10、Option 6、Range 20、Time の取得 9、Trait の `Show`・`Order` の実装 10）で、関数 16、取得 19、メソッド 20、実装 20、親辞書 0 の計 75 行である。束のファイルの行から数えた件数は割り当て表と一致した（`#guard`）。

| 項目 | 結果 |
|---|---|
| 束4 の対象内全件の採取 | 完了。75 行すべてが採取資料にあり、表示名と種別が束のファイルと一致した |
| 実現 | `check` は手順 2 で `accessor not realized: fn:1143` により停止した（共有の検査の取得関数の照合の不具合。当たった行は Range の取得関数 10 行。「止めた理由」の 1）。`realized` と同じ確かめ方で、取得関数だけ構成子名の代わりに鍵と位置を比べる診断の台本（Diag4）では、75 行すべてが準備の被検査の材料に入った。内訳は関数 16、取得 19、メソッド 20、実装 20、親辞書 0 で、束のファイルの期待と一致した。信頼する関数は核の鍵で渡した `%List.map.refined` だけ、信頼する実装は 0 件である |
| 実入口での受理 | 受理を待つ 5 行を除いた閉包（本体 70 行と核の鍵 1 行）を `checkCanonical` が受理し、70 行（関数 11、取得 19、メソッド 20、実装 20）が受理した材料に入った（Diag4）。`check` は手順 2 で止まるので、`check` の受理の件数は出ていない |
| 受理を待つ行 | 5 行。すべて旧核の本体を持つ Range の行で、共有の検査はこれを許さない（「止めた理由」の 2） |
| 旧核の 20 行の照合 | 8 行が一致、12 行が `standard function signature disagrees with its body` で拒否された（「止めた理由」の 3） |
| 負例 | Diag4 で 2 件。束の外の依存の核の鍵（`List.map`）を渡さないと `[1, 12, 1, 1, 0] call signature is invalid` で拒否、旧核の行 `Range.minimum`（fn:1150）に核の鍵 `%Range.maximum.refined` を渡すと `standard function signature disagrees with its body: %Range.maximum.refined` で拒否された。束の実装は親辞書を持たないので、親辞書を除く負例はない。`check` が通らないため、`RunBundle<N>.lean` の形の台本は作っていない |

### 閉包

束の 75 行を種にした閉包は、本体を置く行が 75 行（束の外は 0 行）、核の鍵で渡す行が 1 行（`List.map`、fn:160 → `%List.map.refined`）である。束の外の依存の本体はない。束1 の依存だった `Option.map`・`Option.andThen`・`Option.unwrapOr` はこの束の行であり、束4 の項目の判定でも受理された。

### 項目ごとの判定

閉包の全行を置いた入力の項目ごとの判定（定義と実装の 36 項目。取得関数は項目を持たない）では、次の 5 項目だけが拒否された。

| 行 | 位置と理由 |
|---|---|
| fn:1149 `Range.checkInteger` | `[0, 6, 1] type or certificate check failed` |
| fn:1162 `Range.checkLength` | `[0, 10, 1] type or certificate check failed` |
| fn:1165 `Range.checkedLength` | `[0, 13, 1] type or certificate check failed` |
| fn:1166 `Range.lengthValues` | `[0, 14, 1] type or certificate check failed` |
| fn:1173 `Range.checkIndex` | `[0, 15, 1] type or certificate check failed` |

5 行はいずれも、戻り値の篩（検査した値の範囲、長さと上下限の関係、添字の範囲）を、本体の分岐の条件か引数の篩の事実から導く必要がある。採取資料はこれらの本体に論理の証明書を付けない（`logicCertificates` が空）。理由は依頼が受理を待つ行に置いてよいとする証明書の不足に当たるので、`Bundle4.deferred` に置いた。証明書を渡せば受理されるかは確かめていない。この一覧は項目ごとの判定を見て書いたもので、独立の期待ではない。

## 止めた理由

### 1. 取得関数の実現の照合が正規名の書き換えの前後を比べている

`check` の手順 2（`realized`）は、取得関数の行について、採取資料を読んだ定義の構成子名と、正規名の準備（`prepareCanonical`）が返した材料の構成子名の一致を求める。準備は標準の data の構成子名を正規名へ書き換えるので、旧形式化の宣言を持つ data（Range の三つの記録型）の取得関数では両者が必ず食い違う。

```text
check with deferred core rows: accessor not realized: fn:1143
fn:1143 Range.CheckedInteger.minimum: input=con:1142:0 0 prepared=Benitoite.Range.CheckedInteger 0
fn:746 Time.Instant.unixNanoseconds: input=con:745:0 0 prepared=con:745:0 0
```

Range の取得関数 10 行は、材料に同じ位置で入っている（上の出力の `prepared`）。束1 の取得関数（Json.ParseError）と束4 の Time の取得関数は、正規名の書き換えを受けない data なので一致した。直すには `Check.lean` の照合を、正規名の対応を通して比べる形に変える必要がある。

### 2. 旧核の行を受理を待つ行に置けない

`check` の手順 5 は、旧核の本体を持つ行が `deferred` にあると `a core row is deferred` で止める。受理を待つ 5 行はすべて `Bundle4.core` の行であり、束のファイルの `#guard` は、共有の対応表にある束の行をすべて `core` に置くことを求める。したがって、この束は `Check.lean` を変えずには `check` を通せない。

受理を待つ旧核の行を、本体を除いて核の鍵の宣言だけで照合する扱いにすれば、5 行のうち fn:1165・fn:1166 は照合で一致した（下の表）。この扱いを `Check.lean` に入れるかは、取りまとめの判断を要する。

### 3. 旧核の 12 行の署名が採取の署名と異なる

受理を待つ 5 行を除いた閉包から、旧核の各行の本体を一つずつ除き、採取した署名を核の鍵の宣言として渡して照合した結果である。

| 行 | 核の鍵 | 結果 |
|---|---|---|
| fn:1143〜1145 | `Benitoite.Range.CheckedInteger.{minimum,maximum,value}`（b117〜b119） | 署名の不一致 |
| fn:1149 | `Range.checkInteger`（b016） | 署名の不一致 |
| fn:1150〜1152 | `%Range.{minimum,maximum,value}.refined`（b092〜b094） | 一致 |
| fn:1155〜1158 | `Benitoite.Range.CheckedLength.{minimum,maximum,length,values}`（b120〜b123） | 署名の不一致 |
| fn:1162 | `Range.checkLength`（b020） | 署名の不一致 |
| fn:1163〜1166 | `%Range.{lengthMinimum,lengthMaximum,checkedLength,lengthValues}.refined`（b095〜b098） | 一致 |
| fn:1168・1169 | `Benitoite.Range.CheckedIndex.{values,index}`（b124・b125） | 署名の不一致 |
| fn:1170 | `Benitoite.Range.CheckedIndex.element`（b126） | 一致 |
| fn:1173 | `Range.checkIndex`（b025） | 署名の不一致 |

不一致の 12 行は、R50-L.06g が署名照合で拒否した 39 行のうち Range の行（b016・b020・b025・b117〜b125）と同じである。差は二種類ある。

- 取得関数の 9 行: 採取の戻り値は、受け取った記録の欄と等しいことを述べる篩付きの型（例: `{x: Integer | x == value.minimum}`、列の欄は長さの等式）である。旧核の `StandardOrdinaryCoreBodies.Getter.definition` は欄の型をそのまま返す。採取の署名と旧核の定義を読み比べて確かめた。
- 検査の 3 行: 旧核の `StandardSafe.Checks.Kind.row` の依存列は成功値に篩を持つので、差は篩ではない可能性が高い。採取の `Result`（`builtin: result`）は正規名の対応で `Result` の宣言に写るが、旧核は `StandardSafe.names.result`（`Benitoite.Result.Result`）と、その構成子 `Benitoite.Result.Result.Ok`・`.Error` を使う。R50-L.06g は b029 の差を同じ `Result` の名前に帰した。ただし、この 3 行の正規化した依存列を並べて差を特定してはいない（確かめていない）。

依頼と R50-L.06ad の手引きは、署名の差を処理系の採取した署名にそろえるとする。そろえるには、旧核の取得関数の定義と型付けの証明（`StandardOrdinaryCoreBodies.getter_typed_under` とそれを使う `StandardModelCoreBodies`・`StandardModelWellFormed`・`StandardModelProgram` の証明）を篩付きの戻り値に改め、`StandardSafe.names.result` を使う全ての旧核の行（af の b029 を含む）と証明を `Result` の宣言へ移す必要がある。どちらも旧核の共有のファイルを広く変え、Range の残りの行（fn:1174〜1176、b026〜b028）を持つ ak と、NonEmptyList を持つ af の作業と重なる。並行する束の作業木で別々に変えると衝突するので、この単位では手を付けていない。

## 局所検査

`L` は `<repo>/formal` での `remote-lake.sh claude-r50`、`X` は `<repo>` での `remote-run.sh claude-r50` を表す。`T` は作業木の外の一時ディレクトリで、包みが別機の一時の置き場へ送る。既定のビルドと `lake env lean` には `-M 12288` が適用される。外側の時間は包みの記録（`run=…s`）である。

| コマンド | 終了と出力 |
|---|---|
| `X 'cargo test --offline --locked -p benitoite --test desugar_export exchange::export_standard_bodies -- --include-ignored --nocapture'` | 終了 0、`381 functions (including accessors), 349 builtin declarations, 84 implementations, {"accessor": 108, "inScope": 442, "outside": 2}`、`1 passed`、`run=66s` |
| `X 'cat target/standard-bodies/export-<PID>/standard-bodies-<名前>.json'`（3 回） | 終了 0。3 ファイルの SHA-256 は R50-L.06ad の記録と一致した（下表） |
| `L build Benitoite.Exchange.StandardBodyBundles.Bundle1` | 終了 0、`Build completed successfully (1060 jobs).`、`run=1s`（別機の写しは既に作られていた） |
| `L build Benitoite.Exchange.StandardBodyBundles.Bundle4`（`deferred` が空の版） | 終了 0、`Build completed successfully (1060 jobs).`、`run=3s`。`#guard` 5 件が通った |
| `L env lean -M 12288 --run T/DiagBundle4.lean <3 ファイル>` | 終了 0、`run=107s`。`selected=75 core=[fn:160]`、束の外の本体 0 行、`items=36 rejected=5`。旧核の行ごとの照合は、拒否された 5 行の本体が閉包に残るため、その 5 行に依存しない行も `[0, 6, 1] type or certificate check failed` で拒否された（この照合の結果は使わず、下の Diag2 で取り直した） |
| `L env lean -M 12288 --run <誤ったパス>` | 終了 1。引数の書き誤りで、存在しないファイルを渡した。結果に使っていない |
| `L env lean -M 12288 --run T/Diag2Bundle4.lean <3 ファイル>`（1 回目） | 終了 1。台本の `show` が予約語で構文の誤り。名前を変えて再実行した |
| 同じ（2 回目） | 終了 0、`run=64s`。`check` は `accessor not realized: fn:1143` で止まった。受理を待つ 5 行を除いた閉包（本体 70 行、核の鍵 fn:160）を `accept` が受理した。旧核の照合は上の表 |
| `L env lean -M 12288 --run T/Diag3Bundle4.lean <3 ファイル>` | 終了 0、`run=3s`。取得関数 19 行の構成子名の比較（「止めた理由」の 1） |
| `L env lean -M 12288 --run T/Diag4Bundle4.lean <3 ファイル>` | 終了 0、`run=13s`。`realized: functions=16 accessors=19 methods=20 implementations=20 parents=0`、`accepted: functions=11 accessors=19 methods=20 implementations=20 parents=0`、信頼する関数は両方とも `[%List.map.refined]`、負例 2 件は上の「完了条件」の表のとおり |
| `L build`（既定、`deferred` に 5 行を置いた最終の版） | 終了 0、`Build completed successfully (2596 jobs).`、`run=4s`。`Bundle4` が作り直され、`#guard` 6 件が通った。ログの `declaration uses 'sorry'` と `sorryAx` は 0 行、`error` で始まる行は 0 行 |
| `L env lean -M 12288 T/AxiomsAg.lean` | 終了 0、`run=1s`。出力は「A-L」 |
| `git diff --check` | 終了 0、出力なし |

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,308,018 | `1f1b2da059e46786132de1786f88a1125a707d9a9a42595fc57815e660ebfc06` |
| `standard-bodies-builtins.json` | 135,687 | `dfd0d35d6e6a721e1ef80057509dedbaf3cc0303fe8b49c0e8e7d2c2d19b7929` |
| `standard-bodies-operators.json` | 9,273 | `b43f977ba00ef607d0345ecbce05181c31376381b3fcff1232b43c48528d0918` |

指定の Rust 本体の追加行の検査は `grep` が終了 1、該当 0 行であった。Rust のファイルは変えていない。

```sh
git diff e4e2eaffd67b0c151f0f279c1be12b26c4eb685c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

作業末の work、sandbox の外の試験、全比較、独立レビューは取りまとめの担当であり、未実施である。Rust を変えていないので clippy と統合試験は走らせていない。最大常駐量は未取得（計画上の非採取）である。

### A-L

足した 4 定義の `#print axioms` の出力である。束の行の一覧は定数であり、公理を使わない。`sorryAx` は 0 件である。

```text
'Benitoite.Exchange.StandardBodyBundles.Bundle4.rows' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle4.core' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle4.deferred' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle4.bundle' does not depend on any axioms
```

### 試験の作成時の関門

恒久の試験は加えていない。`Bundle4.lean` の `#guard` は束のファイルの行の数え方と核の鍵の存在を確かめる定数の検査で、採取資料を読まない。R50-L.06ad の `Bundle1.lean` と同じ形であり、四つの問いの答えも同じである。束1 との違いは、旧核の行に取得関数を含めるため `core` の `#guard` が取得の行を許すことと、受理を待つ行が旧核の行であることを確かめる `#guard` を一つ加えたことである。

## 計画からのずれと申し送り

- 単位の完了条件「対象内全件を実現」と受理は、`check` では確かめられていない。再開には、取りまとめが次の三つを決める必要がある。
  1. `Check.lean` の取得関数の照合を、正規名の対応を通して比べる形に直すか（「止めた理由」の 1）。直すときは他の束の検査と同時に変えない。
  2. 証明書を待つ旧核の行を、本体を除いて核の鍵の宣言で照合する扱いを `Check.lean` に入れるか（同 2）。
  3. 旧核の Range の 12 行を採取の署名にそろえる作業を、どの単位が受け持つか（同 3）。取得関数の篩付きの戻り値と `Result` の宣言の移し替えは、ak（Range の残り）と af（NonEmptyList の b029）と同じ旧核の共有のファイルに及ぶ。検査の 3 行の差が `Result` の名前だけかは確かめていないので、受け持つ単位が正規化した依存列を並べて確かめる必要がある。
- `Bundle4.deferred` の 5 行は、証明書の照会と応答を実入口に接続する単位（R50-L.07a・L.07b、R50.09）で受理を確かめ直す。R50-L.06ad の 4 行と同じく、R50-L.06ak の完了条件「全束の和で対象内の未受理0」はこの 5 行を満たせない。
- 採取資料の入力内の鍵は採取ごとの番号である。今回の採取資料の SHA-256 は R50-L.06ad の記録と一致したので、束のファイルの鍵は R50-L.06g の割り当て表のまま使える。

<details>
<summary>Diag2Bundle4.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle4

open Benitoite.Exchange.StandardBodyBundles

def describe (r : Except String Unit) : String := match r with | .ok _ => "ok" | .error e => e

def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let pending := ["fn:1149", "fn:1162", "fn:1165", "fn:1166", "fn:1173"]
  let b := { Bundle4.bundle with deferred := pending }
  -- 共有の検査をそのまま呼ぶ（受理を待つ旧核の行を持つ束）。
  IO.println s!"check with deferred core rows: {match check b m with | .ok _ => "ok" | .error e => e}"
  let ix ← IO.ofExcept m.index
  let acc ← IO.ofExcept (acceptedSelection b ix)
  IO.println s!"accepted closure: {acc.bodies.length} bodies, core {acc.core}, has pending: {acc.bodies.any pending.contains}"
  let accEntries ← IO.ofExcept (coreEntries m ix coreLinks acc.core)
  -- 受理: 受理を待つ 5 行を除いた閉包
  let r : Except String Unit := do let _ ← accept m (← selectInput m ix acc.bodies) accEntries; return ()
  IO.println s!"accept without pending: {describe r}"
  -- 旧核の行を一つずつ照合する（受理を待つ行も、本体を除いて核の鍵で渡す）。
  for (k, body) in b.core do
    let r : Except String Unit := do
      let own ← coreEntries m ix [(k, body)] [k]
      let _ ← accept m (← selectInput m ix (acc.bodies.filter (· != k))) (accEntries ++ own)
      return ()
    IO.println s!"collate {k} {body}: {describe r}"
  return 0
```

</details>

<details>
<summary>Diag3Bundle4.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle4

open Benitoite.Exchange.StandardBodyBundles Benitoite.Exchange
open Benitoite.Release.Refinement.Surface.CheckTables (lookup)

-- 取得関数の実現の照合: 入力の採取資料の構成子名と、正規名の準備の材料の構成子名を並べる。
def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let b := Bundle4.bundle
  let ix ← IO.ofExcept m.index
  let sel ← IO.ofExcept (closure ix (b.rows.map (·.key)))
  let inp ← IO.ofExcept (selectInput m ix sel.bodies)
  let (i, _, _) ← IO.ofExcept (readMaterial m inp)
  let entries ← IO.ofExcept (coreEntries m ix coreLinks sel.core)
  let mat ← IO.ofExcept (prepared m inp entries)
  for r in b.rows.filter (·.kind == .accessor) do
    let some d := i.definitions.find? fun d => ((splitName d.name).toOption.map Prod.snd) == some r.key
      | IO.println s!"{r.key}: missing"
    let source := match d.scope with
      | .accessor _ con k _ _ => s!"{con} {k}"
      | _ => "not an accessor"
    let prepared := match lookup mat.accessors r.key with
      | some (con, k) => s!"{con} {k}"
      | none => "none"
    IO.println s!"{r.key} {r.label}: input={source} prepared={prepared}"
  return 0
```

</details>

<details>
<summary>Diag4Bundle4.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle4

open Benitoite.Exchange.StandardBodyBundles Benitoite.Exchange
open Benitoite.Release.Refinement.Surface.CheckTables (Materials lookup)

/-- 共有の検査の `realized` と同じ確かめ方で行を数える。取得関数だけは、構成子名を比べず、材料に同じ鍵と同じ位置で
入ったことを確かめる（共有の検査の構成子名の比較は正規名の書き換えの前後を比べるため）。 -/
def count (rows : List Row) (defs : List (String × Definition)) (mat : Materials) : Except String Counts := do
  let mut s : Counts := ⟨0, 0, 0, 0, 0⟩
  for r in rows do
    let some d := lookup defs r.key | throw s!"bundle row missing from the selected input: {r.key}"
    match r.kind, d.scope with
    | .function, _ =>
      unless (lookup mat.defs r.key).isSome do throw s!"function body not realized: {r.key}"
      s := { s with functions := s.functions + 1 }
    | .accessor, .accessor _ _ k _ _ =>
      let some (_, k') := lookup mat.accessors r.key | throw s!"accessor not realized: {r.key}"
      unless k == k' do throw s!"accessor position differs: {r.key}"
      s := { s with accessors := s.accessors + 1 }
    | .method, .inScope surface _ =>
      let (some i, some meth) := (surface.implementation, surface.method) | throw s!"method row without owner: {r.key}"
      let some impl := lookup mat.impls i | throw s!"implementation not realized: {i}"
      unless (lookup impl.methods meth).isSome do throw s!"method body not realized: {r.key}"
      s := { s with methods := s.methods + 1 }
    | .implementation, .inScope surface _ =>
      let some impl := lookup mat.impls r.key | throw s!"implementation not realized: {r.key}"
      unless impl.supers.map Prod.fst == surface.supers.map Prod.fst do throw s!"parent dictionaries not realized: {r.key}"
      s := { s with implementations := s.implementations + 1, parents := s.parents + impl.supers.length }
    | _, _ => throw s!"bundle row kind mismatch: {r.key}"
  return s

def counts (c : Counts) : String :=
  s!"functions={c.functions} accessors={c.accessors} methods={c.methods} implementations={c.implementations} parents={c.parents}"

def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let b := Bundle4.bundle
  let ix ← IO.ofExcept m.index
  let sel ← IO.ofExcept (closure ix (b.rows.map (·.key)))
  let inp ← IO.ofExcept (selectInput m ix sel.bodies)
  let (i, _, _) ← IO.ofExcept (readMaterial m inp)
  let defs ← IO.ofExcept (i.definitions.mapM fun d => do return ((← splitName d.name).2, d))
  let entries ← IO.ofExcept (coreEntries m ix coreLinks sel.core)
  let whole ← IO.ofExcept (prepared m inp entries)
  IO.println s!"realized: {counts (← IO.ofExcept (count b.rows defs whole))}"
  IO.println s!"trusted functions={whole.trustedFuns.map Prod.fst} trusted impls={whole.trustedImpls.length}"
  let acc ← IO.ofExcept (acceptedSelection b ix)
  let accEntries ← IO.ofExcept (coreEntries m ix coreLinks acc.core)
  let bodies ← IO.ofExcept (accept m (← IO.ofExcept (selectInput m ix acc.bodies)) accEntries)
  let rows := b.rows.filter fun r => !b.deferred.contains r.key
  IO.println s!"accepted: {counts (← IO.ofExcept (count rows defs bodies))}"
  IO.println s!"accepted trusted functions={bodies.trustedFuns.map Prod.fst} trusted impls={bodies.trustedImpls.length}"
  -- 負例: 束の外の依存の核の鍵（List.map）を落とすと、Show[List[T]] の呼び出しが拒否される。
  let dropped : Except String Unit := do
    let _ ← accept m (← selectInput m ix acc.bodies) []
    return ()
  IO.println s!"without the List.map core key: {match dropped with | .ok _ => "accepted" | .error e => e}"
  -- 負例: 旧核の行 Range.minimum に Range.maximum の核の鍵を渡す。
  let swapped := swappedCore b m "fn:1150" "%Range.maximum.refined"
  IO.println s!"Range.minimum as Range.maximum: {match swapped with | .ok _ => "accepted" | .error e => e}"
  return 0
```

</details>
