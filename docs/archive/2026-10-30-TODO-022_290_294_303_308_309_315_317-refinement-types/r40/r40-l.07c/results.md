# R40-L.07c: 値だけを並べたリストのリテラルと括弧の式を、値として扱う

2026-11-19。Claude（Opus 5.5 のサブエージェント）が行った。R40-L.07b の続きである。作業の途中で、取りまとめから
括弧の式（`(k)`）を同じ変更で値とする追加の依頼を受けた（R40-L.05x1 の P1 の違反。設計者の決定）。

## 着手前の読み（変える関数と波及）

### 依頼の形（`Expr.valueOf?` にリテラルを足す）をそのまま採らなかった理由

`Expr.valueOf?` は呼び出しの引数の計画だけでなく、篩の導入の規則 `E_Refine`（`Surface/Rules.lean`）の前提
`e.valueOf? = some v`、値の束縛の関係（`CheckValueBinding.bindingAt?`・`bindingSeed?`）、束縛の由来
（`LetBindingSource`）、述語の判定の呼び出し（`E_PredicateCall`・`E_PredicateProject`・`directValueCall?`）でも使う。
脱糖の型の保存（性質 1、`HasTypeQ.desugar`）の `E_Refine` の場合は、`desugar_valueOf`（値の式の脱糖は `return v`）を
使う。リテラルを `valueOf?` に入れると、この補題を保つためにリテラルの脱糖を `return [v1, …, vn]` に短絡する必要が
あり、その後は `E_List`・`E_ListRefined` の場合の証明に、要素を束縛した変数を値で置き換える置換の補題
（`HasTypeVQ.subst`。`Builtins.SubstitutionAssumptions` と `SubstOk` を要する）が要る。`desugar_typed`
（`Surface/Theorems.lean`）は `Builtins.ValueAssumptions` だけを仮定するので、主な言明の前提を変えることになる。

そこで、`Expr.valueOf?` にはリストのリテラルを足さず、呼び出しの引数の位置だけが使う取り出し
`Expr.argValueOf?` を足した。引数の計画（`Exprs.argPlan`。`values?`・`evaluated`・`compilePlan`・`callValues?` は
全てこの計画から作る）をこれに切り替えた。引数の位置の値は、規則 `E_CallDirectValues`・`E_CallExternalValues`
（全値）と混在の `E_CallDirect`・`E_CallExternal` の `ValsTel` が、元の文脈の値として核の値の型付け（`ArgVal`）で
検査する。`ArgVal.list`（要素の `ArgElems`）と `ArgVal.refine`（値の項について篩を導く）は既にあり、検査器の
`inferArg` も `.list` の値を期待の `List[a]` と篩で検査する。リテラルの式の脱糖は引数の位置では使わないので、
`desugar_valueOf` も規則も変えずに済む。

括弧の式は、`(e)` の脱糖が `⟦e⟧`（`desugarExpr` の `.paren e => desugarExpr p e`）なので、`Expr.valueOf?` 自体に
`.paren e => e.valueOf?` を足しても `desugar_valueOf` が保たれる。取りまとめの依頼どおり `valueOf?` に足した。
これで `bindingAt?`（値の束縛の関係）・`E_Refine`・述語の判定の呼び出しも括弧の式を値として読む。処理系の
`typeck::refine_value::value_candidate` が `strip_parens` で括弧を外すのと同じ範囲になる。

### 変えた関数

| 関数 | 変更 |
|---|---|
| `Expr.valueOf?`（`Surface/Desugar.lean`） | `.paren e => e.valueOf?` を足した（括弧の中が値なら同じ値）。リテラルは足さない |
| `Exprs.elementValues?`（新） | 全ての要素が `valueOf?` の値のときだけ、ソース順の値の列 |
| `Expr.argValueOf?`（新） | `.paren e => e.argValueOf?`、`.list _ es => es.elementValues?.map .list`、ほかは `e.valueOf?` |
| `Exprs.argPlan` | `valueOf?` を `argValueOf?` に替えた（`values?`・`evaluated`・`compilePlan`・`callValues?` が従う） |
| `Val.toTerm?` | 変えていない。`.list vs` を既に `listValue (vs.map toTerm?)` に写す |
| `CheckValueBinding.bindingAt?`・`bindingSeed?` | 変えていない。`valueOf?` を通じて括弧の式を値として読む。リストのリテラルは読まない |

