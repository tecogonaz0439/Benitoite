# R50-L.06k の結果

基準 B_WORK は `5977c5a90c15cb08a13c41c36fd475291281299d`、ブランチは `m014/r50-l.06k` である。担当は Claude（Opus）である。設計者の指示（2026-11-22）により、Lean は `<repo>/formal` で `remote-lake.sh claude-r50 <lake の引数>` を通して別機で走らせ、手元ではビルドも試験も走らせていない。

この単位は、正規名の実入口（`checkCanonical`）が受理した入力について、次の二つを準備の成功から導く。

- 検査器の表が内部の述語の行を引く鍵と署名が、同じ行を登録した完成側の表でも同じであること（同じ述語行の lookup）。
- 検査器の表が、値の改名・置換の四条件（`Builtins.ValueAssumptions` の `sat_rename`・`admits_rename`・`sat_values`・`admits_values`）を満たすこと。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| [Surface/PredicateProjectionValues.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateProjectionValues.lean)（新規） | 生成名の非衝突 `Table.Rows.Fresh` と、それだけから得る `names_wf_of_fresh`・`lookup_signature_of_fresh`。検査器の表の lookup の等式 `overlay_lookup`。型の制約と署名の許容が型の骨格（`StandardKeyTyping.carrier`）だけを読む表 `CarrierTable` と、その表が四条件を満たす `CarrierTable.values`、内部行を重ねても `CarrierTable` を保つ `CarrierTable.overlay`。骨格の補題 `carriers_rename`・`carriers_values` |
| [CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean) | 交換した組込みの表についての `builtinsOf_carriers`・`builtinsOf_names`（非公開）。準備の証拠 `CheckedParts` に欄 `carriers`・`domain` を足した。`prepareCanonical_values`・`checkCanonical_values`・`checkCanonical_predicate_lookup` を加えた。`checkCanonical_linked_realized` から前提 `values` を除き、`checkCanonical_values` で供給する。正規名の入口の内部行の `#guard` 2 件を加えた |

## 言明

### 値の改名・置換の四条件

```lean
theorem prepareCanonical_values {input b s operators p}
    (h : prepareCanonical input b s operators = .ok p) (P : Benitoite.Release.Refinement.Program) :
    Benitoite.Release.Refinement.Builtins.ValueAssumptions P p.input.B

theorem checkCanonical_values {input b s operators entry}
    (h : checkCanonical input b s operators = .ok entry) (P : Benitoite.Release.Refinement.Program) :
    Benitoite.Release.Refinement.Builtins.ValueAssumptions P entry.val.input.B
```

準備した検査器の表は、交換した組込みの表（`builtinsOf b S ms` の資源の印を差し替えた表）に、本体から収集した内部行を重ねた表（`Check.predicateOverlay`）である。四条件は次の三つの事実から得る。

1. 型の制約は、要約の表 `S` について `ModelConstraints.sat S` と定義上等しい。値の改名と置換の保存は既存の `ModelConstraints.sat_rename`・`sat_values` から得る。
2. 交換の表の署名の許容は `admitsB S constraints C (carriers ts)` であり、型引数の骨格だけを読む。値の改名と置換は骨格を変えない（`carriers_rename`・`carriers_values`）。
3. 内部行の許容は型引数の個数だけを読む。個数は骨格の長さに等しい。

1 と 2 を `CarrierTable` の二つの欄とし、交換の表がそれを満たすことを準備の証拠 `CheckedParts.carriers` に残した。`CarrierTable.values` は型付き像（`TypedValueImages`）も注釈の形成も読まないので、結論はどの核プログラム `P` についても成り立つ。実行の応答は使わない。

### 同じ述語行の lookup

```lean
theorem checkCanonical_predicate_lookup {input b s operators entry}
    (h : checkCanonical input b s operators = .ok entry) :
    ∃ base, ∃ ranges : Check.RangeAdmission base, ∃ rows : PredicateProjection.Table.Rows,
      entry.val.input.builtinSource = .resolved (.checkedCustom base ranges) rows ∧
      (∃ q program forbidden,
        rows = PredicateRowCollection.collectAvoid program (CheckPreparation.sources q program) forbidden) ∧
      rows.Fresh ∧
      (∀ name row, PredicateProjection.Table.lookup rows name = some row →
        entry.val.input.B.sig name = some row.signature ∧ base.sig name = none ∧
        ∀ {P} (T : StandardModel.DataTable P),
          (PredicateProjection.Table.builtins T rows).sig name = some row.signature) ∧
      (∀ name, PredicateProjection.Table.lookup rows name = none → entry.val.input.B.sig name = base.sig name)
```

