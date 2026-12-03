# R50-L.06m の結果

基準 B_WORK は `0adafd6044bc1b05d22305ffd0d551356447cd81`、ブランチは `m014/r50-l.06m` である。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| [exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) | `standard_reference_row` が入力の解決済み ID と採取表で割り当てた正規鍵を結ぶ。関数の本体鍵、実装とそのメソッド・親辞書の本体鍵、その他の種別付き参照を C7 の一行として出す。L.06d の被検査本体の判定を共有する |
| [builtins.rs](../../../../../crates/benitoite/tests/desugar_export/builtins.rs) | 組込み ID から参照元の交換名を得る。通常と精密の比較を区別し、操作と primitive の正規鍵を照合できる形で出す。不透明型の実引数は本文と同じ交換名に含める |
| 本記録 | 検査結果と接続先への申し送りを記す |

## 完了条件

| 項目 | 結果 |
|---|---|
| 実 ID からの種別付き参照 | 全標準を型検査・脱糖した結果から `Option` と `None`、`File.Reader`、`Environment`、`Console.readLine`、`pathBases` を選び、固定した期待と書き出しを照合した。比較演算子は同じ組込み ID の通常と精密で別の鍵を出した |
| 署名の重複と本体の分離 | 関数の行は `name/bodyKey`、実装の行は `name/bodyKeys` のみである。標準本体を被検査側に選んだ対照では、対応する信頼行が各 0 件となった。その他の参照は両方の入力で一致した |
| 同じ標準本体と所有者 | 実際の関数束縛 `fn:160` は `%List.map.refined`、実装 `impl:7452` は `Trait.Monoid.String` であった。メソッド `meth:630` と親クラス `class:627` の対応を確認した。親辞書の割り当てを一つ除いた入力は `missing standard catalog key: Super { owner: NodeId(7452), parent: BindingId(627) }` で停止した |
| L.06h との接続 | Rust の参照行を `V19.readStdlib` と `V19.StdlibInput.canonicalNames` に渡した。`fn:160` は既存の核本体 `StandardModel.Body.b103` を引いた。メソッド本体の鍵を親辞書の鍵で置き換えると、実装のメンバーの所属の検査で拒否された |
| 既定の Lean ビルド | 再試行は終了 0、2,586 ジョブ。ビルドと接続検査の出力に `sorry` の宣言警告と `sorryAx` は各 0 行であった |

## 局所検査

Rust のコマンドは `<repo>` で `CARGO_NET_OFFLINE=true` として実行した。Lean のコマンドは `<repo>/formal` で実行した。下記の `R50_LOCK_DIR` と `R50_LOCKED_LAKE` は依頼で指定したロックディレクトリと包みを指す。PATH の先頭にリポジトリが固定する Lean 4.34.1 の bin を置いた。既定ビルドには `lakefile.toml` の `-M 12288` が適用される。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export -- --include-ignored --skip export_desugar_corpus --nocapture` | 終了 0、`83 passed; 0 failed; 0 ignored; 1 filtered out; finished in 34.57s`。標準本体の採取は `381 functions (including accessors), 349 builtin declarations, 84 implementations, {"accessor": 108, "inScope": 442, "outside": 2}` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0、dev プロファイルは `1m 00s` |
| `cargo test -p benitoite --lib exchange_tests -- --nocapture` | 終了 0、`12 passed; 0 failed; 1 ignored; 2155 filtered out; finished in 4.92s` |
| `cargo fmt --all -- --check` | 終了 0、整形差分なし |
| `LAKE_LOCK_DIR="$R50_LOCK_DIR" timeout 1190 "$R50_LOCKED_LAKE" codex-r50 env lean -M 12288 --run "$R50_PROBE_DIR/V19WriterProbe.lean" "$R50_PROBE_DIR/stdlib.json"` | 終了 0、`resolved fn:160 to %List.map.refined; implementation, members and builtins agree`、`standard implementation member ownership or order mismatch: impl:7452`、`[lake-locked] wait=301s run=3s rc=0` |
| `LAKE_LOCK_DIR="$R50_LOCK_DIR" timeout 1190 "$R50_LOCKED_LAKE" codex-r50 build` | 終了 0、`Build completed successfully (2586 jobs).`、`[lake-locked] wait=0s run=1s rc=0` |
| `rg -n "declaration uses .sorry.\|sorryAx" "$R50_BUILD_LOG" "$R50_LEAN_PROBE_LOG"` | 終了 1、該当 0 行 |
| `git diff --check 0adafd6044bc1b05d22305ffd0d551356447cd81` | 終了 0、出力なし |

既定ビルドの初回は、別の作業木の Lean ビルドが共有ロックを保持していたため、実行セッションに割り込みを送り約 20 分で待機を打ち切った。終了 130 で、Lean のビルド出力はなかった。診断時の `ps` と別セッションからの `kill -0` は `operation not permitted` となった。sandbox の既知の失敗である。`lsof` でロック所有者の作業木と Lean の実行を確認した。

指定の Rust 本体の追加行の検査は終了 1、該当 0 行であった。

```sh
git diff 0adafd6044bc1b05d22305ffd0d551356447cd81 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