### 波及（規則・脱糖・健全性）

- 規則（`E_CallDirectValues`・`E_CallExternalValues`・`E_CallDirect`・`E_CallExternal`・`E_Refine` ほか）の本文は
  変えていない。`callValues?`・`argPlan` の定義の変更で、全値の呼び出しの範囲が広がる。
- 脱糖（`callArgs`・`ArgPlan.direct`）は変えていない。計画が `ArgPlan.direct (.list vs)` を作り、リテラルを束縛せずに
  値を渡す。
- 値の呼び出しの健全性（`CheckExprCallSound` などの `callDirectValues_step`）と `checkProgramAccepted_sound` は、
  計画の値の有効範囲（`Expr.argValueOf_scoped`）と型の有限支持（`source_argValue_support`）を差し替えるだけで、
  言明も証明の構造も変わらない。
- 脱糖の型の保存は `desugar_valueOf` を括弧の再帰に直した。言明は変わらない。
- 述語の模擬（`PredicateSimulation*`）は、全値の引数の脱糖が `return` の列であること（`Exprs.values_desugar`）を
  使っていた。リテラルの引数の脱糖は要素の `return` を束縛してからリストを返す連鎖なので、言明を
  「`argValueComp` の列」に改めた（値なら `return v`、リストの値なら要素の束縛の連鎖。`valueOf?` の値は
  リストの値でないので、今までの値では `return v` に一致する）。利用者の三か所はこの形で閉じる。
- 評価の順と回数: リテラルの全ての要素が値なら、その脱糖は要素の `return` の束縛の連鎖である
  （`Exprs.elementValues_desugar`・`desugar_argValueOf`）。要素は効果を持たず一度ずつ順に束縛されるだけなので、
  束縛せずに値 `[v1, …, vn]` を渡しても評価の結果と効果は変わらない。機械（`Step`）の段の数の一致は示していない
  （段の数は観測の対象でない）。

主な言明（07-04 の一覧）の前提・結論を変える必要は無いと判断し、実装へ進んだ。

## 結論

- 呼び出しの引数の位置に直接書いた、全ての要素が値のリストのリテラル（`same(xs: xs, ys: [1, 2])`・
  `takes(xs: [1, 2])`）を、実入口 `checkProgramAccepted` が受理する。リテラルは束縛せずにリストの値
  `.list [v1, …, vn]` として渡し、引数の篩の義務は値の項 `listValue [t1, …, tn]` を開いた述語になる。義務は
  R40-L.07b の補題の葉 `listValueLength` を含む証明書（核の `Certificate.check` を通るもの）で閉じる。長さ3・
  `L(ys) = L(xs) + 1`・`L(xs) = 3` は拒否する。値でない要素を含む `[1, block 2 end block]` は今までどおり値でない
  引数として通常の型で束縛し、引数の位置では拒否する（束縛の位置では受理する。R40-L.07b のまま）。
- 括弧の式（`(k)`・`([1, 2])`）を、中の式と同じ値とした。R40-L.05x1 で拒否を確かめた `need(n: (k), x: k - 1)` を
  受理し、問い合わせの列は括弧の無い `need(n: k, x: k - 1)` と一致する。`need(n: (k), x: k)`・`need(n: k, x: k)` は
  拒否する。束縛の位置の `bind y <- (5)` も、括弧の無い `5` と同じく値の束縛の関係を付ける。
- 公理・信頼条件は足していない。主な言明・表層の規則（`Surface/Rules.lean`・`Surface/OpenSurface.lean` の全体）・
  `desugar_typed`・`checkProgramAccepted_sound` などの言明は変えていない（照合は下の表）。

## 変えたファイル

全て作業木の `formal/Benitoite/Release/Refinement/`（`Benitoite.lean` は `formal/`）と設計書である。依頼の
「触るファイル」（新しい例のモジュールと results.md）の外のファイルは、取りまとめの補足（追随なら外でもよい）に
よって直した。理由を各行に書く。

