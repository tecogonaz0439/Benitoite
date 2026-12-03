# R50-L.06j2 の結果

基準 B_WORK は `6aefdebdbf1f9bc7ae0fc7f742f00cf2b80ba6fa`、ブランチは `m014/r50-l.06j2` である。担当は Claude（Opus）である。設計者の指示（2026-11-22）により、Lean は `<repo>/formal` で `remote-lake.sh claude-r50 <lake の引数>` を、処理系の判定は `remote-run.sh claude-r50 '<コマンド>'` を通して別機で走らせ、手元ではビルドも試験も走らせていない。

設計者の決定（2026-11-22）は「主な定理の前提を改めて、利用者のレコードと data を使う外部関数を Lean でも受理する」である。R50-L.06j では、主な定理が外部宣言の整形式を合成プログラム `StandardModel.program externals`（標準の data だけを持つ）の上で前提に取っていたため、正規名の入口が同じ宣言表の上の照合を加え、利用者の data を使う外部関数を断っていた。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| [ProgramExtensionTransport.lean](../../../../../formal/Benitoite/Release/Refinement/ProgramExtensionTransport.lean) | `Program.WellFormed.compose_external` を加えた。旧宣言の外部宣言の表の整形式の代わりに、拡張先 P' の宣言表の上の整形式を受ける。`Program.WellFormed.compose` の言明は変えず、証明をこの定理へ委ねた |
| [StandardModelComposedRows.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelComposedRows.lean) | `included_wellFormed` の前提を `(program externals).ExternalWF` から `P.ExternalWF` に改めた。合成プログラムの格納された宣言の整形式は外部宣言の表によらない既存の `definition_scoped`・`cons_scoped` から得る |
| [StandardModelApplication.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelApplication.lean) | `included_premises`・`included_guarantees` の前提を `P.ExternalWF` に改めた。旧の形の前提から同じ結論を得る `example` を加えた |
| [SurfaceLibrary.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceLibrary.lean) | `surface_guarantees`・`linked_main`・`checkProgramAccepted_guarantees`・`checkProgramAccepted_main` から前提 `hw : (program externals).ExternalWF` を除き、外部宣言の整形式を `hR.externalWF`（結合先の宣言表の上）から取る。旧の形の前提を受ける `example` を加えた |
| [Surface/PredicateProgramObservations.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateProgramObservations.lean) | `observations_preserved` から同じ前提を除いた（`checkProgramAccepted_main` と同じ前提に元のプログラムの整形式を加えた形を保つ） |
| [CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean) | R50-L.06j が加えた合成プログラムの宣言表の上の外部宣言の照合（`standardFormation` とその健全性、`LinkEvidence.externals`、文言 `external declaration is invalid over the standard declarations: …`）を除いた。`prepareCanonical_realizes`・`checkCanonical_realizes` の結論 (4) を除き、`checkCanonical_linked_complete`・`checkCanonical_linked_transfer` から前提 `externalWF` を除いた。利用者のレコード・data を使う外部宣言の正負の `#guard` を加えた |
| [SurfaceMainExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceMainExamples.lean)・[SurfaceCheckedMainExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceCheckedMainExamples.lean)・[Surface/PredicateMainExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateMainExamples.lean)・[SafeCheckPreservationExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SafeCheckPreservationExamples.lean)・[StandardModelApplicationExamples.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelApplicationExamples.lean) | 呼び出しを新しい前提に合わせた。例が自分の前提に持つ `(program externals).ExternalWF` は `Includes.externalWF` で P の上へ移して渡す |
| [01-12](../../../../../docs/design/01-spec/01-12-core-calculus.md)・[07-04](../../../../../docs/design/07-quality/07-04-formal-semantics.md) | 主な定理の外部宣言の前提の記述を改めた（下の「設計書の変更」） |

## 言明の変更

