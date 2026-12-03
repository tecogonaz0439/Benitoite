# R50-L.06ah の結果

基準 B_WORK は `e4e2eaffd67b0c151f0f279c1be12b26c4eb685c`、ブランチは `m014/r50-l.06ah` である。担当は Claude（Opus）である。設計者の指示（2026-11-22）により、Lean は `<repo>/formal` で `remote-lake.sh claude-r50 <lake の引数>`、Rust の採取は `<repo>` で `remote-run.sh claude-r50 '<コマンド>'` の包みを通して別機で走らせ、手元ではビルドも試験も走らせていない。束の書き方は R50-L.06ad の「後の束への手引き」に従った。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| [Bundle5.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle5.lean)（新規） | 束5 の 54 行、旧核の行 15 件、親辞書の位置の数 0、受理を待つ行 0 件と、それらの `#guard` |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | `Bundle1` の import の直後に `Bundle5` の import を 1 行加えた |
| 本記録 | |

`Check.lean`・`CoreLinks.lean`・Rust のファイルは触っていない。

## 完了条件

束5 の対象は R50-L.06g の割り当て表の L.06ah の行（Integer64、Json.Codec の一部、Regex の一部、Test.Property の一部、Triple）で、関数 52、取得 0、メソッド 1、実装 1、親辞書の位置 0 の計 54 行である。

| 項目 | 結果 |
|---|---|
| 束5 の対象内全件の実現 | 完了。54 行すべてを、Rust が型検査・脱糖して採取した本体のまま閉包の入力に置き、正規名の準備（`prepareCanonical`）が成功した材料に被検査の本体として入ったことを確かめた。内訳は関数 52、メソッド 1、実装 1 で、束のファイルの行から数えた期待と一致した。信頼する実装と対象外は 0 件、信頼する関数は核の鍵で渡した依存 3 件だけである |
| 実入口での受理 | 54 行すべてを受理した（関数 52、メソッド 1、実装 1）。受理を待つ行は 0 件である。項目ごとの判定は 64 項目（閉包の定義と実装。取得関数は項目を持たない）で拒否 0 件だった |
| 旧核の 15 行の照合 | 完了。Integer64 の 15 行（旧核の b034〜b048）の本体を除き、採取した署名を核の鍵の宣言として渡した入力を `checkCanonical` が受理した。核の鍵を取り違えた負例は `standard function signature disagrees with its body: Integer64.parse` で拒否された |
| 旧核の署名の差（39 行）のうち束5 に入るもの | 0 件。b034〜b048 は 39 行に含まれない |

### 束5 の検査の結果

採取資料の 552 行から束の 54 行を種にして閉包を求めると、本体を置く行が 86 行（束の外が 32 行）、核の鍵で渡す行が 3 行になった。`List.getFront` を参照する行（`List.at`、`Range.getFrom`）は閉包に入らなかった。

| 区分 | 行 |
|---|---|
| 本体を置いた束の外の依存 | `Option.unwrapOr`（fn:211、ag）、`Result.map`・`Result.mapError`（fn:218・219、ai）、Json.Codec の 6 行（fn:905〜907・909〜911、aj）、Test.Property の 17 行（fn:939・941・946・947・951〜955・957〜965、aj）と `Property.Counterexample.libraryVersion`（fn:966、ad）、`uniqueSteps` など 2 行（fn:1003・1004、ae）、`Show[String].show`（fn:688）と `Show[String] supers`（impl:6575、af） |
| 核の鍵で渡した束の外の依存 | `List.fold`（fn:164）、`Pair.first`（fn:227）、`Pair.second`（fn:228） |

束の外の依存の本体 32 行は、束5 と同じ入力で検査され、すべて受理された。括弧の中は割り当て表で依存を受け持つ束である。

### 受理を待つ行

なし（`Bundle5.deferred` は空）。検査は、項目ごとの判定で拒否される束の行がちょうど `deferred` であることを確かめるので、拒否が一件でも出れば失敗する。

## 局所検査

`L` は `<repo>/formal` での `remote-lake.sh claude-r50`、`X` は `<repo>` での `remote-run.sh claude-r50` を表す。`T` は作業木の外の一時ディレクトリで、包みが別機の一時の置き場へ送る。既定のビルドと `lake env lean` には `-M 12288` が適用される。外側の時間は包みの記録（`sync=…s run=…s`）である。