| ファイル | 変更と理由 |
|---|---|
| `Surface/Desugar.lean` | `Expr.valueOf?` に括弧の場合、`Exprs.elementValues?`・`Expr.argValueOf?`・補題 `Expr.argValueOf_of_valueOf` を足し、`Exprs.argPlan` と同じファイルの計画の補題（`values_cons`・`evaluated_cons`・`compilePlan_values`・`MixedCallPlan.evaluations`・`source_length`）を `argValueOf?` に切り替えた。本体の変更 |
| `Surface/Property1Base.lean` | `desugar_valueOf` を括弧の再帰に直した（言明は同じ）。`valueOf_not_list`・`Exprs.elementValues_desugar`・`argValueComp`・`desugar_argValueOf`・`argValueComp_eq_ret`・`argValueComps_eq_rets` を足した。`Exprs.values_desugar` の結論を「`return` の列」から「`argValueComp` の列」に改めた（下の「既存の補題の言明の変更」） |
| `Surface/ScopedProof.lean` | `Expr.valueOf_scoped` を括弧の再帰に直し、`Exprs.elementValues_scoped`・`Expr.argValueOf_scoped` を足して、計画の値の有効範囲の補題を差し替えた |
| `Surface/CheckValueSupport.lean` | `source_value_support` を括弧の再帰に直し、`source_elementValues_support`・`source_argValue_support` を足して、計画の値の型の有限支持の補題を差し替えた |
| `Surface/LetBindingCompletion.lean` | `completeExpr_valueOf` を括弧の再帰に直し、`completeExprs_elementValues`・`completeExpr_argValueOf` を足した |
| `Surface/LetBindingSourceSound.lean` | 補完が計画を保つ二つの補題の参照先を `completeExpr_argValueOf` に替えた |
| `Surface/LetBindingCases.lean` | `non_value_rhs` から括弧の行 `checked proved (body (.paren five)) = false` を外し、`paren_value_rhs`（`(5)`・`((5))` の受理）を足した。括弧の式を値とする決定による受理の変化（下の表） |
| `Surface/PredicateAccessorTargets.lean` | getter の解析の証拠 `Resolved.paren` に前提 `source.valueOf? = none` を足し、`parse` と `Resolved.parse` を合わせた。括弧の中が値なら `Resolved.value` でも読めるので、証拠の一意性（`Resolved.parse`）を保つため |
| `Surface/PredicateSimulationProjectionInputs.lean` | `accessor_desugar`・`getter_source_code` を `argValueOf?` に合わせ、`Resolved.argValue_eq`・`Resolved.value_shape` を足した。`value_source_unchanged` を括弧の再帰に直した。`Resolved.paren` の場合分けの引数を合わせた |
| `Surface/PredicateSimulationSourceShape.lean` | `resolveExpr_valueOf` を括弧の再帰に直し、`resolveCall_no_argValue`・`resolveExprs_elementValues`・`resolveExpr_argValueOf` を足した |
| `Surface/PredicateSimulationScalarSource.lean` | 解決が計画を保つ二つの補題と `scalar_plans_of_returns`・値の引数の脱糖の一致を `argValueOf?`・`argValueComps_eq_rets` に合わせた |
| `Surface/PredicateSimulationSourceRoots.lean` | `GetterCode.not_argValueComp` を足し、`returns_no_target` の仮定を `argValueComp` の列に改めた。`select_plans` を `argValueOf?` に合わせた |
| `Surface/PredicateSimulationCongruence.lean` | `planShape_cons` と `compile_plans` を `argValueOf?` に合わせた |
| `Surface/PredicateSimulationPipeSafety.lean` | `SafeExpr.of_value` を括弧の再帰に直し、`SafeExprs.of_elementValues`・`SafeExpr.of_argValue` を足して計画の補題を差し替えた |
| `Surface/PredicateSimulationSimpleValues.lean` | `SimpleValue.of_valueOf` を括弧の再帰に直した |
| `Surface/PredicateSimulationIdentification.lean` | `value_safe` を `SafeExpr.of_value` に委ねた。`Resolved.paren` の場合分けの引数を合わせた |
| `Surface/PredicateSimulationProjectionValidity.lean` | `Resolved.paren` の場合分けの引数を合わせた |
| `SurfaceCheckedMainExamples.lean`・`SurfaceTargetObservedExamples.lean`・`SurfaceTargetReachExamples.lean`・`Surface/RangeFunctionExamples.lean` | 例の `simp` の集合に `Expr.argValueOf?` を足した |
| `SurfaceTargetReachExamples.lean`・`SurfaceTargetObservedExamples.lean` | 引数 `("hi")`・`(p)` を `{ "hi" }`・`{ p }`（ブロック）に替えた。例は括弧で囲んだリテラルを値でない引数として一度束縛する到達の段（let 二つ）を書いていたが、括弧の式が値になったため。ブロックの脱糖は中の式の脱糖と同じなので、到達の段と IO の事象は変わらない |
| `Surface/ListLiteralEntryExamples.lean` | 引数の位置の節を書き換えた（下の表） |
| `Surface/ParenValueEntryExamples.lean`（新） | R40-L.05x1 の括弧の4入力を、この作業木の呼び出しの形（混在の呼び出しで値の引数を束縛しない。R40-L.13d）に合わせて置いた |
| `formal/Benitoite.lean` | 新しい例のモジュールを import に足した |
| `docs/design/01-spec/01-12-core-calculus.md` | 「呼び出し」の `valueOf?` の説明（括弧付きの値を含めない、の文）を、括弧と `argValueOf?` のリテラルの説明に改めた。`E_CallDirect` の段落の `argPlan` の説明を `argValueOf?` にした |
| `docs/design/07-quality/07-04-formal-semantics.md` | `Surface.Rules` の段落の `Expr.valueOf?` の説明に括弧を足し、`ArgVal` のリストを `argValueOf?` のリテラルと結んだ |
| `r40/r40-l.07c/`（新） | 本書、`axioms.lean`・`axioms.log`、`statements.py`・`statements.log`、`build.log` |

