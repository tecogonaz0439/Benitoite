# R50-L.06j の結果

基準 B_WORK は `fa067558dfd72a1dca7a54bb788fd9b07b8a5dd4`、ブランチは `m014/r50-l.06j` である。担当は Claude（Opus）である。設計者の指示（2026-11-22）により、Lean は `<repo>/formal` で `remote-lake.sh claude-r50 <lake の引数>` の包みを通して別機で走らせ、手元ではビルドも試験も走らせていない。変更したファイルは [CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean) と本記録である。

## 完了条件

| 項目 | 結果 |
|---|---|
| `prepareCanonical_realizes` | 完了。正規名の準備が成功した同じ準備値 `p` について、外部宣言の表を `p.materials.program.externals`、結合先を `P := linkProgram (StandardModel.program externals) p.input.opPrim p.materials.program` と定め、次の四つを得る |
| `CheckTables.Extends` | 完了。`p.input.D` は述語を解決した材料の宣言表に等しい（`resolved_declarations`）ので、`Materials.extends` から `Extends p.input.D p.materials.program.declarations` を得る |
| `Declarations.Realizes` | 完了。利用者の宣言は脱糖した定義が実現する（`link_realizes_external`）。標準関数の宣言は、同じ鍵の保持した核の本体が全欄で実現する。準備で照合した証拠（`StandardAgrees`）から、名前・引数型・結果・効果・型と効果の幅・範囲の種類列の等式を得る |
| `StandardModel.Includes` | 完了。`extends_` の構成子・変性・`consClosed`・`dataInfoOld` は既存の `PreservesStandardData` から、関数は鍵の分離から得る。操作・効果・クラス・実装は合成プログラムが持たない。`internal` と `publicCollisions` も鍵の分離から得る |
| 外部の整形式 | 完了。結合先 `P` の整形式は既存の型宣言の形成（`prepareCanonical_types` と同じ証拠）から、合成プログラム `StandardModel.program externals` の整形式は準備に加えた検査から得る |
| 実入口 | `checkCanonical_realizes` が受理した入力について同じ四つを述べる。`checkCanonical_linked_realized` は、`checkCanonical_support` とあわせて `checkCanonical_linked_transfer` の前提のうち名前・支持・拡張・結合・実現・含有・外部の整形式を供給する。残る前提は表層の整形式（本体の有効範囲を含む）、値の仮定、完成表とその移送の前提である |

## 準備に加えた照合

正規名の入口（`prepareCheckedParts true`）にだけ、次の三つを加えた。交換名の入口の判定は変えていない。成功した照合は `CheckedParts.linking` に `LinkEvidence` として残し、上の定理はこの証拠だけを読む。

| 照合 | 内容と拒否の文言 | 定理で使う欄 |
|---|---|---|
| 標準関数の宣言 | 交換の標準関数の宣言ごとに、同じ鍵の核の本体の署名と照合する（`checkStandardFunction`）。判定は既存の `CompletionAgreement.checkFunction` と同じで、宣言の引数名と引数型の個数の一致を加えた。不一致の文言は `checkFunction` のものをそのまま返す | `Realizes.funs`・`Realizes.ranges` |
| 利用者の定義の鍵 | 通常の定義・取得関数・判定関数の鍵が、核の本体の鍵でも `%` で始まる内部名でも衝突 18 名の公開名でもないこと（`KeysSeparate`）。文言は `program definition key overlaps a standard body key, an internal name or a public collision name` | `Includes.extends_.defs`・`internal`・`publicCollisions` |
| 外部宣言 | 結合先の検査と同じ `checkExternals` を、合成プログラムの宣言表（標準の構成子を列挙する形成の入力 `standardFormation`）でも行う。文言は `external declaration is invalid over the standard declarations: ` に元の文言を続ける | 合成プログラムの `ExternalWF` |

標準関数の照合の健全性には、核の本体の依存列の支持が要る。130 件の本体について、依存列が `StandardSupport.atoms` に支持を持つこと（`standardBody_tel_support`）と、引数名と引数型の個数が等しいこと（`standardBody_names`）を場合分けで証明した。準備で実装の信頼する署名を使わないこと（`trustedImpls = []`）も照合し、証拠に残した。この照合は正規名の入口では常に通る。

## 局所検査

以下の `L` は `<repo>/formal` で `LAKE_LOCK_DIR=<共有ロック> <tmp>/remote-lake-fixed.sh claude-r50` を表す。`<tmp>/remote-lake-fixed.sh` は包みの写しである（下の「計画からのずれと申し送り」）。既定ビルドには `lakefile.toml` の `-M 12288` が適用される。

