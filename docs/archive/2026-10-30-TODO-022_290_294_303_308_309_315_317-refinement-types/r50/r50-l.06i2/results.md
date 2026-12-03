# R50-L.06i2 辞書付きの名前の依存列の結果

基準 B_WORK は `fa067558dfd72a1dca7a54bb788fd9b07b8a5dd4`、ブランチは `m014/r50-l.06i2` である。担当は Claude（Opus）のサブエージェントである。設計者の指示（2026-11-22）により、Lean は `<repo>/formal` で `remote-lake.sh claude-r50 <lake の引数>`、処理系は `remote-run.sh claude-r50 '<コマンド>'` で別機に送って走らせた。手元ではビルドも試験も走らせていない。以下の表の `L` は前者、`R` は後者の包みを表す。

## 変更の要点

| 対象 | 変更 |
|---|---|
| 表層の有効範囲 `Expr.Scoped` | `funDicts`・`methName`・`opDicts` の値の引数の型の列を依存列として読む。新しい `scopedParamTypes` は、i 番目の型を値の変数の上限に i を足した文脈で読む。 [表層の有効範囲](../../../../../formal/Benitoite/Release/Refinement/Surface/Scoped.lean) |
| 型付けの規則 `E_FunDicts`・`E_MethName`・`E_OpDicts`（閉じた表層と開いた表層） | 値化の型を、外側の文脈へ戻した列 `outerParams ps 0` で与える。前提の `paramsIndependent ps 0 = true` を末尾に加えた。呼び出しの頭（`E_CallDirect`）は値の引数の型の列を読まないので、変えていない。 [規則](../../../../../formal/Benitoite/Release/Refinement/Surface/Rules.lean)・[開いた表層の規則](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean) |
| 脱糖 | 三つの値化のラムダの引数の型を `outerParams ps 0` にした。 [脱糖](../../../../../formal/Benitoite/Release/Refinement/Surface/Desugar.lean) |
| 検査器 | 推論（`CheckInfer`・`CheckOpenInfer`）は、先行する引数を参照する列の値化を `dependent dictionary value parameters` で断る。導出の検査（`CheckNoRangeClauses`・`CheckOpen`）は同じ列で型を検査し、`paramsIndependent ps 0` を加えた。 |
| 本体の有効範囲の検査（新規） | `Surface/CheckBodyScoped.lean`。`Block.Scoped` を構文に沿って有限に検査する `block` と、本体の支持 `CheckSource.BlockSupport` の下での健全性 `block_sound` を置いた。 [本体の有効範囲の検査](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckBodyScoped.lean) |
| 正規名の準備 | 述語を解決した後の関数と実装のメソッドの本体に `CheckBodyScoped.block` をかける `checkBodyScopes` を加え、`CheckedParts.bodyScopes` に証拠を置いた。拒否の文言は `invalid function body scope`・`invalid implementation body scope` である。`prepareCanonical_wellFormed` から本体の `Block.Scoped` の二つの前提を外した。 [準備](../../../../../formal/Benitoite/Exchange/CheckInput.lean) |
| 01-12・07-04 | 01-12「型クラス」の表の後に、値の引数の型の列の読み方と値化の限定の決定を置いた。操作の値化の段落と、名前の範囲条件の表の `Expr.Scoped` の行を直した。07-04 に正規名の準備の本体の有効範囲の検査の段落を置き、モジュールの表の行に `Surface.CheckBodyScoped` を加えた。 |

依頼の「核の `Ty.fn` の形成」は変えていない。核の `Ty.fn` は引数の型を平らに読む非依存の関数型であり、`shiftV` や代入も引数を同じ切れ目で移すので、形成だけを依存列に変えると核の補題が保たれない。依存する関数型は既存の `dependentFn` が表す。値化の注釈は、外側へ戻した列の `Ty.fn` について要求する。

先行する引数を参照する列の値化（`bind g <- bound` など）は、この単位の後も Lean が断る。依存するラムダ `dependentLam` は結果の型と潜在効果を持つ依存列を要するが、表層の `funDicts`・`methName`・`opDicts` は結果の型を持たず、交換の欄にもない（下の「申し送り」）。