### 既存の補題の言明の変更（主な言明ではない）

- `Exprs.values_desugar`: 結論 `desugarExprs op args = vs.map Comp.ret` を `vs.map argValueComp` に改めた。リテラルの
  引数の脱糖は `return` でないので、旧の結論は成り立たない。`argValueComp` は `valueOf?` の値（リストの値でない）では
  `return v` に一致し、利用者三か所（`select_plans`・スカラーの値の引数・getter の識別）は同じ帰結を得る。弱めては
  いない（結論は全ての引数の脱糖を正確に与える）。
- `ProjectionArguments.returns_no_target`: 仮定を `values.map argValueComp` に改めた（同じ理由。仮定が広がった）。
- `Exprs.values_cons`・`evaluated_cons`・`planShape_cons`: 右辺の `e.valueOf?` を `e.argValueOf?` に改めた
  （定義の展開の補題）。
- `Resolved.paren`（帰納的な述語の構成子）: 前提を一つ足した。解析 `parse` は値でないときだけ括弧の枝へ進むので、
  `parse` が作る証拠は変わらない。

## `#guard` の判定の前後

### `Surface/ListLiteralEntryExamples.lean`

実入口は `CheckAccept.checkProgramAccepted (certifiedInput defs) accept (source defs)`（証明書の探索は R40-L.07b の
まま。核の `Certificate.check` を通ったものだけを渡す）。`plain…` は証明書を渡さない実入口である。44 件の
`#guard` は build-02 でこのモジュールを検査したときに全て真だった（偽なら誤りになる）。

