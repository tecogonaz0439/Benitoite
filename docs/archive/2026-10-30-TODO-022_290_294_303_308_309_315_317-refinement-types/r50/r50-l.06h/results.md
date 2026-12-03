# R50-L.06h の結果

基準は `m014/r50-l.06h` の `128c252ee9e73adbac141dbd24a98f4eb85d377a` である。

## 編集

- [Refined.lean](../../../../../formal/Benitoite/Exchange/Refined.lean) に、文書の種別と期待する版を指定して検査する共通関数を置いた。
- [Version.lean](../../../../../formal/Benitoite/Exchange/Version.lean) に、corpus 19 の入力、stdlib table 10 の参照行、および三文書の版と標準表識別子を読む関数を置いた。識別子の三欄を、読者が渡した値と個別に照合する。
- [CanonicalNames.lean](../../../../../formal/Benitoite/Exchange/CanonicalNames.lean) で、入力内の鍵を種別ごとに検査し、本文と期待する核に同じ対応を適用する。実装からクラスを引き、メソッドと super の本体鍵を宣言順で照合する。
- [CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean) の `normalizeV19` で、入力固有の宣言との衝突を拒否し、本文、発行、ハンドラの観測をまとめて正規化する。報告に使う定義名、位置、Rust の観測値を保持する。

## 完了条件

| 項目 | 結果 |
|---|---|
| corpus 19・table 10 の版と表識別子 | corpus 19 と stdlib table 10 を復号した。builtins table 10 はヘッダーを検査する。新版の関数は、版違い、識別子の不一致、不正な digest、stdlib の必須欄の欠落を拒否する。 |
| 鍵と本体・観測の正規化 | カタログを受け取る局所入口を実装した。通常と精密の本体鍵を区別し、表層・期待する核・観測に対応を適用する。 |
| 種別・所有者・衝突 | 誤った種別、別実装の本体、欠けた super、重複する参照、入力固有の関数への上書き、正規化後の観測の重複を拒否する。 |
| 新版の実入口 | 未実施。builtins table 10 の行の復号、カタログの供給元、引数付き不透明型の正規形について、下記の確認が残る。 |

## 検査

`<repo>/formal` で次の形で実行した。 `r50_lake` は指定の `lake-locked.sh`、`LAKE_LOCK_DIR` は指定の共有ロックディレクトリである。 `r50_toolchain_bin` は `elan which lake` が返す Lean 4.34.1 のディレクトリである。

```sh
export PATH="$r50_toolchain_bin:$PATH"
export LAKE_LOCK_DIR
"$r50_lake" codex-r50 build
"$r50_lake" codex-r50 env lean -M 12288 <tmp>/V19Probe.lean
```

| 検査 | 結果 |
|---|---|
| 既定ビルド | 終了0。下記のとおり2,586ジョブ。 |
| 版・必須欄・種別・所有者・衝突・本体と観測 | `V19Probe.lean` は終了0。正例2件、拒否の診断を照合した負例16件。 |
| A-L | 公開の定義と非公開の補助を合わせて29件。出力に含まれる公理は `propext`、`Classical.choice`、`Quot.sound` の範囲である。 |
| `rg -n 'declaration uses .sorry.\|sorryAx' <tmp>/build-verified.log <tmp>/probe-verified.log` | 終了1、該当0行。 |

```text
Build completed successfully (2586 jobs).
[lake-locked] wait=0s run=26s rc=0
versions 19/10: Except.ok true
corpus 17: Except.error "unsupported corpus exchange version: 17; regenerate with version 19"
corpus 18: Except.error "unsupported corpus exchange version: 18; regenerate with version 19"
builtins 8: Except.error "unsupported builtins exchange version: 8; regenerate with version 10"
builtins 9: Except.error "unsupported builtins exchange version: 9; regenerate with version 10"
wrong revision: Except.error "stdlib standard table identity mismatch"
wrong profile: Except.error "stdlib standard table identity mismatch"
wrong digest: Except.error "stdlib standard table identity mismatch"
invalid digest: Except.error "standard table digest must be 64 lowercase hexadecimal digits"
missing standardRefs: Except.error "missing exchange field: standardRefs"
wrong kind: Except.error "standard reference kind mismatch: Option"
wrong owner: Except.error "standard implementation member ownership or order mismatch: impl:1"
missing super: Except.error "standard implementation member ownership or order mismatch: impl:1"
parameterized opaque: Except.error "parameterized standard opaque name has no canonical application: Task"
duplicate ref: Except.error "duplicate standard reference"
shadows body: Except.error "input declaration overlaps standard key: fn:1"
observation collision after aliases: Except.error "duplicate canonical handler observation"
bodies, observations, and source names: Except.ok true
[lake-locked] wait=0s run=4s rc=0
```