## 最初の一群

規則を改めた直後の既定ビルド（`L build`、`run=2375s`、終了 1）で壊れた証明は、次の 1 ファイル 1 定理だけだった。

| ファイル | 定理 | 原因と修正 |
|---|---|---|
| `Surface/OpenMethodRangeExamples.lean` | `method_value` | 注釈の `simp` が `outerParams [] 0` を簡約しなかった。`simp` の引数に `outerParams` を加えた |

同じ実行の `CheckOpen.c` の clang の異常終了と、四つのファイルの `CheckDeclarations.olean` の欠けは、止めた前の実行（台本の不具合で待っていたもの）が別機の同じ写しで続いていたための競合と見て、同じコマンドを再び走らせた。再実行ではこれらは出なかった。本体の有効範囲の検査を加えた後の再実行（`run=3078s`、終了 1）では、`CheckInput.lean` の予約語 `scoped` を変数名に使った構文の誤りと、`Monad2Examples.lean` の `simp` に `scopedParamTypes` が要ることの二件だけが出た。この時点の残りの見込みは、修正と増分の再ビルド（約 10 分）、実入口の探り（約 10 分）、全件の書き出しの照合（約 1 時間 10 分）、記録（約 20 分）であった。

主な定理（型付けの保存・進行・エフェクトの健全性・脱糖の型の保存・表層の系）の証明は、規則の前提が広がったことによる修正を要しなかった。`Property1`・`OpenSurfaceProperty1`・`ScopedProof`・`OpenSurfaceScoped`・検査器の健全性の三つの場合は、規則の改めと同時に、列を `outerParams ps 0` に読み替えて直した。

## 完了条件

| 条件 | 結果 |
|---|---|
| 1. 辞書付きの名前の仮引数の列を依存列として読む | 完了。表層の有効範囲は依存列で読む。値化の規則は外側へ戻した列で型付け、先行する引数を参照する列の値化は断る（上記）。核の `Ty.fn` の形成は変えていない（上記の理由） |
| 2. 既存の定理と例が通る。主な定理の言明は変えない | 完了。既定ビルドは終了 0。主な定理の言明は変えていない。変えた言明は `prepareCanonical_wellFormed`（前提を外した。やること 4）と、範囲の構文の補題 `desugar_methName_ranges`・`desugar_opDicts_ranges`・同 `_no_ranges` の等式の右辺（脱糖の変更に合わせた） |
| 3. P1 候補と対照を実入口が受理する | 完了（表層の実入口）。下の「実入口の探り」。交換を通した `checkCanonical` は、処理系の書き出しと Lean の読者の版がこの基準で接続していないため走らせられなかった |
| 4. 本体の有効範囲の検査を正規名の準備に加え、前提から外す | 完了。処理系の全件の書き出しの本体で新しい拒否が無いことを、下の「全件の本体の有効範囲」で確かめた |
| 5. 01-12 と 07-04 を同じ変更で直す | 完了 |

## 検査

| コマンド | 終了と出力 |
|---|---|
| `L build`（着手時） | 終了 0、`Build completed successfully (2592 jobs).`、`run=1s` |
| `L build`（規則を改めた後、一回目） | 台本の不具合（別機のコマンドの改行）で終了 2。取りまとめの指示で同じコマンドを再び走らせた |
| `L build`（規則を改めた後） | 終了 1、`run=2375s`。誤りは「最初の一群」 |
| `L build`（本体の検査を加えた後） | 終了 1、`run=3078s`。誤りは「最初の一群」 |
| `L build`（最終） | 終了 0、`Build completed successfully (2594 jobs).`、`run=90s`。ログの `rg -c '\bsorry(Ax)?\b'` は 0、`declaration uses 'sorry'` も 0 |
| `L env lean -M 12288 <tmp>/AxiomsL06i2.lean` | 終了 0。公理は後掲 |
| `L env lean -M 12288 <tmp>/SurfaceDependentDictionary.lean` | 終了 0。出力は「実入口の探り」 |
| `R 'bash r50-probe/check.sh'`（処理系の判定） | 終了 0。下表 |
| `R 'bash r50-probe/corpus.sh'`・`R 'bash r50-probe/corpus2.sh'` | 終了 0。「全件の本体の有効範囲」 |
| `git diff --check fa067558dfd72a1dca7a54bb788fd9b07b8a5dd4` | 終了 0、出力なし |

