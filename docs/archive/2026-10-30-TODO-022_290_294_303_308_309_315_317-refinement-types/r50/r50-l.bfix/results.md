# R50-L.Bfix 群 B の Lean 側の処置

基準 B_WORK と HEAD は `797611b53464d545138508cd02424858b38d2ac4`、作業ブランチは `m014/r50-l.Bfix` である。[RV-R50.B](../../reviews/RV-R50.B.md) の中-1・中-3・軽-1〜3 を扱った。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/{Rules,OpenSurface,Desugar,Scoped,SourceRename}.lean` | `partialCon` の穴の型をソース順で先行する穴の下で読み、非依存の判定後に外側へ戻した型で型付けと脱糖を行う。束縛位置の検査と改名も同じ規則にした。両側の `E_Lam` のコメントを規則に合わせた。 |
| 同 `{CheckInfer,CheckOpenInfer,CheckNoRangeClauses,CheckOpen,CheckExprPartialSound,CheckOpenExprPartialSound}.lean` | 通常と範囲を開いた推論・案内の検査・健全性の証明に、非依存の判定と外側に戻した引数型を使った。 |
| 同 `{Property1,OpenSurfacePartialCon,OpenSurfaceProperty1,ScopedProof,OpenSurfaceScoped}.lean` | 通常と範囲を開いた型の保存と、脱糖後の束縛位置の整形式性を証明した。 |
| `formal/Benitoite/Exchange/{Convert,UserRefinedEntryExamples}.lean` | 交換から表層へ渡す際に構成子の穴の非依存を検査する。独立脱糖の取得関数には `dataTypes` の構成子名を宣言順に渡す。実入口の正負例と、`Person.nickname` の結果型の照合を加えた。 |
| [01-12](../../../../design/01-spec/01-12-core-calculus.md)、[07-04](../../../../design/07-quality/07-04-formal-semantics.md#交換の形式の版) | 穴と明示ラムダの規則に理由を加え、交換の版の記述を 07-04 へ移した。 |
| [R50-L.03b の結果](../r50-l.03b/results.md)、[R50-L.04 の結果](../r50-l.04/results.md)、本書 | 既存の二記録のコマンドにある場所の名指しを変数名に置き換え、本単位の検査と引き渡しを記した。 |

`partialCon` の結果型は外側の型引数から作り、潜在効果は外側で型付ける固定の式から得る。穴の型には `paramsIndependent` を適用し、先行する穴を参照する注釈を拒否する。非依存の穴列について `outerParams` が参照を保って外側へ戻せることは、既存の `shift_outerType` と `extendMany_outerParams` が与える。篩の自己の番号は 0 のままである。

## 検査の指定

Lean のコマンドは `formal/` で実行した。`R50_LOCK_DIR` と `R50_LOCKED_LAKE` は依頼で指定された共有ロックと包みである。一時の入力・出力は `R50_TMP` に置いたものとして記す。既定ビルドは `lakefile.toml` の `-M 12288` を使う。最大常駐量は未取得（計画上の非採取）。

```sh
lake_r50() { LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"; }
lake_r50 build
lake_r50 env lean -M 12288 Benitoite/Exchange/UserRefinedEntryExamples.lean
lake_r50 env lean -M 12288 Benitoite/Exchange/CallResultClosingExamples.lean
lake_r50 env lean -M 12288 "$R50_TMP/r50-l-bfix-axioms.lean"
```

## 修正前の再現

- `UserRefinedEntryExamples.lean` に構成子の二穴の正例を置き、基準の成果物に対して上記と同じ局所コマンドを実行した。終了1、実行5秒。通常と範囲を開いた両方の `#guard` が `` did not evaluate to `true` `` となった。通常の実入口の出力は `[0, 0, 1]: type or certificate check failed` だった。
- [R50.05 の再現](../r50.05/results.md#data-型の欄を読む-lean-の入口)と同じ Rust の `Person.nickname` 一定義を取り出した corpus を用いた。入力は 29,666 バイト、SHA-256 は `4f2f3011d5d037fa7e6738233c00bc24e4154737710f08627779765c7d85a5d2` である。基準の `desugarDiff` は終了1で、次の二行を出した。

```text
golden functions: matched=0 mismatched=1 outOfScope=0 excluded(check error)=0
mismatch: golden/person-nickname-accessor: Person.nickname (fn:46): definition.header.ret
```

## 旧の保証と対応

| 旧の規則・補題 | 保証 | この変更後の対応 |
|---|---|---|
| `Surface.HasTypeQ.E_PartialCon`、`Surface.OpenSurface.HasTypeQ.E_PartialCon` | 構成子の名前・型引数・引数列を照合し、穴を引数とする純粋なラムダを形成する。固定の式の効果は呼出し時の効果である。 | 引数列の照合・効果の前提を保つ。穴注釈は先行の束縛の下で読み、`paramsIndependent` を前提に、`outerParams` で得た関数の型と引数文脈を用いる。 |
| `Surface.Expr.Scoped` | 構成子の型引数・固定式・穴の型について、有効な束縛位置を検査する。穴の型は外側の文脈で検査していた（`holes := none`）。 | 穴の検査を `holes := some 0` から始め、`HoleArgs.Scoped` が先行する穴を数える。通常の `HasTypeQ.scoped_ranges` と範囲を開いた側の `HasTypeQ.scoped` は、`outerHoleTypes_scoped` により、独立性を確認した穴の型を核のラムダの外側の文脈へ戻す。 |
| `Surface.SourceRename.rewriteHoleArgs` | 固定式と穴の型の外側の値参照を改名する。構成子の穴の型には外側の改名 `ξ` を直接使っていた。 | `rewriteExpr` は構成子でも穴の数を 0 から数え、`rewriteHoleArgs` は先行する穴が `k` 個ある型に `upRen k ξ` を使う。先行する穴の番号を保ち、外側の値参照だけを改名する。固定式は従来どおり `ξ` で改名する。 |
| `Surface.OpenSurface.partialCon_core` | 範囲の任意の具体化で、固定式を順に評価して構成子に値を渡すラムダに核の型を付ける。 | 注釈、引数の型付け、結果の部分型の文脈に `outerParams` を使う。`outerParams_length` により束縛数を保ち、従来の範囲具体化・値・効果・評価順の証明を適用する。 |
| 両側の `partialCon_step` と `HasTypeQ.desugar`、`HasTypeQ.scoped_ranges`（通常）、`HasTypeQ.scoped`（範囲を開いた側）、`OpenSurface.HasTypeQ.rebuild` | 検査の成功から型付けを導き、脱糖後の核で型と束縛位置を保ち、規則の導出を再構成する。 | 各補題の言明を保ち、`E_PartialCon` の場合を新しい規則に接続した。束縛位置には `outerHoleTypes_scoped` を使う。 |

## test-audit の作成時の関門

| 試験 | 観察する契約 | 捕まえる退行 | 既存試験で届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `partialTriple` の外側参照（通常と範囲を開いた側） | 交換から実入口へ渡すと二つの穴の型が同じ外側の値を参照する。独立脱糖では、核の二つの引数型を同じ外側文脈で表す。 | 二番目の型を外側の文脈のまま読むと拒否される。核のラムダで外側へ戻さないと、手で定めた引数型と一致しない。 | 関数の部分適用と明示ラムダの既存例は、構成子の型付けと脱糖の分岐を通らない。 | 不要。既存の交換の復号・準備・全プログラム受理・独立脱糖を使う。 |
| 同じ構成子の固定実引数を 8 に変更 | 篩 `v = 7` を持つ第三引数を実入口で検査する。 | 値の引数の型を照合しなくなると、7 を要求する構成子へ 8 を渡せる。 | 依存する関数の呼出しを断る既存例は、構成子に渡す値を検査する経路を通らない。 | 不要。正例と同じ表・入口に一か所だけ異なる式を渡す。 |
| 一番目の穴の前方参照・二番目の穴の依存 | 一番目の穴の位置では無い束縛を参照できない。二番目の型が一番目の穴を参照する場合は独立脱糖でも拒否する。 | 全穴を先に束縛すると前方参照が有効になり、又は非依存の確認を外すと先行する穴への参照を外側の番号へ読み替える。 | 既存の前方参照の負例は関数の部分適用用であり、構成子の変換経路を通らない。 | 不要。通常・範囲を開いた実入口と独立脱糖に、正例と同じ入力の型の番号を一つだけ変更して渡す。 |
| `nicknameAccessor` | 独立脱糖の取得結果に、`Some` と `None` の判定を結果値と元の欄で結ぶ篩が構成子の宣言順で現れる。 | `dataTypes` の構成子名を渡さないと取得結果の篩が消える。順を変えても手で定めた結果型と一致しない。 | 実入口の `Materials.program` は別経路で構成子名を得る。従来の欄の試験だけでは `operationProgram` の欠けを検出できない。 | 不要。既存の `readCorpus`・`operationProgram`・`desugarAccessor` を使う。 |

## Rust の差分

```sh
git diff 797611b53464d545138508cd02424858b38d2ac4 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力0行、終了状態は `git diff=0 grep=1` である。

## ビルド途中の診断

| コマンド | 出力と処置 |
|---|---|
| 初回の `lake_r50 build` | `OpenSurfacePartialCon.lean:63:6: Type mismatch`。開いた型の保存で、結果型の移動量に外側へ戻した引数列の長さが残った。`outerParams_length` で穴の数にそろえた。`[lake-locked] wait=0s run=717s rc=1`。 |
| `lake_r50 build Benitoite.Exchange.UserRefinedEntryExamples Benitoite.Release.Refinement.Surface.OpenSurfaceScoped desugarDiff` | `ScopedProof.lean:855:49: Type mismatch`。固定式の列から作る計算の束縛数に `+ 0` が残った。両側で `Nat.add_zero` を使ってそろえた。`[lake-locked] wait=477s run=23s rc=1`。 |
| 次の `lake_r50 build` | `nicknameAccessor.toOption == some true` の `#guard` が失敗した。切り出した例の `readCorpus` の出力は `missing data type metadata: data:696` だった。取得対象と異なる欄が参照する `Address` の宣言情報を固定入力へ加えた。`[lake-locked] wait=0s run=837s rc=1`。 |

## 実行ファイルによる局所照合

リポジトリの根で基準・修正後の各成果物に対し、上記の同じ `Person.nickname` の入力を渡した。

```sh
formal/.lake/build/bin/desugarDiff "$R50_TMP/nickname.json" "$R50_TMP/nickname-report.json"
```

修正後は終了0で、`definition.header.ret` を含めて一致した。

```text
golden programs: matched=1 mismatched=0 outOfScope=0 excluded(check error)=0
golden functions: matched=1 mismatched=0 outOfScope=0 excluded(check error)=0
```

`partialTriple` と同じ表と表層・核を、一時の交換文書へ手で書いて `surfaceCheck` と `desugarDiff` に渡した。構成子には三つの引数があり、第三引数は篩 `v = 7` の付いた値である。正例の穴の篩は表層でそれぞれ番号2と3、核のラムダでは両方が番号2である。通常の入口と範囲を開いた入口は、頭部の `rangeParams` だけを `[]` と `[host]` に切り替えた。

```sh
formal/.lake/build/bin/surfaceCheck "$R50_TMP/$case-corpus.json" "$R50_TMP/$case-builtins.json" \
  "$R50_TMP/$case-stdlib.json" refinement_domains "$case" "$R50_TMP/$case-check.json"
formal/.lake/build/bin/desugarDiff "$R50_TMP/$case-golden.json" "$R50_TMP/$case-diff.json"
```

| 入力 | 終了・出力 |
|---|---|
| `outer`、`open` | 両方の `surfaceCheck` は終了0、`"result":{"ok":true}`。両方の `desugarDiff` は終了0、各 `golden functions: matched=1 mismatched=0 outOfScope=0 excluded(check error)=0`。 |
| `wrong`（第三引数が 8） | `surfaceCheck` は終了1、`path=[0,0,1]`、`type or certificate check failed`。 |
| `forward`（第一の穴の型が未束縛の番号3を参照） | `surfaceCheck` は終了1、`path=[0,0,1]`、`type or certificate check failed`。 |
| `earlier`（第二の穴の型が第一の穴を参照） | `surfaceCheck` と `desugarDiff` は各終了2、`partial constructor hole depends on an earlier hole`。 |

基準の `surfaceCheck` では、穴の注釈を旧規則に合わせて両方とも番号2とした対照を終了0で受理した。修正後の正例に使った番号2・3の組は、通常・範囲を開いた側とも終了1、`path=[0,0,1]`、`type or certificate check failed` で拒否した。

## 完了条件

| 条件 | 判定と出力 |
|---|---|
| 構成子の部分適用の正例・負例 | 通常と範囲を開いた実入口で、二つの穴の外側参照を受理し、篩に合わない固定実引数と前方参照を拒否した。独立脱糖は手で書いた核に一致し、先行する穴を参照する注釈は変換で拒否した。実行ファイルによる照合の出力を上に記した。 |
| 取得関数の結果型 | Lean の `nicknameAccessor` の `#guard` が通った。Rust の書き出しを使った `desugarDiff` でも比較1件・不一致0件だった。 |
| 既定ビルドと `sorry` | `lake_r50 build` は終了0。`Build completed successfully (2580 jobs).`、`[lake-locked] wait=216s run=6s rc=0`。ビルド出力の `sorry` の使用警告、`sorryAx`、`error:` は各0行。 |
| 既存と新しい `#guard` | `lake_r50 env lean -M 12288 Benitoite/Exchange/UserRefinedEntryExamples.lean` は70個（既存65個、追加5個）が通過し、`[lake-locked] wait=0s run=2s rc=0`。`CallResultClosingExamples.lean` は同じ指定で既存31個が通過し、`[lake-locked] wait=0s run=1s rc=0`。既存の期待を変えた行は0。 |
| 主な健全性の言明 | 進行、保存、核と表層のエフェクトの健全性、脱糖の型の保存、プログラム型検査と全プログラム受理の健全性の宣言は基準から差分0。完全名を下に記す。 |
| 公理 | `lake_r50 env lean -M 12288 "$R50_TMP/r50-l-bfix-axioms.lean"` は44宣言を照合し、`[lake-locked] wait=0s run=1s rc=0`。許容外は0件。出力は下記。 |
| 仕様例 | 基準と編集後の 01-12 の `` ```text `` ブロック26個は字面がすべて一致した。`cargo test --test spec_examples` は未実施。 |
| 差分の空白検査 | `git diff --check` は終了0、出力0行。 |

### 公理の出力

`r50-l-bfix-axioms.lean` は `import Benitoite` の後、下記の完全名に `#print axioms` を適用した。出力の改行を詰めた。

```text
'Benitoite.Release.Refinement.progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.desugar_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckTables.checkProgram_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.HasTypeQ.E_Lam' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.E_Lam' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.HasTypeQ.E_PartialCon' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.E_PartialCon' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.desugarExpr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.Expr.Scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferPartialConFuel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpenInfer.inferPartialConFuel' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.Check.checkExprAt' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpen.checkExprAt' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.Check.partialCon_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpen.partialCon_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.HasTypeQ.desugar' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.desugar' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.partialCon_core' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.rebuild' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.HasTypeQ.scoped_ranges' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.OpenSurface.HasTypeQ.scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.outerHoleTypes_scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.extendMany_outerParams' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.shift_outerType' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.paramsIndependent' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.outerParams' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.SourceRename.expr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.SourceRename.block' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.SourceRename.0.Benitoite.Release.Refinement.Surface.SourceRename.rewriteExpr' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.SourceRename.0.Benitoite.Release.Refinement.Surface.SourceRename.rewriteHoleArgs' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.prepareEntry' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.entryResult' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.acceptedEntry' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.rejectedEntry' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.sevenTy' does not depend on any axioms
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.tripleData' does not depend on any axioms
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.partialTriple' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.nicknameAccessor' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.Expr.toSurface' does not depend on any axioms
'Benitoite.Exchange.Input.operationProgram' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 計画との差と申し送り

交換の欄と版、証明書の出現位置と番号、台本の引数は基準の形である。今回の 07-04 の変更は、01-12 から移した注釈の読み方に限った。ほかの版の記述の棚卸しは R50.20 と D10 の割り当てに従う。

R50.08c へ構成子の穴の番号の局所照合を、R50.18 へ `Person.nickname` の比較1件・不一致0件を引き渡す。作業末の work、sandbox の外でしか通らない試験、別機の実行、全比較、独立レビューは未実施であり、取りまとめの担当である。単位の検査で sandbox の既知の失敗は出なかった。