| 入力 | R40-L.07b | この単位 | 理由 |
|---|---|---|---|
| `same(xs: xs, ys: [1, 2])`、`L(xs) = 2` | 拒否（`[0,1,1]`） | 受理 | 全値の呼び出しになり、義務 `L(listValue [1, 2]) = L(xs)` を xs の篩と補題の葉で閉じる |
| 同じで `L(xs) = 3` | 拒否 | 拒否 | |
| 同じで篩 `L(ys) = L(xs) + 1` | 拒否 | 拒否 | |
| `same(xs: xs, ys: ([1, 2]))`（新） | — | 受理 | 括弧で囲んだリテラルも同じ値 |
| `same(xs: xs, ys: [x, x])`、`L(xs) = 2`（新） | — | 受理 | 局所の変数の要素も値 |
| 同じで `L(xs) = 3`（新） | — | 拒否 | |
| `same(xs: xs, ys: [1, 2, 1])`、`L(xs) = 2`（新。長さ3） | — | 拒否 | |
| `same(xs: xs, ys: [1, block 2 end block])`、`L(xs) = 2`（新） | — | 拒否（`[0,1,1]`） | 値でない要素を含むので今までどおり通常の型で束縛し、長さの事実が無い |
| `same(xs: xs, ys: [1, 2])` を証明書なしで（新） | — | 拒否（`[0,1,1]`） | 既定の候補に補題の葉は無い |
| `takes(xs: [1, 2])`・`[1, 2, 1]`・`[1]`（新。`xs: List[Integer]{v | L(v) = 2}`） | — | 受理・拒否・拒否 | |
| `bind a: List[Integer] <- List.append(xs: [1, 2], x: 1)`（新） | — | 受理 | 総称の組込み（p255）の期待の型 `List[T]` を型引数で具体化した位置でもリテラルの値を検査する |
| 同じで `{L(v) = 3}`・`{L(v) = 4}`（新） | — | 受理・拒否 | 精密な行の結果 `L(r) = L(listValue [1, 2]) + 1` と補題の葉 |
| `argValueOf?` の値（新）: `[1, 2]`・`([1, 2])` は `listValue [1, 2]`、`[1, block 2 end block]` は値でない、`[1, 2]` の `valueOf?` は none | — | 真・真・真・真 | |
| 篩の無い `same` への `[1, 2]` | 受理 | 受理 | |
| 局所の変数を挟む形 `bind ys: {L(v)=2} <- [1, 2]` の後の `same(xs: xs, ys: ys)` の3件 | 受理・拒否・拒否 | 同じ | |
| 束縛の位置のリテラルの全件と、精密な append・tail の5件 | R40-L.07b の表のとおり | 同じ | 束縛の位置は `valueOf?`（リテラルを値としない）のまま |

R40-L.07b の「引数の位置の義務 `[0,1,1,0,2,1]` の目標・前提一つ・証明書なし」を確かめた `#guard` は、入力が全値の
呼び出しに変わり問い合わせの位置も形も変わったので外した（受理の行と拒否の対照で置き換えた）。

### `Surface/ParenValueEntryExamples.lean`（新）

build の記録の `paren_entry%` の表示（`build.log`）を写す。R40-L.05x1 の列は三つ目の作業木の同名のモジュールの判定。

| 入力 | R40-L.05x1 | この単位 | 理由 |
|---|---|---|---|
| (a) `need(n: k, x: k - 1)` | 受理 | 受理（`(a) … の受理: true`、証明書あり） | |
| (b) `need(n: (k), x: k - 1)` | 拒否 | 受理（`(b) … の受理: true`、`(b) の問い合わせは (a) と同じ: true`、証明書あり） | `(k)` が値になり、`n` へ束縛せず `k` を渡す |
| (c) `need(n: (k), x: k)` | 拒否 | 拒否（経路 `[0,1,1]`、証明書なし） | `k < k` は成り立たない |
| (d) `need(n: k, x: k)` | 拒否 | 拒否（理由 `type or certificate check failed`） | |
| 値の取り出し: `(k)`・`((k))` の `valueOf?`、`(k)` の `argValueOf?` は `.var 0`、`(k - 1)` は値でない | — | 全て真 | |

R40-L.05x1 の `relatesN`（`n` の束縛と `k` の関係 `n = k`）の `#guard` は、この作業木では値の引数を束縛しない
（R40-L.13d）ので対象が無く、問い合わせの列の一致に置き換えた。

### `Surface/LetBindingCases.lean`