Rust のファイルは最終の差分に含まない（探りの一時の試験は消した）。clippy と統合試験は走らせていない。作業末の work、全比較、独立レビューは取りまとめの担当であり、未実施である。最大常駐量は未取得（計画上の非採取）である。

## 処理系の判定

別機で `cargo build -q -p benitoite` の後、各入力に `target/debug/benitoite check` を走らせた（`sync=22s run=70s rc=0`）。`dep-call` は依頼の入力、`plain-call` は第三引数を `Integer` にした対照である。`*-value` は `bind g <- bound` で値にしてから呼ぶ形、`dep-method-*` はトレイトのメソッドの第三引数に同じ篩を置いた形である。

| 入力 | 終了 | 診断 |
|---|---:|---|
| `dep-call` | 0 | なし |
| `plain-call` | 0 | なし |
| `dep-value` | 0 | なし |
| `plain-value` | 0 | なし |
| `dep-method-call` | 0 | なし |
| `dep-method-value` | 0 | なし |

処理系は値化の形も受理する。Lean は `dep-value`・`dep-method-value` を断る（申し送り）。メソッドの二つの入力は、既存の書き手（`named_class_tables`）がメソッドの宣言の型と核の型の不一致の表明（`exchange.rs` の 5334 行）で止まり、交換を書き出せなかった。

## 実入口の探り

交換を通した `checkCanonical` は、この基準では走らせられなかった。処理系の全件の書き出し（`CorpusStream`）は corpus 17・表 8 を書くが、Lean の読者は corpus 18・表 9 だけを受ける。版 18 の形に整えて書き出しても、標準表との照合（`linked data declaration disagrees with the standard table: [Benitoite.IO.File.Info]`）と `prepare` の `issuerEffects membership mismatch` で、依頼の入力も対照も同じく準備で止まった。新版の接続は後の単位（R50.08c）の担当である。

そこで、同じ形を表層の材料で書き、表層の実入口 `CheckAccept.checkProgramAccepted` と、正規名の準備が使う本体の検査 `CheckBodyScoped.block` にかけた。辞書は既存の例のクラス `Paths` と実装 `paths` を使い、`T` を `Unit` に具体化した。値の引数の型は、処理系の書き出しと同じく依存列の番号で書いた（第三引数の篩で `lower` が番号 1）。

| 入力 | `checkProgramAccepted` | 本体の有効範囲 |
|---|---|---|
| 依存する呼び出し `bound(item: (), lower: 0, upper: 1)` | `accepted` | `true` |
| 対照（第三引数が `Integer`） | `accepted` | `true` |
| 篩を誤らせた呼び出し（`lower: 2, upper: 1`） | `rejected: [0, 1, 1]: type or certificate check failed` | `true` |
| 依存する列の値化 | `rejected: [0, 1, 1, 0]: dependent dictionary value parameters` | `true` |
| 対照の値化 | `accepted` | `true` |

`#guard` 4 件が通った。定理 `dependent_head_scoped` は、R50-L.06i の `DependentDictionary.lean` で否定した辞書付きの頭の有効範囲が、依存列の読みで成り立つことを示す（公理は `[propext, Classical.choice, Quot.sound]`）。

## 全件の本体の有効範囲

処理系の全件の書き出し（`export_desugar_corpus`、`--ignored`、`run=3164s`）の各定義を、版の検査と準備の表の照合を通さずに `SurfaceDef.toSurface` で変換し、`CheckBodyScoped.block` にかけた。原子の一覧は `atomsFor` から作った。入力 1832 件、検査した定義 61808 件である。処理系が断った入力など 449 件は、組み込みの表に行がないので数えていない。

| 回 | 本体の文脈 | 拒否 |
|---|---|---|
| 一回目 | 各定義の見出しの個数 | 6002 定義（1002 入力）。全て実装のメソッドの本体 |
| 二回目 | 型パラメータに実装の型パラメータを足した | 同じ 6002 定義 |
| 三回目 | 値の変数に実装の辞書の個数を足した（`ImplDecl.Scoped` と同じ） | 0 定義 |