Lean の定義の追加・変更は 0 件であり、追加定義に対する `#print axioms` は該当なしである。
局所接続で呼んだ既存の定義については、次の出力を確認した。

```text
'Benitoite.Exchange.V19.readStdlib' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.StdlibInput.canonicalNames' depends on axioms: [propext, Classical.choice, Quot.sound]
```

局所試験が採取した標準本体・旧 stdlib 表・網羅性の JSON は、作業前に同じ作業木にあった採取物の直近一組と Python の `Path.read_bytes` で比較し、3 ファイルの全バイトが一致した。

| ファイル | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies.json` | 1,284,176 | `6389e9108d14256af13b5afae7580cf691ff2772651ebd64fb06dd5db9b0be99` |
| `standard-bodies-stdlib.json` | 69 | `cf74f38e1aec3ab03c31ac61e3b4e48fc76f6550ff35a577b779081d07c7cf1b` |
| `standard-bodies-coverage.json` | 46,443 | `b272533140635f16c774363833494b4d2401b5b05819e902623fe35639d2bc4e` |

## 試験の作成時の関門

| 試験 | 守る契約 | 検出する退行 | 既存試験で届かない理由 | 本番への差し込み口 |
|---|---|---|---|---|
| `exchange::standard_reference_writer_uses_checked_ids_and_catalog_bodies` | 実 ID と本体鍵の対応、種別、所有者の宣言順、被検査本体と信頼側の参照の分離 | 通常と精密を混同する、親辞書を落とす、型と構成子を混同する、署名を重複させる、被検査本体を信頼側へ出す | 既存の採取と旧 stdlib 表の試験は corpus 18・table 9 の材料を使う。新版の行を比較する境界がない | 不要。通常の型検査と脱糖から新版の書き出しを直接呼ぶ |
| 一時ファイル `V19WriterProbe.lean` | Rust が書いた参照行の復号、正規鍵と既存核本体の lookup、メソッドと親辞書の所属 | 交換欄の綴りが食い違う、通常側を引く、別のメンバーの本体鍵を受ける | L.06h の局所試験は Lean 側で参照行を組み立てる | 不要。既存の `V19.readStdlib` と `V19.StdlibInput.canonicalNames` を呼ぶ |

## 計画との差と申し送り

R50.08c が接続できるよう、採取表の鍵を入力内の ID で引く対応と、書き出しで参照した ID の列を `standard_reference_row` に渡す形にした。鍵の割り当てが欠けている場合は診断を出す。カタログの全件の鍵の割り当てと同じ結果を渡すことが接続時の前提である。表識別子を付けた三文書の生成、効果の観測の接続、全件カタログとの照合は R50.08c 以降の割り当てである。L.06h が記録した型引数付き不透明型の読者の課題は接続に残る。Rust の参照元の名前には実引数を保持する。

作業末の work、`export_desugar_corpus` を使う全比較、sandbox 外の試験、別機の実行、独立レビューは未実施である。

## L.06h との局所接続の再現

`desugar_export` の出力を `R50_PROBE_LOG` に保存する。`R50_PROBE_DIR` は一時ディレクトリとする。出力した行をそのまま table 10 に包む。この検査は参照行の契約に絞り、標準表識別子と未合成の宣言を局所入力で与える。核本体の照合には `StandardStatic.coreFunctions` を使う。

```sh
python3 - "$R50_PROBE_LOG" "$R50_PROBE_DIR/stdlib.json" <<'PYCODE'
import json
import sys
from pathlib import Path

prefix = "v19 stdlib input: "
row, = [line.removeprefix(prefix) for line in Path(sys.argv[1]).read_text().splitlines()
        if line.startswith(prefix)]
document = {
    "version": 10,
    "standardTable": {"revision": 2, "profile": "writer-probe", "digest": "a" * 64},
    "inputs": [json.loads(row)],
}
Path(sys.argv[2]).write_text(json.dumps(document))
PYCODE
```

<details>
<summary>V19WriterProbe.lean</summary>

```lean
import Benitoite.Exchange.CheckInput

open Lean Benitoite.Exchange Benitoite.Release.Refinement
open Benitoite.Release.Refinement.StandardStatic