| コマンド | 終了と出力 |
|---|---|
| `remote-lake.sh claude-r50 build`（着手時、包みの修正前の版） | 終了 0、`Build completed successfully (2592 jobs).`、`sync=0s run=1s rc=0` |
| `L env lean -M 12288 <tmp>/ProbeSupport.lean`（130 本体の支持の試行） | 終了 0、`sync=1s run=3s rc=0`。`body_tel_support` は `[propext]` のみに依存 |
| `remote-lake.sh claude-r50 env lean -M 12288 Benitoite/Exchange/CheckInput.lean` | 終了 2。包みの不具合（下記）で Lean は起動していない |
| `L env lean -M 12288 Benitoite/Exchange/CheckInput.lean`（一回目） | 終了 1、`run=73s`。`CoverageView`・`closedView` の名前空間（`Benitoite.Release.` を付けた）と、`cases` の後に消える仮の名前（`_` に替えた）の誤り。簡約の未使用の引数の警告 8 件も外した |
| 同じ（二回目） | 終了 0、警告なし、`run=72s` |
| `L build` | 終了 0、`Build completed successfully (2592 jobs).`、`sync=1s run=87s rc=0`。ログの `rg -n '\bsorry(Ax)?\b'` は該当 0 行。`CheckInput.lean` の例の `#guard` は全て通った |
| `L env lean -M 12288 <tmp>/ProbeLinking.lean` | 終了 0、`sync=1s run=3s rc=0`。`#guard` 10 件が通った。出力は下表 |
| `L env lean -M 12288 <tmp>/AxiomsJ.lean` | 終了 0、`sync=1s run=1s rc=0`。出力は「A-L」 |
| `git diff --check fa067558dfd72a1dca7a54bb788fd9b07b8a5dd4` | 終了 0、出力なし |

指定の Rust 差分の検査は `grep` が終了 1、該当 0 行であった。Rust のファイルに差分はないので、clippy と統合試験は走らせていない。

```sh
git diff fa067558dfd72a1dca7a54bb788fd9b07b8a5dd4 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

作業末の work、sandbox の外の試験、全比較、独立レビューは取りまとめの担当であり、未実施である。最大常駐量は未取得（計画上の非採取）である。

### 正負の対照

`ProbeLinking.lean` は、公開の `checkCanonical` と交換名の入口の `prepare` に直接入力を渡す。

| 入力 | 入口 | 結果 |
|---|---|---|
| 判定関数の鍵 `fn:5` | `checkCanonical` | `Except.ok ()` |
| 判定関数の鍵 `Integer64.absolute`（核の本体の鍵） | `checkCanonical` | `Except.error "program definition key overlaps a standard body key, an internal name or a public collision name"` |
| 判定関数の鍵 `%Probe.internal` | `checkCanonical` | 同じ文言で拒否 |
| 判定関数の鍵 `List.mapFrom`（衝突名） | `checkCanonical` | 同じ文言で拒否 |
| 判定関数の鍵 `Integer64.absolute` | `prepare`（交換名の入口） | `Except.ok ()` |
| 外部関数 `(x: Integer) -> Integer` | `checkCanonical` | `Except.ok ()` |
| 外部関数 `(x: Option[Integer]) -> Integer` | `checkCanonical` | `Except.ok ()` |
| 外部関数 `(x: Box[Integer]) -> Integer`（利用者の data） | `checkCanonical` | `Except.error "external declaration is invalid over the standard declarations: external data declaration missing or wrong arity: Box"` |
| 同じ外部関数 | `prepare` | `Except.ok ()` |
| 標準関数 `fn:43` → `Integer64.absolute` | `checkCanonical` | `Except.ok ()` |
| 標準関数 `fn:43` → `Integer64.toFloat`（署名が違う） | `checkCanonical` | `Except.error "standard function signature disagrees with its body: Integer64.toFloat"` |

判定関数の三つの負例は、合成プログラムの鍵を利用者の定義で隠すか、`Includes` の `internal`・`publicCollisions` に反する入力である。交換名の入口の結果は、この単位で照合を加えていない入口の対照として示した。

## A-L

`AxiomsJ.lean` の `#print axioms` の出力である。出力中の改行は詰めた。全て許可された三公理の範囲にあり、`sorryAx` は 0 件である。