一回目と二回目の拒否は、探りの文脈の誤りであった。`show.bnt` の `Show[Option[T]].show` で調べると、メソッドの定義の見出しは実装の型パラメータを含むが、実装の辞書を含まない。本体は実装の辞書を番号 2 で参照する。正規名の準備の検査は `ImplDecl.Scoped` と同じく `id.dictTys.length + ms.params.length` を使うので、この差は準備の検査には無い。利用者の関数の本体に拒否は無かった。

### 三回目の結果

`R 'bash r50-probe/corpus2.sh'` は終了 0、`run=577s` であった。出力は `inputs: 1832; checked definitions: 61808`、`1381 ok`、組み込みの表に行のない入力 449 件で、`SCOPE-REJECT` の行は 0 である。処理系が受理して書き出した全ての利用者の関数と実装のメソッドの本体（辞書付きの名前を含む）は、依存列で読む本体の有効範囲を満たす。

## A-L の公理

`AxiomsL06i2.lean` の出力を一行ずつに詰めた。全て許可された三公理の範囲にあり、`sorryAx` は 0 件である。

```text
Benitoite.Release.Refinement.progress: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.preservation: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.effect_soundness: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.desugar_typed: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound: [propext, Classical.choice, Quot.sound]
Benitoite.Exchange.CheckInput.prepareCanonical: [propext, Classical.choice, Quot.sound]
Benitoite.Exchange.CheckInput.checkCanonical: [propext, Classical.choice, Quot.sound]
Benitoite.Exchange.CheckInput.prepareCanonical_wellFormed: [propext, Classical.choice, Quot.sound]
Benitoite.Exchange.CheckInput.prepareCanonical_support: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.HasTypeQ.scoped_ranges: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.outerParams_scoped: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.CheckBodyScoped.block: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.CheckBodyScoped.block_sound: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.CheckBodyScoped.expr_sound: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.Check.funDicts_step: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.Check.methName_step: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.Check.opDicts_step: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.MethodRangeExamples.value_typed: [propext, Classical.choice, Quot.sound]
Benitoite.Release.Refinement.Surface.OpenMethodRangeExamples.method_value: [propext, Classical.choice, Quot.sound]
```

## 一時検査の作成時の関門

恒久の試験は加えていない。一時の検査の四つの問いへの答えである。

| 問い | `SurfaceDependentDictionary.lean` | 全件の本体の有効範囲 |
|---|---|---|
| 守る契約 | 後ろの引数の篩が前の引数を参照する辞書付きの関数を、実入口が呼び出しとして受理し、篩を誤らせた呼び出しを断る | 正規名の準備に加えた本体の有効範囲の検査が、処理系の受理した本体を断らない |
| 捕まえる退行 | 値の引数の型の列を平らに読み、正しい呼び出しを有効範囲か型付けで断る。または篩の検査を飛ばす | 本体の検査が、処理系の書き出す本体の番号の規約と食い違う |
| 既存の試験との違い | R50-L.06i は否定を証明しただけで、受理を確かめていない。既存の辞書付きの例の列は篩を持たない | 既存の試験は本体の有効範囲を前提に取り、検査しなかった |
| 試験専用の差し込み口 | 不要。公開の `checkProgramAccepted` と `CheckBodyScoped.block` を呼ぶ | 不要。既存の書き出しの試験と公開の変換を使った |

## 編集の範囲の追加

範囲の外で編集したのは次のファイルである。いずれも判定の中身・主な定理の言明・利用者が書ける形・交換の形を変えない。

| ファイル | 理由 |
|---|---|
| `Surface/CheckBodyScoped.lean`（新規） | 本体の有効範囲の有限検査を、`CheckInput` の外に置く。表層の定義だけに依存する |
| `Surface/RangeSyntaxLemmas.lean` | 脱糖の等式の補題を、脱糖の変更に合わせた |
| `Surface/MethodRangeExamples.lean`・`OpenMethodRangeExamples.lean`・`Monad2Examples.lean` | 例の証明を新しい規則と有効範囲に合わせた |
| `Exchange/CheckInput.lean` | `parts_signatures`・`parts_resolved_support` を `prepareCheckedParts` の前へ移した（本体の検査の健全性に使う）。完全な名前は変えていない |