最初の増分ビルドは、elan の shim を使う PATH で実行した。約7分経過しても出力がなかったため、その実行を中断した（終了130）。 `ps` は `operation not permitted` となった（sandbox の既知の失敗）。中断した実行のロックを所有者の記録で照合して片付け、導入済みのツールチェーンの実行ファイルを PATH の先頭に置いて再実行した。再実行で見つかった Lean の予約語と修飾名の誤りを修正した。

Rust の追加行を調べる指定のコマンドは、終了1、該当0行であった。 `git diff --check 128c252ee9e73adbac141dbd24a98f4eb85d377a` は終了0、出力なしであった。

```sh
git diff 128c252ee9e73adbac141dbd24a98f4eb85d377a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 試験の作成時の関門

リポジトリで実行する試験の追加は0件である。下記の局所検査は一時ファイルを使った。

| 局所検査 | 守る境界 | 検出する退行 | 既存の試験で届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| 版・表識別子・必須欄 | corpus 19 と table 10 の読取境界 | 旧版、異なる構成、崩れた digest、参照列の欠落を受ける | 基準の読取例は corpus 18 と table 9 を使う | 不要。版19の読取関数を直接呼ぶ |
| 種別・所有者・衝突 | stdlib の参照行とカタログおよび入力固有の宣言の照合 | 別種別や別実装へ解決する、super を欠いたまま受ける、本体の束縛を上書きする | 基準の例は署名を含む旧表を使い、新版の参照行を読まない | 不要。新版の参照行を復号し、合意済みのカタログ型を使う |
| 本文・期待する核・観測 | 同じ入力を正規化した後の本文と観測 | 通常と精密の鍵を混同する、片側の名前だけを写す、観測の元の定義名や位置を変える、別名による重複を見逃す | 基準の例に、新版の標準参照を本文と観測へ同時に適用する経路がない | 不要。カタログを受け取る正規化関数の戻り値を固定した鍵と照合する |

## 計画との差と申し送り

基準にある `StandardStatic.Catalog` は型と既存列の再利用の定義までである。カタログを受け取る局所入口を設けた。基準を対象に `git grep -n -F ': Catalog' 128c252ee9e73adbac141dbd24a98f4eb85d377a -- 'formal/*.lean'` を実行したところ、`validateResourceCatalog`、`Catalog.dataInfo`、`Catalog.effectMembers` の3行であった。いずれも引数としてカタログを受け取る。対象内全件のカタログの生成と接続は [再設計](../r50-l.06/redesign.md) の後続単位に従う。

[C7](../signatures.md#c7-型パラメータdata標準表) は stdlib table 10 の各行の必須欄を定める。builtins table 10 については、従来の行から取り除く標準の情報を定める一方、残る入力固有の欄の必須集合が基準の文書からは一意に決まらない。また、基準の処理系は `Task[T]` などの型引数を `opaque.name` の文字列内に持つ。宣言の正規鍵だけへの書き換えでは型引数が失われるため、該当する標準参照は診断を返す。型引数を保持する表現を確定してから接続する。 `SurfaceCheck/Main.lean` と `SurfaceCheck/Batch.lean` の接続は未実施である。

作業末の work、sandbox 外の試験、別機での実行、全比較、独立レビューは未実施である。書き手との接続は R50.08c、旧版の読取経路と fixture の撤去は R50-L.06al/am の割り当てである。

## A-L の出力

```text
'Benitoite.Exchange.Refined.readExpectedVersion' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.Refined.readVersion' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.readHeader' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.CorpusDocument' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.readCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.readStdlib' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.StdlibInput.canonicalNames' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CanonicalNames.V19.Names' does not depend on any axioms
'Benitoite.Exchange.CanonicalNames.V19.Names.find?' does not depend on any axioms
'Benitoite.Exchange.CanonicalNames.V19.Names.resolveOne' depends on axioms: [propext]
'Benitoite.Exchange.CanonicalNames.V19.catalogNames' does not depend on any axioms
'Benitoite.Exchange.CanonicalNames.V19.makeNames' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CanonicalNames.V19.Names.rewriteInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.normalizeV19' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.V19.numberedKey' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.V19.nameKinds' does not depend on any axioms
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.V19.bindingsKinds' does not depend on any axioms
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.V19.checkOpaqueBinding' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.V19.addName' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.V19.rewriteString' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.V19.rewritePair' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.V19.nameFieldKinds' does not depend on any axioms
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.V19.childrenContext' does not depend on any axioms
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.V19.rewrite' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.rejectV19Collisions' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.Version.0.Benitoite.Exchange.V19.readIdentity' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.Version.0.Benitoite.Exchange.V19.readRef' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.Version.0.Benitoite.Exchange.V19.readFunctionRef' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.Version.0.Benitoite.Exchange.V19.readImplRef' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