| コマンド | 終了と出力 |
|---|---|
| `X 'cargo test --offline --locked -p benitoite --test desugar_export exchange::export_standard_bodies -- --include-ignored --nocapture'` | 終了 0、`381 functions (including accessors), 349 builtin declarations, 84 implementations, {"accessor": 108, "inScope": 442, "outside": 2}`、`1 passed`、`run=66s` |
| `X 'cat <出力先>/standard-bodies-<名前>.json'`（3 ファイル） | 終了 0。SHA-256 は下表で、R50-L.06ad の記録と一致した |
| `L build Benitoite.Exchange.StandardBodyBundles.Bundle5` | 終了 0、`Build completed successfully (1060 jobs).`、`run=4s`。`Bundle5.lean` の `#guard` 5 件が通った |
| `L env lean -M 12288 --run T/DiagBundle5.lean <3 ファイル>` | 終了 0、`run=31s`。`items=64 rejected=0` |
| `L env lean -M 12288 --run T/RunBundle5.lean <3 ファイル>` | 終了 0、`run=138s`。出力は下の「正負の対照」 |
| `L build`（既定） | 終了 0、`Build completed successfully (2596 jobs).`、`run=4s`（別機の写しが束の外の対象を作り済みで、`Bundle5` の分だけジョブが 1 増えた）。ログの `declaration uses 'sorry'` と `sorryAx` は 0 行 |
| `L env lean -M 12288 T/AxiomsAh.lean` | 終了 0、`run=1s`。出力は「A-L」 |
| `git diff --check e4e2eaffd67b0c151f0f279c1be12b26c4eb685c` | 終了 0、出力なし |

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,308,018 | `1f1b2da059e46786132de1786f88a1125a707d9a9a42595fc57815e660ebfc06` |
| `standard-bodies-builtins.json` | 135,687 | `dfd0d35d6e6a721e1ef80057509dedbaf3cc0303fe8b49c0e8e7d2c2d19b7929` |
| `standard-bodies-operators.json` | 9,273 | `b43f977ba00ef607d0345ecbce05181c31376381b3fcff1232b43c48528d0918` |

Rust のファイルを変えていないので、clippy と統合試験は走らせていない（未実施）。指定の Rust 本体の追加行の検査は、差分が無いので該当 0 行である。

```sh
git diff e4e2eaffd67b0c151f0f279c1be12b26c4eb685c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

作業末の work、sandbox の外の試験、全比較、独立レビューは取りまとめの担当であり、未実施である。最大常駐量は未取得（計画上の非採取）である。

### 正負の対照

最終の `RunBundle5.lean` の出力である（改行を詰めた）。`check` の所要は約 96 秒（`ns=` の値）で、負例 3 件を含む台本全体の外側の時間は 138 秒である。

```text
bundle 5: rows=54 selected=86 core=15 ns=96017077293
realized: functions=52 accessors=0 methods=1 implementations=1 parents=0
accepted: functions=52 accessors=0 methods=1 implementations=1 parents=0
rejected items: []
dependencies (bodies): [fn:211, fn:218, fn:219, fn:905, fn:906, fn:907, fn:909, fn:910, fn:911, fn:939, fn:941, fn:946, fn:947, fn:951, fn:952, fn:953, fn:954, fn:955, fn:957, fn:958, fn:959, fn:960, fn:961, fn:962, fn:963, fn:964, fn:965, fn:966, fn:1003, fn:1004, fn:688, impl:6575]
dependencies (core keys): [fn:164, fn:227, fn:228]
agrees with the bundle file: true
without Show[ConversionError].show: rejected: ….EntryError.typing { path := [1, 1], reason := "implementation declaration or body is invalid", kind := ….rejected }
without Codec.error: rejected: ….EntryError.typing { path := [0, 38, 1, 0, 0, 1, 1, 0, 0, 0, 0], reason := "call signature is invalid", kind := ….rejected }
Integer64.toString as Integer64.parse: rejected: standard function signature disagrees with its body: Integer64.parse
negatives as expected: true
```

| 入力 | 結果 |
|---|---|
| 受理の閉包（束の 54 行を種にした閉包と、その核の鍵の依存） | 受理。束の 54 行が被検査の材料に入る |
| 同じ閉包から実装 `Show[ConversionError]` のメソッドの本体（fn:934）を除く | `[1, 1] implementation declaration or body is invalid` で拒否 |
| 同じ閉包から依存 `Codec.error`（fn:910。束の `Codec.decodeList` と `Codec.decodeMap` が呼ぶ）を除く | `call signature is invalid` で拒否 |
| 旧核の行 `Integer64.toString`（fn:357）に核の鍵 `Integer64.parse` を渡す | `standard function signature disagrees with its body: Integer64.parse` で拒否 |

束5 の実装 `Show[ConversionError]` は親辞書を持たないので、束1 の「親辞書を除く」負例は作れない。代わりに、実装のメソッドの本体を除く負例を置いた。三つの負例の期待の理由は、実行の前に台本へ書いた（束1 の負例の理由と、実装の検査 `checkImplWith`・呼び出しの推論の文言から選んだ）。核の鍵の取り違えには、署名の異なる組（`Integer64 → String` と `String → Option Integer64` の型を持つ 2 行）を選んだ。署名の同じ組（`minimum` と `maximum`）は、署名の照合では区別されないので選ばなかった。

### A-L

束5 で足した 4 定義の `#print axioms` の出力である。いずれも公理に依存せず、`sorryAx` は 0 件である。共有の検査の定義の公理は R50-L.06ad の記録のとおりで、この単位では変えていない。

```text
'Benitoite.Exchange.StandardBodyBundles.Bundle5.rows' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle5.core' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle5.deferred' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle5.bundle' does not depend on any axioms
```