## 計画からのずれと申し送り

- 先行する引数を参照する値の引数の列の値化（関数・メソッド・操作）は、処理系が受理し、Lean が `dependent dictionary value parameters` で断る。受理するには、値化の結果の型（と潜在効果）を表層の構文に持たせ、依存するラムダへ脱糖する必要がある。交換の `funDicts`・`methName`・`opDicts` は `eff` を持つが結果の型を持たない。表層の構成子の欄と交換の形を変えるので、この単位では行わなかった。項目として扱うかを取りまとめが判断する。処理系の核の書き出しも、この値化を `lam` の平らな引数の型として書く（`exchange.rs` の辞書を使う関数の値化の分岐）。
- 値化のラムダの引数の型は `outerParams ps 0` になった。外側の値の変数を参照する型引数を持つ値化では、処理系の核の書き出し（依存列の番号のまま `lam` に書く）と脱糖の結果が食い違いうる。全比較で確かめていない。
- 交換を通した `checkCanonical` の確かめは、書き出し（corpus 17・表 8）と読者（corpus 18・表 9）の接続の後（R50.08c）に、上の入力で行う必要がある。トレイトのメソッドの篩付きの引数は、既存の書き手が表明で止まるので、交換に出せない。
- 正規名の準備に加えた二つの拒否（`invalid function body scope`・`invalid implementation body scope`）は、全件の書き出しの本体では探りで確かめたが、実際の `checkCanonical` の全比較では確かめていない。L.06j・L.06k・R50.08c に申し送る。`CheckInput.lean` の `CheckedParts` に欄 `bodyScopes` を足した。

<details>
<summary>SurfaceDependentDictionary.lean</summary>

