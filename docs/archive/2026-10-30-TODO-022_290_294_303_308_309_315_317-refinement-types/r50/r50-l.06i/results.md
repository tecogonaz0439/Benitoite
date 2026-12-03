# R50-L.06i の結果

R50-L.06i は未完了である。

基準 B_WORK は `36e5951ad9e81a45d03e471b0ec3812a672ce897`、ブランチは `m014/r50-l.06i` である。変更した本番ファイルは [CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean) である。

## 完了条件

| 項目 | 実装と検査 |
|---|---|
| 定義と実装の名前の全件性 | `prepareCanonical_names` を追加した。述語を解決した同じ材料から `CheckTables.NamesComplete`、`CheckAccept.NamesComplete`、各実装の `ImplNamesComplete` を組み立てる。局所検査と A-L で確認した |
| `DefSupport` | `prepareCanonical_signature_support` に、述語の解決後も定義の依存列が支持を持つという言明を置いた。本体の `BlockSupport` と全体の `DefSupport` は未実施 |
| `ImplSupport` | 同じ言明に実装対象型と親辞書の支持を置いた。正規名での準備で、利用者の親辞書の型引数を `formedTys` で作り、標準の親辞書についても証拠を保持する。メソッドの `BlockSupport` と全体の `ImplSupport` は未実施 |
| 表層の `Program.WellFormed` | 正規名の準備で、判定関数と通常関数・取得関数の名前の衝突を拒否する処理と `prepareCanonical_tester_names` を追加した。その他の宣言・本体の有効範囲、生成する取得関数と判定関数の条件を含む全体の整形式は未実施 |
| `prepareCanonical_support` | 未実施。上の四条件を成功した同じ準備値から得る定理は残っている |

## 基準版の再現

固定した範囲 `path {tree = ["data"]}` で `callee` を呼ぶ入力を基準版の `surfaceCheck` に渡した。 `callee` のエフェクトには範囲変数 0 の `ProbeEffect` がある。エフェクトを宣言しない呼び出し元を、実行器は受理した。その報告には範囲変数の原子があり、具体化後の原子がなかった。呼び出し元に具体化後の原子を宣言した対照も受理された。変更後は、正規名の準備で表層の本体・定数・連結する標準メソッドを読み、閉じた範囲列による具体化後の原子を追加する。