行のある鍵では、検査器の表と、同じ行を登録した完成側の表 `PredicateProjection.Table.builtins T rows` が同じ署名を引く。行のない鍵では、検査器の表は交換の表の署名をそのまま引く。生成した鍵は交換の表の名前とも交わらない（`base.sig name = none`）。収集の避ける名前に交換の表の名前の一覧（`builtinNames`）を含めており、交換の表が署名を返す名前はその一覧にある（`CheckedParts.domain`）からである。行の出どころは、元の本体の全出現から収集した表（`collectAvoid`）として固定した。

完成側の登録に要るのは生成名の非衝突だけである。既存の `lookup_signature`・`names_wf` は行の形成の条件（`RowValid`）も含む `Rows.Valid` を前提に取るが、証明が読むのは非衝突の欄だけである。そこで、非衝突だけを前提に取る `lookup_signature_of_fresh`・`names_wf_of_fresh` を置いた。行の形成の条件は、完成側の応答の契約（`row_conditions`）に要る。

### 実入口の定理の前提

`checkCanonical_linked_realized` の前提から `values` を除いた。残る前提は、表層の整形式（本体の有効範囲を含む）、完成表 `Completion`、その移送の三前提（`sourceLocal`・`targetLocal`・`agreement`）である。結論は変えていない。前提を一つ減らしたので、新しい言明は旧の言明を導く。

| 旧の言明が持っていた保証 | 新しい言明での対応 |
|---|---|
| `checkCanonical_linked_realized`: 結合先の `WellTyped (complete L T A)` と `Accepted` | 同じ結論。旧の前提 `values` は `checkCanonical_values accepted _` が供給する |
| `checkCanonical_predicate_rows` | 変更なし。`checkCanonical_predicate_lookup` は同じ表と行について、出どころ・非衝突・完成側の lookup・行のない鍵の lookup を加えた |
| `checkCanonical_linked_transfer`・`checkCanonical_linked_complete`・`checkCanonical_typed_complete` | 変更なし（`values` を前提に取る合成の定理として残した） |

## 完了条件

| 項目 | 結果 |
|---|---|
| 同じ述語行の lookup | 完了。`checkCanonical_predicate_lookup`。完成側の表での lookup は `lookup_signature_of_fresh`、名前の一覧の整形式は `names_wf_of_fresh` |
| `ValueAssumptions` の4欄 | 完了。`prepareCanonical_values`・`checkCanonical_values` が四欄を全て与える。`checkCanonical_linked_realized` の前提から除いた |
| 義務の表の24（利用者の述語の内部行を `.custom` の実入口で判定） | Lean 側の対照を加えた（下の「正負の対照」）。正規名の入口は交換の表を `.checkedCustom` として使い、その上に内部行を重ねる。R50.05 の担当分（Rust 側の型と篩・名前の形成の照合）は未実施 |
| 局所・A-L | 下の「局所検査」と「A-L」 |

## 局所検査

以下の `L` は `<repo>/formal` で `remote-lake.sh claude-r50` を表す。既定のビルドには `lakefile.toml` の `-M 12288` が適用される。

| コマンド | 終了と出力 |
|---|---|
| `L env lean -M 12288 Benitoite/Release/Refinement/Surface/PredicateProjectionValues.lean`（一回目） | 終了 1、`sync=1s run=101s rc=1`。`CarrierTable.overlay` の `rw [carriers_length]` が β 簡約前の項に当たらなかった。`simp only` に替えた |
| 同じ（二回目） | 終了 0、`sync=0s run=2s rc=0`、出力なし |
| `L build Benitoite.Exchange.CheckInput`（一回目） | 終了 1、`run=75s`。`Benitoite.Release.Refinement.PrimName` が無い（正しくは `Benitoite.Release.PrimName`） |
| 同じ（二回目） | 終了 0、`Build completed successfully (1058 jobs).`、`sync=1s run=215s rc=0`（枠の待ち 140 秒を含む） |
| `L env lean -M 12288 <tmp>/ProbePredicateRowsK.lean` | 終了 0、`sync=1s run=3s rc=0`。出力は「正負の対照」 |
| `L build`（恒久の `#guard` を加えた後） | 終了 0、`Build completed successfully (2594 jobs).`、`sync=1s run=98s rc=0`。`PredicateProjectionValues` と `CheckInput`（74 秒）を作り直し、`CheckInput.lean` の `#guard` は全て通った。ログの `rg -n '\bsorry(Ax)?\b'` は該当 0 行。変えた二つのファイルに警告はない |
| `L env lean -M 12288 <tmp>/AxiomsK.lean` | 終了 0、`sync=1s run=2s rc=0`。出力は「A-L」 |
| `git diff --check 5977c5a90c15cb08a13c41c36fd475291281299d` | 終了 0、出力なし |

Rust のファイルに差分はない。指定の Rust 差分の検査は `grep` が終了 1、該当 0 行であった。clippy と統合試験は走らせていない。