| 入力 | 前 | 後 | 理由 |
|---|---|---|---|
| `checked proved (body (.paren five))`（推論した名前の束縛 `bind x <- (5)` の後に `needPositive(n: x)`） | 偽（`non_value_rhs`） | 真（`paren_value_rhs`） | 括弧の式を値とし、`5` と同じく束縛の関係を付ける |
| `body (.paren (.paren five))`（新） | — | 真 | |
| `non_value_rhs` の残り3件（ブロック・定数の埋め込み・呼び出し） | 偽 | 偽 | |

## 完了条件と検査

コマンド中の `<remote-lake>` は `<repo>/private/tools/lean/remote-lake.sh`、`<locks>` は依頼で指定した共有ロックの
置き場、Lean の作業場所は作業木の `formal`。lake は全て推論サーバで走らせた（`[remote-lake]` の行の `run=` が
サーバでの秒数）。外側の時間と最大常駐量は手元の包みの `/usr/bin/time -l` の値で、サーバの Lean のプロセスの
常駐量ではない（サーバの常駐量は測っていない）。

| 確認 | コマンド | 結果 |
|---|---|---|
| 開始版の既定 build | `/usr/bin/time -l env LAKE_LOCK_DIR=<locks> <remote-lake> claude build` | 済み。`Build completed successfully (2554 jobs).`、`[remote-lake] sync=… run=2137s rc=0`、外側 2,137.40 秒。警告 635 件 |
| 浅いモジュールの対象の build（local-01） | `… claude build …Property1Base …ScopedProof …CheckValueSupport …LetBindingCompletion` | 終了1。`Property1Base.lean:154:14: failed to infer 'have' declaration type`（`desugar_argValueOf` の残りの場合）。`run=1108s` |
| 単一ファイル | `… claude env lean -M 12288 …/Surface/Property1Base.lean` | 直した後、終了0 |
| 全体の build（build-01） | `… claude build` | 終了1。`PredicateAccessorTargets.lean:105`（`Resolved.parse` の括弧の場合）、`CheckValueSupport.lean:43`（`by` の型）、`LetBindingCases.lean:59`（括弧の右辺の拒否の例が受理に変わった）。`run=247s` |
| 単一ファイル | `PredicateAccessorTargets`・`CheckValueSupport`・`LetBindingCases` | 直した後、それぞれ終了0（`run=2s`・`1s`・`81s`） |
| 全体の build（build-02） | `… claude build` | 終了1。`PredicateSimulationProjectionInputs.lean:113`（補題の名前空間）、`SurfaceTargetReachExamples.lean:119・190`（括弧の引数が値になった）。`ListLiteralEntryExamples`（150 秒）・`ParenValueEntryExamples`（87 秒）はここで検査され成功。`run=628s` |
| 単一ファイル | `PredicateSimulationProjectionInputs`・`SurfaceTargetReachExamples` | 直した後、それぞれ終了0 |
| 全体の build（build-03） | `… claude build` | 済み。`Build completed successfully (2555 jobs).`、`run=116s rc=0` |
| 作業末の既定 build | `/usr/bin/time -l env LAKE_LOCK_DIR=<locks> <remote-lake> claude build` | 済み。build-03 の後に未使用の simp の引数の警告を一件直してから走らせた。終了0、`Build completed successfully (2555 jobs).`、`[remote-lake] sync=0s run=791s rc=0`、外側 791.79 秒、手元の最大常駐量 11,419,648 バイト。警告 635 件で、開始版の build とファイルごとの件数が同じ（行の番号だけ移動）。[記録](build.log) |
| A-L | `… claude env lean -M 12288 <作業木>/docs/…/r40/r40-l.07c/axioms.lean` | 済み。終了0、`A-L PASS: 17 modules, 5635 declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]`。`#print axioms` の19件（主な定理10・`checkProgramAccepted_sound`・`desugar_typed`・変えた補題7）も同じ三つだけ。`run=2s`、外側 2.46 秒。[記録](axioms.log) |
| 主な言明の照合 | `python3 <作業木>/docs/…/r40/r40-l.07c/statements.py` | 済み。終了0、主な言明の7ファイルと `Surface/Rules.lean`・`Surface/OpenSurface.lean` の全バイトの一致、`desugar_typed`・`checkProgramAccepted_sound`・`HasTypeQ.desugar` などの16言明の一致、`PASS: main statements, core typing rules, desugar_typed, checkProgramAccepted_sound`。外側 0.27 秒。台本は R40-L.07b の写しで、基準を B_WORK `9f0e911f…` に替え、表層の規則の2ファイルを全体の一致に足した。[記録](statements.log) |