### 試験の作成時の関門

恒久の試験は加えていない。Lean の `#guard` は束のファイルの行の数え方と核の鍵の存在を確かめる定数の検査で、採取資料を読まない。束の検査は採取資料を読むので、既定のビルドに入れず、一時の台本から公開の関数を呼ぶ。

| 問い | 答え |
|---|---|
| 守る契約 | 束の各行が、Rust の採取した本体のまま正規名の実入口の被検査の材料に入り、旧核の行の署名が核の本体と一致する。受理を待つ行が無い |
| 捕まえる退行 | 本体が信頼欄へ移る、実装のメソッドが落ちる、依存の本体が欠けたまま受理される、旧核の鍵を取り違える、採取の鍵と表示名がずれる、受理されない行が出る |
| 既存の試験との違い | 束1 と同じ共有の検査を、束5 の行（旧核の Integer64 の 15 行、親辞書の無い実装）に適用する |
| 試験専用の差し込み口 | 不要。`Check.lean` の公開の関数だけを使う |

## 編集の範囲の追加

`formal/Benitoite.lean` の import 1 行（手引きの指定どおり）。ほかに範囲を広げたファイルはない。後の単位の行の「編集」と重なるファイルはない。

## 計画からのずれと申し送り

- 計画からのずれはない。束5 は受理を待つ行を持たないので、R50-L.06ak の完了条件「全束の和で対象内の未受理0」に対して、束5 の分は満たした。
- 束5 の閉包は、他の束が受け持つ 32 行の本体を同じ入力で検査し、すべて受理した（ag・ai・aj・ad・ae・af の行）。これらの束の受理を保証するものではないが、これらの行の本体は束5 の閉包の中で受理されることを各束の担当に申し送る。
- `Benitoite.lean` の import は `Bundle1` の直後に足した。並行する ae〜ag の束も同じ位置に 1 行ずつ足すので、取り込みのときに import の行が衝突する。順序は束の番号順にそろえればよい。

<details>
<summary>RunBundle5.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle5

open Benitoite.Exchange.StandardBodyBundles

def expectReject (label : String) (r : Except String Unit) (reason : String) : IO Bool := do
  match r with
  | .ok _ => IO.println s!"{label}: accepted (expected a rejection)"; return false
  | .error e =>
    IO.println s!"{label}: rejected: {e}"
    return (e.splitOn reason).length > 1

def counts (c : Counts) : String :=
  s!"functions={c.functions} accessors={c.accessors} methods={c.methods} implementations={c.implementations} parents={c.parents}"

def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let b := Bundle5.bundle
  let start ← IO.monoNanosNow
  let s ← IO.ofExcept (check b m)
  let stop ← IO.monoNanosNow
  IO.println s!"bundle {b.name}: rows={b.rows.length} selected={s.selected} core={s.core} ns={stop - start}"
  IO.println s!"realized: {counts s.realized}"
  IO.println s!"accepted: {counts s.accepted}"
  IO.println s!"rejected items: {s.rejected}"
  IO.println s!"dependencies (bodies): {s.dependencies}"
  IO.println s!"dependencies (core keys): {s.coreDependencies}"
  IO.println s!"agrees with the bundle file: {s.agrees b}"
  -- 束5 の実装 Show[ConversionError] は親辞書を持たないので、束1 の「親辞書を除く」負例の代わりに、実装のメソッドの本体を除く。
  let n1 ← expectReject "without Show[ConversionError].show" (negative b m (drop := ["fn:934"]))
    "implementation declaration or body is invalid"
  let n2 ← expectReject "without Codec.error" (negative b m (drop := ["fn:910"])) "call signature is invalid"
  let n3 ← expectReject "Integer64.toString as Integer64.parse" (swappedCore b m "fn:357" "Integer64.parse")
    "standard function signature disagrees with its body: Integer64.parse"
  IO.println s!"negatives as expected: {n1 && n2 && n3}"
  return if s.agrees b && n1 && n2 && n3 then 0 else 1
```

</details>

<details>
<summary>DiagBundle5.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle5

open Benitoite.Exchange.StandardBodyBundles

def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let b := Bundle5.bundle
  let ix ← IO.ofExcept m.index
  let sel ← IO.ofExcept (closure ix (b.rows.map (·.key)))
  IO.println s!"bodies={sel.bodies.length} {sel.bodies}"
  IO.println s!"core={sel.core}"
  let entries ← IO.ofExcept (coreEntries m ix coreLinks sel.core)
  let rs ← IO.ofExcept (itemResults m (← IO.ofExcept (selectInput m ix sel.bodies)) entries)
  for (n, r) in rs do
    IO.println s!"{n}: {r.getD "ok"}"
  IO.println s!"items={rs.length} rejected={(rs.filter (·.2.isSome)).length}"
  return 0
```

</details>

<details>
<summary>AxiomsAh.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle5

open Benitoite.Exchange.StandardBodyBundles
#print axioms Bundle5.rows
#print axioms Bundle5.core
#print axioms Bundle5.deferred
#print axioms Bundle5.bundle
```

</details>