```sh
git diff 5977c5a90c15cb08a13c41c36fd475291281299d -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

作業末の work、全比較、独立レビューは取りまとめの担当であり、未実施である。最大常駐量は未取得である。

## A-L

`AxiomsK.lean` の `#print axioms` の出力である。出力中の改行は詰めた。全て許可された三公理の範囲にあり、`sorryAx` は 0 件である。

```text
'Benitoite.Release.Refinement.Surface.PredicateProjection.Table.Rows.Valid.fresh' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateProjection.Table.collectAvoid_fresh' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateProjection.Table.names_wf_of_fresh' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateProjection.Table.lookup_signature_of_fresh' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateProjection.Table.overlay_lookup' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateProjection.Table.carriers_rename' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.PredicateProjection.Table.carriers_values' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateProjection.Table.CarrierTable.values' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateProjection.Table.CarrierTable.overlay' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_values' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_values' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_predicate_lookup' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_predicate_rows' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_realized' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_realizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_support' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 正負の対照

`ProbePredicateRowsK.lean`（下に全文）は、公開の `checkCanonical` と交換名の入口の `prepare` に直接入力を渡す。表の「内部行」は、本体が使う名前のうち `%Predicate.` で始まる鍵と、検査器の表がその鍵で署名を引けるかの組である。

| 入力 | 入口 | 結果 |
|---|---|---|
| `Float.isFinite(x: …)` を呼ぶ定義 | `checkCanonical` | `Except.ok [("%Predicate.0", true)]` |
| 同じ呼出しを二つの定義に置いたもの | `checkCanonical` | `Except.ok [("%Predicate.0", true), ("%Predicate.0", true)]`。二つの出現は等しい行に解決される |
| 判定でない標準関数 `Float.absolute` を呼ぶ定義 | `checkCanonical` | `Except.ok ([], ["Float.absolute"])`。内部行を作らず、公開名の呼出しを残す |
| `Float.isFinite` をラベル `y` で呼ぶ定義（署名のラベルは `x`） | `checkCanonical` | 型の検査で拒否（`EntryError.typing`、`path := [0, 0, 1]`、`type or certificate check failed`） |
| 署名のラベルを `value` にした `Float.isFinite` | `checkCanonical` | `Except.error "builtin signature disagrees with the standard table: [Float.isFinite]"` |
| `Float.isFinite(x: …)` を呼ぶ定義 | `prepare` | `Except.ok ([("%Predicate.0", true)], true)` |
| 同じ入力に組込み `%Predicate.0` を足したもの | `prepare` | `Except.error "unknown builtin: %Predicate.0"` |

最後の行は、生成名と同じ名前の組込みを交換の表に置く入力を、準備が未知の組込みとして断ることを示す。生成名が交換の表の名前を避けることは、この入力では実行の対照にならず、`checkCanonical_predicate_lookup` の `base.sig name = none` が述べる。

正の 1 行目と、判定でない呼出しの行を、恒久の `#guard` として `CheckInput.lean` の例の節（`canonicalPredicate`）に置いた。

## 恒久の例の作成時の関門

| 問い | 答え |
|---|---|
| 守る契約 | 正規名の入口は、利用者の判定の呼出しを内部行の鍵に解決し、検査器の表はその鍵で署名を引く。判定でない標準関数の呼出しは内部行を作らない |
| 捕まえる退行 | 正規名の入口が内部行を収集しなくなる（`.checkedCustom` の表で解決を止める）、内部行の署名を検査器の表に重ね損ねる、または判定でない呼出しまで内部行にする |
| 既存の試験との違い | 既存の `finitePredicate` は交換名の入口（`prepare`）だけを調べる。正規名の入口で内部行を調べる例はない |
| 試験専用の差し込み口 | 不要。公開の `checkCanonical` を使う |

## 編集の範囲の追加

範囲の外のファイルは変えていない。新しいファイルは範囲の `Surface/PredicateProjection*` の名前にした。既存の `ModelConstraints.lean` の骨格の補題は非公開なので、同じ証明を新しいファイルに置いた。`ModelConstraints.lean` を変えると、それを読む多数のファイルが作り直しになるためである。

## 計画からのずれと申し送り

- 行の形成の条件 `Rows.Valid P rows` の第一の欄（`RowValid`）は、この単位では準備から導いていない。既存の `collected_valid_of_core` は完成表の `CoreAssumptions` から導くので、L.06l・L.06an が完成表を組むときに同じ行へ適用できる。この単位は、完成側の lookup と名前の一覧の整形式を、その条件なしに得る形にした。
- `CheckInput.lean` の `CheckedParts` に欄 `carriers`・`domain` を足し、`prepareCheckedParts` の戻り値に `builtinsOf_carriers`・`builtinsOf_names` の証拠を足した。L.06l・R50.08c に申し送る。
- `checkCanonical_linked_realized` の前提から `values` を除いた。この定理を使う箇所はほかにない。
- 処理系の Rust のファイルは変えていない。義務の表の24のうち R50.05 の担当分は未実施である。