全比較（`scripts/check-formal.sh`）・Rust の検査・`scripts/check.sh` は依頼どおり未実施である。単位の四条件の
(1)〜(3) は、標準表の参照先を切り替えないので該当しない。(4) の実入口の局所確認は上の `#guard` である。
一つのコマンドが40分を超えたことは無い（最長は開始版の build の 2,137 秒）。所要は着手から作業末まで約1時間45分。

## 弱める形の確認（共通の指示3）

失敗を真として返す変更、検査を外す変更、篩を落とす変更は無い。`argValueOf?` は要素の一つでも `valueOf?` が none なら
none を返し、リテラルは今までどおり値でない引数として束縛する。引数の位置のリストの値は `ArgVal.list`（要素ごとの
`ArgElems`）と `ArgVal.refine`（値の項について篩を導く。核の V-Refine）で検査し、篩の義務は値の項 `listValue` を
開いた述語として残る。受理に変わった行は上の表に理由を書き、同じ表に拒否の対（長さ3・越える篩・値でない要素・
証明書なし）を置いた。既存の拒否の行で外したのは、R40-L.07b の引数の位置の拒否（受理へ置き換えた）と、
`non_value_rhs` の括弧の行（括弧の式を値とする設計者の決定で受理に変わり、`paren_value_rhs` に移した）である。
`Resolved.paren` に足した前提は証拠の一意性のためで、解析が受け入れる形は変わらない。

## 試験の作成時の関門（test-audit）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 実入口 `checkProgramAccepted` が、
   呼び出しの引数の位置の全値のリストのリテラルと括弧の式を値として扱い、引数の篩の義務を値の項で検査すること
   （受理と拒否）。処理系の受理がこの範囲に収まること（P1）を判断する独立の基準になる。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** `argValueOf?` が値でない要素を含む
   リテラルを値とする（`[1, block 2 end block]` の拒否と `isNone` の行が失敗する）、リテラルの値の検査で篩を落とす
   （長さ3・`L(xs) = 3`・越える篩の拒否が失敗する）、括弧を外さなくなる（(b) の受理と問い合わせの一致が失敗する）、
   括弧の中が値でない式も値とする（`(k - 1)` の行）、総称の組込みの期待の型でリテラルを検査できなくなる
   （`List.append` の受理が失敗する）。
3. **既存のテストがその失敗を捕まえないのはなぜか。** 引数の位置のリテラルの受理は R40-L.07b まで拒否だけを
   記録していた。括弧の4入力は三つ目の作業木の例にだけあり、この作業木には無かった。
4. **本番のコードが必要としない差し込み口を要するか。** 要しない。公開の実入口と既存の `logicCertificates` の欄
   だけを使う。

## 共通の指示10（Rust の差分の grep）

Rust のソース（`crates/benitoite/src`・`examples`）は変えていないので、該当する行は無い。

## 計画からのずれと申し送り

### 依頼の形からのずれ

- リストのリテラルを `Expr.valueOf?` でなく、新しい `Expr.argValueOf?`（引数の計画だけが使う）に足した。理由は
  冒頭の「着手前の読み」。`bindingAt?`・`E_Refine` の位置（束縛と篩の導入）では、リテラルは今までどおり要素を
  束縛する（R40-L.07b の補題の葉で閉じる）。束縛の位置でもリテラルを値にするには、`E_List`・`E_ListRefined` の
  脱糖の型の保存に置換の補題が要り、`desugar_typed` の前提（`Builtins.ValueAssumptions`）を変えることになるので
  行っていない。
- 括弧（取りまとめの追加の依頼）は `Expr.valueOf?` 自体に足した。束縛の位置・篩の導入・述語の判定の呼び出しも
  括弧の式を値として読む。
