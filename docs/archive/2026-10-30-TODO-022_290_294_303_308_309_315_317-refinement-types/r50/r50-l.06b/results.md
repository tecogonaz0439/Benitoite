# R50-L.06b の結果

2026-11-21。ブランチは `m014/r50-l.06b`、基準 B_WORK は `9531956b16473c169eaa13c46889747acbd76a8d` である。

## 変更ファイル

- [StandardStatic.lean](../../../../../formal/Benitoite/Release/Refinement/StandardStatic.lean) に標準カタログの型、旧定義の鍵付き列と、data metadata および効果の所属の lookup を置いた。
- [Version.lean](../../../../../formal/Benitoite/Exchange/Version.lean) の `Benitoite.Exchange.V19` に新版の値と、表識別子、関数・実装・その他の標準参照の交換型および JSON の書き出しの定義を置いた。
- [signatures.md](../signatures.md#c7-型パラメータdata標準表) の C7/C18 に鍵の割り当て、JSON の欄、表識別子の表現を記した。
- 本記録を加えた。

## 完了条件

| 項目 | 結果 |
|---|---|
| C7 と標準静的表 | `StandardStatic.Catalog` を定めた。構成子、クラスのメソッド、実装のメソッドと super は所有者の行に宣言順で置く。data は推論済みの `DataVarianceDecl` を保持し、同じ行から構成子宣言を作る。既存列は核本体130件、合成済み組込み459件、data 宣言38件であった。核本体と合成済み組込みの鍵は各列で重複0件であった |
| C18 の版と識別子 | corpus 19、builtins と stdlib の table 10、coverage 8、`proof-steps-v1` を `decide` で確認した。表識別子、関数・実装の本体鍵と種別付き `standardRefs` の書き出しを固定した JSON と照合した |
| C19 の欄と所属 | `State` の `some []`、`IO.All` の `none`、`Process.Environment` の操作4件と発行1件の列を `decide` で確認した。基準からある `EffectEntry`、`OpEntry`、`HandlerObservation` を局所に復号し、発行・宣言範囲・観測値の必須欄の欠落が拒否されることを確かめた |
| 代表行の `decide` | 4件が通った。`RoundingMode` の構成子順と arity、効果の所属、鍵の種別と通常・精密の別、交換の版を確認した |
| 既定ビルドと A-L | ビルドは終了0、2,586ジョブであった。A-L の出力60行のうち52行は公理依存なし、8行は許可済みの `propext`、`Classical.choice`、`Quot.sound` であった。両ログで `sorry` 警告と `sorryAx` は0件であった |

## コマンドと出力

Lean は `<repo>/formal` で実行した。下の二つの環境変数には依頼で指定されたロックディレクトリと `lake-locked.sh` のパスを入れる。既定ビルドは `lakefile.toml` の `-M 12288` を使う。

```sh
lake_r50() {
  LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

| コマンド | 終了と出力 |
|---|---|
| `lake_r50 env lean -M 12288 Benitoite/Release/Refinement/StandardStatic.lean` | 初回の型検査は終了0。`[lake-locked] wait=0s run=1s rc=0` |
| `lake_r50 build Benitoite.Exchange.Version` | 初回の接続は終了0。`Build completed successfully (1024 jobs).`、`[lake-locked] wait=0s run=2s rc=0` |
| `python3 run.py build.log env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 build` | 最終差分は終了0。`Build completed successfully (2586 jobs).`、`[lake-locked] wait=0s run=21s rc=0`、`elapsed=20.726s rc=0`、`rusage_children_maxrss=2823487488`。既存の交換例も `Built Benitoite.Exchange.FormatExamples (3.5s)` と出力された。リンカは `-L/usr/local/lib` のディレクトリ不在を警告した |
| `python3 run.py probe.log env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 env lean -M 12288 StandardStaticProbe.lean` | 終了0。`(130, 459, 38)`、`[lake-locked] wait=0s run=2s rc=0`、`elapsed=1.785s rc=0`、`rusage_children_maxrss=2174697472`。各 `decide` と `#guard` および下記の A-L 60行を確認した |
| `rg -n 'declaration uses .sorry.\|sorryAx' build.log probe.log` | 終了1、該当0行 |
| `git diff --check 9531956b16473c169eaa13c46889747acbd76a8d` | 終了0、出力なし |

最初に `/usr/bin/time -l` で代表行の検査を計った。Lean は `[lake-locked] wait=0s run=2s rc=0`、計測器は `1.73 real` の後に `time: sysctl kern.clockrate: Operation not permitted` を出力し、終了1となった。これは sandbox の既知の失敗である。最終実行では Python の `getrusage(RUSAGE_CHILDREN)` の `ru_maxrss` をバイト単位で採取した（macOS の `getrusage(2)`）。外側の時間は包みを含む。

Rust の追加行を調べる指定のコマンドは終了1、該当0行であった。

```sh
git diff 9531956b16473c169eaa13c46889747acbd76a8d -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 試験の作成時の関門

リポジトリへの試験の追加・変更は0件である。依頼の局所検査のために使った一時ファイルの検査は次のとおりである。

| 局所検査 | 守る境界 | 検出する退行 | 基準の試験で届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| `dataRows` と `effectRows` | 標準カタログを引いた結果と所属の列 | 構成子の宣言順が変わる、空の効果が未登録になる、発行が所属表から落ちる | 基準の例は旧表の lookup を使う | 不要。新しい表の型と lookup を直接使う |
| `typedKeys`、`versions`、`stdlib` と `DocumentHeader` の `#guard` | 新版の交換欄と正規鍵 | 通常と精密の本体鍵を混同する、型と構成子の鍵を混同する、表の版・必須の欄の綴りが変わる | 基準の例は corpus 18・table 9 を使う | 不要。既存の核本体列と新版の交換型を使う |
| `effectFields`、`opFields`、`observationFields` の `#guard` | C19 の必須欄の復号 | 範囲変数を Top に置き換える、発行や Rust の観測値が欠けた行を受ける | 既存の実入口の例に加え、この試行では復号時の必須欄の有無を直接照合する | 不要。既存の交換型の復号を使う |

## 計画との差と申し送り

C7 の `standardRefs` には `{kind,keys:[入力鍵,標準鍵]}` を使い、追加の内部定義には `stdlib:` の接頭辞を割り当てた。C18 の digest は全件カタログの採取資料の確定バイト列の SHA-256 とした。採取資料の実値とその全行数の照合は未実施である。上述の行数は基準から再利用した列の計数である。

型検査後の全標準宣言の採取は L.06c、本体の採取は L.06d、資源関連16件の実行区分の接続は L.06e の割り当てである。標準側と結合先への同じ metadata の適用、および `variance_valid` と `program_wellFormed` の証明の更新は L.06f に申し送る。新版の厳密な読者は L.06h、書き手との接続は R50.08c、旧版の読取経路の撤去は L.06al/am の割り当てである。

作業末の work、sandbox 外の試験、別機の実行、全比較、独立レビューは未実施である。

## A-L の出力

```text
'Benitoite.StandardStaticProbe.dataRows' does not depend on any axioms
'Benitoite.StandardStaticProbe.effectRows' does not depend on any axioms
'Benitoite.StandardStaticProbe.typedKeys' does not depend on any axioms
'Benitoite.StandardStaticProbe.versions' does not depend on any axioms
'Benitoite.StandardStaticProbe.inventory' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.KeyKind' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.Key' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.Identity' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.EffectAtom' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.Signature' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.RangeAdmission' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.Execution' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.PrimitiveSignature' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.PrimitiveRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.OperatorRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.OperationRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.EffectRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.EffectRow.members' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.ConstructorRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.DataRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.DataRow.summaryDecl' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.OpaqueRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.ConstantRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.FunctionRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.ClassRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.MethodBody' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.SuperBody' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.ImplementationRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.FailureRow' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.Catalog' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.coreFunctions' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.composedSignatures' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.Catalog.dataInfo' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.Catalog.effectMembers' does not depend on any axioms
'Benitoite.Exchange.V19.corpusVersion' does not depend on any axioms
'Benitoite.Exchange.V19.tableVersion' does not depend on any axioms
'Benitoite.Exchange.V19.coverageVersion' does not depend on any axioms
'Benitoite.Exchange.V19.proofStepsVersion' does not depend on any axioms
'Benitoite.Exchange.V19.StandardRef' does not depend on any axioms
'Benitoite.Exchange.V19.FunctionRef' does not depend on any axioms
'Benitoite.Exchange.V19.ImplBodyKeys' does not depend on any axioms
'Benitoite.Exchange.V19.ImplRef' does not depend on any axioms
'Benitoite.Exchange.V19.StdlibInput' does not depend on any axioms
'Benitoite.Exchange.V19.DocumentHeader' does not depend on any axioms
'Benitoite.Exchange.V19.instToJsonIdentity' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.instToJsonKeyKind' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.instToJsonStandardRef' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.instToJsonFunctionRef' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.instToJsonImplBodyKeys' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.instToJsonImplRef' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.instToJsonStdlibInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.instToJsonDocumentHeader' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardStatic.instDecidableEqKeyKind' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.instDecidableEqKey' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.instDecidableEqIdentity' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.instDecidableEqRangeAdmission' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.instDecidableEqExecution' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.instReprKeyKind' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStatic.instReprKey' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardStatic.instReprIdentity' depends on axioms: [propext]
```

## 局所検査の再現

`StandardStaticProbe.lean` と `run.py` を一時ディレクトリに置き、コマンドの二つのファイル名をその場所に合わせて指定する。 `StandardStaticProbe.lean` の代表表は、計算と交換欄を確かめるための局所入力である。採取した全件の標準表は後続の L.06c/d が供給する。

```lean
import Benitoite.Exchange.Version

namespace Benitoite.StandardStaticProbe
open Lean Benitoite.Release.Refinement
open Benitoite.Release.Refinement.StandardStatic
open Benitoite.Exchange (EffectEntry OpEntry HandlerObservation)
open Benitoite.Exchange.V19

private def catalog : Catalog where
  identity := ⟨1, "sample", "c0"⟩
  primitives := []
  operators := []
  operations := []
  effects := [
    ("State", ⟨[], [], .top, none⟩),
    ("Process.Environment", ⟨["Process.arguments", "Process.scriptDirectory",
      "Process.environmentVariable", "Process.workingDirectory"],
      [ScopeSignatures.pathBasesName], .top, none⟩)]
  failure := ⟨"Failure.Fail", "Failure.raise"⟩
  effectAliases := []
  dataTypes :=
    let d := StandardModel.roundingMode
    [(d.name, ⟨"Benitoite.RoundingMode.RoundingMode", false, false, ⟨d.ntys, [], [], []⟩,
      d.constructors.map fun (name, args) => (name, ⟨args, none, [], none⟩)⟩)]
  opaqueTypes := []
  aliases := []
  constants := []
  functions := coreFunctions
  classes := []
  implementations := []
  outside := []

theorem dataRows :
    ((catalog.dataInfo "RoundingMode").map (·.arity) = some 0) ∧
    ((catalog.dataTypes.lookup "RoundingMode").map
      (fun row => ((row.summaryDecl "RoundingMode").constructors.map Prod.fst)) =
       some ["RoundingMode.HalfToEven", "RoundingMode.HalfAwayFromZero", "RoundingMode.TowardZero",
         "RoundingMode.TowardNegativeInfinity", "RoundingMode.TowardPositiveInfinity"]) := by
  decide

theorem effectRows :
    catalog.effectMembers "State" = some [] ∧
    catalog.effectMembers "IO.All" = none ∧
    catalog.effectMembers "Process.Environment" =
      some ["Process.arguments", "Process.scriptDirectory", "Process.environmentVariable",
        "Process.workingDirectory", "Example.pathBases"] ∧
    ((catalog.effects.lookup "Process.Environment").map (·.issuers) = some ["Example.pathBases"]) := by
  decide

theorem typedKeys :
    (⟨.data, "Option"⟩ : Key) ≠ ⟨.constructor, "Option"⟩ ∧
    ((coreFunctions.lookup "%List.map.ordinary").isSome = true) ∧
    ((coreFunctions.lookup "%List.map.refined").isSome = true) ∧
    ((composedSignatures.lookup "Example.pathBases").isSome = true) := by
  decide

theorem versions :
    corpusVersion = 19 ∧ tableVersion = 10 ∧ coverageVersion = 8 ∧
      proofStepsVersion = "proof-steps-v1" := by
  decide

def inventory : Nat × Nat × Nat :=
  (coreFunctions.length, composedSignatures.length, StandardModel.declarations.length)
#eval inventory
#guard (coreFunctions.map Prod.fst).eraseDups.length == coreFunctions.length
#guard (composedSignatures.map Prod.fst).eraseDups.length == composedSignatures.length

private def stdlibFields : List (String × Json) := [
  ("group", toJson "sample"), ("name", toJson "keys"),
  ("functions", Json.arr #[Json.mkObj [("name", toJson "fn:103"), ("bodyKey", toJson "%List.map.refined")]]),
  ("impls", Json.arr #[Json.mkObj [
    ("name", toJson "impl:15"),
    ("bodyKeys", Json.mkObj [
      ("implementation", toJson "Trait.Monoid.String"), ("cls", toJson "Trait.Monoid"),
      ("methods", toJson [("meth:1", "Trait.Monoid.String.empty")]),
      ("supers", toJson [("class:1", "Trait.Monoid.String.super.Semigroup")])])]])]

private def stdlibJson : Json := Json.mkObj (stdlibFields ++ [
  ("standardRefs", Json.arr #[Json.mkObj [
    ("kind", toJson "data"), ("keys", Json.arr #[toJson "data:2", toJson "Option"])]])])

private def stdlib : StdlibInput :=
  ⟨"sample", "keys", [⟨"fn:103", "%List.map.refined"⟩],
   [⟨"impl:15", ⟨"Trait.Monoid.String", "Trait.Monoid",
      [("meth:1", "Trait.Monoid.String.empty")], [("class:1", "Trait.Monoid.String.super.Semigroup")]⟩⟩],
   [⟨.data, ("data:2", "Option")⟩]⟩

#guard toJson stdlib == stdlibJson
#guard toJson (KeyKind.«class») == Json.str "class"

private def digest : String := "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
#guard toJson (⟨19, ⟨1, "sample", digest⟩⟩ : DocumentHeader) == Json.mkObj [
  ("version", toJson (19 : Nat)), ("standardTable", Json.mkObj [
    ("revision", toJson (1 : Nat)), ("profile", toJson "sample"), ("digest", toJson digest)])]

private def effectFields : List (String × Json) := [
  ("name", toJson "Source"), ("ops", toJson (["op:8"] : List String)),
  ("declaredRange", toJson (RangeIx.rvar 0))]

#guard ((fromJson? (Json.mkObj (effectFields ++ [("issuers", Json.arr #[])])) :
  Except String EffectEntry).map (·.declaredRange)).toOption == some (.rvar 0)
#guard !(fromJson? (Json.mkObj effectFields) : Except String EffectEntry).isOk

#guard !(fromJson? (Json.mkObj [
  ("name", toJson "Source"), ("ops", Json.arr #[]), ("issuers", Json.arr #[])]) : Except String EffectEntry).isOk

private def opFields : List (String × Json) := [
  ("name", toJson "op:8"), ("eff", toJson "Source"), ("effectKind", toJson "ordinary"),
  ("dictParams", Json.arr #[]), ("header", toJson ({
    tparams := [], neffs := 0, effParams := [], names := [], params := [], ret := .base "Unit",
    eff := [], rangeParams := [.path] } : Benitoite.Exchange.Header))]

#guard ((fromJson? (Json.mkObj (opFields ++ [("declaredRange", toJson (RangeIx.rvar 0))])) :
  Except String OpEntry).map (·.declaredRange)).toOption == some (.rvar 0)
#guard !(fromJson? (Json.mkObj opFields) : Except String OpEntry).isOk

private def observationFields : List (String × Json) := [
  ("definition", toJson "fn:103"), ("path", toJson ([0, 2] : List Nat)),
  ("effect", toJson (Benitoite.Exchange.Atom.name "Source" (.rvar 0))),
  ("issuesSelected", toJson false), ("rustTypeckHandled", toJson true)]
#guard ((fromJson? (Json.mkObj (observationFields ++ [("rustIrHandled", toJson false)])) :
  Except String HandlerObservation).map (·.rustIrHandled)).toOption == some false
#guard !(fromJson? (Json.mkObj observationFields) : Except String HandlerObservation).isOk

#print axioms dataRows
#print axioms effectRows
#print axioms typedKeys
#print axioms versions
#print axioms inventory
end Benitoite.StandardStaticProbe

#print axioms Benitoite.Release.Refinement.StandardStatic.KeyKind
#print axioms Benitoite.Release.Refinement.StandardStatic.Key
#print axioms Benitoite.Release.Refinement.StandardStatic.Identity
#print axioms Benitoite.Release.Refinement.StandardStatic.EffectAtom
#print axioms Benitoite.Release.Refinement.StandardStatic.Signature
#print axioms Benitoite.Release.Refinement.StandardStatic.RangeAdmission
#print axioms Benitoite.Release.Refinement.StandardStatic.Execution
#print axioms Benitoite.Release.Refinement.StandardStatic.PrimitiveSignature
#print axioms Benitoite.Release.Refinement.StandardStatic.PrimitiveRow
#print axioms Benitoite.Release.Refinement.StandardStatic.OperatorRow
#print axioms Benitoite.Release.Refinement.StandardStatic.OperationRow
#print axioms Benitoite.Release.Refinement.StandardStatic.EffectRow
#print axioms Benitoite.Release.Refinement.StandardStatic.EffectRow.members
#print axioms Benitoite.Release.Refinement.StandardStatic.ConstructorRow
#print axioms Benitoite.Release.Refinement.StandardStatic.DataRow
#print axioms Benitoite.Release.Refinement.StandardStatic.DataRow.summaryDecl
#print axioms Benitoite.Release.Refinement.StandardStatic.OpaqueRow
#print axioms Benitoite.Release.Refinement.StandardStatic.ConstantRow
#print axioms Benitoite.Release.Refinement.StandardStatic.FunctionRow
#print axioms Benitoite.Release.Refinement.StandardStatic.ClassRow
#print axioms Benitoite.Release.Refinement.StandardStatic.MethodBody
#print axioms Benitoite.Release.Refinement.StandardStatic.SuperBody
#print axioms Benitoite.Release.Refinement.StandardStatic.ImplementationRow
#print axioms Benitoite.Release.Refinement.StandardStatic.FailureRow
#print axioms Benitoite.Release.Refinement.StandardStatic.Catalog
#print axioms Benitoite.Release.Refinement.StandardStatic.coreFunctions
#print axioms Benitoite.Release.Refinement.StandardStatic.composedSignatures
#print axioms Benitoite.Release.Refinement.StandardStatic.Catalog.dataInfo
#print axioms Benitoite.Release.Refinement.StandardStatic.Catalog.effectMembers
#print axioms Benitoite.Exchange.V19.corpusVersion
#print axioms Benitoite.Exchange.V19.tableVersion
#print axioms Benitoite.Exchange.V19.coverageVersion
#print axioms Benitoite.Exchange.V19.proofStepsVersion
#print axioms Benitoite.Exchange.V19.StandardRef
#print axioms Benitoite.Exchange.V19.FunctionRef
#print axioms Benitoite.Exchange.V19.ImplBodyKeys
#print axioms Benitoite.Exchange.V19.ImplRef
#print axioms Benitoite.Exchange.V19.StdlibInput
#print axioms Benitoite.Exchange.V19.DocumentHeader
#print axioms Benitoite.Exchange.V19.instToJsonIdentity
#print axioms Benitoite.Exchange.V19.instToJsonKeyKind
#print axioms Benitoite.Exchange.V19.instToJsonStandardRef
#print axioms Benitoite.Exchange.V19.instToJsonFunctionRef
#print axioms Benitoite.Exchange.V19.instToJsonImplBodyKeys
#print axioms Benitoite.Exchange.V19.instToJsonImplRef
#print axioms Benitoite.Exchange.V19.instToJsonStdlibInput
#print axioms Benitoite.Exchange.V19.instToJsonDocumentHeader
#print axioms Benitoite.Release.Refinement.StandardStatic.instDecidableEqKeyKind
#print axioms Benitoite.Release.Refinement.StandardStatic.instDecidableEqKey
#print axioms Benitoite.Release.Refinement.StandardStatic.instDecidableEqIdentity
#print axioms Benitoite.Release.Refinement.StandardStatic.instDecidableEqRangeAdmission
#print axioms Benitoite.Release.Refinement.StandardStatic.instDecidableEqExecution
#print axioms Benitoite.Release.Refinement.StandardStatic.instReprKeyKind
#print axioms Benitoite.Release.Refinement.StandardStatic.instReprKey
#print axioms Benitoite.Release.Refinement.StandardStatic.instReprIdentity
```

```python
import os
import resource
import signal
import subprocess
import sys
import time

started = time.monotonic()
log_path, *args = sys.argv[1:]
with open(log_path, "w") as log:
    process = subprocess.Popen(args, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    try:
        rc = process.wait(timeout=1198)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGTERM)
        try:
            process.wait(timeout=1)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
        rc = 124
print(f"elapsed={time.monotonic() - started:.3f}s rc={rc}")
print(f"rusage_children_maxrss={resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss}")
sys.exit(rc)
```