```lean
import Benitoite.Release.Refinement.Surface.CheckAccept
import Benitoite.Release.Refinement.Surface.CheckBodyScoped
import Benitoite.Release.Refinement.Surface.CheckMethodRangeExamples

/-! R50-L.06i2 の一時の探り。辞書付きの関数の後ろの引数の篩が前の引数を参照する形
`bound[T: Paths](item: T, lower: Integer, upper: Integer{x | lower <= x}) -> Integer` を、
実入口 `CheckAccept.checkProgramAccepted` と本体の有効範囲の検査が受理することを確かめる。
第三引数を `Integer` にした対照、篩を誤らせた呼び出し、値として使う形も並べる。 -/
namespace R50L06i2Probe
open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface CheckTables
noncomputable section

def int : Ty := .base .integer
def unit : Ty := .base .unit
def accept : CheckAccept.AcceptInput :=
  { ok := "Ok", rules := fun _ => none, limits := ⟨⟨100,100⟩,⟨100,100⟩⟩,
    methodKey := fun i m => i ++ "." ++ m }
def baseInput : Check.Input :=
  { CheckMethodRangeExamples.input with
    builtinSource := .custom {CheckMethodRangeExamples.builtins with sat := fun _ _ p => p = {}},
    satDec := fun _ _ p => !p.equality && !p.key, proofSteps := 1000 }

def lit : Nat → Expr
  | 0 => .literal (.integer ⟨0, by decide⟩)
  | 1 => .literal (.integer ⟨1, by decide⟩)
  | _ => .literal (.integer ⟨2, by decide⟩)

/-- 第三引数の型。依存するときは篩が第二引数（番号 1）と篩の束縛（番号 0）を参照する。 -/
def upperTy (dependent : Bool) : Ty := if dependent then .refined int (.le (.var 1) (.var 0)) else int
def params (dependent : Bool) : List Ty := [.tvar 0, int, upperTy dependent]

/-- 辞書の引数が値の引数の前に並ぶので、本体では upper が番号 0 である。 -/
def bound (dependent : Bool) : Surface.Def :=
  { tparams := [TypeCtx.valueParam], neffs := 0, names := ["item", "lower", "upper"],
    params := params dependent, ret := int, eff := Eff.empty, dictParams := [("Paths", 0)],
    body := .last (.local 0) }

/-- 実装 `paths` の辞書で T を Unit に具体化する。値の引数の型は依存列の番号のまま書く（処理系の書き出しと同じ）。 -/
def head (dependent : Bool) : Expr :=
  .funDicts "bound" [unit] [] [.impl "paths" [] []] ["item", "lower", "upper"] [unit, int, upperTy dependent]

def callMain (dependent : Bool) (lower upper : Nat) : Surface.Def :=
  { tparams := [], neffs := 0, names := [], params := [], ret := int, eff := Eff.empty,
    body := .last (.call (head dependent) [some "item", some "lower", some "upper"] [0, 1, 2]
      (.cons .unit (.cons (lit lower) (.cons (lit upper) .nil)))) }

/-- 値として使い、束縛した名前を呼ぶ。 -/
def valueMain (dependent : Bool) : Surface.Def :=
  { tparams := [], neffs := 0, names := [], params := [], ret := int, eff := Eff.empty,
    body := .bind .bind (.fn ["item", "lower", "upper"] [unit, int, upperTy false] int Eff.empty) (head dependent)
      (.last (.call (.local 0) [some "item", some "lower", some "upper"] [0, 1, 2]
        (.cons .unit (.cons (lit 0) (.cons (lit 1) .nil))))) }

def materials (dependent : Bool) (main : Surface.Def) : Materials :=
  { CheckMethodRangeExamples.materials with defs := [("bound", bound dependent), ("main", main)] }

def accepted (m : Materials) : String :=
  match CheckAccept.checkProgramAccepted (m.input baseInput) accept m.program with
  | .ok () => "accepted"
  | .error (.typing e) => s!"rejected: {e.path}: {e.reason}"
  | .error (.cover _ _) => "rejected: cover"

/-- 本体の有効範囲の検査（正規名の準備が使うもの）を、全ての本体に適用する。 -/
def bodyScoped (m : Materials) : Bool :=
  m.defs.all fun (_, d) => CheckBodyScoped.block (m.input baseInput).formation d.rangeParams.length
    d.tparams.length d.neffs d.coreParams.length d.body

#eval [("dependent call 0<=1", accepted (materials true (callMain true 0 1)), bodyScoped (materials true (callMain true 0 1))),
  ("plain call", accepted (materials false (callMain false 0 1)), bodyScoped (materials false (callMain false 0 1))),
  ("dependent call 2<=1", accepted (materials true (callMain true 2 1)), bodyScoped (materials true (callMain true 2 1))),
  ("dependent value", accepted (materials true (valueMain true)), bodyScoped (materials true (valueMain true))),
  ("plain value", accepted (materials false (valueMain false)), bodyScoped (materials false (valueMain false)))]

#guard accepted (materials true (callMain true 0 1)) == "accepted"
#guard accepted (materials false (callMain false 0 1)) == "accepted"
#guard accepted (materials true (callMain true 2 1)) != "accepted"
#guard bodyScoped (materials true (callMain true 0 1)) && bodyScoped (materials false (callMain false 0 1))

/-- 規則を改める前に成り立たなかった表層の有効範囲が、依存列の読みで成り立つ。 -/
theorem dependent_head_scoped : (head true).Scoped 0 0 0 := by
  simp [head, upperTy, int, unit, Expr.Scoped, scopedTypes, scopedRows, scopedParamTypes, DictEv.ScopedList,
    DictEv.Scoped, NamesWF, Ty.SourceScoped, Ty.WF, Pred.WF, Pred.VarsIn, Term.VarsIn, Ty.RowsIn,
    Ty.RangesScoped, Ty.NotContCore, Ty.core]

#print axioms dependent_head_scoped
end
end R50L06i2Probe
```

</details>

<details>
<summary>AllCanonical.lean（三回目）</summary>