外部宣言の表の整形式を述べる宣言表を、合成プログラム `StandardModel.program externals` から、利用者の data とレコードを含むプログラム P（表層の系では結合先 `linkProgram (StandardModel.program externals) q.opPrim p`）へ移した。外部宣言の表そのもの（`externals`）は両者で同じであり（`Program.Extends.externals`）、変わるのは、整形式が型の名前と arity を引く宣言表だけである。

- `StandardModel` の系（`included_wellFormed`・`included_premises`・`included_guarantees`）は、前提 `hw : (program externals).ExternalWF` を `hw : P.ExternalWF` に替えた。
- 表層の系（`surface_guarantees`・`linked_main`・`checkProgramAccepted_guarantees`・`checkProgramAccepted_main`・`observations_preserved`）は前提 `hw` を除いた。これらは宣言表の実現 `hR : q.D.Realizes (linkProgram …)` を既に前提に取り、その欄 `Realizes.externalWF` が結合先の宣言表の上の整形式そのものである。旧の言明では、二つの宣言表の上の整形式を二つの前提で受けていた。新しい言明では結合先の上の一つだけを受け、同じ命題を二度受けない。
- 結論はどの定理も変えていない。

旧の前提は新しい前提を導く（`Includes.externalWF : (program externals).ExternalWF → P.ExternalWF`）。したがって新しい言明は旧の言明を導く。逆は成り立たない（利用者の data を使う外部宣言は P の上でだけ整形式である）。新しい言明が適用できる入力は旧の言明より広く、同じ入力での結論は同じである。

### 保証の対応表

| 旧の言明が持っていた保証 | 新しい言明での対応 |
|---|---|
| `included_wellFormed`: `P.WellFormed` | 同じ結論。旧の前提からは `included_wellFormed hI (hI.externalWF hw) hadd` で得る（`StandardModelComposedRows` の自身への適用の `example` は P = 合成プログラムで旧の証拠をそのまま渡す） |
| `included_premises`: `P.WellFormed`・`P.WellTyped (complete L T A)`・`P.EffectsOk`・`CoreAssumptions`・`TargetAgreement` | 同じ五つ。型付けは旧の証明でも `hI.externalWF hw`（= P の上の整形式）だけを読んでいた |
| `included_guarantees`: 進行・保存・実行列の保存・実行関数の健全性・開始の型付け・エフェクトの健全性・一段と到達先の対象健全性・事象一般の対象健全性・ラムダ名の形のエフェクトの健全性（`ProgramGuarantees` の十欄） | 同じ十欄。旧の前提を受けて `hI.externalWF hw` を渡す `example` を `StandardModelApplication.lean` に置いた |
| `surface_guarantees`: 結合先の `ProgramGuarantees` | 同じ結論。旧の前提 `hw` を追加で受ける形の `example` を `SurfaceLibrary.lean` に置いた（`hw` を使わずに通る） |
| `linked_main`: 開始の型付け・ε が空の場合の事象と未処理の操作の排除・到達した IO の対象（`MainGuarantees`） | 同じ結論 |
| `checkProgramAccepted_guarantees`・`checkProgramAccepted_main`: 元のソースの `Accepted` と結合先の `ProgramGuarantees`（と `MainGuarantees`） | 同じ結論 |
| `observations_preserved`: main の開始からの有限・無限の実行、非停止、終端の観測と効果の被覆の四つの同値 | 同じ結論 |
| 脱糖の型の保存（`Surface.desugar_typed`）・性質 1 の `link_additions` | 変更なし |
| `Program.WellFormed.compose` | 言明は同じ。証明を `compose_external` へ委ねた |
| `StandardModel.statement_premises`・`program_wellFormed`・`program_typed` | 変更なし（合成プログラム自身についての言明） |
| `prepareCanonical_realizes`・`checkCanonical_realizes` の結論 (4) `(program externals).ExternalWF` | 除いた。これは主な定理ではなく、正規名の入口の定理である。利用者の data を使う外部宣言を受理するので、受理した入力でこの命題は成り立たない。主な定理への接続に要る結合先の上の整形式は、結論 (2) `Realizes` の欄 `externalWF` が持つ |
| `checkCanonical_linked_complete`・`checkCanonical_linked_transfer`・`checkCanonical_linked_realized`: 結合先の `WellTyped` と `Accepted` | 同じ結論。前提 `externalWF` を除き、`realizes.externalWF` を使う |