- 評価の一致は、リテラルの脱糖が要素の `return` の束縛の連鎖であること（`Exprs.elementValues_desugar`・
  `desugar_argValueOf`）と、括弧の脱糖が中の式の脱糖と同じこと（`desugar_valueOf`）を補題で示した。機械の段の
  列の一致（束縛の連鎖を進めた結果が値そのものであること）は示していない。

### 処理系への申し送り（R40.15）

- **引数の位置の値（`Expr.argValueOf?`）**: 直接の呼び出し（関数・組込み・操作・メソッド・外部）の全値と混在の
  両方の経路で、次の式を束縛せずに元の値として渡す。
  1. `valueOf?` の値: 局所の名前、リテラル、直接の負号を持つリテラル、Unit、引数のない構成子、と、それらを任意の
     数の括弧で囲んだ式。
  2. リストのリテラル `[e1, …, en]`（n = 0 の `[]` を含む。任意の数の括弧で囲んでもよい）で、全ての要素 ei が
     1 の値であるもの（要素も括弧で囲んでよい）。値は `.list [v1, …, vn]`、値の項は
     `listValue [t1, …, tn]`（`ti` は要素の値の項。`Val.toTerm?`）。要素にリストのリテラル・展開・
     そのほかの式を含むリテラルは値でない（入れ子のリテラル `[[1], [2]]` も値でない）。リストの展開
     `[..e]` は値でない。
  - 処理系の `typeck/calls.rs` の `argument_value_types`・`argument_value_terms` は `refine_value::value_candidate`
    （`strip_parens` で括弧を外す）を使うので、1 は既に一致する。2 のリテラルの候補を引数の位置にだけ足す必要が
    ある。`value_candidate` 自体（篩の導入 `E_Refine`・束縛・定数・record の欄の位置で使う）にはリテラルを
    足さない（Lean の `valueOf?` はリテラルを値としない）。
  - 値のリストは、期待の引数の型 `List[a]`（篩付きなら基の型）の要素の型 `a` で各要素を検査する（Lean の
    `inferArg` の `.list` の腕）。リテラルの注釈の要素の型ではない。期待の型が `List[_]` の形でないときは
    「dependent argument signature mismatch」で断る。
  - 引数の篩の義務は `p.open (listValue [t1, …, tn])` になる。長さの義務は R40-L.07b の補題 `listValueLength` の
    葉を含む証明書で閉じる。処理系の書き出しがこの義務の証明書を `logicCertificates` に入れる必要がある
    （R40-L.07b の申し送りと同じ）。
  - 同じ入力: `same(xs: xs, ys: [1, 2])`（`xs: {L(v)=2}`）受理、`L(xs)=3` と `L(ys)=L(xs)+1` 拒否、
    `ys: ([1, 2])` 受理、`[x, x]` 受理、`[1, 2, 1]` 拒否、`[1, block 2 end block]` 拒否、
    `takes(xs: [1, 2])` 受理・`[1, 2, 1]`・`[1]` 拒否、`bind a: List[Integer]{v | L(v) = 3} <- List.append(xs: [1, 2], x: 1)`
    受理・`= 4` 拒否。
- **括弧**: Lean の `Expr.valueOf?` は括弧を外す（`(e)` は e と同じ値）。処理系の `refine_value::strip_parens`
  （`value_candidate`）と同じ範囲になった。束縛の位置 `bind y <- (5)`（推論した名前の束縛）も、括弧の無い `5` と
  同じく値の束縛の関係を付ける（`LetBindingCases.paren_value_rhs`）。処理系の値の束縛の関係の付与が
  `value_candidate` を通るかを R40.15 で同じ入力で確かめる必要がある。R40-L.05x1 の4入力の判定は
  (a) 受理・(b) 受理・(c) 拒否・(d) 拒否。
- **述語の getter の解析**（`PredicateAccessorTargets.parse`）: 括弧で囲んだ値 `(x)` は、括弧の枝でなく値として
  読む（根の式は括弧の式のまま）。結果の値と項は括弧の無い場合と同じである。

### その他

- 控え: `<repo>/work/m014/r40-lean/checkpoints/R40-L.07c-01.patch`〜`-05.patch`（取りまとめの手元の作業領域。
  本書の根拠ではない）。
- git の書き込み操作はしていない。
