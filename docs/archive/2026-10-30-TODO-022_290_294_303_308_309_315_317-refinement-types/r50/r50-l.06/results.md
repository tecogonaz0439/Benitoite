# R50-L.06 の調査結果

基準 B_WORK は `4f0334165ca2eba3e5c12212b0b873eb3ab60a05`、作業ブランチは `m014/r50-l.06` である。変更したファイルは本書だけである。Git は読み取りに使った。

## 停止条件

既存の表層の実入口が検査した入力を、L70 #18 の既存の系へそのまま渡すには、`(CheckPreparation.prepare q p).input.B = StandardModel.complete L T A` が要る。閉包の合成済み署名が一致していても、この等式は成り立たない。既存の `ranged-valid` は交換の実入口で受理され、閉包には `File.writeTextIn` がある。その交換表で `File.Write` の所属は `[File.writeTextIn]` である。一方、完成表では、どの `L`・`T`・`A` でも同じラベルの所属に `File.writeBytesIn` が入る。後者は `StandardModel.complete_agree` から Lean で証明した。[交換の例](../../../../../formal/Benitoite/Exchange/FormatExamples.lean#L382)・[実入口の系](../../../../../formal/Benitoite/Release/Refinement/SurfaceLibrary.lean#L184)

効果の所属の差は本体の検査にも現れる。`Benitoite.IO.Console.writeLine` を呼び、その操作だけを扱って空効果を要求する定義を作った。最初の表では受理された。同じ定義と節を保って、表の `IO.Console.Write` に標準の `print` を加えると、型検査で拒否された。どちらも現在の `closureOf` は標準名で `[Console.writeLine]` を返した。`handled` は効果に属する全操作を読むので、閉包の署名だけを照合しても受理結果は移せない。完成表の `Console.Write` に `print` が含まれることも Lean で確かめた。[閉包の形成](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L124)・[効果の差し引き](../../../../../formal/Benitoite/Release/Refinement/HandlerContracts.lean#L112)

完成表で直接検査する経路には別の障害がある。`StandardModel.complete` をそのまま返す実行可能な定義を試すと、Lean は `lean.dependsOnNoncomputable` を報告した。また、現行の観測入口は交換名のラベルで `effOps` を引く。標準名で形成した入力を実入口に渡すなら、元の観測をどの名前で引くかも入口の契約に含める必要がある。[完成表](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean#L248)・[ハンドラ観測の読者](../../../../../formal/SurfaceCheck/Main.lean#L56)

既存の等式を供給する経路と、有限の照合から型付けを移す経路では、L.07 に渡す入力と定理の署名が異なる。実行例を落として等式を成立させたり、一致を仮定として足したりすると、要求された接続の証明にならない。署名と読者の指定を取りまとめに戻す停止条件を適用し、Lean の実装ファイルは編集していない。

## 完了条件と局所検査

| 条件 | 結果 |
|---|---|
| 交換表と完成表の形成、署名・型制約・範囲・効果・構成子と改名の対応 | 完成表との新しい接続は未実施。合成済みの `List.head` を使う既存例は成功した。非 Top の `File.writeTextIn` を受理する入力で、効果の所属の等式に反例があった。 |
| 全表形成と閉包内外の失敗 | 既存の data の変性・欄型の対照は成功した。効果の対照では、`print` の追加によって閉包の一覧が変わらず、本体の検査結果が変わった。効果を含む閉包の証明は未実施。 |
| 名前の区分と仮定側の登録 | `Console.writeLine` が `StandardModel.ioNames` に属することを確認した。三区分は δ 80、IO 47、資源状態 16 の計 143 名で、形式化の外の 7 名を合わせて 150 名となる。実登録との全件照合、`RoundingMode` の五構成子と Map・Set の番号の照合は未実施。 |
| 未知名の拒否 | 基準版では、呼び出す未知名 `L06.Unknown` の署名を sidecar に置くと、`unknownBuiltins` に残ったうえで受理された。準備で拒絶する変更は未実施。 |
| 実入口の内部述語 | 基準版の交換入力では `CheckPreparation.enabled` が `false` であった。内部行を作り、解決した本体を実入口で検査する正負例は未実施。 |
| 既定ビルドと A-L | 基準版の既定ビルドは成功した。`sorry` の使用と `sorryAx` の出力はともに 0 件であった。本番の新規・変更宣言はなく、基準版の三宣言と一時の反例の公理を下に写した。 |

`lake_r50` は、主作業木の `<lake-locked> codex-r50` を `LAKE_LOCK_DIR=<ロックの包み>` で呼ぶ。実行位置は対象作業木の `formal/` である。

| 実行したコマンド | 出力と終了 |
|---|---|
| `lake_r50 build` | `Build completed successfully (2580 jobs).`、`[lake-locked] wait=0s run=1s rc=0`。最初の表示が切れたため、ログを保存して再実行し、`sorry` の使用警告と `sorryAx` の出力を検索した。該当行 0 件。 |
| `lake_r50 env lean -M 12288 Benitoite/Exchange/CheckedDataEntryExamples.lean` | 全 `#guard` 成功、`[lake-locked] wait=0s run=2s rc=0`。 |
| `lake_r50 env lean -M 12288 Benitoite/Exchange/StandardRefinedEntryExamples.lean` | 全 `#guard` 成功、`[lake-locked] wait=0s run=0s rc=0`。 |
| `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-counterexample.lean` | 下記の出力、`[lake-locked] wait=0s run=12s rc=0`。試作中の型名の曖昧さ、自由変数を含む `decide`、節の引数不足と再帰深度のエラーは一時ファイルだけで修正した。 |
| `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-complete.lean` | `error(lean.dependsOnNoncomputable): failed to compile definition, consider marking it as 'noncomputable' because it depends on 'StandardModel.complete', which is 'noncomputable'`、`[lake-locked] wait=5s run=1s rc=1`。 |
| `git diff --check` | 出力なし、終了 0。 |

一時の反例は `FormatExamples.lean` を写し、`end Effects` の直前に観測を足して実行した。第 1 行は `ranged-valid` の全プログラム受理、交換表の効果所属、閉包の署名である。第 2 行は `writeLine("x")` とその一節からなるハンドラの受理と交換表の効果所属である。第 3 行は名前の三区分と形式化の外の件数である。第 4 行は同じ Console の定義を使い、表に `print` とその所属だけを加えたときの対照である。第 5 行は署名を持つ未知名の報告と受理、および内部行の自動解決の状態である。

```text
Except.ok (true, some ["File.writeTextIn"], ["File.writeTextIn"])
Except.ok (true, some ["Benitoite.IO.Console.writeLine"])
(80, 47, 16, 7)
(Except.ok (["Console.writeLine"], "accepted"), Except.ok (["Console.writeLine"], "type or certificate check failed"))
Except.ok (["L06.Unknown"], true, false)
```

効果所属の反例の言明を以下に示す。証明では、`T.base.effects "File.Write"` に `File.writeBytesIn` が含まれることを `StandardModel.effects` の有限の判定から得た。その所属を `(StandardModel.complete_agree L T A).effects` で完成表へ移した。

```lean
open Benitoite.Release.Refinement in
theorem completedFileWrite_ne {P : Benitoite.Release.Refinement.Program}
    (T : StandardModel.DataTable P) (L : StandardModel.NameLists)
    (A : StandardModel.AssumedTable) :
    (StandardModel.complete L T A).effects "File.Write" ≠ some ["File.writeTextIn"] := by
  intro he
  have hm : ∃ bs, T.base.effects "File.Write" = some bs ∧ "File.writeBytesIn" ∈ bs := by
    have h : ((T.base.effects "File.Write").any (·.contains "File.writeBytesIn")) = true := by
      change ((StandardModel.effects "File.Write").any (·.contains "File.writeBytesIn")) = true
      decide
    cases hh : T.base.effects "File.Write" with
    | none => simp [hh] at h
    | some bs => exact ⟨bs, rfl, List.contains_iff_mem.mp (by simpa [hh] using h)⟩
  obtain ⟨bs, hbs, hmem⟩ := hm
  obtain ⟨cs, hcs, hc⟩ := (StandardModel.complete_agree L T A).effects "File.Write" bs
    "File.writeBytesIn" hbs hmem
  rw [he] at hcs
  cases hcs
  simp at hc
```

### 公理

```text
'Benitoite.Exchange.CheckInput.prepare_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_agrees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_constraints' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.FormatExamples.Effects.completedFileWrite_ne' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### テストの作成時の関門

リポジトリに試験は追加していない。一時の Console の対照は次の条件で作った。

1. 本体の空効果の検査で、ハンドラが対象とする効果に属する全操作を数えることを観測した。
2. 本体が直接呼ぶ名前と節に現れる名前だけで表の対応を判定すると、追加された `print` を見落とす。この場合は同じ成功が期待されてしまうが、対照では失敗する。
3. 既存の効果の例は発行を含む Environment と、利用者宣言の全節・不足節を調べる。名前変換後の同じ閉包に対して組込み効果の所属だけが増える対照は含まない。
4. 本番の差し込み口は不要である。既存の `readCorpus`、`readBuiltins`、`CheckInput.prepare`、`CheckAccept.checkProgramAccepted` を呼び出した。

### Rust の差分

```sh
git diff 4f0334165ca2eba3e5c12212b0b873eb3ab60a05 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力なし。検索は一致なしで終了 1。

## 申し送り

| 残り | 所要の見込み |
|---|---|
| 取りまとめが、標準名で形成した入力を完成表で検査する入口と既存の交換名の観測の接続、または有限の閉包の一致から完成表の型付けへ移す定理の署名を決める。後者では、ハンドラが読む効果について所属全件と発行を照合し、未参照の宣言は全表形成の検査で扱う。 | 不明 |
| 確定した署名で完成表と交換表の形成、名前の区分、範囲、構成子、内部述語を実装し、同じ入口で正負例・既定ビルド・A-L を確かめる。 | 旧計画は能動時間 75–150 分。入口と証明の形の確定後に再見積もり。 |
| 取りまとめの work、必要な sandbox 外の試験、別機、群 C の独立レビュー・処置確認、F-CONN の全比較と受け入れ。 | 未実施。時間は不明。 |

## 再開

再開時の基準 B_WORK は `bc71d3ed80abe3f85ff32f676ac01c278739667a` である。交換の実入口で検査した入力について、閉包の照合から完成表の下の型付けを得る案を検証した。変更したファイルは本書だけである。

### 移送先のプログラム

標準名に写すのが照合表だけで、完成表の下で型付けする本体が交換名を保持する場合、要求された結論には反例がある。既存の例と同じ発行操作 `Benitoite.IO.Process.pathBases` を一度呼び、その値を返す定義を、交換の準備と `CheckAccept.checkProgramAccepted` に渡した。実入口は受理し、照合の閉包は `["Example.pathBases"]` であった。実際に脱糖した本体は `.app (.prim "Benitoite.IO.Process.pathBases" [] [] []) []` であった。この入力にはハンドラがない。[交換表の選択](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L838)・[組込み名の変換](../../../../../formal/Benitoite/Exchange/CanonicalNames.lean#L26)

どの `T` と `A` でも `StandardModel.complete StandardModel.nameLists T A` は、標準名の署名を持つ。交換名は合成側と仮定側の両方の一覧の外にあるので、その名前の lookup は `none` になる。核の型付けの導出を場合分けし、この呼出しが型付けできれば `V_Prim` が交換名の署名を要求することを示した。したがって、範囲パラメータのない定義がこの本体を持つプログラムについて、完成表の下の `Program.WellTyped` は成り立たない。証明した言明は次の形である。[署名の選択](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean#L236)・[核の定義とプログラムの型付け](../../../../../formal/Benitoite/Release/Refinement/ProgramTyping.lean#L39)

```lean
theorem raw_issuer_program_untypable {P : Benitoite.Release.Refinement.Program}
    (T : StandardModel.DataTable P) (A : StandardModel.AssumedTable) {key d}
    (lookup : P.defs key = some d) (ranges : d.rkinds = [])
    (body : d.body = .app (.prim envIssuer [] [] []) []) :
    ¬ P.WellTyped (StandardModel.complete StandardModel.nameLists T A)
```

`envIssuer` は既存例にある交換名である。標準名だけで照合した閉包が完成表に含まれることからは、交換名での lookup を得られない。交換名そのもので署名の一致を要求すると、この発行操作が移送の前提を満たさない。効果の所属を閉包へ加えても、呼出しに残る名前の差は解消しない。

### 閉包外の連結操作

現在の閉包には、ハンドラの所属以外にも欠ける参照がある。文字列補間の二部分を連結する検査は、表層の本体に `add` がなくても `q.opPrim (.binary .add) (.base .string)` から組込みを引く。二部分の補間を実入口に与え、同じ演算子表を保ったまま組込み表の `%String.add` 一件の有無を変えた。どちらの閉包も空であり、一件を持つ表では受理、一件を欠く表では `call signature is invalid` になった。弱化の証明には、本体で暗黙に生成する演算子の参照も閉包に含める必要がある。[補間の型検査](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInterpolation.lean#L157)・[現在の閉包の形成](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L124)

### L.07 に渡す言明の案

定理名の案を `Benitoite.Exchange.CompletionAgreement.checkedUnder_complete` とする。移送元は交換の実入口が準備した `p` と `q` の `CheckTables.CheckedUnder p q` とする。L.07 が実入口の成功からこれを供給する。移送先には、名前変換の対応を持つ標準名の `pStd` と `qStd` を置く。前提として、両側の本体・宣言・演算子の参照を結ぶ名前変換の証拠、暗黙の呼出しとハンドラの全所属を含む閉包での静的な欄の一致、閉包外の行に依存しないことの証拠を取る。結論は `CheckTables.CheckedUnder pStd { qStd with builtinSource := .custom (StandardModel.complete L T A) }` とする。その入力を `SurfaceLibrary.link_additions` へ渡すときは、標準名で形成した宣言表の実現と既存の完成表の条件を使う。既存の主定理の言明を保つ案である。

この案は移送先のプログラムを標準名に写したものと明示する。元の本体のまま型付けを移す結論に対する反例を確認したため、指定された停止条件に従い、上記の署名の確定は取りまとめに戻す。

### 再開後の検査

| 検査 | コマンドと結果 |
|---|---|
| 発行操作の実入口と完成表の反例、補間の対照、A-L | `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-resume.lean`。下記の出力、`[lake-locked] wait=0s run=5s rc=0`。`FormatExamples.lean` の写しの `end Effects` の前に検査を書いた。発行操作の定義は `entryInput` と `preparedEntry` を使い、補間はテキスト `"a"` と文字列式 `"b"` の二部分を持つ。試作の型名・再帰深度・レコードの記法・相互帰納型に対する `induction` と構造再帰の失敗は一時ファイルで修正した。 |
| 既定ビルド | `lake_r50 build`。 `Build completed successfully (2580 jobs).`、`[lake-locked] wait=0s run=0s rc=0`。`sorry` の使用警告と `sorryAx` は 0 件。 |
| 変更範囲 | `git diff --check` は出力なし、終了 0。下記の Rust の差分検索は一致なしで終了 1。 |

```text
Except.ok (true, ["Example.pathBases"], ["Benitoite.IO.Process.pathBases"])
'Benitoite.Exchange.FormatExamples.Effects.complete_canonicalIssuer_found' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.FormatExamples.Effects.raw_issuer_untypable' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.FormatExamples.Effects.raw_issuer_program_untypable' depends on axioms: [propext, Classical.choice, Quot.sound]
(Except.ok ([], "accepted"), Except.ok ([], "call signature is invalid"))
```

```sh
git diff bc71d3ed80abe3f85ff32f676ac01c278739667a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

リポジトリに試験を追加していない。一時の補間の対照は、暗黙の連結を閉包の参照として数える契約を確かめた。補間構文を辿っても連結先を列挙しない退行を捕まえる。既存の Console の対照は効果の所属を読む経路を検査するため、この参照には届かない。本番に差し込み口は加えず、既存の準備と全プログラムの検査を使った。

| 未実施の項目 | 所要の見込み |
|---|---|
| 取りまとめによる移送先と署名の確定。有限の一致と弱化の証明、ハンドラの全所属と暗黙の呼出しを含む閉包、Console の `#guard`。 | 署名の確定後に再見積もり。 |
| 準備での未知名拒否と仮定側の全件照合、型制約・範囲・構成子の対応、内部述語の実入口の正負例。 | 不明。 |
| 作業末の work、sandbox 外の試験、別機、独立レビューと処置の確認、全比較と受け入れ。 | 不明。 |

## 再開（二回目）

基準 B_WORK は `88456dd9fb0c8b16505cb53c3eafc937e52fffdc` である。変更したファイルは [CompletionAgreement.lean](../../../../../formal/Benitoite/Exchange/CompletionAgreement.lean)、[CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean)、本書の三つである。

### 標準関数の参照が残る反例

既存の `StandardRefinedEntryExamples.mapJson` は、結果の長さを篩に持つ `List.map` の例である。交換名の入口と、照合と同じ写像で標準名へ写した入口の両方が受理した。標準名へ写した後も、利用者の `fn:0` の核の本体は `fn:103` に対する `.fnRef` の直接呼出しであった。検査器の宣言には `fn:103` の署名がある。利用者の脱糖結果にはその本体がなく、標準本体に結合しても `fn:103` の定義はない。合成側の精密な定義の鍵は `%List.map.refined` である。[交換の既存例](../../../../../formal/Benitoite/Exchange/StandardRefinedEntryExamples.lean#L383)・[標準本体の結合](../../../../../formal/Benitoite/Release/Refinement/SurfaceLibrary.lean#L12)

`V_Fun` が参照した鍵で定義を要求することを使い、次の言明を Lean で証明した。組込み表 `B` は任意であり、完成表にも適用できる。この例には組込みの呼出しやハンドラがないので、組込み署名と効果所属の閉包を広げても、欠けた関数定義は得られない。[核の関数値の型付け](../../../../../formal/Benitoite/Release/Refinement/Typing.lean#L167)

```lean
theorem absent_std_body_precludes_typing {P : Benitoite.Release.Refinement.Program}
    {B : Builtins} {key d ts es rs args} (found : P.defs key = some d) (ranges : d.rkinds = [])
    (body : d.body = .app (.fnRef "fn:103" ts es rs) args) (absent : P.defs "fn:103" = none) :
    ¬ P.WellTyped B
```

書き出しの `FunEntry.name` は入力ごとの束縛番号 `fn:<id>` である。sidecar の残りは `header` と `dictParams` であり、合成側で本体を引く鍵は含まれない。対照として、同じ例の参照と sidecar の鍵をともに `fn:9001` に換えても、両入口は受理した。これも脱糖した参照先に本体を持たない。既存例のテストは別途分かっている `%List.map.refined` の署名と照合する。入力の別の番号から同じ鍵が得られることや、同じ署名を持つ本体の同一性をその比較からは導けない。[標準宣言の書き出し](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L4444)・[既存例で照らす標準本体](../../../../../formal/Benitoite/Exchange/StandardRefinedEntryExamples.lean#L425)

不足する前提は、利用者が参照する標準関数の各束縛と、結合先に本体を持つ標準の鍵との対応である。参照、sidecar の署名、標準本体で同じ対応を検証する必要がある。交換文書にはその情報がなく、作業範囲の Lean の二ファイルだけでは現在の書き出しから証人を供給できない。今回の停止条件を適用し、既存の主定理と交換の形を保った。書き出し元が持つ標準の識別情報を、入力ごとの束縛番号に結び付ける方法を取りまとめに戻す。

### 実装した範囲

| 条件 | 実装と局所の結果 |
|---|---|
| 登録と未知名 | `CompletionAgreement.checkRegistration` を形成可能な全組込み行と参照の閉包に適用した。合成済み・仮定側の三区分・一覧外を区別し、仮定側の種類を照合する。署名だけを持つ未参照の未知名も準備で拒否する。 `registerAssumed` と `complete_assumed` は、仮定側の静的な署名を同じ表から登録する場合の完成表の lookup を証明する。応答を含む実登録との全件比較は未実施。 |
| 暗黙の参照 | 表層 JSON の参照に、`PredicateGeneratedNames.sourceNames` が実際の脱糖から列挙する組込み名を加え、追加した署名から届く data を辿る。補間の `%String.add` は閉包に入り、無関係な登録済み行を加えても受理された。連結の署名を欠く表は準備で拒否する。連結を持つ正常な表と欠いた表を同じ成功にする検査は未実施。 |
| 効果と範囲 | ハンドラの組込み節のラベルから、操作と発行の所属を全件照合する。Console の一節の例は、`print` を欠けば準備で拒否し、所属をそろえれば `print` も閉包に入り、空効果の要求を本体の型検査が拒否する。範囲は参照する行ごとに表の規則を照合し、既存の非 Top の正負例を維持した。 |
| 内部述語 | 形成済みの表と本体の名前を避けて内部行を一度収集し、同じ行で署名表を拡張して定義と実装メソッドの本体を解決する。 `Float.isFinite` の局所例で、脱糖の呼出し先が登録済み内部行に変わり、全プログラムを受理することを確かめた。 |
| 標準名での本体と型付け | `canonicalDocuments` を照合と `prepareCanonical` で共有し、`checkCanonical` は同じ `CheckAccept.checkProgramAccepted` を標準名の交換表に適用する。発行操作の局所例で照合と脱糖が同じ `Example.pathBases` を参照して受理した。 `CompletionAgreement.typed_complete` は、名前をそろえた核で弱化と閉包内の静的な欄の一致を前提に型付けを移す。 `checkCanonical_typed_complete` は、その接続を標準名の入口から補完を要しない場合について証明した。交換名の入口の成功だけから標準名の受理を得る証明、有限の実際の閉包から一般の弱化・一致を導く証明、補完された標準関数を含む L.07 向けの署名の確定は未実施。 |

効果の所属の実行時の比較は長さと要素を比べる。差し引きは節が全操作を持つかを読むためである。 `Reads.Agrees.effects` は既存の型付け移送を使うため、より強いリストの等式を取る。この等式を有限の比較から得る証明は置いていない。 `Reads.Agrees.sat` と署名の `admits` は命題の意味の一致を要求する。署名の構造だけでその前提を満たしたとは扱わない。

### 脱糖が作る参照

組込み呼出しの列挙は、同じ `opPrim` と本体を用いる `desugarBlock` の結果を読み取るため、ソースにある文字列への依存を避けられる。引数の順と束縛番号のずらしは新しい名前を作らない。[脱糖の定義](../../../../../formal/Benitoite/Release/Refinement/Surface/Desugar.lean)・[組込み名の走査](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateGeneratedNames.lean)

| 脱糖の箇所 | 脱糖後の参照と列挙 |
|---|---|
| `binary`、非リテラルの `neg` | `opPrim` が型に対して選んだ組込みを `.prim` に置く。脱糖後の `.app` から取る。符号付きリテラルは定数になる。 |
| `interpolation`、`interpolate`、`joinStringFrom` | 二部分以上の連結には文字列の加算を使う。変換・書式指定は表層から受け取る変換関数を `CallHead.apply` で呼ぶ。組込みの変換と連結はともに脱糖から取る。 |
| `listSpread` と `spreadFinish` | 非空の側だけを表層の concat の頭で連結する。頭が組込みなら脱糖から取る。 |
| `tryResultDie`、`tryOptionDie`、`dieFailure` | 表層の `exit` の鍵から組込みを呼ぶ。Result では入力の辞書とメソッドを使い、Result・Option の枝では指定された構成子を使う。exit は脱糖で取り、辞書・メソッド・構成子は元入力の欄にもある。 |
| `directCallee`、`CallHead.apply`、`call`・`pipe`・部分適用、名前から作るラムダ | 関数・組込み・操作・メソッド・外部関数の頭を元入力から引き継ぐ。組込みは値の形も走査する。普通の標準関数の鍵は元入力と脱糖に残り、この反例のとおり結合先との対応が要る。 |
| `constE`、構築・record 更新・`try` の枝、`accessorDef`・`testerDef` | 定数の本体へ入り、構成子・欄は元の式と宣言にある鍵を使う。生成した取得・判定の本体が使う構成子は宣言から届く。 |
| `handleE`、`handleFail`、節 | 節の操作を局所の本体へ移す。組込みの節は効果表が選ぶ操作と発行の全所属も読むので、この参照は表層のハンドラから別に加える。Fail は専用形である。 |
| 述語の名前解決と `directValueCall?` | 元の組込みを検証した表で、生成した内部名を登録する。準備済みの本体の脱糖は登録済みの鍵を読む。完全な完成表への内部行の登録証明は未実施。 |

### 再開（二回目）の検査

| 項目 | コマンドと結果 |
|---|---|
| 登録、効果、暗黙の呼出し、内部述語、標準名の入口 | `lake_r50 build Benitoite.Exchange.CheckInput`。 `Build completed successfully (1051 jobs).`、追加の `#guard` 6 件成功、`[lake-locked] wait=0s run=3s rc=0`。試作中に出た括弧と型推論、等式証明の誤りは修正して再実行した。 |
| 既定ビルド | `lake_r50 build`。 `Build completed successfully (2582 jobs).`、`[lake-locked] wait=0s run=6s rc=0`。 `sorry` の使用警告と `sorryAx` は 0 件。 |
| 既存の data、効果、標準署名、範囲の正負例 | `lake_r50 env lean -M 12288 Benitoite/Exchange/<対象>.lean`。対象は `CheckedDataEntryExamples`、`FormatExamples`、`StandardRefinedEntryExamples`、`RangeAdmissionExamples` の順。全て終了 0、ロック待ち各 0 秒、実行 1・3・0・0 秒。 |
| 標準関数の実入口と反例 | `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-second-counterexample.lean`。 `StandardRefinedEntryExamples.lean` の写しに観測と証明を加えた。修飾した型名で再検査し、下の出力、`[lake-locked] wait=0s run=2s rc=0`。 |
| A-L | `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-second-axioms.lean`。47 宣言、`[lake-locked] wait=0s run=13s rc=0`。許可された三公理の範囲に収まり、`sorryAx` は 0 件。 |
| 差分 | `git diff --check` と新規 Lean ファイルの空白の検査は出力なし。下の Rust の差分検索は一致なしで終了 1。 |

反例の出力の組は、交換名の入口の受理、標準名の検査器の宣言にある署名、標準名へ写した本体の呼出し先、その本体の表での不在を示す。

```text
Except.ok (true, true, ["fn:103"], true)
Except.ok (true, true, ["fn:9001"], true)
'Benitoite.Exchange.StandardRefinedEntryExamples.std_map_exchange_key_absent' depends on axioms: [propext]
'Benitoite.Exchange.StandardRefinedEntryExamples.std_map_link_key_absent' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardRefinedEntryExamples.absent_std_body_precludes_typing' depends on axioms: [propext, Classical.choice, Quot.sound]
```

```sh
git diff 88456dd9fb0c8b16505cb53c3eafc937e52fffdc -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

#### テストの作成時の関門

1. 実入口で、補間の連結が閉包に入ること、Console の所属不足を受理しないこと、未知の行を拒否すること、内部述語と標準名の発行が入力から実際に参照されることを検査する。
2. 表層に明記した名前だけを列挙する、ハンドラの節に出ない操作を落とす、sidecar の登録を無条件に信用する、内部行を作るだけで本体から使わない、標準名を照合だけへ適用する、という退行で失敗する。
3. 既存の例は標準の署名・変性・範囲や個々のハンドラの判定を検査する。今回の変更は閉包と各実入口の間にあるので、同じ検査を繰り返す代わりに、欠ける行と本体が参照する名前を対照にした。
4. 本番の差し込み口は不要である。小さな交換の型・本体・sidecar を組み立て、実際の準備と全プログラムの受理を呼んだ。

#### A-L の出力

```text
'Benitoite.Exchange.CompletionAgreement.assumedKind' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.registeredAssumption' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.checkRegistration' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.checkEffect' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.standardRangeRule' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.checkRangeRule' depends on axioms: [propext]
'Benitoite.Exchange.CompletionAgreement.registerAssumed' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.complete_assumed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.signature_eq' depends on axioms: [propext, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.Reads' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.Reads.restrict' depends on axioms: [propext]
'Benitoite.Exchange.CompletionAgreement.Reads.Agrees' does not depend on any axioms
'Benitoite.Exchange.CompletionAgreement.Reads.Agrees.fields' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.bodyOfFields' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.programOfFields' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.Reads.Local' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.typed_complete' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.canonicalDocuments' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.closeData' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.closureOf' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.handlerEffects' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkedClosure' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.predicateRows' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.resolveMaterials' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.Parts.prepared' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.Parts.sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_variance' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_typed_complete' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_agrees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_constraints' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.exampleBuiltin' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.examplePrim' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.exampleInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.examplePrepare' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.exampleAccepted' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.joined' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.console' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.finitePredicate' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.canonicalIssuer' depends on axioms: [propext, Classical.choice, Quot.sound]
```

#### 申し送り

| 残り | 所要の見込み |
|---|---|
| 標準関数の束縛と完成側の本体を結ぶ情報の出どころ・署名・読者を決め、同じ文書の対応で名前を書き換える。その後に仮定側の実登録・全範囲・構成子を照合し、有限の一致と弱化の証明を L.07 の入口へ渡す。 | 形式の指定後に再見積もり。 |
| 作業末の work、sandbox 外の試験、別機、独立レビューと処置の確認、全比較と受け入れ。 | 未実施。時間は不明。 |

## 再開（三回目）

基準は `247a01c7f512678be34bd2ec36ffea341ca8aeb4`。変更は [CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean)、[CompletionAgreement.lean](../../../../../formal/Benitoite/Exchange/CompletionAgreement.lean)、[signatures.md](../signatures.md) の C7 とこの記録である。

### 標準本体の鍵

stdlib sidecar 9 の `functions[].bodyKey` を必須の文字列とした。既存の `name` をキーにした対応を使うため、束縛番号を別の欄に重ねて持たせていない。復号時に束縛番号の形、番号と本体の鍵の各一意性、合成プログラムの本体表に鍵が存在することを検査する。型付きの材料から直接準備する入口でも同じ条件を検査する。

照合では標準名へ写した署名を読み、型パラメータ、効果パラメータ数、範囲パラメータの種類の列、辞書を含む依存列を結合先の定義と比べる。`CompletionAgreement.checkFunction_sound` は両方の依存列の有限支持の下で照合結果から等式を得る。型や値の中の名前を書き換えずに変換を共用できるよう、関数参照の構文 `funName`、`funDicts`、`fnRef` の `name` 欄だけに対応を適用する。標準名の入口で検査器の宣言を引く鍵にも同じ `bodyKey` を使う。

前回の `List.map` の例に `"bodyKey":"%List.map.refined"` を足した。束縛番号を `fn:103` と `fn:9001` にした二例で交換名の `prepare` と既存の `CheckAccept.checkProgramAccepted`、標準名の `checkCanonical` が受理した。いずれも利用者本体の核の呼出し先は `%List.map.refined` になり、結合先でその標準本体を引けた。

### 結合先の構成子が欠ける反例

同じ `List.map` の正例は、交換の組込み sidecar が `dataDecls:[]` でも受理される。標準名への変換と束縛番号の変換を済ませた後、既存の `Surface.linkProgram` は標準本体を保持し、構成子の表には交換から得た宣言だけを使う。したがって、合成プログラムには存在する `Option.None` が結合後の表では欠ける。精密な `List.map` の補助本体は `Option.None` と `Option.Some` を読む。結合後のプログラム全体については、さらに標準の `Pair.first` の引数型が `Pair` の構成子を要求するため、任意の組込み表の下で `Program.WellTyped` が成り立たない。[結合](../../../../../formal/Benitoite/Release/Refinement/SurfaceLibrary.lean#L12)、[List.map の補助本体](../../../../../formal/Benitoite/Release/Refinement/StandardModelListBodies.lean#L479)

再現は [StandardRefinedEntryExamples.lean](../../../../../formal/Benitoite/Exchange/StandardRefinedEntryExamples.lean#L12) の写しを使う。`mapJson` の標準関数の一行に上記の欄を足し、下記を同じ名前空間の末尾で検査する。出力の六欄は順に、交換名の実入口の受理、構成子材料が空、結合後に `Option.None` が不在、利用者側の脱糖結果に `Pair.first` が不在、結合後に `Pair.first` が存在、合成プログラムに `Option.None` が存在、を表す。 `checkCanonical` の拒否は組全体を `.error` にする。

```lean
open Benitoite.Release.Refinement in
private def linkedMapDeclarations : Except String (Bool × Bool × Bool × Bool × Bool × Bool) := do
  let (i,b,s,ops) ← decoded mapJson
  let raw ← prepare i b s ops
  let p := (← checkCanonical i b s ops).val
  let base := StandardModel.program []
  let P := linkProgram base p.input.opPrim p.materials.program
  return ((CheckAccept.checkProgramAccepted raw.input raw.accept raw.materials.program).isOk,
    p.materials.cons.isEmpty, (P.cons "Option.None").isNone,
    ((desugarProgram p.input.opPrim p.materials.program).defs "Pair.first").isNone,
    (P.defs "Pair.first").isSome, (base.cons "Option.None").isSome)

#guard match linkedMapDeclarations with
  | .ok (true, true, true, true, true, true) => true
  | _ => false

open Benitoite.Release.Refinement in
private theorem linked_map_without_constructor_table {P : Benitoite.Release.Refinement.Program} {B : Builtins}
    (empty : ∀ c, P.cons c = none)
    (pair : P.defs "Pair.first" = some StandardModel.Body.b106.definition) :
    ¬ P.WellTyped B := by
  intro h
  have declared := (h.defs _ _ pair).2.2.1.declared
  change ((∃ n, P.DataArity "Pair" n ∧ 2 = n) ∧ _) ∧ _ at declared
  obtain ⟨n, arity, _⟩ := declared.1.1
  obtain ⟨c, cd, hc, _⟩ := arity.1
  rw [empty c] at hc
  cases hc

open Benitoite.Release.Refinement in
private theorem linked_map_declarations_counterexample (p : Prepared)
    (empty : p.materials.cons = [])
    (pair : (desugarProgram p.input.opPrim p.materials.program).defs "Pair.first" = none) (B : Builtins) :
    ¬ (linkProgram (StandardModel.program []) p.input.opPrim p.materials.program).WellTyped B := by
  apply linked_map_without_constructor_table
  · intro c
    change CheckTables.lookup p.materials.cons c = none
    rw [empty]
    rfl
  · simp only [linkProgram, pair, Option.orElse_none]
    exact StandardModel.body_lookup [] .b106
```

この入力では `StandardModel.Includes.extends_.cons` が求める構成子の包含が成り立たない。名前の対応と、交換の組込み閉包を完成表と照合した結果から、結合先の構成子の存在は導けない。さらに、合成プログラムの `dataInfo "Option"` は `none` である。宣言を合成するよう変更する場合は、構成子を補うだけでなく、交換が持つ変性の宣言と `Program.Extends.dataInfoOld` の関係も定める必要がある。

### 証明した条件付きの言明

`Benitoite.Exchange.CheckInput.checkCanonical_linked_complete` は、`checkCanonical input b s operators = .ok entry`、名前と有限支持、全宣言の整形式、結合後の宣言表の実現 `entry.val.input.D.Realizes P`、標準プログラムの包含 `StandardModel.Includes externals P`、値と完成表の条件を前提に取る。さらに、交換表と完成表それぞれについて `CompletionAgreement.Reads.LocalAdditions` と、閉包での静的な欄の等式 `CompletionAgreement.Reads.Agrees` を取る。結論は `P.WellTyped (StandardModel.complete L T A) ∧ CheckAccept.Accepted entry.val.accept entry.val.input entry.val.materials.program` である。ここで `P = Surface.linkProgram (StandardModel.program externals) entry.val.input.opPrim entry.val.materials.program` である。

証明では実入口の健全性から `CheckedUnder` を得る。 `Surface.link_additions` で得た追加宣言の義務を、`CompletionAgreement.additions_complete` で完成表へ移し、`StandardModel.included_premises` を適用する。標準本体の型付けを有限の交換表から作り直さないため、弱化の前提は追加宣言に限定した。上の反例を受理する入口からは構成子の包含を供給できないため、この条件付きの定理を L.07 の確定署名とする条件は満たさない。主な健全性の定理の変更はない。

### テストの作成時の関門

1. `Integer64.absolute` の手書き入力で、復号、交換名での受理、同じ対応で写した核の参照、結合先の本体を確認する。負例は必須欄の欠落、束縛番号と本体の鍵それぞれの重複、存在しない鍵、番号の形、署名の不一致、利用者定義との衝突を確認する。
2. 復号が必須欄や二方向の一意性を見落とす場合、署名と本体の対応を準備で検査しない場合、標準の名前を照合にだけ使って本体に交換の番号を残す場合に失敗する。
3. 既存の `List.map` の例は、手で決めた鍵で合成表の署名を照合していた。今回は同じ入力で、復号した対応が宣言と脱糖した本体の実際の参照先に適用されることも検査した。既存の六つの閉包・登録・内部述語の `#guard` も対象ビルドで再実行した。
4. 試験専用の公開 API や差し込み口を設けず、手書きの型・本体・sidecar を復号・準備・受理の既存の入口へ渡した。期待する本体の鍵と拒否理由は入力と別に固定した。

### 局所検査

コマンド中の `lake_r50` は指定のロック付き起動である。実行ディレクトリは `formal/`。

| 完了条件 | コマンドと結果 |
|---|---|
| 完成表の形成と閉包、範囲の許容、効果の全所属、名前の登録、内部述語 | `lake_r50 build Benitoite.Exchange.CompletionAgreement Benitoite.Exchange.CheckInput`。 `Build completed successfully (1053 jobs).`、`[lake-locked] wait=0s run=4s rc=0`。前回の補間、Console、全組込み行の登録、内部述語、発行の正負を含む既存六件と今回の八件の `#guard` が通った。閉包から弱化と全ての静的な欄の等式を得る証明は未実施。 |
| 束縛番号の照合、正負例 | 同じ対象ビルド。標準に結合した一件と、復号・準備の拒否七件。手書きの既存三ファイルの一時コピーに `bodyKey` だけを各行に加え、`lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-third-<対象>.lean` を `StandardRefinedEntryExamples`、`CheckedDataEntryExamples`、`UserRefinedEntryExamples` に実行した。順に `run=1s rc=0`、`run=2s rc=0`、`run=2s rc=0`。 |
| 標準名で完成表へ移す定理 | `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-third-counterexample.lean`。二つの番号で各 `Except.ok (true, ["%List.map.refined"], true)`、宣言表の観測は `Except.ok (true, true, true, true, true, true)`、`[lake-locked] wait=0s run=2s rc=0`。構成子の包含が偽になる反例を確認したので、移送を完了条件として受け入れない。 |
| 既定ビルド | `lake_r50 build`。 `error: build failed`、`[lake-locked] wait=0s run=5s rc=1`。必須欄を持たない既存三ファイルの `#guard` が失敗した。下に診断箇所を記す。 |
| A-L | `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-third-axioms.lean`。対象二モジュールの宣言35件、`[lake-locked] wait=0s run=9s rc=0`。反例の証明も含めて `sorryAx` は0件。 |
| Rust・差分 | `git diff --check` は出力なし。下の Rust の差分検索は出力なしで終了 1。 |

既定ビルドで最初に失敗した行を各ファイルについて示す。`StandardRefinedEntryExamples` で5件、`CheckedDataEntryExamples` で10件、`UserRefinedEntryExamples` で9件が失敗した。作業木の編集範囲は指定された Lean の二ファイルと記録・署名に限定した。手書き入力を更新する際の対応は `fn:103 → %List.map.refined`、`fn:92 → %Range.minimum.refined`、`fn:16 → Range.checkInteger` である。一時コピーでの変更は各ファイルで順に1・2・4行であり、既存の `#guard` を維持した。

```text
error: Benitoite/Exchange/StandardRefinedEntryExamples.lean:361:0: Expression
error: Benitoite/Exchange/CheckedDataEntryExamples.lean:535:0: Expression
error: Benitoite/Exchange/UserRefinedEntryExamples.lean:254:0: Expression
error: build failed
[lake-locked] wait=0s run=5s rc=1
```

```sh
git diff 247a01c7f512678be34bd2ec36ffea341ca8aeb4 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### A-L の出力

```text
'Benitoite.Exchange.CheckInput.FunEntry' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.validateFunctionBindings' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.StdlibInput' does not depend on any axioms
'Benitoite.Exchange.CheckInput.instFromJsonStdlibInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.renameFunctionReferences' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.canonicalDocuments' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.prepareParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_variance' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.parts_entry' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_complete' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_typed_complete' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_agrees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_constraints' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.functionMatches' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CompletionAgreement.checkFunction' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.checkFunction_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.definitionOfFields' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.implementationOfFields' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.programOfFields' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CompletionAgreement.Reads.LocalAdditions' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CompletionAgreement.0.Benitoite.Exchange.CompletionAgreement.additionsOfFields' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CompletionAgreement.additions_complete' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.typed_complete' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.absoluteEntry' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.absoluteInput' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.bindingSidecar' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.linkedAbsolute' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.rejectsBinding' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private._stdin.0.Benitoite.Exchange.StandardRefinedEntryExamples.linked_map_declarations_counterexample' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

### 申し送り

| 残り | 状態と時間の見込み |
|---|---|
| 完成型付けの移送先の宣言表 | 結合した標準本体が読む構成子と変性の宣言を移送先でどう作るかの判断待ち。L.07 に渡す署名は未確定。判断後に再見積もり。 |
| 手書き入力三ファイルへの必須欄の追加と作業木での既定ビルド | 一時コピーの局所検査は終了 0。作業木への反映と反映後の既定ビルドは未実施。局所の再実行は数秒。 |
| Rust の書き手、作業末の work、sandbox 外、別機、全比較、独立レビューと受け入れ | 未実施。時間は不明。 |

## 再開（四回目）

基準は `4a432dd37a05be88354ab2c1c79b4709ad906719`。

### 型付けが参照する宣言

移送先は、名前と束縛番号を写した利用者本体に標準本体を結合した核のプログラムである。`Program.WellTyped` は全定義と全実装の型付け、変性、外部宣言の整形式を要求する。各本体の条件には依存列の型付けと、種類を満たすすべての範囲の具体化が含まれる。[ProgramTyping.lean](../../../../../formal/Benitoite/Release/Refinement/ProgramTyping.lean)、[RangeTyping.lean](../../../../../formal/Benitoite/Release/Refinement/RangeTyping.lean)

| 参照 | 閉包への含め方と理由 |
|---|---|
| 利用者の定義、取得関数、tester、標準の署名と本体 | 含める。`V_Fun` は本体表のキーで依存列・型と行・範囲の幅を取得する。結合に残る標準本体はすべて根となり、内部補助と再帰の参照にも同じ条件が掛かる。 |
| 組込みの署名、演算子、暗黙の組込み、仮定側の登録 | 含める。`V_Prim`、`ClauseSig`、`C_IssuePathBases` が署名の型・効果・分類・範囲制約を読む。利用者本体の脱糖が挿す参照と、保持する全標準本体からの参照を含める。 |
| data、構成子、構成子順、arity、欄 | 含める。`Ty.Declared`、`Ty.HasKind`、`V_Con`、網羅性とパターン、篩の field と constructor test が所属・型・欄の位置を読む。型名が必要なら全構成子を保持し、構成子の引数型からさらに辿る。 |
| 変性、制約、公開境界 | 含める。`Program.VarianceValid`、`Ty.LeQ.data`、`CheckVariance.metadata` が `dataInfo`、欄への出現、制約と公開境界の型を読む。受理した交換の変性を移送先にも残す。 |
| 型引数の制約と型の要約 | 含める。`V_Fun`、`V_Op`、`V_Dict`、メソッド、Map と Set が `sat` を、組込みが署名の `admits` を読む。単独の名前に限らず、宣言表全体から作る要約と同じ判定を使う。 |
| 効果と操作、所属と発行 | 含める。`V_Op`、`ClauseSig`、`handled` が利用者の操作・効果の宣言、組込みの署名と所属を読む。節のある操作に加え、選んだラベルの全所属と `issuesIn` の発行を含める。 |
| 範囲と対象の種類 | 含める。組込みの `admitsR`、関数、メソッドと操作の種類列、具体化で参照する型と効果を含める。 `effKind` は対象と応答の条件で使う。閉じた範囲の式の演算は構文の判断であり、別の行は持たない。 |
| 不透明型と資源 | 含める。`ConstOK`、`V_Checked`、`CheckedWitness`、`AtCallAdmissible`、`C_Use` が値の対象の種類、保持する要求型、資源の印を読む。要求型と診断の型に現れる data にも辿る。 |
| 内部の篩と論理 | 含める。生成した述語の表、`Pred.Declared` が参照する data と構成子、内部の組込みの署名、証明書に現れる型と参照を含める。命題の意味と `Entails` は論理の規則で定まり、標準の宣言行を追加しない。 |
| 型クラス、実装、辞書、super | 含める。`ImplDecl.WellTyped`、`V_Dict`、`V_Super`、`C_Meth` が対応する宣言、辞書の型、全メソッドと super の本体、範囲を読む。 |
| 外部型、関数、使用、所有 | 含める。`P.ExternalWF`、`V_ExternalRef`、`V_ExternalHandle`、`C_External` が型・関数の同一性、所属、型、引数と結果の使用列を読む。構造と適格性の検査は交換の外部表を使う。 |
| 文脈、値の束縛、ストア、継続、局所 builder、行変数 | 本体・型の構文と導出に含める。これらの参照は束縛位置に対する参照であり、外部の宣言表の行は追加しない。 |
| 応答、解放、実行時対象の観測 | `WellTyped` の閉包には応答を入れない。完成表の契約として残し、主な健全性の定理が要求する `Completion` と対象条件で扱う。 |

参照の根を確かめた判断は `HasTypeVQ`、`HasTypeCQ`、`HasTypeArmsQ`、`HasTypeClausesQ`、`Ty.Declared`、`Pred.Declared`、`ClauseSig`、`handled`、`Program.Additions`、`StandardModel.DataTable` である。[Typing.lean](../../../../../formal/Benitoite/Release/Refinement/Typing.lean)、[Declared.lean](../../../../../formal/Benitoite/Release/Refinement/Declared.lean)、[HandlerContracts.lean](../../../../../formal/Benitoite/Release/Refinement/HandlerContracts.lean)、[StandardModelCompletion.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean)

### 標準本体と構成子の閉包

`linkProgram` は合成プログラムの本体を保持するため、`StandardModel.Body.all` の全130件を根にした。各核本体を走査して、関数参照の先が同じ本体表にあることと、組込み・発行の参照先が合成表にあることを検査する。変換が対応していない式や、合成プログラムで供給できない参照が現れたら拒否する。標準本体だけが使う組込みの型付けには合成表の行を使い、交換にも同じ行がある場合は署名と範囲の許容を照合する。利用者の表層入力が要求する組込みと効果の所属には既存の閉包検査を適用する。

同じ入口で、合成プログラムの宣言表の構成子を検査器の宣言材料へ加えた。交換に同じ data の宣言があれば構成子を照合し、交換が持つ順と変性・制約・公開境界の欄を保つ。合成表から追加した行は構成子の形成と型の要約に使う。合成表に変性の宣言がない行について、新たな変性の宣言は作らない。

`mapJson` に、`Pair.Pair` の引数が二つの型変数である行を追加した場合と追加しない場合を比較した。どちらも交換名・標準名の実入口が受理し、標準名の核の呼出し先、本体、`Pair.Pair`、`Option.None` を同じ形で引けた。 `CheckInput.lean` の新しい3件の `#guard` では、構成子の有無による正例2通り、第二の引数型を変えた負例、標準本体から参照する `Integer.toString` の署名の有無・誤った結果型を確かめる。

### 署名だけを持つ標準実装の反例

標準関数の呼出し先と構成子を閉じた後にも、標準の型クラス実装には本体を供給できない例が残る。既存の書き手は標準の実装について `signature`、`methods`、`supers` を出す。ここでメソッドと super の列にあるのは名前である。Lean は宣言同士と名前の列を照合した後、`trustedImpls` を検査器の宣言表に加える。信頼する実装は `userImpls` から除かれ、合成プログラムにも実装本体の表がない。[書き手](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L4444)、[材料の形成](../../../../../formal/Benitoite/Exchange/CheckInput.lean)、[標準プログラムの元表](../../../../../formal/Benitoite/Release/Refinement/StandardOrdinaryCoreBodies.lean#L91)

反例には、標準ライブラリの `Show[Integer]` と同じ形の署名を使う。実装とメソッドには手書き入力内の鍵を与える。 `CheckInput.lean` の写しで、`CompletionExamples` に次を加えた。正の観測四欄は、交換名の検査が受理したこと、標準名の検査器には署名があること、結合した核には実装がないこと、結合後に `Pair.Pair` があることを示す。標準名の実入口が失敗した場合は `.error` を返す。[標準ライブラリの実装](../../../../../crates/benitoite/src/prelude/stdlib/Trait.bnt#L300)

```lean
private def trustedDictionaryInput : Input × BuiltinInput × StdlibInput := Id.run do
  let int : Ty := .base "Integer"
  let string : Ty := .base "String"
  let cls : ClassEntry := {
    name := "class:0", supers := [], methods := [{
      name := "meth:0", header := {
        tparams := [], neffs := 0, effParams := [], names := ["x"],
        params := [.tvar 0], ret := string, eff := [] } }] }
  let impl : ImplEntry := {
    name := "impl:0", tparams := [], dictParams := [], cls := cls.name, target := int }
  let input := exampleInput [("x", int)] string (.last (.call
    (.methName (.impl impl.name [] []) "meth:0" [] [] [] ["x"] [int] [])
      [some "x"] [0] [.local 0]))
  return ({ input with classes := [cls], impls := [impl] }, exampleBuiltin [],
    { group := input.group, name := input.name, functions := [],
      impls := [⟨impl, ["meth:0"], []⟩] })

private def trustedDictionaryResult : Except String (Bool × Bool × Bool × Bool) := do
  let (i,b,s) := trustedDictionaryInput
  let raw ← prepare i b s []
  let p := (← checkCanonical i b s []).val
  let P := Benitoite.Release.Refinement.Surface.linkProgram
    (Benitoite.Release.Refinement.StandardModel.program []) p.input.opPrim p.materials.program
  let some d := P.defs "fn:0" | throw "missing probe"
  let .meth (.dict "impl:0" [] []) "meth:0" [] [] [.var 0] [] := d.body | throw "different probe body"
  unless d.names == ["x"] && d.params.length == 1 && d.rkinds.isEmpty do
    throw "different probe header"
  return (exampleAccepted raw, (p.input.D.impls "impl:0").isSome,
    (P.impls "impl:0").isNone, (P.cons "Pair.Pair").isSome)

#guard match trustedDictionaryResult with
  | .ok (true, true, true, true) => true
  | _ => false
```

`ComputationInputs` と `ValueInversion` を読み込み、型付けの否定を同じ写しで証明した。 `inv_meth` から辞書の型付けを取り出し、`inv_dict` から `P.impls "impl:0" = some _` を得る。この lookup は組込みの完成表に依存しない。

```lean
open Benitoite.Release.Refinement in
private theorem missingDictionaryPrecludesTyping
    {P : Benitoite.Release.Refinement.Program} {B : Builtins} {d : Benitoite.Release.Refinement.Def}
    (noneImpl : P.impls "impl:0" = none)
    (definition : P.defs "fn:0" = some d)
    (hrange : d.rkinds = [])
    (tel : d.tel = .param "x" (.base .integer)
      (.done (.base .string) Benitoite.Release.Refinement.Eff.empty))
    (body : d.body = .meth (.dict "impl:0" [] []) "meth:0" [] [] [.var 0]) :
    ¬ P.WellTyped B := by
  intro h
  have typed := (h.defs "fn:0" d definition).2.2.2
  rw [hrange, tel, body] at typed
  change TelBodyTy _ _ _ _ _ _ _ _ _ at typed
  cases typed with
  | param t =>
    cases t with
    | done computation =>
      obtain ⟨_, _, _, _, _, _, _, dictionary, _⟩ := computation.inv_meth rfl
      obtain ⟨_, found, _⟩ := dictionary.inv_dict rfl
      rw [noneImpl] at found
      cases found
```

この入力で推移的にたどった実装の宣言は交換にある。その実装のメソッド本体は交換からも合成プログラムからも取得できない。欠ける前提は、参照された標準実装と、メソッド・super の本体を持つ核の実装との対応である。既存の `checkCanonical_linked_complete` では `D.Realizes P` の実装の欄を供給できない。全種の閉包と移送の完了条件を満たさないため、L.07 の署名は未確定とした。変性についても、交換が標準 data の変性を指定する場合、既存の `Program.Extends.dataInfoOld` が要る等式は、今回の構成子の照合では供給していない。

### 局所検査

`lake_r50` は指定のロック付き起動であり、`formal/` から実行した。変更した Lean ファイルは `CheckInput.lean` と手書き入力の `StandardRefinedEntryExamples.lean`、`CheckedDataEntryExamples.lean`、`UserRefinedEntryExamples.lean` である。三ファイルにはそれぞれ1・2・4個の `bodyKey` を追加した。既存の試験条件を維持した。

| 完了条件 | コマンドと結果 |
|---|---|
| 型付けの参照の洗い出し | この節冒頭の表。変更した宣言材料と、必要な実装本体の不足を記録した。 |
| 標準本体、組込み、data と構成子の閉包 | `lake_r50 build`。新規3件と既存14件の `#guard` が通った。 `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-fourth-map.lean` は `Except.ok (true, "%List.map.refined", true, true, true)` を2回出し、`[lake-locked] wait=0s run=1s rc=0`。 |
| その他の閉包 | 補間、Console の所属と発行、未知名、内部述語、範囲、外部署名、利用者の型宣言の既存検査を既定ビルドで再実行した。全種類について閉包内外の新規対照を置く検査と、全件を移すための弱化の証明は未実施。 |
| 完成表への移送 | `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-fourth-dictionary.lean`。 `Except.ok (true, true, true, true)`、`[lake-locked] wait=0s run=3s rc=0`。上記の型付けの否定を確認した。 |
| 手書き入力と既定ビルド | `lake_r50 build`。 `Build completed successfully (2584 jobs).`、`[lake-locked] wait=0s run=9s rc=0`。 `sorry` の警告は0件。 |
| A-L | `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-fourth-axioms.lean`。下記10宣言、`[lake-locked] wait=0s run=3s rc=0`。反例の証明を含めて `sorryAx` は0件。 |
| Rust・差分 | `git diff --check` は出力なし。下記の Rust の検索は一致なしで終了1。 |

```sh
git diff 4a432dd37a05be88354ab2c1c79b4709ad906719 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### テストの作成時の関門

1. 標準の構成子を省いた交換が同じ標準構成子に結合し、標準本体からしか読まない組込みも交換にあれば照合することを、実入口の受理と結合先の lookup で確かめる。
2. 標準の構成子を結合しない場合、交換から来た誤った構成子をそのまま採用する場合、標準本体にだけ出る組込みの誤った署名を見落とす場合に失敗する。
3. 既存の手書き入力の検査は保持した。追加の対照では、その入力が明記しない宣言を結合後のプログラムから実際に引いた。
4. 試験用の公開 API を加えず、同じ `checkCanonical` と `linkProgram` を呼んだ。期待する `Pair` の引数型・所属と `Integer.toString` の署名は手で定めた。

### A-L の出力

```text
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.completeData' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.coreReferences' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standardBodyPrimitives' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_complete' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.pairDeclaration' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.linkedPair' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.linkedPrimitive' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private._stdin.0.Benitoite.Exchange.CheckInput.missingDictionaryPrecludesTyping' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

### 申し送り

| 残り | 状態と時間の見込み |
|---|---|
| 標準の実装本体と宣言表の接続、移送の証明 | 実装の鍵と型付け済みの本体の出どころ、標準 data の変性を保持したときの移送を決める必要がある。判断後に再見積もり。 |
| Rust の書き手、末尾の work、sandbox 外、別機、全比較、独立レビューと受け入れ | 未実施。時間は不明。 |

## 再開（五回目）

基準は `8c9a7e304514dc9e5f7648e1afe6e74e3a6c0fa9`。

### 閉包の鍵の対応

| 前回の参照 | 完成表の側の鍵と対応 |
|---|---|
| 利用者の定義、取得関数、tester、標準の署名と本体 | 標準の関数は既存の `functions[].bodyKey` で入力内の `fn:` から標準本体へ写す。利用者の本体とその取得関数・tester は同じプログラムの定義表に結合し、入力内の鍵を使う。 |
| 組込みの署名、演算子、暗黙の組込み、仮定側の登録 | `CanonicalNames.primitiveName` と演算子表が標準の名前を供給する。明示参照・暗黙参照を同じ名前で照合する。仮定側も標準名の三つの一覧で登録する。 |
| data、構成子、構成子順、arity、欄 | `CanonicalNames.ofInputs` の型・構成子の対応を使う。所属は型の鍵、欄は構成子と位置で照合する。arity と順は宣言の欄であり、別の鍵を持たない。 |
| 変性、制約、公開境界 | data の対応を共用する。変性・制約・公開境界は同じ data 行の内容である。標準側が持つ変性との関係は移送の証明の条件である。 |
| 型引数の制約と型の要約 | 型引数は束縛位置で読む。型の要約は写した data の鍵から再計算し、組込みの `admits` は組込みの鍵を使う。 |
| 効果と操作、所属と発行 | 既存の効果と組込みの名前の写像を使う。利用者の操作・効果は同じ宣言表に置き、所属ではその鍵を使う。 |
| 範囲と対象の種類 | `admitsR` は組込み、`effKind` は効果、`valKind` は不透明型の既存の鍵を使う。範囲パラメータは束縛位置で読む。 |
| 不透明型と資源 | 不透明型と保持する要求型には既存の対応がある。今回は通常資源四種の公開名と入力の数値鍵の対応を `opaqueNames` から作り、型と `isResource` に共用した。 |
| 内部の篩と論理 | `CanonicalNames.pred` と `fieldRef` が構成子・型・欄の既存の鍵を使う。内部組込みの新しい鍵は検査器が割り当てた同じ `%Predicate.` の行を使う。今回は受理の結果から同じ登録表を取り出す定理を加えた。局所の論理証明書は位置と番号で読む。 |
| 型クラス、実装、辞書、super | 今回、必須の `impls[].bodyKeys` を追加した。入力のクラス・実装・メソッド・super を標準の側へ写す。辞書は実装とクラスの対応を共用する。実装ごとのメソッドと super の本体は個別の標準鍵を持つ。 |
| 外部型、関数、使用、所有 | 同じ外部宣言を結合前後で使い、外部型と関数の ID・component を保つ。使用・所有は署名の位置とその型 ID で読む。 |
| 文脈、値の束縛、ストア、継続、局所 builder、行変数 | 束縛位置と導出の変数を保持する。標準宣言への鍵は不要である。 |
| 応答、解放、実行時対象の観測 | 型付けの移送で新しい鍵を作らない。組込み、外部宣言、資源の行の鍵は完成表の各契約も使う。 |

### 実装と移送の署名

[CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean) と [signatures.md の C7](../signatures.md#c7-型パラメータdata標準表) を変更した。辞書の呼出しに要るキーと、本体を引くキーの両方を同じ対応から取るため、`bodyKeys` には実装、クラス、全メソッド、全 super の対応を持たせた。実装・本体の鍵が一意であること、全メンバーが既知の同じ所有者の行を指すことを復号で検査する。同じクラスの複数の実装では、クラスとメソッドの対応が等しいことを検査する。

標準名の入口は、台帳からメソッドと super の本体を得て通常の `ImplMaterial` を作る。組込みの行は標準実装が直接参照する署名を用意し、交換にも行があれば従来の標準との照合を通す。メソッドは `CheckAccept.checkProgramAccepted` で検査し、受理の本体の鍵にも同じ対応を渡す。今回の台帳は、数値と Byte を変換する `Show` の11実装と、`Semigroup[String]`・`Monoid[String]` の計13件を持つ。未知の台帳の鍵は拒否する。処理系の書き手は計画上の後続作業であり、全標準ライブラリの実装本体の台帳への取り込みは未実施である。[実装の出どころ](../../../../../crates/benitoite/src/prelude/stdlib/Trait.bnt)

`Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer` は、標準名の入口の受理から名前の全件性を得る。定義と実装の支持、実装のメンバーの全件性、宣言の拡張と整形式、結合先での宣言の実現と標準プログラムの包含、値・外部・完成表の契約、両表での `Reads.LocalAdditions` と `Reads.Agrees` を前提に、同じ結合先の `P.WellTyped (StandardModel.complete L T A)` と実入口の必須判定の受理を返す。`checkCanonical_predicate_rows` は入口が割り当てた内部述語の鍵と署名の lookup を返す。完成側には既存の `PredicateProjection.Table.names` と `lookup_signature` がある。主な健全性の定理の言明は変更していない。

`checkCanonical_linked_transfer` は上記の前提を供給できる入力に対する定理である。以下の反例では同じ入力で閉包の一致を供給できない。R50-L.07 の全入力の入口の署名は未確定とした。また、標準 data の変性を交換に明示した場合の `Program.Extends.dataInfoOld` の供給は、今回も未実施である。

### 資源状態の署名は鍵の一致で移せない

`File.closeReader` は、鍵を `IO.File.closeReader → File.closeReader`、資源の型を入力内の番号から `File.Reader` へ写せる。Rust の宣言は `uses State` の通常の関数であり、書き手は `kind="pure"`、`opEff=null` と `statePure` の所属を出す。既存の完成表は同じ鍵を仮定側の状態の区分に置き、`Completion.ioKind` によりその署名の種類を `.io` または `.exit` に限る。`RowConditions.io_op` は署名の効果を所属ラベルから定め、`Completion.stateFree` はそのラベルが `State` であることを禁じる。[Rust の宣言](../../../../../crates/benitoite/src/prelude/stdlib/IO/File.bnt#L76)、[書き出し](../../../../../crates/benitoite/tests/desugar_export/builtins.rs#L421)、[状態の区分](../../../../../formal/Benitoite/Release/Refinement/StandardModelNameLists.lean#L40)、[完成表の契約](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean#L256)

再現は `State` 付きの関数値として `File.closeReader` を返す定義一件である。標準名の準備は分類の不一致で拒否する。同じ名前変換と脱糖の下で、分類を照合する前の交換表と独立に作った宣言材料を既存の `CheckAccept.checkProgramAccepted` に渡すと受理する。後者の三欄は、型検査と必須判定の受理、資源名の登録、潜在効果が `State` のみで外側の効果と範囲パラメータが空、を表す。実入口の拒否を受理に変える実装は加えていない。

核では、`Program.WellTyped` からこの定義の返却値の型付けを反転する。 `V_Prim` が要求する署名と、状態側の完成表が許すその署名の効果を取り出す。結果の依存列まで部分型をたどっても、`State` 一つの行では別ラベルの操作の効果を被覆できない。従って `File.closeReader ∈ L.state` を保つ全ての整形式の `L`、宣言表 `T`、契約を満たす `A` で、この核のプログラムの型付けが成り立たない。内部述語の名前の追加や、実装本体の鍵の追加でもこの反例は解消しない。残る判断は、状態を使う通常関数の署名・応答を完成表のどの契約に置くかである。

### 局所検査

`lake_r50` は指定のロック付き起動であり、`formal/` から実行した。

| 完了条件 | コマンドと結果 |
|---|---|
| 必須欄、鍵の一意性と所属、辞書と super の閉包 | `lake_r50 build`。新規10件の `#guard` が通った。 `Show[Integer]` は組込み署名の交換での有無によらず、同じ辞書、メソッド、メソッド本体、受理の鍵を使った。 `Monoid[String]` は `Semigroup[String]` の明示行の有無によらず同じ辞書に結合した。欠落、二つの実装の同じ鍵、重複する入力の鍵、未知の実装・メソッド・super、足りないメンバーを拒否した。 |
| 写像の網羅 | この節冒頭の表。資源の検査では `File.Reader` の入力番号を二通りにして、結合後の型と資源の印を一致させた。既存の構成子・変性・効果の所属・発行・範囲・外部・内部述語の局所検査をビルドで再実行した。全種類について新規の対照を置く作業は未実施。 |
| 完成表への移送 | `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-fifth-state.lean`。型付けの否定を証明し、`[lake-locked] wait=0s run=2s rc=0`。 `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-fifth-state-entry.lean` は下記の2行、`[lake-locked] wait=0s run=4s rc=0`。 |
| 既定ビルド | `lake_r50 build`。 `Build completed successfully (2584 jobs).`、`[lake-locked] wait=0s run=10s rc=0`。 `sorry` の警告は0件。 |
| A-L | `lake_r50 env lean -M 12288 <tmp>/benitoite-r50-l06-fifth-axioms.lean`。対象42宣言、`[lake-locked] wait=0s run=10s rc=0`。反例の証明も含めて `sorryAx` は0件。 |
| Rust・差分 | `git diff --check` は出力なし。下記の Rust の検索は一致なしで終了1。 |

```text
Except.error "assumed builtin kind disagrees with the standard list: File.closeReader"
Except.ok (true, true, true)
```

```sh
git diff 8c9a7e304514dc9e5f7648e1afe6e74e3a6c0fa9 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### テストの作成時の関門

1. 接続の実入口で、辞書の参照先、メソッドの核の本体、super の辞書とその本体を引く。資源は型と分類の両方が同じ鍵を使うことを確かめる。
2. 署名だけで受理し本体を欠く退行、super を推移的にたどらない退行、鍵の欠落・重複・不明の行が通る退行、資源の型名だけを写して分類を落とす退行で失敗する。
3. 既存の `bodyKey` の検査と作用する表が異なる。今回は実装の供給と辞書の呼出しが同じ鍵に達すること、及び表の明示・省略の対照を加えた。
4. 試験専用の公開入口を設けず、実際の復号、標準名の準備、全プログラムの受理を使った。期待する本体と拒否理由は標準ソースと実装の契約から定めた。

### 残りと見込み

| 作業 | 見込み |
|---|---|
| 資源状態の関数の分類、静的な署名と応答の契約を決め、既存の16名と一致を確認する | 設計判断と独立レビューの待ちは不明。判断後の Lean の変更と局所検査は45〜75分の見込み。 |
| 全標準実装の本体と super の台帳を、後続の `standard-bodies` の出力と、同じ入出力の型付けから供給する | 入手できる本体の一覧が確定するまで不明。現在の手書き台帳は13件であり、これを全件の見込みに外挿しない。 |
| 標準 data の変性を含む包含の証拠、閉包での一致と弱化、L.07 の署名固定と全種類の対照 | 上二項の形式が確定した後の作業を60〜100分と見込む。 |
| Rust の書き手、末尾の work、sandbox 外、別機、全比較、独立レビューと受け入れ | 未実施。時間は不明。 |

### A-L の出力

```text
'Benitoite.Exchange.CheckInput.ImplBodyKeys' does not depend on any axioms
'Benitoite.Exchange.CheckInput.TrustedImpl' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.StandardMethod' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.StandardSuper' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.StandardImpl' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.methodHeader' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standardPure' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.showImpl' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.semigroupString' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.monoidString' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standardImpls' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standardImpl' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.validateImplBindings' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.MemberNames' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.compatibleKeys' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.memberNames' depends on axioms: [propext]
'Benitoite.Exchange.CheckInput.instFromJsonStdlibInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.writeKey' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.renameMemberReferences' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.resourceAliases' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.canonicalResource' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.canonicalDocuments' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.validateImplDeclarations' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.standardImplClosure' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.stdImplSignature' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.stdClassSignature' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.completeStandardClasses' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.completeImplPrimitives' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.parts_transfer_names' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCanonical_parts' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkCanonical_parts' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_predicate_rows' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.showDictionary' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.dictSidecar' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.linkedShow' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.rejectsImplBinding' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.monoidDictionary' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.semigroupDictionary' does not depend on any axioms
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.linkedSuper' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.linkedResource' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private._stdin.0.closeReader_program_not_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### 反例の再現コード

次の断片を `CheckInput.lean` の写しの `CompletionExamples` の末尾に加え、`<tmp>/benitoite-r50-l06-fifth-state-entry.lean` として検査した。

<details>
<summary>入力と局所の検査</summary>

```lean
private def closeReaderInput : Input × BuiltinInput := Id.run do
  let resource := Ty.opaque "41:[]" .top
  let result := Ty.data "Result" [.base "Unit", .opaque "IOError" .top]
  let effect : Eff := [.name "State" .top]
  let signature := Ty.dependentFn ["reader"] [resource] result effect
  let input := exampleInput [] signature (.last (.primName "IO.File.closeReader" [] [] []))
  let row := { (examplePrim "IO.File.closeReader" [("reader", resource)] result) with eff := effect }
  let b := { (exampleBuiltin [row] [⟨"State", [], [], .top⟩]) with
    resources := [41], opaqueNames := [("41:[]", "Benitoite.IO.File.Reader")],
    statePure := [row.name] }
  return (input,b)

private def closeReaderCanonical : Except String Unit := do
  let (i,b) := closeReaderInput
  let _ ← checkCanonical i b (dictSidecar []) []

#eval closeReaderCanonical
#guard match closeReaderCanonical with
  | .error e => e == "assumed builtin kind disagrees with the standard list: File.closeReader"
  | .ok () => false


open Benitoite.Release.Refinement.Surface in
private def closeReaderBeforeCompletion : Except String (Bool × Bool × Bool) := do
  let (i,b) := closeReaderInput
  let (source, b, sidecar, operators, keys) ← canonicalDocuments i b (dictSidecar []) []
  let b ← completeData b
  let [d] := source.definitions | throw "expected single probe"
  let .inScope userDef _ := d.scope | throw "expected probe in scope"
  let userDef ← userDef.toSurface
  let atoms := (atomsFor source b sidecar operators).filterMap Atom.toRelease
  let prims := (← formedMaterials atoms b).map Subtype.val
  let cons := (← b.dataDecls.flatMapM (formedConstructors atoms)).map Subtype.val
  let S ← b.summaryTable
  let B := { (builtinsOf b S prims) with isResource := canonicalResource b keys }
  let materials : Materials := { cons, defs := [("fn:0", userDef)] }
  let q := materials.input {
    D := materials.declarations, builtinSource := .custom B, opPrim := fun _ _ => none
    formation := { atoms, ctors := materials.constructors }
    satDec := satDecOf S, admitsDec := admitsDecOf S prims, admitsRDec := admitsRDecOf b, proofSteps := defaultProofSteps }
  let core := desugarDef q.opPrim userDef
  let .ret (.prim "File.closeReader" [] [] []) := core.body | throw "wrong canonical body"
  let .done (.dependentFn tel) outer := core.tel | throw "wrong canonical result"
  return ((CheckAccept.checkProgramAccepted q (ScopeAcceptanceEntry.acceptInput none) materials.program).isOk,
    B.isResource "File.Reader",
    CheckCompare.rawEffEq atoms tel.effect (Benitoite.Release.Refinement.Eff.single "State") &&
      CheckCompare.rawEffEq atoms outer Benitoite.Release.Refinement.Eff.empty && core.rkinds.isEmpty)

#eval closeReaderBeforeCompletion
#guard match closeReaderBeforeCompletion with
  | .ok (true, true, true) => true
  | _ => false

```

</details>

次は `<tmp>/benitoite-r50-l06-fifth-state.lean` として検査した。

<details>
<summary>完成表の下での型付けの否定</summary>

```lean
import Benitoite.Exchange.CheckInput
import Benitoite.Release.Refinement.ValueInversion

set_option maxRecDepth 4096
set_option maxHeartbeats 4000000

open Benitoite.Release (stateEff)
open Benitoite.Release.Refinement
open Benitoite.Release.Refinement.StandardModel

private theorem latentLe (P : Program) (Γ : Ctx) (Φ : List Pred) (t u : Tel)
    (h : TelLe P Γ Φ t u) : Eff.Covers [] [] u.effect t.effect := by
  cases t with
  | done a e =>
    cases h with
    | done _ cover => exact cover
  | param n a t =>
    cases h with
    | param _ step =>
      have cover := latentLe P _ _ t _ step
      exact cover
termination_by structural t

private theorem latentClosure {P Γ Φ t u} (h : TelClosure P Γ Φ t u) :
    Eff.Covers [] [] u.effect t.effect := by
  match h with
  | .refl => exact Eff.Covers.refl _ _ _
  | .tail h step => exact (latentLe _ _ _ _ _ step).trans (latentClosure h)

private theorem effectAtoms (t : Tel) (env : SubstEnv) (rows : env.rows = []) (ranges : env.ranges = []) :
    (Tel.bind env t).effect.atoms = t.effect.atoms := by
  cases t with
  | done a e =>
    cases e
    simp only [Tel.bind_done, Tel.effect, Eff.bind, Eff.rawBind, rows, ranges,
      instAtoms_nil, substAtoms_nil, Eff.norm, Eff.atoms]
  | param n a t =>
    simp only [Tel.bind_param, Tel.effect]
    exact effectAtoms t env.up (by simp [SubstEnv.up, rows]) ranges
termination_by structural t

private theorem signatureEffect (ns : List String) (ps : List Ty) (ret : Ty) (eff : Eff) :
    (signatureTel ns ps ret eff).effect = eff := by
  induction ns generalizing ps with
  | nil => rfl
  | cons n ns ih => cases ps <;> simp only [signatureTel, Tel.effect, ih]

private theorem rangeAtoms (t : Tel) :
    (Tel.instR [] t).effect.atoms = t.effect.atoms := by
  cases t with
  | done a e =>
    change Eff.atoms (Eff.instR [] e) = Eff.atoms e
    cases e
    simp [Eff.instR_eq_bind, Eff.bind, Eff.rawBind, Eff.norm, Eff.atoms, SubstEnv.rangesOnly, instAtoms_nil, substAtoms_nil]
  | param n a t =>
    change (Tel.instR [] t).effect.atoms = t.effect.atoms
    exact rangeAtoms t
termination_by structural t

private theorem closeReader_not_typed_with_state {P : Program} {L : NameLists} {T : DataTable P} {A : AssumedTable}
    (wf : L.WF) (state : "File.closeReader" ∈ L.state) (completion : Completion L T A) {Ψ Q C Γ Φ t}
    (effect : t.effect = Eff.single stateEff) {valueType}
    (typed : HasTypeVQ P (complete L T A) Ψ Q C Γ Φ
      (.prim "File.closeReader" [] [] []) valueType)
    (sub : Ty.LeQ P Γ Φ valueType (.dependentFn t)) : False := by
  obtain ⟨s, u, hs, ranges, _, _, _, core, htel⟩ := typed.inv_prim (rs := []) rfl
  obtain ⟨actual, chosen, relation⟩ := sub.fnCore core
  change some t = some actual at chosen
  cases chosen
  have htel := htel.trans relation
  have hass : "File.closeReader" ∈ L.assumed := List.mem_append_right _ state
  have hcomp : "File.closeReader" ∉ L.composed := fun member => wf.disjoint _ member hass
  have has : A.sig "File.closeReader" = some s := by
    simpa only [complete, ExternalModel.builtins, completeBase, ite_eq_right hcomp, ite_eq_left hass] using hs
  have kind := completion.ioKind _ _ has (Or.inr state)
  obtain ⟨label, _, hop, _, _, _, shape⟩ := completion.rows.io_op _ _ hass hs kind
  have distinct : label ≠ stateEff := fun e => (completion.stateFree _ _ has) (e ▸ hop)
  have hks : s.rkinds = [] := List.length_eq_zero_iff.mp ranges.1.symm
  have heff : s.eff = Eff.single label := by
    cases hsh : s.shape <;> simp only [hsh] at shape
    · exact shape.2.2
    · exact shape.2.2
    · simp [hks] at shape
  have atoms : (instantiatedTel (Tel.instR [] s.tel) [] []).effect.atoms =
      (Eff.single label).atoms := by
    rw [instantiatedTel, effectAtoms _ _ rfl rfl, rangeAtoms, PrimSig.tel, signatureEffect, heff]
  have hmem : (instantiatedTel (Tel.instR [] s.tel) [] []).effect.mem (.name label (.fixed .top)) := by
    change (instantiatedTel (Tel.instR [] s.tel) [] []).effect.atoms _ = true
    rw [atoms]
    simp [Eff.single, Eff.atoms]
  obtain ⟨b, hb, cover⟩ := (latentClosure htel).1 _ hmem
  rw [effect] at hb
  have only : b = .name stateEff (.fixed .top) := by
    cases b <;> simp_all [Eff.mem, Eff.atoms, Eff.test, Eff.single, RangeIx.top]
  subst b
  have eq : stateEff = label := by simpa [Atom.Covers] using cover
  exact distinct eq.symm


private theorem returnTypes {P B Ψ Q C Γ Φ R code target ε Δ v}
    (typed : HasTypeCQ P B Ψ Q C Γ Φ R code target ε Δ) (body : code = .ret v) :
    ∃ valueType, HasTypeVQ P B Ψ Q C Γ Φ v valueType ∧ Ty.LeQ P Γ Φ valueType target := by
  match typed with
  | .C_Return typed => cases body; exact ⟨_, typed, .refl⟩
  | .C_Normal typed =>
    obtain ⟨_, value, sub⟩ := returnTypes typed body
    exact ⟨_, value, sub.trans (.convert (Ty.norm_idem _).symm)⟩
  | .C_Sub typed sub .. =>
    obtain ⟨_, value, le⟩ := returnTypes typed body
    exact ⟨_, value, le.trans sub⟩
  | .C_Eff typed _ => exact returnTypes typed body
  | .C_BuilderLet .. | .C_BuilderOp .. | .C_Let .. | .C_App .. |
    .C_DependentApp .. | .C_If .. | .C_Match .. | .C_Lazy .. | .C_Escape .. |
    .C_Use .. | .C_Handle .. | .C_Handle_Fail .. | .C_Resume .. | .C_ResumeL .. |
    .C_ResumeNorm .. | .C_ResumeLNorm .. | .C_Meth .. | .C_MethR .. |
    .C_External .. | .C_IssuePathBases .. | .C_CheckAt .. => cases body
termination_by structural typed

private theorem closeReader_program_not_typed {P : Program} {L : NameLists} {T : DataTable P} {A : AssumedTable}
    (wf : L.WF) (state : "File.closeReader" ∈ L.state) (completion : Completion L T A) {d : Def} {t : Tel}
    (found : P.defs "fn:0" = some d)
    (ranges : d.rkinds = [])
    (latent : t.effect = Eff.single stateEff)
    (signature : d.tel = .done (.dependentFn t) Eff.empty)
    (body : d.body = .ret (.prim "File.closeReader" [] [] [])) :
    ¬ P.WellTyped (complete L T A) := by
  intro typed
  have definition := (typed.defs _ _ found).2.2.2
  rw [ranges, signature, body] at definition
  change TelBodyTy _ _ _ _ _ _ _ _ _ at definition
  cases definition with
  | done term =>
    obtain ⟨_, value, sub⟩ := returnTypes term rfl
    exact closeReader_not_typed_with_state wf state completion latent value sub

example : "File.closeReader" ∈ nameLists.state := by decide

#print axioms closeReader_program_not_typed
```

</details>