## 正規名の入口の照合

`prepareCheckedParts` は、外部宣言の表を材料の宣言表（標準の data と利用者の data を含む）の上で `checkExternals` で検査する。この検査は R50-L.06j の前からあり、この単位でも変えていない。未知の型・型の数の不一致・名目 ID の不一致・重複などは、ここで断る。R50-L.06j が正規名の入口にだけ加えた二度目の検査（標準の宣言表の上）を除いた。利用者の定義の鍵の照合、標準関数の宣言の照合、信頼する実装の署名を使わないことの照合は保った。

## 完了条件

| 項目 | 結果 |
|---|---|
| 1. 主な定理の前提を改め、保証の対応表を書く | 完了。上の「言明の変更」と「保証の対応表」 |
| 2. 正規名の入口の照合を改め、利用者の data・レコードを使う外部関数を受理する。ほかの拒否は保つ | 完了。下の「正負の対照」 |
| 3. 実入口と処理系の判定 | 完了。下の「正負の対照」と「処理系の判定」 |
| 4. 既存の定理と例が既定のビルドで通る | 完了。既定のビルドは一回目から終了 0（2592 ジョブ）、`sorry` は 0 件。壊れた証明はなかった（下の「最初の一群」） |
| 5. 01-12 と 07-04 を同じ変更で直す | 完了。下の「設計書の変更」 |

## 局所検査

以下の `L` は `<repo>/formal` で `remote-lake.sh claude-r50` を表す。既定のビルドには `lakefile.toml` の `-M 12288` が適用される。

| コマンド | 終了と出力 |
|---|---|
| `L build`（言明と呼び出しを改めた後、一回目） | 終了 0、`Build completed successfully (2592 jobs).`、`sync=1s run=3654s rc=0`。別機の写しは B_WORK より古い基準から増分でビルドした。ログの `rg -n '\bsorry(Ax)?\b'` は該当 0 行。変えたファイルに新しい警告はない（`SurfaceCheckedMainExamples.lean` の警告 3 件は変えていない 359・404・451 行のもの） |
| `L env lean -M 12288 <tmp>/ProbeUserExternals.lean` | 終了 0、`sync=2s run=3s rc=0`。`#guard` 12 件が通った。出力は「正負の対照」 |
| `L build`（`CheckInput.lean` に恒久の `#guard` を加えた後、二回目） | 終了 0、`Build completed successfully (2592 jobs).`、`sync=1s run=97s rc=0`。`CheckInput` は 73 秒。`sorry` は 0 行。`CheckInput.lean` の警告はない |
| `L env lean -M 12288 <tmp>/AxiomsJ2.lean` | 終了 0、`sync=2s run=1s rc=0`。出力は「A-L」 |
| `git diff --check 6aefdebdbf1f9bc7ae0fc7f742f00cf2b80ba6fa` | 終了 0、出力なし |

Rust のファイルに差分はない（`git diff 6aefdebdb… --stat -- crates` は空）。

### 最初の一群

前提を改めた後の一回目のビルドで、壊れた証明はなかった。前提を受け渡すだけの呼び出し元は、ビルドの前に `rg` で全件を探して直した（`included_premises`・`included_guarantees`・`included_wellFormed`・`surface_guarantees`・`linked_main`・`checkProgramAccepted_guarantees`・`checkProgramAccepted_main`・`observations_preserved` と CheckInput の三つの定理）。残りの見込みはない。

## 正負の対照

`ProbeUserExternals.lean`（下に全文）は、公開の `checkCanonical`（正規名の入口）と `prepare`（交換名の入口）に直接入力を渡す。利用者の data `Box[T]`（構成子 `Empty`・`Full(Integer, T)`）とレコード `Point`（欄 `x`・`y`）を組込みの表の data 宣言に置いた。