## 局所検査の再現

次のコードを `<tmp>/V19Probe.lean` に置く。ここで使うカタログは参照の照合と正規化を試す局所入力である。

<details>
<summary>V19Probe.lean</summary>

```lean
import Benitoite.Exchange.CheckInput

namespace V19Probe
open Lean Benitoite.Exchange
open Benitoite.Release.Refinement.StandardStatic

private def identity : Identity := ⟨2, "probe", String.ofList (List.replicate 64 'a')⟩

private def sig : Signature := ⟨[], [], [], [], [], .base .unit, [], [], none⟩
private def table : Catalog where
  identity
  primitives := []
  operators := []
  operations := [("Probe.emit", ⟨sig, "Probe.Effect", .top⟩)]
  effects := [("Probe.Effect", ⟨["Probe.emit"], [], .top, none⟩)]
  failure := ⟨"Failure.Fail", "Failure.raise"⟩
  effectAliases := []
  dataTypes := [("Option", ⟨"Option", false, false, ⟨1, [.covariant], [], []⟩,
    [("Option.None", ⟨[], none, [], none⟩)]⟩)]
  opaqueTypes := [("Task", ⟨1, false, none, none⟩)]
  aliases := []
  constants := []
  functions := coreFunctions
  classes := [("Probe.Cls", ⟨.value, [("Probe.Cls.method", sig)], ["Probe.Parent"]⟩),
    ("Probe.Parent", ⟨.value, [], []⟩)]
  implementations := [
    ("Probe.Impl", ⟨⟨[], [], "Probe.Cls", .base .unit⟩,
      [⟨"Probe.Cls.method", "Probe.Impl.method", [], .empty⟩],
      [⟨"Probe.Parent", "Probe.Impl.parent", .local 0⟩]⟩),
    ("Probe.Other", ⟨⟨[], [], "Probe.Cls", .base .integer⟩,
      [⟨"Probe.Cls.method", "Probe.Other.method", [], .empty⟩],
      [⟨"Probe.Parent", "Probe.Other.parent", .local 0⟩]⟩)]
  outside := []

private def impl : V19.ImplRef :=
  ⟨"impl:1", ⟨"Probe.Impl", "Probe.Cls", [("meth:4", "Probe.Impl.method")],
    [("class:5", "Probe.Impl.parent")]⟩⟩

private def refs : V19.StdlibInput :=
  ⟨"probe", "one", [⟨"fn:103", "%List.map.ordinary"⟩, ⟨"fn:9001", "%List.map.refined"⟩], [impl],
    [⟨.data, ("data:2", "Option")⟩, ⟨.constructor, ("con:2:0", "Option.None")⟩,
      ⟨.effect, ("effect:3", "Probe.Effect")⟩, ⟨.operation, ("op:4", "Probe.emit")⟩]⟩

private def root (version : Nat) (id : Identity) (inputs : List Json) : Json :=
  Json.mkObj [("version", toJson version), ("standardTable", toJson id), ("inputs", toJson inputs)]

private def report (label : String) (check : Except String Bool) (expected : Except String Bool) :
    IO Unit := do
  let agrees := match check, expected with
    | .ok a, .ok b => a == b
    | .error a, .error b => a == b
    | _, _ => false
  if !agrees then throw (IO.userError s!"{label}: expected {repr expected}, got {repr check}")
  IO.println s!"{label}: {repr check}"

private def form (f con eff operation : String) : Input :=
  let header : Header := ⟨[], [], 0, [], [], [], .base "Unit", [], [], none⟩
  let body := Block.last (.handleE (.last (.funName f [] [] []))
    [.mk (.user operation) 0 0 (.last (.nullCon con [])) 0 none 0])
  let core := Comp.app (.fnRef f [] [] []) []
  let scope : Scope := .inScope ⟨"main", [], header, body, [], none, none, []⟩ ⟨header, core, [], []⟩
  let acceptance : ScopeAcceptanceEntry := ⟨[], [], ⟨⟨1, 1⟩, ⟨1, 1⟩⟩⟩
  { dataTypes := [], group := "probe", name := "one", excluded := [],
    definitions := [⟨"entry (fn:1)", Json.mkObj [("tailMatch", toJson ([2, 1] : List Nat))], scope⟩],
    constants := [⟨"main", "local-constant", .base "String", .literal (.string "fn:103")⟩],
    candidates := [.name eff .top], ops := [], effects := [], primOps := [],
    classes := [], impls := [], scopeAcceptance := toJson acceptance,
    issuerEffects := [eff],
    handlerObservations := [⟨"entry (fn:1)", [0, 0, 1], .name eff .top, false, true, true⟩] }

#eval do
  let stdlib := root 10 identity [toJson refs]
  report "versions 19/10" (do
    let _ ← V19.readHeader identity "builtins" (root 10 identity [])
    let _ ← V19.readCorpus identity (root 19 identity [toJson (form "fn:103" "con:2:0" "effect:3" "op:4")])
    let rs ← V19.readStdlib identity stdlib
    return rs.map toJson == [toJson refs]) (.ok true)
  report "corpus 17" ((V19.readHeader identity "corpus" (root 17 identity [])).map (fun _ => true))
    (.error "unsupported corpus exchange version: 17; regenerate with version 19")
  report "corpus 18" ((V19.readHeader identity "corpus" (root 18 identity [])).map (fun _ => true))
    (.error "unsupported corpus exchange version: 18; regenerate with version 19")
  report "builtins 8" ((V19.readHeader identity "builtins" (root 8 identity [])).map (fun _ => true))
    (.error "unsupported builtins exchange version: 8; regenerate with version 10")
  report "builtins 9" ((V19.readHeader identity "builtins" (root 9 identity [])).map (fun _ => true))
    (.error "unsupported builtins exchange version: 9; regenerate with version 10")
  report "wrong revision" ((V19.readStdlib identity (root 10 { identity with revision := 1 } [toJson refs])).map (fun _ => true))
    (.error "stdlib standard table identity mismatch")
  report "wrong profile" ((V19.readStdlib identity (root 10 { identity with profile := "other" } [toJson refs])).map (fun _ => true))
    (.error "stdlib standard table identity mismatch")
  let otherDigest := String.ofList (List.replicate 64 'b')
  report "wrong digest" ((V19.readStdlib identity (root 10 { identity with digest := otherDigest } [toJson refs])).map (fun _ => true))
    (.error "stdlib standard table identity mismatch")
  report "invalid digest" ((V19.readStdlib identity (root 10 { identity with digest := "0A" } [toJson refs])).map (fun _ => true))
    (.error "standard table digest must be 64 lowercase hexadecimal digits")
  report "missing standardRefs" ((V19.readStdlib identity (root 10 identity [
      Json.mkObj [("group", toJson "probe"), ("name", toJson "one"),
        ("functions", toJson ([] : List Json)), ("impls", toJson ([] : List Json))]])).map (fun _ => true))
    (.error "missing exchange field: standardRefs")
  report "wrong kind" (({ refs with standardRefs := [⟨.opaque, ("data:2", "Option")⟩] } :
      V19.StdlibInput).canonicalNames table |>.map (fun _ => true))
    (.error "standard reference kind mismatch: Option")
  report "wrong owner" (({ refs with impls := [{ impl with bodyKeys :=
      { impl.bodyKeys with methods := [("meth:4", "Probe.Other.method")] } }] } :
      V19.StdlibInput).canonicalNames table |>.map (fun _ => true))
    (.error "standard implementation member ownership or order mismatch: impl:1")
  report "missing super" (({ refs with impls := [{ impl with bodyKeys :=
      { impl.bodyKeys with supers := [] } }] } :
      V19.StdlibInput).canonicalNames table |>.map (fun _ => true))
    (.error "standard implementation member ownership or order mismatch: impl:1")
  report "parameterized opaque" (({ refs with standardRefs := [⟨.opaque, ("42:[1]", "Task")⟩] } :
      V19.StdlibInput).canonicalNames table |>.map (fun _ => true))
    (.error "parameterized standard opaque name has no canonical application: Task")
  report "duplicate ref" (({ refs with standardRefs := refs.standardRefs ++ refs.standardRefs } :
      V19.StdlibInput).canonicalNames table |>.map (fun _ => true))
    (.error "duplicate standard reference")
  report "shadows body" ((CheckInput.normalizeV19 table (form "fn:103" "con:2:0" "effect:3" "op:4")
      { refs with functions := [⟨"fn:1", "%List.map.ordinary"⟩] }).map (fun _ => true))
    (.error "input declaration overlaps standard key: fn:1")
  report "observation collision after aliases" (do
    let input := form "fn:103" "con:2:0" "effect:3" "op:4"
    let [row] := input.handlerObservations | throw "fixture requires one observation"
    let aliases : List V19.StandardRef := refs.standardRefs ++ [V19.StandardRef.mk .effect ("effect:4", "Probe.Effect")]
    let _ ← CheckInput.normalizeV19 table { input with handlerObservations :=
      [row, { row with effect := .name "effect:4" .top }] } { refs with standardRefs := aliases }
    return true) (.error "duplicate canonical handler observation")
  report "bodies, observations, and source names" (do
    let [r] ← V19.readStdlib identity stdlib | throw "fixture requires one stdlib row"
    let actual ← CheckInput.normalizeV19 table (form "fn:9001" "con:2:0" "effect:3" "op:4") r
    return toJson actual == toJson (form "%List.map.refined" "Option.None" "Probe.Effect" "Probe.emit"))
    (.ok true)

end V19Probe

#print axioms Benitoite.Exchange.Refined.readExpectedVersion
#print axioms Benitoite.Exchange.Refined.readVersion
#print axioms Benitoite.Exchange.V19.readHeader
#print axioms Benitoite.Exchange.V19.CorpusDocument
#print axioms Benitoite.Exchange.V19.readCorpus
#print axioms Benitoite.Exchange.V19.readStdlib
#print axioms Benitoite.Exchange.V19.StdlibInput.canonicalNames
#print axioms Benitoite.Exchange.CanonicalNames.V19.Names
#print axioms Benitoite.Exchange.CanonicalNames.V19.Names.find?
#print axioms Benitoite.Exchange.CanonicalNames.V19.Names.resolveOne
#print axioms Benitoite.Exchange.CanonicalNames.V19.catalogNames
#print axioms Benitoite.Exchange.CanonicalNames.V19.makeNames
#print axioms Benitoite.Exchange.CanonicalNames.V19.Names.rewriteInput
#print axioms Benitoite.Exchange.CheckInput.normalizeV19

open Lean Elab Command in
run_cmd do
  let wanted := ["numberedKey", "nameKinds", "bindingsKinds", "checkOpaqueBinding", "addName",
    "rewriteString", "rewritePair", "nameFieldKinds", "childrenContext", "rewrite",
    "rejectV19Collisions", "readIdentity", "readRef", "readFunctionRef", "readImplRef"]
  let constants := (← getEnv).constants.toList
  for suffix in wanted do
    let found := constants.filter fun (name, _) =>
      let text := name.toString
      (text.startsWith "_private.Benitoite.Exchange." && text.endsWith s!".V19.{suffix}") ||
        (suffix == "rejectV19Collisions" && text.endsWith ".CheckInput.rejectV19Collisions")
    let [(name, _)] := found | throwError "expected one private definition ending in {suffix}"
    elabCommand (← `(command| #print axioms $(mkIdent name):ident))
```

</details>