private def identity : Identity :=
  ⟨2, "writer-probe", String.ofList (List.replicate 64 'a')⟩

private def sign : Signature := ⟨[], [], [], [], [], .base .unit, [], [], none⟩

private def table : Catalog where
  identity
  primitives :=
    ("Console.readLine", ⟨.declared sign [], .existing .io, some "Console.Read",
      none, .untargeted, none⟩) ::
      composedSignatures.map (fun (name, sig) =>
        (name, ⟨sig, .existing .pure, none, none, .untargeted, none⟩))
  operators := []
  operations := []
  effects := [("Console.Read", ⟨["Console.readLine"], [], .top, none⟩),
    ("Process.Environment", ⟨[], ["Example.pathBases"], .top, none⟩)]
  failure := ⟨"Failure.Fail", "Failure.raise"⟩
  effectAliases := []
  dataTypes := [("Option", ⟨"Option", false, false, ⟨1, [.covariant], [], []⟩,
    [("Option.None", ⟨[], none, [], none⟩)]⟩)]
  opaqueTypes := [("File.Reader", ⟨0, true, none, none⟩)]
  aliases := []
  constants := []
  functions := coreFunctions
  classes := [("Trait.Monoid", ⟨.value, [("Trait.Monoid.empty", sign)], ["Trait.Semigroup"]⟩),
    ("Trait.Semigroup", ⟨.value, [], []⟩)]
  implementations := [("Trait.Monoid.String", ⟨⟨[], [], "Trait.Monoid", .base .string⟩,
    [⟨"Trait.Monoid.empty", "Trait.Monoid.String.empty", [], .empty⟩],
    [⟨"Trait.Semigroup", "Trait.Monoid.String.super.Semigroup", .local 0⟩]⟩)]
  outside := []

private def readOne (j : Json) : Except String V19.StdlibInput := do
  let [row] ← V19.readStdlib identity j | throw "writer probe needs one input"
  pure row

def main (args : List String) : IO UInt32 := do
  let [filename] := args | throw (IO.userError "usage: V19WriterProbe <stdlib.json>")
  let j ← IO.ofExcept (Json.parse (← IO.FS.readFile filename))
  let row ← IO.ofExcept (readOne j)
  let names ← IO.ofExcept (row.canonicalNames table)
  let some fn := row.functions.head? | throw (IO.userError "missing function")
  let some (FunctionRow.core body) := table.functions.lookup fn.bodyKey
    | throw (IO.userError "function did not select a core body")
  unless names.find? .function fn.name == some "%List.map.refined" &&
      body.key == StandardModel.Body.b103.key do
    throw (IO.userError "List.map resolved to an unexpected core body")
  let some implementation := row.impls.head? | throw (IO.userError "missing implementation")
  let [method] := implementation.bodyKeys.methods | throw (IO.userError "missing method")
  let [parent] := implementation.bodyKeys.supers | throw (IO.userError "missing super")
  unless names.find? .implementation implementation.name == some "Trait.Monoid.String" &&
      names.find? .method method.1 == some "Trait.Monoid.empty" &&
      names.find? .class parent.1 == some "Trait.Semigroup" &&
      names.find? .primitive "Benitoite.IO.Process.pathBases" == some "Example.pathBases" &&
      names.find? .operation "Benitoite.IO.Console.readLine" == some "Console.readLine" do
    throw (IO.userError "unexpected standard name")
  IO.println s!"resolved {fn.name} to {body.key}; implementation, members and builtins agree"
  let wrong := { implementation with bodyKeys := {
    implementation.bodyKeys with methods := [(method.1, parent.2)] } }
  match ({row with impls := [wrong]} : V19.StdlibInput).canonicalNames table with
  | .error error =>
    unless error == s!"standard implementation member ownership or order mismatch: {implementation.name}" do
      throw (IO.userError error)
    IO.println error
  | .ok _ => throw (IO.userError "wrong implementation member accepted")
  pure 0

#print axioms Benitoite.Exchange.V19.readStdlib
#print axioms Benitoite.Exchange.V19.StdlibInput.canonicalNames
```

</details>

## 取りまとめの作業末の work（2026-11-22）

基準 `0adafd6044bc1b05d22305ffd0d551356447cd81`、HEAD `c73acdbcb4adb34a33fabaeb8e0da1910feaa5ed`。コマンドは `scripts/check.sh --level work --base 0adafd6044bc1b05d22305ffd0d551356447cd81 --test desugar_export`。選ばれた単位は fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally。終了 0、外側 213 秒。lib は 2,134 件成功・34 件 ignored、`desugar_export` は 82 件成功・2 件 ignored。計画からのずれはない。