```text
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_realizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_realizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_realized' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.link_realizes_external' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_wellFormed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_data' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standardBody_tel_support' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standardBody_names' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standard_lookup_shape' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.signatureTel_inj' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.StandardAgrees' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkStandardFunction' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.SeparateKey' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.KeysSeparate' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.LinkEvidence' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standardFormation' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standardFormation_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.resolved_declarations' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.desugar_defs_none' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.desugar_defs_key' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.isSome_lookup_key' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.desugar_funs' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.parts_separate' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standard_ops_none' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standard_effects_none' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standard_classes_none' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standard_impls_none' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.CheckedParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 一時検査の作成時の関門

恒久の試験は加えていない。上の結合の定理は三つの照合の成功だけから結論を得るので、照合を外すと証明が通らない。一時検査は、照合が受理すべき入力を断らないことと、断るべき入力を断ることを確かめる。

| 問い | 答え |
|---|---|
| 守る契約 | 正規名の入口が、結合先で標準の本体を上書きする鍵、内部名、衝突名の鍵、合成プログラムの上で整形式でない外部宣言、核の本体と署名の違う標準関数の宣言を断り、利用者の鍵・基本型と標準の data だけを使う外部宣言・一致する標準関数の宣言を受理する |
| 捕まえる退行 | 照合が利用者の鍵や標準の data を使う外部宣言まで断る。または判定関数の鍵の照合を落として、核の本体の鍵に判定関数を置いた入力を受理する |
| 既存の試験との違い | 既存の例は標準関数の結合（`linkedAbsolute`）と交換名の入口の外部宣言（`FormatExamples`）を調べる。判定関数の鍵と、合成プログラムの上の外部宣言の対照はない |
| 試験専用の差し込み口 | 不要。公開の `checkCanonical`・`prepare` を使う |

## 編集の範囲の追加

範囲の外のファイルは変えていない。単位の行の `SurfaceLibrary.lean` と `ProgramExtension.lean` も変えていない。`SurfaceLibrary.link_realizes` は表層の整形式全体を前提に取るので、外部宣言の整形式だけを前提に取る `link_realizes_external` を `CheckInput.lean` に置いた。`SurfaceLibrary.lean` を変えると、それを読む述語のシミュレーションの部分木が全て作り直しになるためである。関数の欄の証明（`desugar_funs`）は `Surface/Theorems.lean` の `declarationsFor_realizes` の同じ欄の証明を写した。

## 計画からのずれと申し送り

- 外部宣言の整形式を合成プログラムの上でも検査するので、利用者の data（例: `Box`）を引数や結果に使う外部関数を、正規名の入口は断る。主な定理（`SurfaceLibrary.surface_guarantees`、`StandardModel.included_premises`）が合成プログラム `StandardModel.program externals` の上の整形式を前提に取り、合成プログラムは利用者の data の構成子を持たないためである。交換名の入口は同じ入力を受理する（上の対照）。旧 Rust の書き出しは外部関数を除くので、今の交換の入力にこの形はない。新版の書き出しは R50.10 の担当である。利用者が書ける外部宣言を狭めるので、受理を保つには、外部宣言の表を合成プログラムから分ける主な定理の改め方を設計者に諮る必要がある。
- 判定関数と取得関数の鍵の照合、標準関数の照合の位置（形成の直後に移り、文言は同じ）は、処理系が受理する入力を新しく断らないことを全比較で確かめていない。利用者の通常の定義の鍵は `functionKey` が `fn:N` に限るので、照合の対象になりうるのは取得関数と判定関数の鍵である。
- `prepareCanonical_wellFormed` は L.06i のまま本体の `Block.Scoped` を前提に取る。`checkCanonical_linked_realized` も表層の整形式を前提に取る（設計者の判断の後に別の単位で扱う）。
- `CheckInput.lean` の `CheckedParts` に欄 `linking` を、`prepareCheckedParts` の標準関数の行の部分型に照合の証拠を、外部宣言の検査の直後に `linking` の照合を足した。L.06k・L.06l・R50.08c に申し送る。
- 共有の包み `remote-lake.sh` は、作業中（2026-11-21 23:43）の更新で別機の枠の列挙が `$(seq 1 …)` になり、改行が別機のコマンドを壊して終了 2 となった。包みは変えず、`<tmp>` に写しを作り、その一行だけを `$(seq -s " " 1 …)` に直して使った。記録の置き場は `LAKE_LOCK_DIR` で元の包みと同じにした。

<details>
<summary>ProbeLinking.lean</summary>

```lean
import Benitoite.Exchange.CheckInput

/-! 正規名の準備に加えた結合の照合（標準関数の宣言、利用者の定義の鍵、標準の宣言表での外部宣言）の正負の対照。 -/
open Lean Benitoite.Exchange
open Benitoite.Exchange.CheckInput

namespace R50L06jProbe

def header (names : List String := []) (params : List Ty := []) (ret : Ty := .base "Unit") (eff : Eff := []) :
    Header :=
  { tparams := [], neffs := 0, effParams := [], names, params, ret, eff }