<details>
<summary>ProbePredicateRowsK.lean</summary>

```lean
import Benitoite.Exchange.CheckInput

/-! 正規名の入口で、利用者の判定の呼出しが内部行になり、その行を検査器の表が同じ鍵で引くことの対照。 -/
open Lean Benitoite.Exchange
open Benitoite.Exchange.CheckInput
open Benitoite.Release.Refinement.Surface.PredicateGeneratedNames (sourceNames)

namespace R50L06kProbe

def header (names : List String := []) (params : List Ty := []) (ret : Ty := .base "Unit") (eff : Eff := []) :
    Header :=
  { tparams := [], neffs := 0, effParams := [], names, params, ret, eff }

def definition (name : String) (head : Header) (body : Block := .last .unit) : Definition :=
  let source : SurfaceDef := {
    package := "root", coverageView := [], header := head, body, dictParams := [],
    implementation := none, method := none, supers := [] }
  let core : CoreDef := { header := head, body := .ret (.const .unit), lambdaEffects := [], supers := [] }
  ⟨name, Json.mkObj [], .inScope source core⟩

def prim (name : String) (parameters : List (String × Ty)) (ret : Ty) : BuiltinEntry :=
  { name, names := parameters.map Prod.fst, params := parameters.map Prod.snd, ret,
    kind := "pure", opEff := none, eff := [],
    tparams := [], neffs := 0, effParams := [], classConstraints := [], unconvertibleTypes := [],
    rkinds := [], shape := .untargeted }

def builtins (prims : List BuiltinEntry) : BuiltinInput :=
  { group := "r50", name := "rows", prims, effects := [], resources := [],
    dataDecls := [], summaries := [], statePure := [], supplementalData := [], supplementalPrims := [],
    effKinds := [], valKinds := [], admitsR := [], valContents := [] }

def stdlib : StdlibInput := { group := "r50", name := "rows", functions := [], impls := [] }

def float : Ty := .base "Float"
def bool : Ty := .base "Boolean"

def finite (param : String) : BuiltinEntry := prim "Float.isFinite" [(param, float)] bool

/-- `label` を引数のラベルとして `Float.isFinite` を呼ぶ定義。 -/
def input (label : String) : Input :=
  { group := "r50", name := "rows", excluded := [], dataTypes := [], constants := [],
    ops := [], effects := [], primOps := [], classes := [], impls := [], issuerEffects := [],
    scopeAcceptance := Json.null, handlerObservations := [],
    definitions := [definition "probe (fn:0)" (header ["x"] [float] bool)
      (.last (.call (.primName "Float.isFinite" [] [] []) [some label] [0] [.local 0]))] }

/-- 使った名前のうち、内部行の鍵と、検査器の表がその鍵で引く署名の有無。 -/
def internalKeys (p : Prepared) : List (String × Bool) :=
  (sourceNames p.input p.materials.program).filterMap fun name =>
    if name.startsWith "%Predicate." then some (name, (p.input.B.sig name).isSome) else none

def canonical (label param : String) : Except String (List (String × Bool)) := do
  let entry ← checkCanonical (input label) (builtins [finite param]) stdlib []
  return internalKeys entry.val

def exchange (label param : String) (extra : List BuiltinEntry := []) :
    Except String (List (String × Bool) × Bool) := do
  let p ← prepare (input label) (builtins (finite param :: extra)) stdlib []
  return (internalKeys p,
    (Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted p.input p.accept p.materials.program).isOk)

#eval canonical "x" "x"
#eval canonical "y" "x"

def twice : Input :=
  { input "x" with definitions := (input "x").definitions ++ [definition "again (fn:1)" (header ["x"] [float] bool)
      (.last (.call (.primName "Float.isFinite" [] [] []) [some "x"] [0] [.local 0]))] }

def absoluteInput : Input :=
  { input "x" with definitions := [definition "probe (fn:0)" (header ["x"] [float] float)
      (.last (.call (.primName "Float.absolute" [] [] []) [some "x"] [0] [.local 0]))] }

#eval (do let e ← checkCanonical twice (builtins [finite "x"]) stdlib []; return internalKeys e.val : Except String _)
#eval (do let e ← checkCanonical absoluteInput (builtins [prim "Float.absolute" [("x", float)] float]) stdlib []
          return (internalKeys e.val, sourceNames e.val.input e.val.materials.program) : Except String _)
#eval canonical "value" "value"
#eval exchange "x" "x"
#eval exchange "x" "x" [prim "%Predicate.0" [] bool]

end R50L06kProbe
```

</details>
