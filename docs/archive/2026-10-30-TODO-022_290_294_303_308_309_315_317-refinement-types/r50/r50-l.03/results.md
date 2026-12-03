# R50-L.03 依存列、照合の腕、整数の値域

基準 B_WORK は `561e7da2de02e51953c7762392b5edadd6fcefee`、作業ブランチは `m014/r50-l.03` である。交換の形は corpus 17、組込み表・標準宣言表・網羅性の交換 8 で検査した。

## 変更

- [Convert.lean](../../../../../formal/Benitoite/Exchange/Convert.lean#L563) の `Expr.toSurface` で、Integer8/16/32、UnsignedInteger16/32/64、Byte のリテラルと、Integer8/16/32 の直接負号を値域に照合する。旧版では独立脱糖の入力と期待コアの両方に Integer8 の −129 を置くと一致した。変換で共有の `IntKind.min/max` を使い、直接負号では符号を適用してから照合する。Byte は 0〜255 と照合する。`Const.toRelease` は核の定数の構造を写す境界であり、値域を照合する地点は表層への変換と既存の型検査である。
- [UserRefinedEntryExamples.lean](../../../../../formal/Benitoite/Exchange/UserRefinedEntryExamples.lean#L322) に、実入口と独立脱糖を使う例を加えた。期待コアのタグ、値番号、型引数、結果の篩と潜在効果は入力とは別に指定した。検査用の組込み表と標準宣言表は、既存の `localJson` から読み、正負例で共有した。
- [CallResultClosingExamples.lean](../../../../../formal/Benitoite/Exchange/CallResultClosingExamples.lean#L119) に、使用位置の局所を読む型引数が別名の型引数の形成を満たさない例と、自己だけを読む篩のスコープが適格である例を加えた。

## 完了条件と局所の出力

`locked` は `formal/` で実行した `LAKE_LOCK_DIR=<locks> <locked-lake> codex-r50` を表す。共有ロックと包みは依頼の指定どおりである。個別の Lean ファイルは `-M 12288`、既定 build は `lakefile.toml` の同じ設定で実行した。

| 完了条件 | コマンドと結果 |
|---|---|
| C5 の依存列の形成 | `locked env lean -M 12288 Benitoite/Exchange/UserRefinedEntryExamples.lean`。終了0、`[lake-locked] wait=0s run=2s rc=0`。前の引数を読む第二引数、全引数の下の結果・効果を受理した。第二引数から束縛外の値を読む形は `[0,0]` の `function declaration or body is invalid`、名前1個・型2個は形成時の `invalid parameter names` で拒否した。 |
| L70 #4 の依存ラムダと部分適用 | 同じ `UserRefinedEntryExamples.lean`。 `dependentEntries` の8項目が成立した。正例は実入口で受理され、独立脱糖の定義2件は `[true, true]`。固定式は外側の変数、定数7の順に評価し、呼出しは宣言順に `[var 2, var 0, var 1]` を渡す。未束縛の型変数、穴の代わりに外側の値を読む結果、潜在 Fail の欠落は、いずれも実入口で拒否し、脱糖の固定期待とも不一致になった。拒否はそれぞれ `[0,0,1,0]` の `call signature is invalid`、`[0,0,1]` の `type or certificate check failed` 2件である。 |
| L70 #5/#7 の腕、照合値、到達不能な腕 | 同じ `UserRefinedEntryExamples.lean`。多選択肢の腕の対応は `[0,1]` と `[1,0]`。核の照合値は `var 0`（腕に入る前）、腕内では `var 2`、ガードの外側の Boolean は `var 4`、本体のパターン変数は `var 1` である。正例は受理され、脱糖は定義2件とも一致した。ガードの入力番号を3から2に変え、番号2が参照する List をガードへ渡すと型検査は拒否した。非空 List の空パターンの腕でも、未宣言の関数は `[0,0,1,0,1,0,0]` の `call signature is invalid`、誤った結果型と許可外の Fail はそれぞれ `[0,0,1]` の `type or certificate check failed` で拒否した。 |
| L70 #2 の捕捉 | `locked env lean -M 12288 Benitoite/Exchange/CallResultClosingExamples.lean`。終了0、`[lake-locked] wait=0s run=0s rc=0`。篩の自己を0とした `var 2` は使用位置の2局所の下で整形式である。値引数を1個持つ `sizedPathAlias` の下ではこの篩は整形式でなく、型引数の形成 `AliasTypeArgs` を満たさない。自己だけを読む篩は同じ別名の値のスコープを満たした。 |
| 整数リテラルの値域 | 同じ `UserRefinedEntryExamples.lean`。7型の両端が変換を通り、上端の次の値を拒否した。直接負号の Integer8/16/32 は最小値を通し、その一つ下を拒否した。Integer8 の −128 は実入口で受理され、脱糖の定義1件が一致した。比較用の期待コアにも −129 を書いた例は `integer constant -129 outside [-128, 127]`、+128 の表層の例は `integer constant 128 outside [-128, 127]` で変換時に拒否した。 |
| 独立脱糖の実行ファイル | `.lake/build/bin/desugarDiff <tmp>/desugar-positive.json <tmp>/desugar-positive-report.json` は終了0、3入力と5定義が全件一致した。−129 を持つ `desugar-invalid-width.json` は終了2、`desugarDiff: integer constant -129 outside [-128, 127]` であった。 |
| O079 の網羅性 | `.lake/build/bin/coverageProgramDiff <tmp>/coverage.json <tmp>/builtins.json <tmp>/coverage-report.json` は終了0。Month の上端を11にした `coverage-short-month.json` を同じ組込み表で検査し、終了1、位置2の `exhaustive: false` を確認した。下に出力を記す。不明な腕を保持する既存の `Coverage.unknown_keeps_arms` も既定 build と公理の照合に含めた。 |
| 既定 build | `/usr/bin/time -p locked build`。終了0、`Build completed successfully (2580 jobs).`、`[lake-locked] wait=0s run=6s rc=0`、`real 5.38`。既存の lint 警告の再表示があり、`sorry` の警告は0件であった。 |
| A-L | 変更した3ファイルを同じモジュール名で一時領域に写し、`#print axioms` を末尾の名前空間内に加えた。 `locked env lean -M 12288 --root=<tmp>/audit <tmp>/audit/Benitoite/Exchange/<対象>.lean` は3ファイルとも終了0。追加29宣言と既存9宣言、計38宣言を照合した。下に出力を記す。 |
| Rust 差分と空白 | `git diff --check` は終了0。下記の Rust 差分の照合は0行で、連鎖の終了は `git diff=0 grep=1` であった。 |

基準版の変換に追加の値域例を実行したときは、`locked env lean -M 12288 Benitoite/Exchange/UserRefinedEntryExamples.lean` が終了1となり、値域外の2件の `#guard` が失敗した。−129 の独立脱糖の結果は `Except.ok [true]` であった。修正後は同じ値域の境界と拒否を確かめる例が終了0となった。

```text
coverageProgramDiff: inputs=1 matches=4 bindings=0 matched=4 mismatched=0 outOfScope=0 fuelExhausted=0
coverageProgramDiff: inputs=1 matches=4 bindings=0 matched=3 mismatched=1 outOfScope=0 fuelExhausted=0
```

独立脱糖の入力は、例ファイルの複製を `locked env lean -M 12288 --root=<tmp>/local-inputs <tmp>/local-inputs/Benitoite/Exchange/UserRefinedEntryExamples.lean`（終了0、`[lake-locked] wait=0s run=2s rc=0`）で検査した際に書き出した。正例の入力は `partialInput`、`guardPositive`、`widthInput` の −128、負例は `widthInput` の −129 である。いずれも `group` を独立脱糖の読者が使う `golden` とした。

```text
golden programs: matched=3 mismatched=0 outOfScope=0 excluded(check error)=0
golden functions: matched=5 mismatched=0 outOfScope=0 excluded(check error)=0
desugarDiff: integer constant -129 outside [-128, 127]
```

網羅性の局所入力は両方とも `version: 8`、`group: golden`、`name: refined-coverage` の一入力である。組込みの全配列は空である。網羅性の入力の `bindings` は空、照合4件の `package` は `root`、`coverageView` は空、各腕はガードなしである。位置0は `Integer{false}` に空の腕、位置1は `0 < List.length(xs)` に `[_, ..]`、位置2は `1 <= x and x <= 12` に `1..12`、位置3は `List.length(xs) = 2` に `[_, _]` を対応させた。負例の変更は位置2のパターン `1..11` だけである。

```sh
git diff 561e7da2de02e51953c7762392b5edadd6fcefee -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### A-L の出力

全依存は `propext`、`Quot.sound`、`Classical.choice` の範囲内であり、`sorryAx` は0件である。出力の折り返しを整えた。

```text
'_private.Benitoite.Exchange.Convert.0.Benitoite.Exchange.checkIntegerBounds' depends on axioms: [propext]
'_private.Benitoite.Exchange.Convert.0.Benitoite.Exchange.checkIntegerWidth' depends on axioms: [propext]
'_private.Benitoite.Exchange.Convert.0.Benitoite.Exchange.signedLiteral' depends on axioms: [propext]
'_private.Benitoite.Exchange.Convert.0.Benitoite.Exchange.unsignedLiteral' depends on axioms: [propext]
'Benitoite.Exchange.Expr.toSurface' does not depend on any axioms
'Benitoite.Exchange.desugar' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.entryInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.entryHeader' does not depend on any axioms
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.entryDef' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.readEntry' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.prepareEntry' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.entryResult' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.entryDesugaring' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.integerTy' does not depend on any axioms
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.equalTo' does not depend on any axioms
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.integerTypeArgument' does not depend on any axioms
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.dependentSignatureJson' does not depend on any axioms
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.partialInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.acceptedEntry' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.rejectedEntry' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.dependentEntries' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.telescopeInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.nonemptyListTy' does not depend on any axioms
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.guardInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.guardPositive' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.widthInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.UserRefinedEntryExamples.0.Benitoite.Exchange.UserRefinedEntryExamples.widthRow' depends on axioms: [propext]
'Benitoite.Exchange.readCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.FormationTypes.formedTy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckDeclarations.checkDef' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.desugar_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Coverage.unknown_keeps_arms' depends on axioms: [propext, Quot.sound]
'_private.Benitoite.Exchange.CallResultClosingExamples.0.Benitoite.Exchange.CallResultClosingExamples.aliasUseSiteArgument' does not depend on any axioms
'_private.Benitoite.Exchange.CallResultClosingExamples.0.Benitoite.Exchange.CallResultClosingExamples.aliasUseSiteScope' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CallResultClosingExamples.0.Benitoite.Exchange.CallResultClosingExamples.aliasArgumentCannotCapture' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CallResultClosingExamples.0.Benitoite.Exchange.CallResultClosingExamples.aliasSelfRefinementScope' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.AliasDecl.expand_annotation' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## test-audit の作成時の関門

| 例 | 観察できる契約 | 検出する退行 | 既存の例で届かない箇所 | 本番への差し込み口 |
|---|---|---|---|---|
| 依存列と部分適用 | 宣言の形成、表層の受理、脱糖の独立した期待コアとの一致 | 前の値や穴の番号の捕捉、型引数・篩・潜在効果の欠落、固定式の評価順と引数の並べ替えの混同 | 既存の呼び出し結果の例は、部分適用の核の `dependentLam` の署名と本体を一緒に照合しない | 既存の corpus reader、`prepare`、`checkProgramAccepted`、`desugar` を使う。 |
| 照合の腕 | v17 の入力と核の間で、選択肢、照合値、ガードと本体の値番号が対応する。到達不能な腕も静的検査を受ける | パターン変数や外側の局所の番号の取り違え、除去できる腕の名前・型・効果を検査しない退行 | 既存の単独の網羅性の例と呼び出し結果の例には、複数選択肢のガードを含む交換入力と核の番号の対照がない | 同じ公開入口を使い、型検査の負例では診断位置と区分も照合する。 |
| 別名の型引数 | 定理 `AliasDecl.expand_annotation` の型引数の前提が使用位置の自由な値の参照を区別する | 別名の文脈を使用位置の文脈と混同し、束縛外の参照を形成済みとする退行 | 既存の `sizedPathAlias` の展開例は篩を含まない閉じた型引数を使う | 既存の `AliasTypeArgs` と `Ty.WF` の上で証明する。 |
| 整数の値域 | 直接負号を含むリテラルの表層への変換と、独立脱糖・表層の実入口における拒否 | 値域外の定数がコアまで進み、同じ不正値を持つ期待コアとの比較で成功する退行 | 旧例の変換時の値域は主に i64 であり、狭い幅の型検査の拒否だけでは独立脱糖を覆わない | 既存の `Expr.toSurface` と二つの実入口を使う。 |

## R50.04〜.06 への申し送り

- **R50.04**。v17 の腕はパターン束縛の直後から外側の局所を数える。現行の `toArms` が同じ位置に照合値のスロットを入れるため、Lean の表層と核ではそのスロットを含めて数える。Rust の表層の書き出しと核の書き出しは、この変換の前後の番号を確認する。
- **R50.05**。別名の適用の来歴は corpus の展開済み型に含まれない。本単位の対照は Lean の展開定理の前提で、使用位置と別名本体の文脈を区別する。使用位置での捕捉の拒否と、取得関数の結果型の比較（L70 #6）は Rust の元入力と実書き出しで確認する。
- **R50.06**。穴に依存する結果と潜在 Fail を持つ正例の核は `dependentLam` である。固定式をラムダの内側でソース順に評価し、実引数は宣言順へ並べる。未束縛の型変数を渡した負例では、変換がその型引数を保持し、表層の実入口が呼出しの署名で拒否する。

計画への追加は、基準版で再現した表層の整数値域の不足を `Convert.lean` の変換で塞いだことと、局所の独立脱糖・網羅性の実行ファイルでも正負を確かめたことである。署名、交換の欄と台本の引数は現行どおりである。L70 #3 の Rust との照合、作業末の work、別機、全比較、群 B の独立レビューは未実施である。最大常駐量は未取得（計画上の非採取）である。