```lean
import SurfaceCheck.Main
open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput

/-! R50-L.06i2 の一時の探り。処理系の全件の書き出し（版 17・8）の各定義の本体を、正規名の準備が使う本体の有効範囲の
検査（`CheckBodyScoped.block`）に通す。書き出しの版と Lean の読者の版がまだ接続していない（後の単位）ので、版の検査と
準備の表の照合は通さず、定義を `SurfaceDef.toSurface` で変換し、原子の一覧は `atomsFor` から作る。 -/

def patch (j : Json) : Json :=
  let j := if (j.getObjVal? "issuerEffects").toOption.isNone then j.setObjVal! "issuerEffects" (Json.arr #[]) else j
  if (j.getObjVal? "handlerObservations").toOption.isNone then j.setObjVal! "handlerObservations" (Json.arr #[]) else j

#eval show IO Unit from do
  let dir := "../target/r50-corpus"
  let corpus := CanonicalNames.resultJson (← readJson (dir ++ "/named-programs-corpus.json"))
  let operators ← IO.ofExcept (corpus.getObjValAs? (List OperatorEntry) "operators")
  let bj := CanonicalNames.resultJson (← readJson (dir ++ "/named-programs-builtins.json"))
  let inputs ← IO.ofExcept (corpus.getObjValAs? (Array Json) "inputs")
  let mut counts : List (String × Nat) := []
  let mut defs := 0
  for ij in inputs do
    let group ← IO.ofExcept (ij.getObjValAs? String "group")
    let name ← IO.ofExcept (ij.getObjValAs? String "name")
    let mut key := "ok"
    match (fromJson? (patch ij) : Except String Input),
        (selectInput bj group name).bind (fromJson? · : Json → Except String BuiltinInput) with
    | .ok input, .ok b =>
      if !input.excluded.isEmpty then key := "excluded" else
      let s : StdlibInput := { group, name, functions := [], impls := [] }
      let atoms := (atomsFor input b s operators).filterMap Atom.toRelease
      let q : Benitoite.Release.Refinement.Surface.CheckFormation.Input := ⟨atoms, fun _ => [], []⟩
      match input.constantCache with
      | .error e => key := s!"constant error: {String.ofList (e.toList.take 60)}"
      | .ok constants =>
        for d in input.definitions do
          match d.scope with
          | .inScope source _ =>
            match source.toSurface constants with
            | .error e => key := s!"convert error: {String.ofList (e.toList.take 60)}"
            | .ok sd =>
              defs := defs + 1
              -- 実装のメソッドの本体は、実装の辞書の後にメソッドの引数が並ぶ文脈で読む（`ImplDecl.Scoped` の
              -- `id.dictTys.length + ms.params.length`）。メソッドの定義の見出しは実装の辞書を持たない。型パラメータの
              -- 個数は見出しが実装の型パラメータを含む（`show.bnt` の `Show[Option[T]]` で確かめた）。
              let implDicts := match source.implementation, source.method with
                | some i, some _ => ((input.impls.find? (·.name == i)).map (·.dictParams.length)).getD 0
                | _, _ => 0
              if !(Benitoite.Release.Refinement.Surface.CheckBodyScoped.block q sd.rangeParams.length
                  sd.tparams.length sd.neffs (implDicts + sd.coreParams.length) sd.body) then
                IO.println s!"SCOPE-REJECT {group}/{name} {d.name} (method: {source.method.isSome})"
                key := "scope rejected"
          | _ => pure ()
    | .error e, _ => key := s!"decode error: {String.ofList (e.toList.take 60)}"
    | _, .error e => key := s!"builtin decode error: {String.ofList (e.toList.take 60)}"
    counts := match counts.find? (·.1 == key) with
      | some _ => counts.map fun (k, n) => if k == key then (k, n + 1) else (k, n)
      | none => counts ++ [(key, 1)]
  IO.println s!"inputs: {inputs.size}; checked definitions: {defs}"
  for (k, n) in counts do IO.println s!"{n}\t{k}"
```

全件の書き出しは、`BENITOITE_DESUGAR_DIFF_DIR=target/r50-corpus cargo test -q -p benitoite --test desugar_export export_desugar_corpus -- --ignored --exact` で作り、`formal` で `lake env lean -M 12288 ../r50-probe/AllCanonical.lean` を走らせた（いずれも別機の写し）。

</details>