| 外部関数 | 入口 | 結果 |
|---|---|---|
| `(x0: Integer) -> Point`（利用者のレコードを結果に） | `checkCanonical` | `Except.ok ()` |
| `(x0: Box[Integer]) -> Integer`（利用者の data を引数に） | `checkCanonical` | `Except.ok ()`（R50-L.06j では `external declaration is invalid over the standard declarations: …` で拒否） |
| `(x0: Box[Integer]) -> Option[Point]`（入れ子） | `checkCanonical` | `Except.ok ()` |
| `(x0: Box[Integer]) -> Point` | `prepare` | `Except.ok ()` |
| `(x0: Integer) -> Integer`・`(x0: Option[Integer]) -> Integer` | `checkCanonical` | `Except.ok ()`（`#guard` のみ） |
| `(x0: Nope) -> Integer`（未知の型） | `checkCanonical` | `Except.error "external data declaration missing or wrong arity: Nope"` |
| `(x0: Box) -> Integer`（型の数が少ない） | `checkCanonical` | `Except.error "external data declaration missing or wrong arity: Box"` |
| `(x0: Integer) -> Point[Integer]`（型の数が多い） | `checkCanonical` | `Except.error "external data declaration missing or wrong arity: Point"` |
| `(x0: Option[Nope]) -> Integer`（入れ子の未知の型） | `checkCanonical` | `Except.error "external data declaration missing or wrong arity: Nope"` |
| `(x0: Nope) -> Integer` | `prepare` | `Except.error "external data declaration missing or wrong arity: Nope"` |

同じ正負の五つの形（レコードの結果、data の引数と入れ子、未知の型、少ない型の数、多い型の数）を、恒久の `#guard` として `CheckInput.lean` の例の節に置いた（未知の型の名前は `Unknown`）。

## 処理系の判定

`remote-run.sh claude-r50 '<コマンド>'`（作業木の写しの根で実行）で `cargo run -q -p benitoite -- check <ファイル>` を走らせた（`sync=1s run=2s rc=0`）。負例は、既存の fixture `testdata/external/records/` の `main.bnt` を別機の一時ディレクトリへ写し、一行だけを `sed` で置き換えて作った。

| 入力 | 終了と診断 |
|---|---|
| `testdata/external/records/main.bnt`（利用者のレコード `Point` を引数と結果に、利用者の data `Shape`・`Color`・`Plain`・`MyError` を引数と結果と `Result`・`Option` の中に使う） | 0 |
| `testdata/external/wit-generic-values/main.bnt`（型引数を持つ利用者のレコード・data） | 0 |
| `records` の `move(p: Point)` を `move(p: Nope)` に替えたもの（未知の型） | 2、`error[E0301]: cannot find `Nope` in this scope` |
| 同じく `move(p: Point[Integer])`（型の数の不一致） | 2、`error[E0410]: `Point` expects 0 type argument(s) but 1 were given` |
| `records` の `shape(s: Shape)` を `shape(s: Option[Shape, Integer])` に替えたもの（型の数の不一致） | 2、`error[E0410]: `Option` expects 1 type argument(s) but 2 were given` |
| `testdata/external/record-mismatch/main.bnt`（WIT との欄の名前の食い違い） | 2、E1008・E1009 |

処理系は利用者のレコードと data を使う外部宣言を受理し、未知の型と型の数の不一致を断る。Lean の正規名の入口の判定は、この単位で処理系の向きにそろった（WIT との構造照合は Lean の判定の範囲の外である）。

## 一時検査と恒久の例の作成時の関門

CheckInput.lean に加えた `#guard` は、正規名の入口（公開の `checkCanonical`）が利用者のレコード・data を使う外部宣言を受理し、未知の型と型の数の不一致を断ることを確かめる。