別の入力では、通常関数と `Option.Some` の判定関数の鍵を `fn:0` にそろえた。基準版の実行器は受理した。表層の `Program.WellFormed.testers` は、判定関数の鍵で通常関数と取得関数の lookup が空であることを要求する。変更後は、正規名の準備で同じ材料の判定関数を照合する。 [表層の整形式](../../../../../formal/Benitoite/Release/Refinement/Surface/Theorems.lean#L83)

## 局所検査

`<repo>` で下記の再現コードを `<tmp>/reproduce.py` として実行した。基準版の実行器は作業開始時の増分ビルドの成果を用いた。この実行器は交換の `prepare` を使う。正規名の準備と全プログラムの検査は、同じ型の入力で `checkCanonical` を直接呼んで照合した。

```sh
rtk proxy python3 "$R50_TMP/reproduce.py" formal/.lake/build/bin/surfaceCheck "$R50_TMP/baseline"
```

```text
omitted: rc=0, definitions=2, variable=true, fixed=false, ok=true
declared: rc=0, definitions=2, variable=true, fixed=true, ok=true
shadow: rc=0, definitions=1, ok=true
```

初回の独立した再現入力は `scopeAcceptance` が `null` で、実行器が `missing scopeAcceptance` を返した。場面別の判定を含まない有効な入力に直した後、上記の 3 件を確認した。

`<repo>/formal` で、依頼で指定した `R50_LOCK_DIR`、`R50_LOCKED_LAKE` と、導入済み Lean 4.34.1 の実行ファイルを先頭に置いた `PATH` を使う。 `R50_TMP` は一時ディレクトリである。 `R50_G_TMP` に置いた小束と `CheckG.lean` の出どころは L.06g の記録である。 [小束の再現](../r50-l.06g/results.md#照合の再現)

| コマンド | 終了と出力 |
|---|---|
| `rtk proxy env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 env lean -M 12288 Benitoite/Exchange/CheckInput.lean` | 最終実行は終了 0、`[lake-locked] wait=0s run=16s rc=0` |
| 同じ包みで `build` | 最終実行は終了 0、`Build completed successfully (2588 jobs).`、`[lake-locked] wait=0s run=25s rc=0`。ログに `sorry`・`sorryAx` の該当行は 0 |
| 同じ包みで `env lean -M 12288 "$R50_TMP/Probe.lean"` | 基準版と変更後ともに終了 0、`[lake-locked] wait=0s run=1s rc=0`。下記の出力 |
| 同じ包みで `env lean -M 12288 "$R50_TMP/ProbeCheck.lean"` | 最終実行は終了 0、`[lake-locked] wait=226s run=1s rc=0`。正負の対照と拒否位置を `#guard` 4 件で照合した |
| 同じ包みで `env lean -M 12288 "$R50_TMP/Axioms.lean"` | 終了 0、`[lake-locked] wait=0s run=1s rc=0`。公理の出力は後掲 |
| 同じ包みで `env lean -M 12288 --run "$R50_G_TMP/CheckG.lean" "$R50_G_TMP"` | 終了 0、`[lake-locked] wait=0s run=2s rc=0`。関数 2、実装 2、メソッド 2、親辞書 1 の小束を受理し、親辞書を除いた対照は `path := [1, 1]`、`reason := "implementation declaration or body is invalid"` で拒否した |
| `git diff --check 36e5951ad9e81a45d03e471b0ec3812a672ce897` | 終了 0、出力なし |

初回の局所検査は共有ロックを 825 秒待ち、18 秒の実行で終了 1 となった。 `Block` の修飾と証拠の型の指定を直した。続く局所検査と初回のビルドでは、名前付きの lookup の書き換え、構文、証明の手数上限を直した。準備の証明に限って `maxHeartbeats` を 600,000 に設定した。最終ビルド後にログを表示する外側のシェルで予約済みの変数名を使い、シェルが終了 1 となった。包み自身は上表の `rc=0` を記録した。

最初の待機中、別のロック所有プロセスへの `kill -0` と `ps` は `Operation not permitted` を返した（sandbox の既知の失敗）。ロックの解放後に局所検査が進んだ。一時検査の `#guard` を追加した初回は、Lean の予約語を変数名に使って終了 1 となった。変数名を直して上表の最終結果を得た。

`Probe.lean` の最初の値は、変数の原子の有無、具体化後の原子の有無、呼び出し元がエフェクトを省いた入力の受理の順である。二番目はエフェクトを明示した入力の受理であり、三番目は判定関数の鍵が衝突した入力の結果である。

| 入力 | 基準版 | 変更後 |
|---|---|---|
| 呼び出し元がエフェクトを省いた | `Except.ok (true, false, true)` | `Except.ok (true, true, false)`。 `path := [0, 1, 1]`、`reason := "type or certificate check failed"`、`kind := ErrorKind.rejected` |
| 呼び出し元がエフェクトを明示した | `true` | `true` |
| 通常関数と判定関数の鍵が衝突した | `Except.ok true` | `Except.error "tester name overlaps a program definition or accessor"` |

`R50L06iProbe.head_support_requires_range_image` は、元の範囲変数の原子があれば `HeadInputsSupport` が具体化後の原子を要求することを示した。 `R50L06iProbe.shadow_prevents_wellFormed` は同じ鍵に通常関数と判定関数が登録されたときに `Program.WellFormed` が成り立たないことを示した。 `R50L06iProbe.finite_effect_observation` は、列にある全原子の所属が一致しても有限支持が異なる二つのエフェクトを構成した。

指定の Rust 差分検査は終了 1、該当 0 行であった。

```sh
git diff 36e5951ad9e81a45d03e471b0ec3812a672ce897 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

作業末の work、sandbox 外の試験、別機での実行、全比較、独立レビューは未実施である。最大常駐量は未取得（計画上の非採取）である。

## A-L

追加した宣言と変更した準備に対する `#print axioms` の出力である。出力中の改行は詰めた。依存は許可された三公理の範囲内であり、`sorryAx` は 0 件である。

```text
'Benitoite.Exchange.CheckInput.Parts.prepared' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_names' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_signature_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_tester_names' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.closedFunctionRanges' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.canonicalAtomsFor' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.resolveImpl' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.resolveMaterials' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.parts_transfer_names' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.parts_transfer_impl_names' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.parts_def_signature_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.parts_impl_lookup' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.parts_impl_target_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.formedDictionary' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.formedDictionaries' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.formedSupers' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.ImplMaterialSupport' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.TesterNamesFree' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkTesterNames' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.CheckedParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'R50L06iProbe.finite_effect_observation' depends on axioms: [propext]
'R50L06iProbe.head_support_requires_range_image' depends on axioms: [propext, Classical.choice, Quot.sound]
'R50L06iProbe.shadow_prevents_wellFormed' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## test-audit の作成時の関門

| 問い | 固定範囲での関数呼び出し | 判定関数の名前の衝突 |
|---|---|---|
| 守る契約 | 宣言した範囲変数を具体化してもエフェクトを保持する | 通常関数・取得関数・判定関数の役割を同じ鍵に重ねない |
| 捕まえる退行 | 具体化後の原子がないため、呼び出し元がエフェクトを省ける | 通常関数と同じ鍵の判定関数が見落とされる |
| 既存の試験との違い | 既存の範囲の交換例は、署名や操作・組込みの範囲を照合する。この対照では通常関数を固定範囲で呼び、呼び出し元のエフェクトだけを変える | 既存の判定関数の型付け例は、同じ鍵に通常関数が登録された場合の準備を通さない |
| 試験専用の差し込み口 | 不要。準備と型検査の入口を使う | 不要。通常関数と判定関数を交換の入力に置く |

## 計画との差と申し送り

変換済みの本体は `Block.toSurface`、定数は `Input.constantCache` が作る。これらの結果に、本体の型・エフェクトの支持を表す証拠はない。 `Eff` の原子の所属は `Atom → Bool` なので、変換後に選んだ有限列の各項目を評価するだけでは、その列の外が空であることを証明できない。ここを閉じるには、型と行を形成した箇所で証拠を作り、定数展開、照合の束縛の移動、内部述語の解決を通して同じ証拠を得る必要がある。閉じた範囲の追加だけから本体全体の支持は導けない。 `FormationTypes` は `Convert` を import しているので、`Convert` から既存の `formedTy` を直接呼ぶと循環する。共通の型・行の変換を下位に置くか、既存の変換に支持の証拠を付ける構成を定める必要がある。 [本体の変換](../../../../../formal/Benitoite/Exchange/Convert.lean#L735)・[支持の定義](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSource.lean)

表層の整形式については、宣言の種類別の形成と、有効範囲および生成関数の証明が残る。 `checkPreparedProgram` が巡回する本体は通常関数と実装である。 `AccessorOk` のパターンの型・網羅性・観測する欄の事実の形成は、`recordOk` の構成子の署名照合からは導けない。取得関数と判定関数の生成規則を、有限な宣言材料から別途確かめる必要がある。 [本体の検査](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckTables.lean#L11)・[取得関数の形成条件](../../../../../formal/Benitoite/Release/Refinement/Surface/Theorems.lean#L28)

署名については、行変数の上限、範囲変数の閉性、kind、型注釈の検査を重ねた場合に `SignatureScopedR` が成り立つことを一時ファイルで証明した。 `env lean -M 12288 "$R50_TMP/SignatureFormation.lean"` は終了 0、`[lake-locked] wait=0s run=1s rc=0` であった。準備の入口への組み込みは未実施である。

```text
'Benitoite.Release.Refinement.Surface.R50L06iSignatureFormation.checkSignature_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
```

照合の束縛を移すときの支持の保存は、一時ファイルで `SourceRename` の相互再帰から試した。最初の試行では、`sizeOf` が減ることを証明する箇所で `omega could not prove the goal` が出た。構造再帰を推定させる試行は共有ロック待ちで起動元を中断した。固有のログを開いた子プロセスを確認したが、正確なプロセス群への停止も `Operation not permitted` であった（sandbox の既知の失敗）。この試行の結果は未取得であり、本番の差分には含めていない。

変更は指定された範囲内である。L.06j・L.06k・R50.08c に、`CheckInput.lean` の有限原子の形成、親辞書の形成、判定関数の名前の照合、および準備からの言明を追加した箇所を申し送る。

## 基準版の再現コード

<details>
<summary>reproduce.py</summary>

```python
import json
import subprocess
import sys
from pathlib import Path

binary = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
identity = {"group": "r50", "name": "support"}
unit = {"base": {"name": "Unit"}}
path_range = {"fixed": {"path": {"tree": ["data"]}}}
variable = {"name": {"value": "ProbeEffect", "ix": {"rvar": 0}}}
fixed = {"name": {"value": "ProbeEffect", "ix": path_range}}
fn = {"name": "fn:0", "tys": [], "effs": [], "ranges": [path_range]}

def definition(name, ranges, effects, expression, core):
    header = dict(tparams=[], tparamKinds=[], neffs=0, effParams=[],
                  names=[], params=[], ret=unit, eff=effects, rangeParams=ranges, proofSteps=None)
    return dict(name=name, annotations={}, scope={"inScope": {
        "surface": dict(package="root", coverageView=[], header=header, body={"last": {"expr": expression}},
                        dictParams=[], implementation=None, method=None, supers=[]),
        "core": dict(header=header, body=core, lambdaEffects=[], supers=[]),
    }})

def corpus(definitions, testers):
    fields = dict(dataTypes=[], excluded=[], definitions=definitions, constants=[], candidates=[],
                  ops=[], effects=[], primOps=[], classes=[], impls=[], scopeAcceptance={"patterns": [], "hosts": [], "limits": {
                      "body": {"items": 512, "operations": 16384},
                      "whole": {"items": 2048, "operations": 65536}}},
                  aliases=[], records=[], testers=testers, externals=[], logicCertificates=[],
                  issuerEffects=[], handlerObservations=[])
    return dict(version=18, operators=[], annotations={}, inputs=[identity | fields])

def write(name, obj):
    path = out / name
    path.write_text(json.dumps(obj))
    return path

builtins = write("builtins.json", dict(version=9, inputs=[identity | {
    key: [] for key in ("prims", "effects", "resources", "dataDecls", "summaries", "statePure",
                          "supplementalData", "supplementalPrims", "effKinds", "valKinds",
                          "admitsR", "valContents", "opaqueNames")
}]))
stdlib = write("stdlib.json", dict(version=9, inputs=[identity | dict(functions=[], impls=[])]))
ret_unit = {"ret": {"value": {"const": {"value": "unit"}}}}
callee = definition("callee (fn:0)", ["path"], [variable], "unit", ret_unit)

for label, effects in [("omitted", []), ("declared", [fixed])]:
    caller = definition("caller (fn:1)", [], effects,
                        {"call": {"callee": {"funName": fn}, "args": [], "labels": [], "positions": []}},
                        {"app": {"callee": {"fnRef": fn}, "args": []}})
    src = write(f"{label}.json", corpus([callee, caller], []))
    dst = out / f"{label}-report.json"
    result = subprocess.run([binary, src, builtins, stdlib, "r50", "support", dst], capture_output=True, text=True)
    assert result.returncode == 0, (label, result.returncode, result.stdout, result.stderr)
    report = json.loads(dst.read_text())
    assert report["definitions"] == 2 and report["result"] == {"ok": True}, report
    assert variable in report["atoms"] and (fixed in report["atoms"]) == bool(effects), report
    print(f"{label}: rc=0, definitions=2, variable=true, fixed={str(bool(effects)).lower()}, ok=true")

ordinary = definition("ordinary (fn:0)", [], [], "unit", ret_unit)
src = write("shadow.json", corpus([ordinary], [{"function": "fn:0", "constructor": "Option.Some"}]))
dst = out / "shadow-report.json"
result = subprocess.run([binary, src, builtins, stdlib, "r50", "support", dst], capture_output=True, text=True)
assert result.returncode == 0, (result.returncode, result.stdout, result.stderr)
report = json.loads(dst.read_text())
assert report["definitions"] == 1 and report["result"] == {"ok": True}, report
print("shadow: rc=0, definitions=1, ok=true")
```

</details>

## 正規名での準備の再現コード

以下を `<tmp>/ProbeCheck.lean` に写す。基準版には、末尾の `#guard` 4 件を外して同じ入力を渡す。

<details>
<summary>ProbeCheck.lean</summary>

```lean
import Benitoite.Exchange.CheckInput

open Lean Benitoite.Exchange
open Benitoite.Exchange.CheckInput

namespace R50L06iProbe

def header (ranges : List Benitoite.Scope.Domain.Kind := []) (effects : Eff := []) : Header :=
  { tparams := [], neffs := 0, effParams := [], names := [], params := [],
    ret := .base "Unit", eff := effects, rangeParams := ranges }

def definition (name : String) (head : Header) (body : Block) : Definition :=
  let source : SurfaceDef := {
    package := "root", coverageView := [], header := head, body, dictParams := [],
    implementation := none, method := none, supers := [] }
  let core : CoreDef := { header := head, body := .ret (.const .unit), lambdaEffects := [], supers := [] }
  ⟨name, Json.mkObj [], .inScope source core⟩

def pathRange : Benitoite.Release.Refinement.RangeIx := .fixed (.absolute (.path (.tree ["data"])))

def input (declaresEffect : Bool := false) : Input :=
  { group := "r50", name := "support", excluded := [], dataTypes := [], constants := [],
    ops := [], effects := [], primOps := [], classes := [], impls := [], issuerEffects := [],
    scopeAcceptance := Json.null, handlerObservations := [],
    definitions := [
      definition "callee (fn:0)" (header [.path] [.name "ProbeEffect" (.rvar 0)]) (.last .unit),
      definition "caller (fn:1)" (header [] (if declaresEffect then [.name "ProbeEffect" pathRange] else [])) (.last (.call (.funName "fn:0" [] [] [pathRange]) [] [] []))] }

def builtins : BuiltinInput :=
  { group := (input false).group, name := (input false).name, prims := [], effects := [], resources := [],
    dataDecls := [], summaries := [], statePure := [], supplementalData := [], supplementalPrims := [],
    effKinds := [], valKinds := [], admitsR := [], valContents := [] }

def stdlib : StdlibInput := { group := (input false).group, name := (input false).name, functions := [], impls := [] }

def closedRangeSupport : Except String (Bool × Bool × Bool) := do
  let p ← prepareCanonical (input false) builtins stdlib []
  let some d := p.materials.program.defs "fn:1" | throw "missing caller"
  let .last (.call (.funName "fn:0" [] [] [ix]) [] [] .nil) := d.body
    | throw "unexpected caller body"
  unless ix == pathRange do throw "wrong range"
  return (p.input.formation.atoms.contains (.name "ProbeEffect" (.rvar 0)),
    p.input.formation.atoms.contains (.name "ProbeEffect" pathRange),
    (checkCanonical (input false) builtins stdlib []).isOk)

theorem head_support_requires_range_image
    (q : Benitoite.Release.Refinement.Surface.CheckFormation.Input)
    (B : Benitoite.Release.Refinement.Builtins)
    (h : Benitoite.Release.Refinement.Surface.CheckArguments.HeadInputsSupport q B
       (.funName "fn:0" [] [] [pathRange]))
    (present : Benitoite.Release.Refinement.Atom.name "ProbeEffect" (.rvar 0) ∈ q.atoms) :
    Benitoite.Release.Refinement.Atom.name "ProbeEffect" pathRange ∈ q.atoms :=
  h.2.2 _ rfl _ present

def shadow : Input := { (input false) with
  definitions := [definition "callee (fn:0)" (header []) (.last .unit)]
  testers := [⟨"fn:0", "Option.Some"⟩] }

def testerShadow : Except String Bool := do
  let entry ← checkCanonical shadow builtins stdlib []
  let p := entry.val.materials.program
  return (p.defs "fn:0").isSome && p.testers "fn:0" == some "Option.Some"

theorem shadow_prevents_wellFormed
    (p : Benitoite.Release.Refinement.Surface.Program) (d : Benitoite.Release.Refinement.Surface.Def)
    (defined : p.defs "fn:0" = some d) (tester : p.testers "fn:0" = some "Option.Some") :
    ¬ p.WellFormed := by
  intro wf
  have absent := (wf.testers "fn:0" "Option.Some" tester).1
  rw [defined] at absent
  cases absent

def checkOmittedEffect : Except String Unit :=
  (checkCanonical (input false) builtins stdlib []).map (fun _ => ())

theorem finite_effect_observation {atoms : List Benitoite.Release.Refinement.Atom}
    {other : Benitoite.Release.Refinement.Atom} (missing : other ∉ atoms) :
    ∃ (left right : Benitoite.Release.Refinement.Eff),
      (∀ a ∈ atoms, left.atoms a = right.atoms a) ∧
      left.Support (· ∈ atoms) ∧ ¬ right.Support (· ∈ atoms) := by
  let left : Benitoite.Release.Refinement.Eff := ⟨fun _ => false, []⟩
  let right : Benitoite.Release.Refinement.Eff := ⟨fun a => decide (a = other), []⟩
  refine ⟨left, right, ?_, ⟨?_, trivial⟩, ?_⟩
  · intro a ha
    have different : a ≠ other := fun h => missing (h ▸ ha)
    simp [left, right, Benitoite.Release.Refinement.Eff.atoms, different]
  · intro a ha
    cases ha
  · intro supported
    exact missing (supported.1 other (decide_eq_true rfl))

#eval closedRangeSupport
#eval checkOmittedEffect
#print axioms finite_effect_observation
#eval (checkCanonical (input true) builtins stdlib []).isOk
#eval testerShadow
#print axioms head_support_requires_range_image
#print axioms shadow_prevents_wellFormed

#guard match closedRangeSupport with
  | .ok (hasVariable, hasFixed, accepted) => hasVariable && hasFixed && !accepted
  | .error _ => false

#guard (checkCanonical (input true) builtins stdlib []).isOk

#guard match checkOmittedEffect with
  | .ok _ => false
  | .error message =>
    (message.splitOn "path := [0, 1, 1]").length == 2 &&
      (message.splitOn "ErrorKind.rejected").length == 2

#guard match testerShadow with
  | .ok _ => false
  | .error message => message == "tester name overlaps a program definition or accessor"

end R50L06iProbe
```

</details>

<details>
<summary>Axioms.lean</summary>

```lean
import Benitoite.Exchange.CheckInput

open Lean Elab Command

#print axioms Benitoite.Exchange.CheckInput.Parts.prepared
#print axioms Benitoite.Exchange.CheckInput.prepareCanonical
#print axioms Benitoite.Exchange.CheckInput.checkCanonical
#print axioms Benitoite.Exchange.CheckInput.prepareCanonical_names
#print axioms Benitoite.Exchange.CheckInput.prepareCanonical_signature_support
#print axioms Benitoite.Exchange.CheckInput.prepareCanonical_tester_names

run_cmd
  let mod := `Benitoite.Exchange.CheckInput
  let names : List Name := [
    `Benitoite.Exchange.CheckInput.closedFunctionRanges,
    `Benitoite.Exchange.CheckInput.canonicalAtomsFor,
    `Benitoite.Exchange.CheckInput.resolveImpl,
    `Benitoite.Exchange.CheckInput.resolveMaterials,
    `Benitoite.Exchange.CheckInput.parts_transfer_names,
    `Benitoite.Exchange.CheckInput.parts_transfer_impl_names,
    `Benitoite.Exchange.CheckInput.parts_def_signature_support,
    `Benitoite.Exchange.CheckInput.parts_impl_lookup,
    `Benitoite.Exchange.CheckInput.parts_impl_target_support,
    `Benitoite.Exchange.CheckInput.formedDictionary,
    `Benitoite.Exchange.CheckInput.formedDictionaries,
    `Benitoite.Exchange.CheckInput.formedSupers,
    `Benitoite.Exchange.CheckInput.ImplMaterialSupport,
    `Benitoite.Exchange.CheckInput.TesterNamesFree,
    `Benitoite.Exchange.CheckInput.checkTesterNames,
    `Benitoite.Exchange.CheckInput.CheckedParts,
    `Benitoite.Exchange.CheckInput.prepareCheckedParts]
  for name in names do
    let id := mkIdent (mkPrivateNameCore mod name)
    elabCommand (← `(command| #print axioms $id:ident))
```

</details>

<details>
<summary>SignatureFormation.lean</summary>

```lean
import Benitoite.Exchange.CheckInput

namespace Benitoite.Release.Refinement.Surface

namespace R50L06iSignatureFormation

def checkSignature (q : CheckFormation.Input) (P : Refinement.Program)
    (ks : List Scope.Domain.Kind) (C : TypeCtx) (ne : Nat) (t : Tel) : Bool :=
  CheckAdmissible.rowsTelCheck q.atoms ne t &&
    (OpenRangeFormationCheck.tel q.atoms ks.length t &&
      (CheckFormation.kindTy q P (TypeCtx.kinds C) (.dependentFn t) .value &&
        CheckOpenFormation.annotation q ks P C [] [] (.dependentFn t)))

theorem checkSignature_sound {q P ks C ne t}
    (hq : q.Sound P) (ht : t.Support (· ∈ q.atoms)) (h : checkSignature q P ks C ne t = true) :
    SignatureScopedR P ks C ne t := by
  simp only [checkSignature, Bool.and_eq_true] at h
  have rows := (CheckAdmissible.rowsTelCheck_spec ne t ht).mp h.1
  have ranges := OpenRangeFormationCheck.tel_sound ht h.2.1
  have kind := CheckFormation.kindTy_sound hq.ctors h.2.2.1
  have annotation := CheckOpenFormation.annotation_sound (a := .dependentFn t) hq (Check.CtxSupport.empty _) ht h.2.2.2
  exact ⟨⟨annotation.wf, rows, ranges⟩, rows, kind, annotation⟩

end R50L06iSignatureFormation
end Benitoite.Release.Refinement.Surface

#print axioms Benitoite.Release.Refinement.Surface.R50L06iSignatureFormation.checkSignature_sound
```

</details>

## 続き

継続の基準 B_WORK は `bbfc0100337e5b48c8310c76bce426d252cd50d3`、ブランチは `m014/r50-l.06i` である。

### 固定範囲の呼び出しに対する Rust の判定

前回の Lean の入力は、引数のない関数参照に固定範囲の列を直接与えていた。利用者が呼び出しに範囲の列を直接書く構文はない。 `callee["/data/**"]()` は角括弧の位置で E0201 となり、`callee()` は範囲を決める引数がないので、呼び出し元が同じ範囲を宣言しても E0519 となった。

利用者が書ける対照では、`callee` に `Scope.PathIn[R]` の引数を置き、`caller` の引数型 `Scope.PathIn["/data/**"]` から `R` を決める。呼び出し元がエフェクトを省いた両例は E0501 で拒否され、明示した両例は受理された。 `callee` の本体が純粋な前回に近い形でも、処理系は宣言した潜在効果を呼び出し元で要求した。この対照で前回の Lean の変更による P1 の不一致は確認されなかった。

`<repo>` で `rtk proxy cargo build --offline --locked -p benitoite` を実行した。終了 0 で、`` Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 56s `` が出た。下記のソースを `<tmp>` に置き、そのディレクトリで各入力に `rtk proxy "$R50_BIN" check "$R50_CASE.bnt"` を実行した。 `R50_BIN` は `<repo>/target/debug/benitoite` である。

| `R50_CASE` | 終了 | 診断の行 |
|---|---:|---|
| `pure-omitted` | 2 | `` error[E0501]: this function performs `File.Read["/data/**"]` but does not declare it ``。呼び出し位置は `pure-omitted.bnt:9:10` |
| `pure-declared` | 0 | 診断なし |
| `omitted` | 2 | `` error[E0501]: this function performs `File.Read["/data/**"]` but does not declare it ``。呼び出し位置は `omitted.bnt:9:10` |
| `declared` | 0 | 診断なし |
| `no-witness` | 2 | `` error[E0519]: effect `callee` is not covered by one surrounding atom (notCovered) ``。呼び出し位置は `no-witness.bnt:8:10` |
| `explicit-range` | 2 | `` error[E0201]: expected a newline or the end of the block, found `[` ``。角括弧は `explicit-range.bnt:8:16` |

<details>
<summary>Rust の再現入力</summary>

`pure-omitted.bnt` は次のとおりである。

```benitoite
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File

function callee[range R: path](path: Scope.PathIn[R]) -> Unit uses File.Read[R]
  return ()
end function

function caller(path: Scope.PathIn["/data/**"]) -> Unit
  return callee(path: path)
end function

function main() -> Unit
  return ()
end function
```

`pure-declared.bnt` は `caller` の署名に `uses File.Read["/data/**"]` を加える。 `omitted.bnt` と `declared.bnt` は、それぞれ上の二つの入力で `callee` と `caller` の戻り値型を `Result[String, IOError]` にし、`callee` の本体を `return File.readTextIn(path: path)` に置き換える。

`no-witness.bnt` は次のとおりである。

```benitoite
import Benitoite.Unofficial.IO.File

function callee[range R: path]() -> Unit uses File.Read[R]
  return ()
end function

function caller() -> Unit uses File.Read["/data/**"]
  return callee()
end function

function main() -> Unit
  return ()
end function
```

`explicit-range.bnt` は `return callee()` を `return callee["/data/**"]()` に置き換える。

</details>

一時再現は、固定範囲の関数の潜在効果が呼び出し元で要求される契約を調べる。具体化後の効果を見落として呼び出し元の宣言なしで受理した場合に検出できる。既存の `refinement_domains.rs` の固定範囲の対照は覆わない範囲を宣言した場合と、引数なしで範囲を決められない場合を扱う。今回の対照では、範囲を決められる呼び出し元から宣言そのものを省く。本番 CLI の入口を用いた。

### 表層の整形式を妨げる入力

型クラス `class:0` に、型・値パラメータを持たず、戻り値型が `tvar 1` のメソッド `meth:0` を置く。他の宣言からこのクラスを参照せず、通常の `Unit` 関数を一つ置く。クラスの型を表す束縛だけがあるので、メソッドの戻り値型で使える型変数は `tvar 0` である。対照では戻り値型だけを `tvar 0` に置き換える。

`ClassEntry.convert` はメソッドの署名の支持を作る。型変数の支持には束縛の上限が含まれない。 `CheckTables.checkPreparedProgram` は変性、効果の所属、関数と実装の本体を検査する。実装も呼び出しもないクラスのメソッド署名はそこで検査されない。一方、`Surface.Program.WellFormed.types.classes` は、使われていないクラスにも `MethSig.Scoped` を要求する。この入力の `Ty.WF` の条件は `1 < 1` となる。本体の変換で支持を引き継いでも、ここで要求される整形式の証拠は得られない。

下記の一時ファイル `UnformedClass.lean` で、corpus 19 の `V19.readCorpus`、`normalizeV19`、`checkCanonical` を順に実行した。標準名を参照しない入力なので、読取と正規化には検査用のカタログを渡した。`checkCanonical` には同じ入力識別子の型付き sidecar を渡した。出力の組は、準備後のメソッドの型変数の上限と戻り値の変数番号である。通常の関数を一件含み、準備後のクラスとメソッドを読み取れた場合に限って組を返す。

`formal/` で、指定の包みを `LAKE_LOCK_DIR=<共有ロック>`、担当名を `codex-r50`、引数を `env lean -M 12288 <tmp>/UnformedClass.lean` として実行した。最終実行は終了 0 で、次の行が出た。

```text
Except.ok (1, 0)
Except.ok (1, 1)
'R50L06iContinuation.unused_method_outside_scope' depends on axioms: [propext, Classical.choice, Quot.sound]
[lake-locked] wait=0s run=1s rc=0
```

`unused_method_outside_scope` は、準備後の表にこの署名が残っているなら、その表層プログラムが `WellFormed` を満たせないことを証明する。`checkCanonical` は `prepareCanonical` とその後の検査がともに成功したときに `ok` を返すので、この反例は検査の成功を前提に加えても残る。

<details>
<summary>Lean の再現入力と反例の証明</summary>

```lean
import Benitoite.Exchange.CheckInput

namespace R50L06iContinuation
open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput

def header (ret : Ty) : Header :=
  { tparams := [], neffs := 0, effParams := [], names := [], params := [], ret, eff := [] }

def input (ret : Ty) : Input :=
  let head := header (.base "Unit")
  let surface : SurfaceDef := {
    package := "root", coverageView := [], header := head, body := .last .unit,
    dictParams := [], implementation := none, method := none, supers := [] }
  let core : CoreDef := { header := head, body := .ret (.const .unit), lambdaEffects := [], supers := [] }
  { group := "r50", name := "unformed", excluded := [], dataTypes := [], constants := [],
    ops := [], effects := [], primOps := [], impls := [], issuerEffects := [],
    scopeAcceptance := toJson (⟨[], [], ⟨⟨1, 1⟩, ⟨1, 1⟩⟩⟩ : ScopeAcceptanceEntry),
    handlerObservations := [],
    definitions := [⟨"ordinary (fn:0)", Json.mkObj [], .inScope surface core⟩],
    classes := [{name := "class:0", methods := [⟨"meth:0", header ret⟩], supers := []}] }

def builtins : BuiltinInput :=
  { group := "r50", name := "unformed", prims := [], effects := [], resources := [],
    dataDecls := [], summaries := [], statePure := [], supplementalData := [], supplementalPrims := [],
    effKinds := [], valKinds := [], admitsR := [], valContents := [] }

def stdlib : StdlibInput := { group := "r50", name := "unformed", functions := [], impls := [] }

open Benitoite.Release.Refinement.StandardStatic in
def catalog : Catalog :=
  { identity := ⟨2, "probe", String.ofList (List.replicate 64 'a')⟩,
    primitives := [], operators := [], operations := [], effects := [],
    failure := ⟨"Failure.Fail", "Failure.raise"⟩, effectAliases := [],
    dataTypes := [], opaqueTypes := [], aliases := [], constants := [],
    functions := coreFunctions, classes := [], implementations := [], outside := [] }

def readInput (index : Nat) : Except String Input := do
  let source := input (.tvar index)
  let document := Json.mkObj [("version", toJson (19 : Nat)),
    ("standardTable", toJson catalog.identity), ("inputs", toJson [source])]
  let decoded ← V19.readCorpus catalog.identity document
  let [decodedInput] := decoded.inputs | throw "wrong number of corpus inputs"
  let refs : V19.StdlibInput := ⟨source.group, source.name, [], [], []⟩
  normalizeV19 catalog decodedInput refs

/-- 空のクラスを用いた成功や段そのものの誤りと区別して、材料に残った変数番号を読む。 -/
def observed (index : Nat) : Except String (Nat × Nat) := do
  let checked ← checkCanonical (← readInput index) builtins stdlib []
  let some cls := checked.val.materials.program.classes "class:0" | throw "missing class"
  let some sig := cls.methods "meth:0" | throw "missing method"
  unless sig.params.isEmpty do throw "expected no parameters"
  let .tvar i := sig.ret | throw "wrong result type"
  return (sig.tparams.length + 1, i)

#eval observed 0
#eval observed 1
#guard match observed 0, observed 1 with
  | .ok (bound0, index0), .ok (bound1, index1) =>
      bound0 == 1 && index0 == 0 && bound1 == 1 && index1 == 1
  | _, _ => false

open Benitoite.Release.Refinement in
theorem unused_method_outside_scope {p : Surface.Program} {c : ClassDecl} {sg : MethSig} {i : Nat}
    (owner : p.classes "class:0" = some c) (method : c.methods "meth:0" = some sg)
    (noParams : sg.params = []) (result : sg.ret = .tvar i)
    (outside : sg.tparams.length + 1 ≤ i) :
    ¬ p.WellFormed := by
  intro formed
  have signatureScoped : sg.Scoped p.declarations.core c.argumentKind :=
    formed.types.classes "class:0" c owner "meth:0" sg method
  have resultWF := signatureScoped.2.1.1
  have tel : sg.tel = .done (.tvar i) sg.eff := by
    cases names : sg.names <;> simp [MethSig.tel, noParams, result, names, signatureTel]
  have inside : i < (sg.tparams ++ [⟨{}, c.argumentKind⟩] : TypeCtx).length := by
    change (Benitoite.Release.Refinement.Ty.dependentFn sg.tel).WF _ _ _ at resultWF
    rw [tel] at resultWF
    exact resultWF.1
  exact (Nat.not_lt_of_ge outside) (by simpa using inside)

#print axioms unused_method_outside_scope
end R50L06iContinuation
```

</details>

この一時再現の契約は、正規名の準備に成功した同じ表層プログラムの整形式である。未使用のクラスの署名から束縛の上限の検査が漏れると、整形式であり得ない署名が準備と検査を通る。既存の名前と支持の検査はこの上限を調べないため、結果型の変数番号だけが違う二入力を用いた。新版の読取・正規化・検査を通し、準備後の表を観測した。期待する変数番号と上限はメソッドの束縛から先に決めた。恒久試験の追加はない。

### 継続の完了条件と検査

| 条件 | 結果 |
|---|---|
| 固定範囲の呼び出しの対照 | 局所検査済み。Rust はエフェクトの省略を E0501 で拒否し、宣言した形を受理した |
| 定義と実装の名前の全件性、定義の依存列と実装の対象・親辞書の支持 | 基準版で証明済み。上の完了条件と A-L の記録を参照 |
| 述語解決後の本体とメソッドの `BlockSupport` | 未実施。表層の整形式と受理範囲の条件が両立しないことを確認した時点で、変換と証明の編集を止めた |
| 表層の `Program.WellFormed` と `prepareCanonical_support` | 未実施。`checkCanonical` が受理する反例で `Program.WellFormed` が成り立たない |
| 既定の Lean ビルド | `formal/` で同じ包みの引数を `build` として実行。`Build completed successfully (2588 jobs).`、`[lake-locked] wait=0s run=1s rc=0`。ログの `rg -n '\bsorry(Ax)?\b'` は該当 0 行、終了 1 |
| A-L | 一時ファイルの反例の定理の出力を上に記録した。本番の定義の追加はなく、基準版の監査対象に差分はない |
| `git diff --check` | 終了 0、出力なし |
| 作業末の work、sandbox 外の試験、別機の実行、全比較 | 未実施。取りまとめの担当 |

指定の Rust 差分の検査を実行した。`grep` は終了 1、該当 0 行であった。Rust ファイルに差分がないため、clippy と統合試験は未実施である。

```sh
git diff bbfc0100337e5b48c8310c76bce426d252cd50d3 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### 編集の範囲の追加

継続で編集したファイルは `results.md` のみである。`formal/` と `crates/benitoite/` に変更はない。R50.08c の編集先と重なる箇所はない。

### 計画からのずれと申し送り

受理範囲を保ったまま `prepareCanonical` の成功から表層の整形式を導く条件は、この反例で満たせない。メソッド署名の形成で不正な変数番号を拒否するには、受理範囲を変更する判断が要る。既存の受理範囲を保つ場合は、整形式の言明に必要な前提と、その前提を実入口のどこから得るかの決定が要る。本体の支持を引き継ぐ変更で解消できるのは `BlockSupport` の側である。

## 続き（三回目）

基準 B_WORK は `78ad9eb15bf0cce27be1a69f3ce0dc85b430b3cf`、ブランチは `m014/r50-l.06i` である。

### 表層の整形式と Rust の書き出し

`Surface.Program.WellFormed` は、型・操作・クラス・外部の宣言表と、表層の通常関数・実装・取得関数・判定関数を検査する。型の宣言表の `defs` と `impls` は定義により空である。表層の通常関数と実装の条件は、それぞれ表層の `defs` と `impls` にある。 [表層の整形式](../../../../../formal/Benitoite/Release/Refinement/Surface/Theorems.lean#L83)・[核の宣言表](../../../../../formal/Benitoite/Release/Refinement/Surface/Basic.lean#L407)・[核の整形式](../../../../../formal/Benitoite/Release/Refinement/ProgramWellFormed.lean#L75)

| 欄 | 基準の準備から得られる条件と不足する条件 | Rust の局所対照・書き手の根拠 |
|---|---|---|
| `types.defs`・`types.impls` | `Declarations.core` は常に空の lookup を返す | 本体を別の欄で照合する |
| `types.cons` | 変性の検査は、欄の注釈の形成・kind、metadata がある場合の引数数を確かめる。構成子を持つ型全体の arity、および欄の行変数と範囲変数の閉性の証拠が要る | `empty-data` は E0411、引数を省いた `constructor-arity` は E0426、data の効果パラメータの `data-effect` は E0216。いずれも型付きの出力はない。閉じた効果を持つ欄の `record-callback` は受理し、取得関数が 1 件出る |
| `types.ops` | 名前、辞書の添字上限、操作自身の効果、範囲の列を `OpEntry.toRelease` が検査する。辞書引数の先頭の列と、依存列全体の有効範囲・kind・注釈の証拠が要る | `operation-scope` の範囲変数 0 と `operation-dict` の `[["class:43",0]]` を書き出した。後者では先頭の引数の型も `dict class:43 (tvar 0)` である。未束縛の範囲を使う `operation-unbound` は E0520、高カインドの操作の `operation-ctor` は E0510 |
| `types.classes` | 署名の支持と名前を検査する。前回の反例のとおり、使われないメソッドも `MethSig.Scoped` を要する | `unbound` は E0301 で宣言を出さない。`class-bound` はクラスの変数 0、`method-bound` はメソッドの変数 0 とクラスの変数 1 を出す。`method-effect` は行と範囲の変数 0 と追加辞書を出す。精密な結果型も加えた `method-rich` は CLI が受理したが、現行の書き手は型検査の署名と核の署名の一致を検査するアサーションで停止した |
| `types.metadata` | 変性列の長さと構成子の引数数は変性の証拠から得られる。制約と公開境界の型の四名前空間・kind・注釈が要る | 書き手は制約を同じ宣言のパラメータ位置から作り、公開境界を空列で出す。構成子の arity、metadata の arity と変性列は同じ `AdtDef` の型パラメータ数を使う。 [data の書き出し](../../../../../crates/benitoite/tests/desugar_export/builtins.rs#L850) |
| `types.external` | `checkExternals` により、宣言鍵・型の arity・関数の署名を検査する。検査結果として得る `ExternalWF` の証拠を準備値まで保持する処理が要る | 今回の対照で外部宣言の採否は未実施。旧 Rust の書き出しは外部関数を除外する。新版の書き出しは R50.10 の担当である |
| `defs` | 名前と依存列の支持は準備済み。実入口の本体検査は名前・kind・注釈・行を読む。準備成功からの署名の有効範囲と、述語解決後の本体の `Block.Scoped` が要る | `def-unbound` は E0301。上の正例では `main` が 1 件出る。本体全体の四名前空間の照合は未実施 |
| `impls` | 実装対象と親辞書の支持を準備する。残る条件は辞書の型変数の上限、実装対象の有効範囲・注釈、辞書型の kind・注釈、親辞書と各メソッドの本体の有効範囲である | `implementation-generic` は受理し、実装の対象に一つの束縛と型変数 0、メソッドの本体 1 件が出る。`impl-unbound` は E0301。親辞書とメソッド本体の全条件の照合は未実施 |
| `accessors` | 一意の名前、欄の位置、元の構成子署名は検査する。生成した署名の形成、パターンの型と網羅性、結果の欄型、観測の事実の形成を要する | `record-dependent` は 2 件、`record-callback` は 1 件を出す。書き手は型検査の record の唯一の構成子と欄の束縛を使う。 [取得関数の書き出し](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L4028) |
| `testers` | 通常関数と取得関数との名前の非衝突は証明済み。生成した署名の形成と構成子のパターンの型付けを要する | `tester-variant` は `fn:46/con:43:0` と `fn:47/con:43:1` を出す。書き手は名前解決の tester の束縛を鍵にする。 [判定関数の書き出し](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L878) |

`<repo>` で各対照に `target/debug/benitoite check "$T/$case.bnt"` を実行した。表の受理は終了 0、E で始まる診断のある対照は終了 2 である。`T` は一時ディレクトリである。書き出しでは、既存の統合試験の `export` を、同じ基準で作った Rust ライブラリに結び、`R50_SOURCE="$T/$case.bnt" R50_OUTPUT="$T/$case.json" "$T/export-probe" user_exchange_probe --exact` で呼んだ。`method-rich` の書き出しは終了 101、`` assertion `left == right` failed `` であり、他の書き出しは終了 0 である。Rust CLI が拒否した全 8 件では `excluded` に該当診断が 1 件入り、`classes` と `definitions` はともに 0 件だった。 [書き出しの入口](../../../../../crates/benitoite/tests/desugar_export.rs#L398)・[クラスと実装の書き出し](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L5324)

### 一時検査と test-audit

| 問い | 対照で確かめること |
|---|---|
| 守る契約 | 正規名での準備から得る整形式のために追加する検査が、Rust が作る正しい宣言を拒否しないこと。未束縛の変数や欠けた arity は Rust の型付き出力に入らないこと |
| 捕まえる退行 | 署名の束縛を一つずらす、操作の辞書を見落とす、record の取得関数を一般の関数として扱い欄の証拠を失う、または Rust の拒否を空の成功として数える |
| 既存の試験との差 | 前回の Lean の反例は直接作った署名を読み、Rust がその署名を出すかを確かめていない。今回は実ソースの型検査と書き手で照合した |
| 試験用の差し込み口 | 不要。実 CLI と既存の統合試験の書き手を一時ファイルから呼んだ。恒久試験の追加はない |

### 変更と完了条件

| 項目 | この時点の状態 |
|---|---|
| 定義・実装・メソッド・親辞書の名前の全件性 | 既存の `prepareCanonical_names` が同じ準備値について証明する |
| 表層の `WellFormed.types` | `prepareCanonical_types` で証明した。構成子、操作、クラス、metadata、外部の形成を準備の証拠として保持する |
| 取得関数と判定関数の形成 | 準備中に生成した署名とパターンを照合する。取得関数では網羅性と欄の観測の事実も照合する。述語解決後の宣言に、この証拠を移す処理が既定ビルドを通った |
| `DefSupport`・`ImplSupport` | 依存列、実装対象、親辞書の支持は既存の `prepareCanonical_signature_support` で証明済み。定義とメソッドの `BlockSupport` は未完了 |
| `Program.WellFormed` 全体と `prepareCanonical_support` | 本体・実装の有効範囲と支持を結ぶ作業が残る |

変更ファイルは [CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean)、[CheckDeclarationBase.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean)、本記録である。前回のクラス署名の検査を引き継いだ。変更は指定された編集範囲内である。

### Lean の局所検査

`<repo>/formal` で、指定のロックディレクトリと包みをそれぞれ `R50_LOCK_DIR` と `R50_LOCKED_LAKE` として使った。以下の `L` は `env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50` を表す。既定ビルドには `lakefile.toml` の `-M 12288` が適用される。

| コマンド | 終了と出力 |
|---|---|
| `L build Benitoite.Exchange.CheckInput`（前回の差分） | 終了 0、`Build completed successfully (1055 jobs).`、`[lake-locked] wait=0s run=1s rc=0` |
| `L build Benitoite.Exchange.CheckInput`（三回目の差分、初回） | 終了 1、`[lake-locked] wait=900s run=61s rc=1`。構成子と metadata の証明で `base.formation` と構成子一覧を持つ `q.formation` の指定、取得関数の facts の名前空間、組み込み署名の支持の引数を修正した |
| 同じ部分ビルド（再実行） | 終了 1、`[lake-locked] wait=136s run=35s rc=1`。残った `` Invalid field `bind` `` を `Check.CtxSupport.bind` の明示呼び出しに直した |
| `L build` | 終了 0、`Build completed successfully (2588 jobs).`、`[lake-locked] wait=0s run=794s rc=0`。ログの `rg -n '\bsorry(Ax)?\b'` は終了 1、該当 0 行 |
| `L env lean -M 12288 "$T/RenameSupport.lean"` | 終了 0、`[lake-locked] wait=180s run=2s rc=0`。照合の束縛の改名が本体の支持を保つ補題を一時ファイルで証明した。再帰する補題を簡約器に一括して渡す代わりに、各構成子の子を明示して適用し、`sizeOf` の減少を示した |
| `L env lean -M 12288 --run "$T/Verify.lean" <9 入力>`（初回） | 終了 1、`[lake-locked] wait=321s run=1s rc=1`。先行する `#guard` は `Except.ok (1, 0)` と `Except.error "invalid class method signature"` を照合した。非公開名の数値の節をコマンドに直接書いて構文エラーが出たため、`mkPrivateNameCore` で構成する形に直した |
| `git diff --check 78ad9eb15bf0cce27be1a69f3ce0dc85b430b3cf` | 終了 0、出力なし |

指定の Rust 差分検査は終了 1、該当 0 行であった。

```sh
git diff 78ad9eb15bf0cce27be1a69f3ce0dc85b430b3cf -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

作業末の work、sandbox 外の試験、別機の実行、全比較は未実施であり、取りまとめの担当である。Rust のファイルへの差分は 0 件であり、Rust の clippy と統合試験の全件実行は未実施である。RSS は未取得（計画上の非採取）である。別作業木がロックを保持していた時間は上表の待ち時間に含む。


`Verify.lean` の再実行では、宣言の対照用の一時入力に含めた data 名と、各本体の coverage view の data 名をそろえた。元の交換 JSON は保管し、局所の対照では対象の宣言と必要な型だけを準備へ渡した。試行 2 は終了 1、9 件とも `unknown coverage view type` であり、試行 3 は終了 0 であった。件数は順に定義・クラス・操作・取得関数・判定関数・実装である。期待件数は元のソースの宣言から固定した。

```text
Except.ok (1, 0)
Except.error "invalid class method signature"
class-bound-local.json: (1, (1, (0, (0, (0, 0)))))
method-bound-local.json: (1, (1, (0, (0, (0, 0)))))
method-effect-local.json: (1, (2, (0, (0, (0, 0)))))
operation-scope-local.json: (1, (0, (1, (0, (0, 0)))))
operation-dict-local.json: (1, (1, (1, (0, (0, 0)))))
record-dependent-local.json: (1, (0, (0, (2, (0, 0)))))
record-callback-local.json: (1, (0, (0, (1, (0, 0)))))
tester-variant-local.json: (1, (0, (0, (0, (2, 0)))))
implementation-generic-local.json: (1, (1, (0, (1, (0, 1)))))
declaration cases: 9, mismatches: 0
[lake-locked] wait=0s run=1s rc=0
```

### A-L の公理

`L env lean -M 12288 --run "$T/Verify.lean" <9 入力>` の `#print axioms` の出力である。

```text
'R50L06iContinuation.unused_method_outside_scope' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckDeclarations.typeScopedCheck' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckDeclarations.typeScopedCheck_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckDeclarations.signatureScopedCheck' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckDeclarations.signatureScopedCheck_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_names' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_signature_support' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_tester_names' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_types' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_data' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkClassScopes' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkConstructorScopes' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkOperationScopes' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.metadataTypes' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.formedMetadata' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkMetadataScopes' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.generatedDataSupport' depends on axioms: [propext,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkGeneratedSignature' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkTester' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkAccessor' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkRows' depends on axioms: [propext,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkGeneratedFunctions' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.DeclarationFormation' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.CheckedParts' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

## 続き（四回目）

基準 B_WORK は `aa0b3b9d6ecac7fa5acfff48d0d5fe653f2122b5`、ブランチは `m014/r50-l.06i` である。着手時の既定ビルドは終了 0 で、`Build completed successfully (2588 jobs).`、`[lake-locked] wait=0s run=1s rc=0` と出力した。

### 辞書付き呼び出しの引数型と `WellFormed.defs`

引数の篩が先行する仮引数を参照する辞書付き呼び出しを調べた。下の入力と、`upper: Integer{x | lower <= x}` を `upper: Integer` に替えた対照は、ともに Rust の `check` を通った。既存の書き手は両方を除外 0 件で出力した。

```text
trait Marker[T]
  function mark(item: T) -> Unit
end trait

implement Marker[Integer]
  function mark(item: Integer) -> Unit
    ()
  end function
end implement

function bound[T: Marker](item: T, lower: Integer, upper: Integer{x | lower <= x}) -> Integer
  return upper
end function

function main() -> Unit
  bind _ <- bound(item: 1, lower: 0, upper: 1)
  ()
end function
```

書き手は `main` の `funDicts.params[2]` を `Integer{x | lower <= x}` の篩として出力し、`lower` を値変数 1、篩で束縛した `x` を値変数 0 で表す。比較した対照では第三引数の注釈は `Integer` である。 [辞書付きの名前の書き出し](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L2127)

`Expr.Scoped` の `funDicts` 行は、各仮引数の注釈に呼び出し元と同じ値変数の上限を使う。`main` の呼び出し位置では上限は 0 である。篩自身の束縛を加えると `lower` について `1 < 1` が必要になる。 [表層の有効範囲](../../../../../formal/Benitoite/Release/Refinement/Surface/Scoped.lean#L35)・[核の型の有効範囲](../../../../../formal/Benitoite/Release/Refinement/Context.lean#L254)

`main` の `funDicts` から読み取った名前と仮引数の注釈は次のとおりである。実引数の位置は両入力とも `[0, 1, 2]` である。

```json
{
  "name": "fn:46",
  "names": ["item", "lower", "upper"],
  "params": [
    {"base": {"name": "Integer"}},
    {"base": {"name": "Integer"}},
    {"refined": {"base": {"base": {"name": "Integer"}}, "predicate": {"le": {"left": {"var": {"index": 1}}, "right": {"var": {"index": 0}}}}}}
  ]
}
```

### 一時検査の作成時の関門

| 問い | 答え |
|---|---|
| 守る契約 | Rust が受理して書き出した辞書付き呼び出しが、先行する仮引数への参照を保ったまま表層の整形式を満たせること |
| 検出する退行 | 呼び出しの仮引数型を、先行する仮引数の束縛を加えずに検査し、正しい呼び出しを準備で拒否する |
| 既存の試験との差 | 三回目の対照は宣言の署名、取得関数と判定関数の形成を確かめた。今回の対照は同じ辞書付き呼び出しの第三仮引数の型だけを変え、本体の形成条件を調べた |
| 試験専用の差し込み口 | 不要。実 CLI、既存の書き手、表層の変換と公開の準備を使った。恒久試験は追加していない |

### Rust の局所検査

`<repo>` で、上の入力と対照を `<tmp>` の `dependent-dictionary.bnt`、`plain-dictionary.bnt` として実行した。 `R50_TMP` は一時ディレクトリで、`R50_EXPORT_PROBE` は二回目の調査で既存の `export` を呼ぶ一時実行器である。

```sh
rtk proxy target/debug/benitoite check "$R50_TMP/$R50_CASE.bnt"
rtk proxy env R50_SOURCE="$R50_TMP/$R50_CASE.bnt" R50_OUTPUT="$R50_TMP/$R50_CASE.json" \
  "$R50_EXPORT_PROBE" user_exchange_probe --exact
```

CLI は各入力で終了 0、診断なし。書き手は各入力で終了 0、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 83 filtered out` で、出力の `excluded` は空列であった。

| 出力 | バイト数 | SHA-256 |
|---|---:|---|
| `dependent-dictionary.json` | 261594 | `15ff19b7aa8d7b50744d66e5fedf364d141131d99518d006e3df91bfdc0893d0` |
| `plain-dictionary.json` | 259647 | `e2422823325b9a271c091c86fcccd20cab453e9a7abd4f4098db9d4b776dbd49` |

## 続き（五回目、Claude）

基準 B_WORK は `9f801d59f0d740269c7dda114fd928982a1f4c97`、ブランチは `m014/r50-l.06i` である。担当は設計者の指示（2026-11-22）で Codex から Claude に替わった。

### 着手時の既定ビルド

`<repo>/formal` で包みの引数を `build` として実行した。終了 0、`Build completed successfully (2588 jobs).`、`[lake-locked] wait=322s run=1s rc=0` である。四回目の最後の変更（記録だけで、Lean の差分はない）は既定ビルドを通る。

### 進め方

本体の支持（`BlockSupport`）は、本体を変換した後の値からは判定できない。効果の所属が `Atom → Bool` の関数であり、`Convert` の本体の変換（`Block.toSurface`）は `partial def` で中身を証明に使えないためである。そこで、正規名の準備に限り、本体と定数を支持の証拠とともに形成する変換（`Exchange/BodyFormation.lean`、三回目の一時ファイルを基にした）を使う。形成した証拠を、照合の束縛の改名、検査器の表から述語の行を加えた表への移送、内部の述語の解決の三段で、準備した本体まで運ぶ。

### 進み 1: 支持を運ぶ三つの補題

| ファイル | 内容 | 局所の検査 |
|---|---|---|
| [SourceRename.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/SourceRename.lean) | 末尾の節に `block_support_preserved`・`expr_support_preserved` を足した。改名の前後で `BlockSupport`・`ExprSupport` は同値である。三回目の一時ファイル（`RenameSupport.lean`）の証明を写した。非公開の改名の関数を読むので同じファイルに置き、`CheckSource` を取り込んだ（`CheckSource` は `SourceRename` に依存しない） | `env lean -M 12288 Benitoite/Release/Refinement/Surface/SourceRename.lean`、終了 0、`[lake-locked] wait=0s run=2s rc=0` |
| [BodyFormation.lean](../../../../../formal/Benitoite/Exchange/BodyFormation.lean)（新規） | 本体・定数・辞書を `Convert` の変換と同じ構文へ変換し、`BlockSupport` の証拠を返す `formedBlock`・`constantCache`。三回目の一時ファイルを基にし、範囲の列が空の関数の呼出しで像の検査を省く分岐、改名の補題の利用、符号なしの整数のリテラルの検査の順（`unsignedValue` の後に幅）を `Convert` にそろえた | 依存の作り直し（`build Benitoite.Exchange.CheckSupport …`、1030 jobs、`run=847s rc=0`）の後、`env lean -M 12288`、終了 0 |
| [CheckSourcePreparation.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSourcePreparation.lean)（新規） | `blockSupport_transport`（原子の一覧が等しく、新しい表の署名が元の表の署名か範囲の像を支持する署名なら、支持は移る）、`resolveBlockWith_support`（呼出し一つの解決が支持を保てば本体の解決も保つ）、`PredicateProjectionCalls.resolveCall_support`・`resolveBlock_support` | 初回は二件の誤り（原子の等式の書き換えが効かない、照合の腕の見張りの `match` で核の型の不一致）。等式を `▸` で移し、見張りと `die` の文言を構成子で場合分けした。三回目で終了 0、`[lake-locked] wait=1177s run=7s rc=0` |

`Convert` の本体の変換は `partial def` なので、形成した本体が従来の変換と同じ構文であることは証明していない。両者は構成子ごとに同じ変換と同じ検査を同じ順で行う。違いは、正規名の入口で範囲の像と効果の原子の一覧への所属を確かめる拒否が増えることと、見出しと本体の拒否の文言の順である。

## 続き（六回目、Claude）

基準 B_WORK は `ff451915be56104d21b7ac212828cc299f4970ce`、ブランチは `m014/r50-l.06i` である。設計者の指示（2026-11-22）により、Lean は `<repo>/formal` で `remote-lake.sh claude-r50 <lake の引数>`、処理系は `remote-run.sh claude-r50 '<コマンド>'` で別機に送って走らせた。手元ではビルドも試験も走らせていない。以下の表の `L` は前者の包みを表す。

### 着手時の既定ビルド

五回目の最後の変更は未検査だった。`L build` は終了 1 で、`Benitoite.Exchange.CheckInput` だけが失敗した（`[remote-lake] sync=1s run=4001s rc=1`。別機の写しが古い基準から増分でビルドしたため長い）。この実行の途中で `remote-run.sh` が作業木を同じ写しへ送ったので、`CheckInput` は六回目の進み 2・3 の編集を含む版で検査された。誤りは次の四種である。

| 誤り | 原因と修正 |
|---|---|
| `Unknown identifier MethName` | 名前空間 `Benitoite.Exchange` では解決しない。`Benitoite.Release.MethName` と書いた |
| `parts_resolved_support` 他の `Block` の型の不一致 | `Block` が交換の `Benitoite.Exchange.Block` に解決した。表層の `Benitoite.Release.Refinement.Surface.Block` と書いた |
| `blockSupport_transport rfl …` の型の不一致 | `rfl` を先に繰り上げて二つの検査の入力を一つに単一化した。`q₁`・`B₁`・`q₂`・`B₂` を名前付きの引数で渡した |
| 本体の形成の結果の支持の型の不一致 | do 記法の分岐の中では、文脈の欄 `formation`・`builtins` と `base` の欄が定義で一致すると判定されなかった。分岐の外で `rfl` の等式 `contextFormation`・`contextBuiltins` を置き、`▸` で移した。文脈は非公開の関数 `bodyContextOf` で作る |

併せて、五回目の `parts_impl_methods_support` の未使用の simp の引数 `ImplMaterial.decl` を外した。

### 進み 2: 関数の名前と署名の有効範囲（`WellFormed.defs` の第 1・2 欄）

非公開の `checkDefScopes` を加えた。正規名の準備で、利用者の各関数について `NamesWF d.coreNames d.coreParams` と既存の `CheckDeclarations.signatureScopedCheck`（行・範囲・kind・注釈）を検査し、その健全性から `SignatureScopedR` を得る。証拠を `DeclarationFormation.defs` に置き、述語の解決の後の材料へ移した（解決は本体だけを替える）。 [関数の署名の検査](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L1485)

本体の検査 `CheckDeclarations.checkDef` も、同じ名前の整形式・行・kind・注釈を照合する。したがって、検査器が受理する宣言の範囲は狭まらない。拒否の位置が準備に早まり、文言が `invalid function declaration scope` になる。下の `ProbeScopes.lean` で確かめた。範囲変数を束縛しない型変数を引数型に置いた入力は、準備と実入口でこの文言で拒否される。対照の `Unit` の引数は両方で受理される。処理系はこの形を E0301 で拒否し、型付きの出力を出さない（三回目の表の `def-unbound`）。

### 進み 3: 実装の見出しの有効範囲（`ImplDecl.Scoped` のメソッドの本体以外の欄）

非公開の `ImplHeadScoped` は、`ImplDecl.Scoped` の七つの欄からメソッドの本体の欄を除いた六つの欄を持つ。辞書の型変数の上限、対象の四名前空間、対象と辞書の型の注釈、辞書の型の kind、上位の辞書の有効範囲である。`checkImplScopes` がこれらを検査する。上位の辞書の有効範囲（`Surface.DictEv.Scoped`）には有限の検査がなかったので、相互再帰の `dictScopedCheck`・`dictsScopedCheck` と健全性の証明を加えた。上位の辞書の型の支持は、準備で作る `ImplMaterialSupport` の正規名の欄から渡す。 [実装の見出しの検査](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L1553)

実装の検査 `checkImpl` も、対象の kind・辞書の型の注釈・上位の辞書の型付けを照合する。標準の実装の上位の辞書は `impl` の空の引数列なので、有効範囲は自明に成り立つ。

### 進み 4: `prepareCanonical_support` と `prepareCanonical_wellFormed`

五回目に書いた `prepareCanonical_support`・`checkCanonical_support` と、述語の解決の後の本体の支持（`parts_resolved_support`・`parts_def_support`・`parts_impl_methods_support`）が既定ビルドを通った。同じ準備値について、名前の全件性（`CheckTables.NamesComplete`・`CheckAccept.NamesComplete`・`ImplNamesComplete`）、`DefSupport`（依存列と述語を解決した本体の支持）、`ImplSupport`（対象・メソッドの本体・上位の辞書）を得る。 [準備からの支持](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L2492)

`prepareCanonical_wellFormed` の前提を、関数の本体の `Block.Scoped` と、実装のメソッドの本体の `Block.Scoped` だけに絞った。型・操作・クラス・外部の宣言表、関数の名前と署名、実装の見出しと上位の辞書、取得関数、判定関数の欄は、準備から得る。 [準備からの整形式](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L2515)

### 本体の有効範囲で止めた理由

本体の `Block.Scoped` を準備で検査すると、処理系が受理して交換に書き出す形を拒否する。依頼の条件に従い、この条件は拒否に加えずに止めた。

四回目の辞書付き呼び出しの入力（`bound(item: T, lower: Integer, upper: Integer{x | lower <= x})` を `main` から呼ぶ）を、別機の処理系で再び検査した。

| 入力 | `benitoite check` の終了 | 診断 |
|---|---:|---|
| `dependent-dictionary` | 0 | なし |
| `plain-dictionary`（第三引数を `Integer` にした対照） | 0 | なし |

`remote-run.sh claude-r50 '…'` で下の台本を送り、`[remote-run] sync=2s run=97s rc=0` であった。書き手は `funDicts` の `params` を、呼び出す関数の型 `Ty::Fn` の各引数から作る。依存列の中の番号のまま書くので、第三引数の篩では `lower` が値変数 1 になる（四回目の記録の JSON）。 [辞書付きの名前の書き出し](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L2126)

表層の `Expr.Scoped` の `funDicts` 行は、`params` を呼び出し元の値変数の上限 `nv` で平らに読む（`scopedTypes nr nt ne nv ps`）。核の `Ty.fn` の形成も、引数の列を同じ上限で平らに読む。型付けの規則 `E_FunDicts` は注釈 `Ty.Annotation D.core C Γ (.fn names ps r ε)` を要求するので、その形成が要る。下の `DependentDictionary.lean` で、この列について三つの否定を証明した。呼び出し元の値変数が 0 個の位置で、`Ty.fn` の形成、`E_FunDicts` の注釈、`funDicts` の有効範囲は、いずれも成り立たない。 [表層の有効範囲](../../../../../formal/Benitoite/Release/Refinement/Surface/Scoped.lean#L35)・[核の形成](../../../../../formal/Benitoite/Release/Refinement/Context.lean#L245)・[型付けの規則](../../../../../formal/Benitoite/Release/Refinement/Surface/Rules.lean#L340)

したがって、この入力は今の Lean の実入口でも型付けで拒否される。本体の有効範囲を準備で検査しても、この入力の採否は変わらない。ただし、処理系が受理する形を Lean が拒否する差は、有効範囲を加える前から残っている。他の構文で、有効範囲が型付けより厳しい箇所がないことも確かめていない。本体の有効範囲を準備から得るには、次のどちらかの判断が要る。

- `funDicts`・`methName`・`opDicts` の仮引数の列を依存列として読むよう、表層の `Expr.Scoped`・`Ty.fn` の形成・`E_FunDicts` の注釈を改める。主な定理の前提と型付けの規則が変わるので、この単位の編集の範囲を超える。
- 今の定義のまま本体の有効範囲の検査を準備に加え、全 Rust 受理入力で新しい拒否がないことを全比較で確かめる。辞書付き呼び出しの依存列の差は、別の項目として扱う。

### 完了条件と検査

| 条件 | 結果 |
|---|---|
| 名前の全件性 | 完了。`prepareCanonical_support` の第 1・2 欄と実装の `ImplNamesComplete` |
| `DefSupport` | 完了。依存列と、述語を解決した本体の `BlockSupport` |
| `ImplSupport` | 完了。対象、述語を解決したメソッドの本体、上位の辞書 |
| 述語の解決の後の `BlockSupport` | 完了。`parts_resolved_support`（改名・表の移送・述語の解決の三段で証拠を運ぶ） |
| `prepareCanonical_support` | 完了。実入口の `checkCanonical_support` も同じ欄を得る |
| 表層の `Program.WellFormed` | 一部。関数と実装のメソッドの本体の `Block.Scoped` を除く全ての欄を準備から得る。本体の有効範囲は前提に残した（上の理由） |

| コマンド | 終了と出力 |
|---|---|
| `L build`（着手時） | 終了 1。`✖ [2503/2592] Building Benitoite.Exchange.CheckInput`、`sync=1s run=4001s rc=1`。誤りは上表 |
| `L env lean -M 12288 Benitoite/Exchange/CheckInput.lean`（一回目） | 終了 1、残り二件。`host-wait=625s`、`run=684s` |
| 同じ（二回目、`pp.explicit` を一時的に付けた） | 終了 1、残り二件。`run=37s` |
| 同じ（三回目） | 終了 0、警告 1 件（未使用の simp の引数。外した）。`run=42s` |
| `L build`（最終） | 終了 0、`Build completed successfully (2592 jobs).`、`sync=0s run=51s rc=0`。ログの `rg -n '\bsorry(Ax)?\b'` は該当 0 行 |
| `L env lean -M 12288 <tmp>/ProbeScopes.lean` | 終了 0。出力は `Except.ok ()`、`Except.ok ()`、`Except.error "invalid function declaration scope"` が二行。`#guard` 3 件が通った |
| `L env lean -M 12288 <tmp>/DependentDictionary.lean` | 初回は `BaseTy` の名前空間の誤りで終了 1。直した後は終了 0 |
| `L env lean -M 12288 <tmp>/Axioms6.lean` | 終了 0。公理は後掲 |
| `git diff --check ff451915be56104d21b7ac212828cc299f4970ce` | 終了 0、出力なし |

指定の Rust 差分の検査は `grep` が終了 1、該当 0 行であった。Rust のファイルに差分はないので、clippy と統合試験は走らせていない。作業末の work、全比較、独立レビューは取りまとめの担当であり、未実施である。最大常駐量は未取得（計画上の非採取）である。

```sh
git diff ff451915be56104d21b7ac212828cc299f4970ce -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### A-L の公理

`Axioms6.lean` の出力を一行ずつに詰めた。全て許可された三公理の範囲にあり、`sorryAx` は 0 件である。`DependentDictionary.lean` の `fn_not_annotation`・`funDicts_not_scoped` も `[propext, Classical.choice, Quot.sound]` である。

```text
Benitoite.Exchange.CheckInput.prepareCanonical: [propext, Classical.choice, Quot.sound]
Benitoite.Exchange.CheckInput.checkCanonical: [propext, Classical.choice, Quot.sound]
Benitoite.Exchange.CheckInput.prepareCanonical_support: [propext, Classical.choice, Quot.sound]
Benitoite.Exchange.CheckInput.checkCanonical_support: [propext, Classical.choice, Quot.sound]
Benitoite.Exchange.CheckInput.prepareCanonical_wellFormed: [propext, Classical.choice, Quot.sound]
Benitoite.Exchange.CheckInput.prepareCanonical_types: [propext, Classical.choice, Quot.sound]
Benitoite.Exchange.CheckInput.prepareCanonical_names: [propext, Classical.choice, Quot.sound]
Benitoite.Exchange.BodyFormation.formedBlock: [propext, Classical.choice, Quot.sound]
Benitoite.Exchange.BodyFormation.constantCache: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.SourceRename.block_support_preserved: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.SourceRename.expr_support_preserved: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.CheckSource.blockSupport_transport: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.PredicateCalls.resolveBlockWith_support: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.PredicateProjectionCalls.resolveCall_support: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.PredicateProjectionCalls.resolveBlock_support: [propext, Classical.choice, Quot.sound]
（非公開）CheckInput.checkDefScopes・dictScopedCheck・dictScopedCheck_sound・dictsScopedCheck_sound・typesScopedCheck_sound・ImplHeadScoped・checkImplScopes・BodiesSupport・bodyContextOf・parts_signatures・parts_resolved_support・parts_def_support・parts_impl_methods_support・DeclarationFormation・CheckedParts・prepareCheckedParts: いずれも [propext, Classical.choice, Quot.sound]
```

### 一時検査の作成時の関門

恒久の試験は加えていない。一時の検査の四つの問いへの答えである。

| 問い | `ProbeScopes.lean` | `DependentDictionary.lean` と処理系の対照 |
|---|---|---|
| 守る契約 | 正規名の準備が、関数の署名の有効範囲を本体と別に検査し、整形式の証拠を準備値に残す | 本体の有効範囲を準備に加える前に、処理系が受理して書き出す形を Lean の定義が受け付けるかを知る |
| 捕まえる退行 | 署名の検査を外して範囲外の型変数を通す。または正しい署名まで断る | 処理系の受理を確かめずに、書き出しに現れる依存列を拒否に加える |
| 既存の試験との違い | 三回目の対照はクラスの署名と生成関数を調べた。今回は利用者の関数の署名の一行だけを変える | 四回目は処理系の受理と書き出しを調べた。今回は Lean の三つの定義がその列を断ることを証明した |
| 試験専用の差し込み口 | 不要。公開の `prepareCanonical`・`checkCanonical` を呼ぶ | 不要。実 CLI と定義そのものを使う |

### 編集の範囲の追加

六回目に編集したのは `formal/Benitoite/Exchange/CheckInput.lean` と本記録だけである。`CheckSupport.lean`・`CheckDeclarationBase.lean` は変えていない。五回目に範囲の外で足した `Exchange/BodyFormation.lean`（新規）、`Surface/CheckSourcePreparation.lean`（新規）、`Surface/SourceRename.lean` の末尾の節は、今回の既定ビルドで初めて検査が通った。本体の形成を `CheckInput` から分けたのは、`Convert` と `FormationTypes` の import の循環を避けるためである。

### 計画からのずれと申し送り

- 表層の `Program.WellFormed` の本体の有効範囲は未完了である。上の二つの判断のどちらを採るかを取りまとめに諮る。採否が決まるまで、`prepareCanonical_wellFormed` は本体の `Block.Scoped` を前提に取る。
- 準備に加えた二つの拒否（`invalid function declaration scope`・`invalid implementation declaration scope`）と、五回目の正規名の本体の形成（`BodyFormation`）は、処理系が受理する入力を新しく断らないことを全比較で確かめていない。`BodyFormation.formedBlock` は `partial def` なので、従来の `Block.toSurface` と同じ構文を返すことも証明していない。範囲の像と効果の原子の所属を確かめる拒否が増えている。
- 辞書付き呼び出しの依存する仮引数の列は、処理系が受理し、Lean の型付けが拒否する。今の全比較の既知差の一覧にない。項目として扱うかを取りまとめが判断する。
- `CheckInput.lean` の準備の関数に `checkDefScopes`・`checkImplScopes` の呼び出しと `DeclarationFormation` の二つの欄を足した。L.06j・L.06k・R50.08c に申し送る。

<details>
<summary>ProbeScopes.lean</summary>

```lean
import Benitoite.Exchange.CheckInput

open Lean Benitoite.Exchange
open Benitoite.Exchange.CheckInput

/-! 正規名の準備が、関数の署名の有効範囲を本体と別に検査することを確かめる。正例は同じ形の署名を受理する。 -/
namespace R50L06iScopes

def header (params : List Ty) (names : List String) : Header :=
  { tparams := [], neffs := 0, effParams := [], names, params, ret := .base "Unit", eff := [] }

def definition (name : String) (head : Header) : Definition :=
  let source : SurfaceDef := {
    package := "root", coverageView := [], header := head, body := .last .unit, dictParams := [],
    implementation := none, method := none, supers := [] }
  let core : CoreDef := { header := head, body := .ret (.const .unit), lambdaEffects := [], supers := [] }
  ⟨name, Json.mkObj [], .inScope source core⟩

def input (params : List Ty) : Input :=
  { group := "r50", name := "scopes", excluded := [], dataTypes := [], constants := [],
    ops := [], effects := [], primOps := [], classes := [], impls := [], issuerEffects := [],
    scopeAcceptance := Json.null, handlerObservations := [],
    definitions := [definition "f (fn:0)" (header params (params.map fun _ => "x"))] }

def builtins : BuiltinInput :=
  { group := "r50", name := "scopes", prims := [], effects := [], resources := [],
    dataDecls := [], summaries := [], statePure := [], supplementalData := [], supplementalPrims := [],
    effKinds := [], valKinds := [], admitsR := [], valContents := [] }

def stdlib : StdlibInput := { group := "r50", name := "scopes", functions := [], impls := [] }

def prepared (params : List Ty) : Except String Unit :=
  (prepareCanonical (input params) builtins stdlib []).map fun _ => ()

def checked (params : List Ty) : Except String Unit :=
  (checkCanonical (input params) builtins stdlib []).map fun _ => ()

#eval prepared [.base "Unit"]
#eval checked [.base "Unit"]
#eval prepared [.tvar 0]
#eval checked [.tvar 0]

#guard (prepared [.base "Unit"]).isOk && (checked [.base "Unit"]).isOk
#guard match prepared [.tvar 0] with
  | .ok _ => false
  | .error message => message == "invalid function declaration scope"
#guard match checked [.tvar 0] with
  | .ok _ => false
  | .error message => message == "invalid function declaration scope"

end R50L06iScopes
```

</details>

<details>
<summary>DependentDictionary.lean</summary>

```lean
import Benitoite.Exchange.CheckInput

/-! Rust が受理して書き出す辞書付き呼び出しの依存する仮引数の列（第三引数の篩が第二引数を参照する）を、
表層の有効範囲と型付けの注釈が受け付けないことを確かめる。 -/

namespace R50L06iDependentDictionary
open Benitoite.Release.Refinement

/-- `bound(item: T, lower: Integer, upper: Integer{x | lower <= x})` の書き出しの仮引数の型。篩の中で
`lower` は値変数 1、篩の束縛 `x` は値変数 0 である。 -/
def params (int : Benitoite.Release.BaseTy) : List Ty :=
  [.base int, .base int, .refined (.base int) (.le (.var 1) (.var 0))]

/-- 呼び出し元の値変数が 0 個の位置（`main`）では、依存する列を平らに読む `Ty.fn` の形成は成り立たない。 -/
theorem fn_not_wf (int : Benitoite.Release.BaseTy) (names : List String) (r : Ty) (e : Eff) (nr nt : Nat) :
    ¬ (Ty.fn names (params int) r e).WF nr nt 0 := by
  intro h
  have third := h.2.1.2.2.1
  have pred := third.2.1
  simp [Pred.WF, Pred.VarsIn, Term.VarsIn] at pred

/-- 型付けの規則 `E_FunDicts` が要求する注釈も成り立たない。 -/
theorem fn_not_annotation (int : Benitoite.Release.BaseTy) (names : List String) (r : Ty) (e : Eff) (P : Program) (C : TypeCtx) :
    ¬ Ty.Annotation P C [] (.fn names (params int) r e) :=
  fun h => fn_not_wf int names r e 0 C.length h.wf

/-- 表層の `funDicts` の有効範囲も、同じ列を呼び出し元の値変数の上限で読むので成り立たない。 -/
theorem funDicts_not_scoped (int : Benitoite.Release.BaseTy) f ts es ds names rs (nt ne : Nat) :
    ¬ (Surface.Expr.funDicts f ts es ds names (params int) rs).Scoped nt ne 0 := by
  intro h
  have types := h.2.2.2.2.1
  have third := types.2.2.1
  have pred := third.1.2.1
  simp [Pred.WF, Pred.VarsIn, Term.VarsIn] at pred

#print axioms fn_not_annotation
#print axioms funDicts_not_scoped
end R50L06iDependentDictionary
```

</details>

<details>
<summary>処理系の対照の台本（別機で実行）</summary>

```sh
set -u
T=$(mktemp -d)
cat > "$T/dependent-dictionary.bnt" <<'BNT'
trait Marker[T]
  function mark(item: T) -> Unit
end trait

implement Marker[Integer]
  function mark(item: Integer) -> Unit
    ()
  end function
end implement

function bound[T: Marker](item: T, lower: Integer, upper: Integer{x | lower <= x}) -> Integer
  return upper
end function

function main() -> Unit
  bind _ <- bound(item: 1, lower: 0, upper: 1)
  ()
end function
BNT
sed 's/upper: Integer{x | lower <= x}/upper: Integer/' "$T/dependent-dictionary.bnt" > "$T/plain-dictionary.bnt"
cargo build -q -p benitoite 2>&1 | tail -3
for c in dependent-dictionary plain-dictionary; do
  target/debug/benitoite check "$T/$c.bnt"; echo "$c: exit=$?"
done
rm -rf "$T"
```

</details>