def definition (name : String) (head : Header) (body : Block := .last .unit) : Definition :=
  let source : SurfaceDef := {
    package := "root", coverageView := [], header := head, body, dictParams := [],
    implementation := none, method := none, supers := [] }
  let core : CoreDef := { header := head, body := .ret (.const .unit), lambdaEffects := [], supers := [] }
  ⟨name, Json.mkObj [], .inScope source core⟩

def base : Input :=
  { group := "r50", name := "linking", excluded := [], dataTypes := [], constants := [],
    ops := [], effects := [], primOps := [], classes := [], impls := [], issuerEffects := [],
    scopeAcceptance := Json.null, handlerObservations := [],
    definitions := [definition "f (fn:0)" (header)] }

def builtins (data : List DataEntry := []) : BuiltinInput :=
  { group := "r50", name := "linking", prims := [], effects := [], resources := [],
    dataDecls := data, summaries := [], statePure := [], supplementalData := [], supplementalPrims := [],
    effKinds := [], valKinds := [], admitsR := [], valContents := [] }

def stdlib (functions : List FunEntry := []) : StdlibInput :=
  { group := "r50", name := "linking", functions, impls := [] }

def canonical (i : Input) (data : List DataEntry := []) (functions : List FunEntry := []) : Except String Unit :=
  (checkCanonical i (builtins data) (stdlib functions) []).map fun _ => ()

def exchange (i : Input) (data : List DataEntry := []) (functions : List FunEntry := []) : Except String Unit :=
  (prepare i (builtins data) (stdlib functions) []).map fun _ => ()

def failsWith (r : Except String Unit) (prefix_ : String) : Bool :=
  match r with
  | .ok _ => false
  | .error e => e.startsWith prefix_

/-! 判定関数の鍵。核の本体の鍵・内部名・衝突名を断り、利用者の鍵を受理する。 -/
def tester (key : String) : Input := { base with testers := [⟨key, "Option.Some"⟩] }

def keyMessage := "program definition key overlaps a standard body key, an internal name or a public collision name"

#eval canonical (tester "fn:5")
#eval canonical (tester "Integer64.absolute")
#eval canonical (tester "%Probe.internal")
#eval canonical (tester "List.mapFrom")
#eval exchange (tester "Integer64.absolute")

#guard (canonical (tester "fn:5")).isOk
#guard failsWith (canonical (tester "Integer64.absolute")) keyMessage
#guard failsWith (canonical (tester "%Probe.internal")) keyMessage
#guard failsWith (canonical (tester "List.mapFrom")) keyMessage

/-! 外部宣言。標準の data と基本型だけを使う宣言を受理し、利用者の data を使う宣言は標準の宣言表の上で断る。 -/
def intTy : Ty := .base "Integer"

def boxDecl : DataEntry := {
  package := "root", typeName := "Box", name := "Box", ntys := 1, variances := [.covariant],
  isRecord := false, extensible := false, builtin := .ordinary,
  ctors := [⟨some "Empty", none, "Box.Empty", []⟩, ⟨some "Full", none, "Box.Full", [intTy, .tvar 0]⟩] }

def external (param : Ty) : Input :=
  { base with externals := [.function 0 4 "probe" (header ["x"] [param] intTy) []] }

#eval canonical (external intTy)
#eval canonical (external (.data "Option" [intTy]))
#eval canonical (external (.data "Box" [intTy])) [boxDecl]
#eval exchange (external (.data "Box" [intTy])) [boxDecl]

#guard (canonical (external intTy)).isOk
#guard (canonical (external (.data "Option" [intTy]))).isOk
#guard failsWith (canonical (external (.data "Box" [intTy])) [boxDecl])
  "external declaration is invalid over the standard declarations: "
#guard (exchange (external (.data "Box" [intTy])) [boxDecl]).isOk

/-! 標準関数の宣言。核の本体と同じ署名を受理し、署名の異なる本体の鍵を断る。 -/
def absoluteEntry (bodyKey : String) : FunEntry :=
  { name := "fn:43", bodyKey, dictParams := [], header := header ["n"] [intTy] intTy }

def absoluteInput : Input :=
  { base with definitions := [definition "probe (fn:0)" (header ["n"] [intTy] intTy)
    (.last (.call (.funName "fn:43" [] [] []) [some "n"] [0] [.local 0]))] }

#eval canonical absoluteInput [] [absoluteEntry "Integer64.absolute"]
#eval canonical absoluteInput [] [absoluteEntry "Integer64.toFloat"]

#guard (canonical absoluteInput [] [absoluteEntry "Integer64.absolute"]).isOk
#guard match canonical absoluteInput [] [absoluteEntry "Integer64.toFloat"] with
  | .error e => e == "standard function signature disagrees with its body: Integer64.toFloat"
  | .ok _ => false

end R50L06jProbe
```

</details>