| 問い | 答え |
|---|---|
| 守る契約 | 正規名の入口は、利用者のレコードを結果に、利用者の data を引数に使う外部宣言を受理し（03-10「型の対応」）、未知の型と型の数の不一致を `checkExternals` の文言で断る |
| 捕まえる退行 | 結合のための照合を再び合成プログラムの宣言表の上で行い、利用者の data を使う外部宣言を断る（R50-L.06j の形）。または外部宣言の検査を外して未知の型を受理する |
| 既存の試験との違い | 既存の例は標準関数の結合と交換名の入口の外部宣言（`FormatExamples`）を調べる。正規名の入口で利用者の型を使う外部宣言の対照はない。正の `#guard` のうち data を引数に使う形は、基準 B_WORK の判定では失敗する（R50-L.06j の結果の表の `Box` の行が同じ入力の拒否を記録している） |
| 試験専用の差し込み口 | 不要。公開の `checkCanonical` を使う |

否定の例は、期待する文言 `external data declaration missing or wrong arity: <名前>` の一致まで確かめ、別の検査に断られて通ることを防ぐ。

## 設計書の変更

- 01-12「確かめる性質」の `included_guarantees` の段落: 前提を `P.ExternalWF` に改め、理由（03-10 の型の対応と、旧の前提から新しい前提が導かれること）を加えた。
- 01-12 の `surface_guarantees` の段落: 外部宣言表の構造検証を別の前提とする記述を、`Realizes` の欄が結合後の P の宣言表の上で持つ記述に改めた。
- 07-04 の `SurfaceMain`・`SurfaceLibrary`・`SurfaceDeclarationAgreement`・`ProgramExtensionTransport`・`StandardModelApplication` の段落と、前提の表の「標準の宣言を含むプログラムの条件」の行: 同じ変更を反映し、`compose_external` を加えた。

## A-L

`AxiomsJ2.lean` の `#print axioms` の出力である。出力中の改行は詰めた。全て許可された三公理の範囲にあり、`sorryAx` は 0 件である。

```text
'Benitoite.Release.Refinement.Program.WellFormed.compose_external' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Program.WellFormed.compose' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.included_wellFormed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.included_premises' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.included_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.Includes.externalWF' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.linked_main' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.checkProgramAccepted_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.checkProgramAccepted_main' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateProgramSemantics.observations_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.desugar_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.step_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_realizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_realizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_complete' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_realized' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 編集の範囲の追加

単位の行の「編集」は依頼文が定めていないので、依頼の 1〜5 に要るファイルを編集した。`ProgramExtensionTransport.lean` は、合成プログラムの上の外部宣言の整形式を要しない整形式の合成（`compose_external`）を置くために編集した。既存の `compose` の言明は変えていない。`Surface/PredicateProgramObservations.lean` と各 `Examples` は、言明を改めた定理の呼び出し元である。

## 計画からのずれと申し送り

- 表層の系の言明は、前提 `hw` の型を結合先に替える形ではなく、前提を除く形にした。宣言表の実現 `hR` の欄が同じ命題を結合先の上で持つので、型を替えるだけでは同じ前提を二度受けるためである。`StandardModel` の系は `Realizes` を前提に持たないので、`P.ExternalWF` を前提に残した。
- 正規名の入口の定理 `prepareCanonical_realizes`・`checkCanonical_realizes` の結論から (4) を除いた。後の単位（L.06k・L.06l・R50.08c）がこの四つ組を分解していれば、三つ組に直す必要がある。この単位の時点の作業木には、この二つを使う箇所は `checkCanonical_linked_realized` のほかにない。
- 処理系の Rust のファイルは変えていない。clippy と統合試験は走らせていない。
- 作業末の work、全比較、独立レビューは取りまとめの担当であり、未実施である。最大常駐量は未取得である。

<details>
<summary>ProbeUserExternals.lean</summary>

```lean
import Benitoite.Exchange.CheckInput

/-! 正規名の入口が、利用者のレコード・data を使う外部宣言を受理し、未知の型と型の数の不一致を断ることの対照。 -/
open Lean Benitoite.Exchange
open Benitoite.Exchange.CheckInput

namespace R50L06j2Probe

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

def stdlib : StdlibInput := { group := "r50", name := "linking", functions := [], impls := [] }

def canonical (i : Input) (data : List DataEntry := []) : Except String Unit :=
  (checkCanonical i (builtins data) stdlib []).map fun _ => ()

def exchange (i : Input) (data : List DataEntry := []) : Except String Unit :=
  (prepare i (builtins data) stdlib []).map fun _ => ()

def failsWith (r : Except String Unit) (prefix_ : String) : Bool :=
  match r with
  | .ok _ => false
  | .error e => e.startsWith prefix_

def intTy : Ty := .base "Integer"

def boxDecl : DataEntry := {
  package := "root", typeName := "Box", name := "Box", ntys := 1, variances := [.covariant],
  isRecord := false, extensible := false, builtin := .ordinary,
  ctors := [⟨some "Empty", none, "Box.Empty", []⟩, ⟨some "Full", none, "Box.Full", [intTy, .tvar 0]⟩] }

def pointDecl : DataEntry := {
  package := "root", typeName := "Point", name := "Point", ntys := 0,
  isRecord := true, extensible := false, builtin := .ordinary,
  ctors := [{ name := "Point", fields := some ["x", "y"], args := [intTy, intTy] }] }

def external (params : List Ty) (ret : Ty) : Input :=
  { base with externals := [.function 0 4 "probe" (header ((List.range params.length).map (s!"x{·}")) params ret) []] }

def userData : List DataEntry := [boxDecl, pointDecl]

-- 正の例: 利用者のレコードを結果に、利用者の data を引数に、入れ子でも使う。
#eval canonical (external [intTy] (.data "Point" [])) userData
#eval canonical (external [.data "Box" [intTy]] intTy) userData
#eval canonical (external [.data "Box" [intTy]] (.data "Option" [.data "Point" []])) userData
#eval exchange (external [.data "Box" [intTy]] (.data "Point" [])) userData

#guard (canonical (external [intTy] (.data "Point" [])) userData).isOk
#guard (canonical (external [.data "Box" [intTy]] intTy) userData).isOk
#guard (canonical (external [.data "Box" [intTy]] (.data "Option" [.data "Point" []])) userData).isOk
#guard (exchange (external [.data "Box" [intTy]] (.data "Point" [])) userData).isOk
-- 標準の data と基本型だけの宣言も引き続き受理する。
#guard (canonical (external [intTy] intTy)).isOk
#guard (canonical (external [.data "Option" [intTy]] intTy)).isOk

-- 負の例: 未知の型、型の数の不一致（多い・少ない）、宣言のない data の入れ子。
#eval canonical (external [.data "Nope" []] intTy) userData
#eval canonical (external [.data "Box" []] intTy) userData
#eval canonical (external [intTy] (.data "Point" [intTy])) userData
#eval canonical (external [.data "Option" [.data "Nope" []]] intTy) userData
#eval exchange (external [.data "Nope" []] intTy) userData

def missing := "external data declaration missing or wrong arity: "
#guard failsWith (canonical (external [.data "Nope" []] intTy) userData) (missing ++ "Nope")
#guard failsWith (canonical (external [.data "Box" []] intTy) userData) (missing ++ "Box")
#guard failsWith (canonical (external [intTy] (.data "Point" [intTy])) userData) (missing ++ "Point")
#guard failsWith (canonical (external [.data "Option" [.data "Nope" []]] intTy) userData) (missing ++ "Nope")
#guard failsWith (exchange (external [.data "Nope" []] intTy) userData) (missing ++ "Nope")
-- 旧の照合の文言はもう出ない。
#guard !(failsWith (canonical (external [.data "Box" [intTy]] intTy) userData)
  "external declaration is invalid over the standard declarations: ")

end R50L06j2Probe
```

</details>
