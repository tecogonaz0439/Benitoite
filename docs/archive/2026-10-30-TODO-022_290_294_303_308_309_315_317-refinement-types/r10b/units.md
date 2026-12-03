# R10b の作業単位（下書き、再開3）

2026-11-14。[detail.md](detail.md) 第4節の単位の一覧を、大きさのためにこのファイルへ分けた。再開1で、独立レビュー [RV-R10b-plan](../reviews/RV-R10b-plan.md)（ChatGPT Pro、不可）の所見に従い、単位を並べ直して番号を振り直した（旧の番号との対応は detail.md 第10節）。再開2で、処置の確認（ChatGPT Pro、条件付き可）の所見 R1〜R8 に従い、旧 .35（節の範囲変数を Top が覆う比較を節の境界に限る）を群 A の最初の単位 .00 へ前倒しし、変性の型と組み込みの表の提供順・未接続の義務の結果・引数のスロットの型・Character の欄の関係を直した。再開3で、Opus の確認 [RV-R10b-plan-check](../reviews/RV-R10b-plan-check.md) の所見 N1〜N6 に従い、.00 の境界の比較を解く段の外の二箇所にも当て、E0473 を期待する既存の試験の直しを .05・.13・.14 に入れ、未接続の義務の原因を二つに分けた。各単位の依頼には detail.md 第4.0節の共通の指示の全文と、本書の冒頭の五段落と当該の節を写す。署名は [signatures.md](signatures.md) の節を指す。`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `formal/Benitoite/Release/Refinement/Surface/`、`src/` は `crates/benitoite/src/` を指す。見込みは能動時間であり実測ではない。

並べ方の規則: 各単位は、その時点で取り込み済みのソースと signatures.md の固定署名だけでコンパイルでき、完了条件へ届く。前の単位の完了条件に後の単位の機能を入れない。完了条件の入力は、その単位の時点で狙った検査へ届く形にする（届かない経路の試験を置かない）。どの単位の後も、受理は Lean の実入口の受理の範囲に収まる（detail.md 第2.1節の原則 P1）。新しいファイルとモジュールの宣言は、そのファイルを初めて使う単位の「触るファイル」に入れる（signatures.md 第1.1節）。

反例の台本（`r10b/sweep/`、.04 で作る）: 受理・拒否・診断の符号を変える単位は、同じ単位で `r10b/sweep/expected.tsv` の「今の期待」の列の該当行を直し、直した行と理由を results.md に書く。期待は Lean の規則で読んで決め、実装の出力に合わせて決めない。取りまとめは各単位の取り込みの後に台本を走らせ、外れ 0 を確かめる。

各節の「途中の検査」は単位の途中に走らせてよい局所の検査で、作業末の work（detail.md 第7節）とは別である。lib の試験は `cargo test -p benitoite --lib -- --exact <名前>` で一件ずつ、統合試験は `cargo test -p benitoite --test <ターゲット> -- --exact <名前>` で確かめる。試験のフィルタを二つ渡すときは、コマンドを二つに分ける。ソースの grep は `grep -rn`（又は `rg -n`）で再帰的に行う。

止める条件（全単位に共通）: 次のどれかに当たったら、実装を進めずに報告する。(1) signatures.md の型の欄・構成子・関数の引数と戻り値を変える必要。(2) Lean の実入口（推論 `S/CheckInfer.lean`・`S/CheckOpenInfer.lean` を含む）が断る形を受理しないと完了条件へ届かない。(3) 既存の受理の規則を狭める必要（単位の節が名指しした形を除く）。(4) 利用者の書ける形を広げる・狭める新しい規則が要る（単位の節が名指しした形を除く）。(5) `decide` の結果のうち `Proved` 以外を受理に使う必要。(6) 標準の組み込みの表（`builtins/table.rs`・標準の `.bnt`）の署名を変える必要。

## 群 A: 判定への接続の骨格

### R10b.00 節の範囲変数を Top が覆う比較を節の境界に限る（旧 .35 を前倒しした。J-R10b-13 の案 A）

- 目的: 処理系の `RangeIndex::covers` は全ての被覆の比較で Top が節の剛な範囲の変数を覆うので、節の本体の中のラムダの潜在効果などの比較で、Lean の実入口（開いた表層の `Atom.Covers` と、節の境界だけの `ClauseCoverage.AtomCovers`）より広く受理する。群 A の前にこの差を閉じ、R10b の全ての単位の開始の状態で原則 P1 を成り立たせる（R6）。通常の被覆（Top は節の範囲変数を覆わない）と、節の境界の被覆（今閉じる節が束縛した範囲変数だけを Top が覆う）を分け、.07・.08 はこの後の通常の被覆を使う。
- 読むもの: signatures.md 第14節、`S/ClauseCoverage.lean`、`S/CheckCompare.lean` の `clauseAtomCovers`、`S/OpenSurface.lean` の `HasClausesQ.consRanges`、`S/CheckOperationRangeExamples.lean` の `ClauseTopCoverage`（`top_checked`・`fixed_rejected`・`outer_rejected`・`result_escape_rejected`）、`L/Atoms.lean` の `Atom.Covers`、`reviews/RV-LMR-s18.md` の F-1、`src/types/builtin.rs` の `RangeIndex::covers`、`src/types/mod.rs` の `EffectName::covers`・`EffectSet::covers`、`src/typeck/effects/handle.rs` の節の型付け（`widen_clause_effects` と `EffSub` の Cover）、`src/typeck/solve.rs` の `widen`・`effect_accepts` とその二つの呼び出し元、`src/typeck/scoped_calls.rs` の `signature_at_call`・`open_effects_covered`・`index_covers_all`、`src/typeck/solve.rs` の `clause_context`、`src/ir/check.rs` の `fn clause`、`src/ir/desugar/effects.rs`（handle の効果へ Top に丸めて渡す箇所）、`grep -rn '\.covers(\|open_effects_covered' src`。
- 触るファイル: `src/types/builtin.rs`、`src/types/mod.rs`、`src/typeck/solve.rs`、`src/typeck/scoped_calls.rs`、`src/ir/check.rs`、`src/typeck/effects/handle.rs`（必要なときだけ）、`src/typeck/effects/tests.rs`、R10a-G の試験のうち期待が変わるもの（`src/typeck/tests/refinement.rs`・`src/ir/check.rs` と `src/ir/desugar/tests.rs` の試験。変える前に止める条件 (3) に当たらないか、Lean の判断で確かめる）。
- 署名: signatures.md 第14節（`RangeIndex::covers_at_clause_boundary`・`EffectName::covers_at_clause_boundary`・`EffectSet::covers_at_clause_boundary`・`open_effects_covered_at`・`effect_accepts` の `closing` の引数）。
- 手順: (1) `RangeIndex::covers` の `(None, Some(Index::Clause { .. }))` の腕を `false` にする。(2) `covers_at_clause_boundary` は `covers` に加え、Top が `closing` に含まれる節の範囲変数だけを覆う。(3) 解く段の `effect_accepts` の二つの呼び出し元で、`sub.var` の `widen` の項目（今閉じる節の `NodeId` の列。`handle` が `widen_clause_effects` で登録する）を `closing` に渡す。`widen` の無い比較は `None`。(4) `scoped_calls.rs` の `signature_at_call` の開いた範囲の呼び出しの検査を `open_effects_covered_at(&self.scheme.effects, &scheme.effects, self.solver.clause_context())` にする（N1。精密な判定は解く段が受け持つ）。(5) `ir/check.rs` の `fn clause` の効果の比較を、`comp.eff.covers_at_clause_boundary(&clause.body.eff, &[clause.node])` が偽のときだけ今の誤りの報告へ進む形にする（N1）。(6) `grep -rn '\.covers(\|open_effects_covered' src` の全ての呼び出し元を、signatures.md 第14節の表の分類（境界の三箇所と通常）で results.md に写す。表に無い呼び出し元は分類を決めずに報告する。(7) 期待が変わる既存の試験は、Lean の判断（`top_checked` は受理、`F-1` の形は拒否）に合わせて直し、旧と新の期待の表を results.md に置く。
- 完了条件: `typeck::effects::tests::clause_range_covered_by_top_only_at_boundary`（節の本体の効果を外の Top で覆う形の受理。Lean の `top_checked`）、`typeck::effects::tests::lambda_top_effect_in_clause_body_is_rejected`（節の本体の中のラムダが Top の `File.Read` を宣言し `File.Read[節の R]` を読む形の拒否。RV-LMR-s18 の F-1 の形）、`typeck::effects::tests::lambda_clause_effect_in_clause_body_is_accepted`（同じラムダの潜在効果を `File.Read[R]` にした対照の受理）、`typeck::effects::tests::outer_function_range_is_not_covered_by_top`（外側の関数の範囲変数。Lean の `outer_rejected`）、`typeck::effects::tests::inner_boundary_does_not_cover_outer_clause_range`（内側のハンドラの節の境界で、外側のハンドラの節の範囲変数を Top が覆わない行。外側の節の本体の中の、潜在効果を Top の `File.Read` と宣言したラムダの中の内側の `handle` の節が `File.Read[外側の節の R]` を読む形の拒否。内側の節は、自分の範囲パラメータを束縛する操作の節（剛な節）にする。そうしないと `handle` の `widen` に外側の節を入れる誤りを捕まえない。N3。RV-R10b-plan-check の探り P4）、`typeck::effects::tests::own_clause_range_in_top_lambda_is_accepted`（受理の対照。Top を宣言したラムダの中の剛な節が自分の節の R を読む形。探り P2。closing を狭くしすぎた実装を捕まえる）、`typeck::effects::tests::nested_clause_reads_outer_clause_range_without_lambda`（受理の対照。入れ子の剛な節が、ラムダを経ずに外側の節の R を読む形。探り P3。処理系は .00 の前も後も受理する。Lean が受理するかは確かめておらず、.39 の対応表へ送る）、`typeck::effects::tests::clause_range_does_not_escape_to_result`（Lean の `result_escape_rejected`）。既存の試験 `typeck::tests::refinement::clause_range_effect_is_covered_only_by_top`・`typeck::tests::refinement::clause_inside_range_function_keeps_both_contexts`（生成の段の境界の比較。N1）と `ir::desugar::tests::clause_range_effect_is_widened_to_top_on_the_handle`（IR 検査器の境界の比較。N1）が変わらず通る。統合試験 `vm_handlers`・`scoped_calls`・`desugar_export` が通る。R10a の反例の台本 87 件の外れ 0（変わる件があれば、その件と理由を results.md に書き、取りまとめが .04 の開始の期待に使う）。
- 起こりやすい弱め方（書かない）: 境界の比較の外に Top の被覆を残す。`closing` に外側の節を含める。外の関数の範囲変数（`Index::Var`）を Top で覆う。期待が変わる試験を消す。
- 依存: なし（B_WORK `35f7b097b`）。旧 .35 は旧 .34（範囲の残り）の後に置いていたが、.34 の内容（Top と宣言の範囲変数の組・O074・O165）はこの単位に要らないことを確かめた（被覆の規則だけを変え、範囲の推論・具体化を変えない）。見込み: 75〜120 分。超える理由: 境界の比較を三箇所に当て、呼び出し元の分類と、R10a-G の試験の期待の直しを同時に行う。途中の検査: `cargo test -p benitoite --lib typeck::effects`、`cargo test -p benitoite --lib ir::`、`cargo test -p benitoite --test vm_handlers`。

### R10b.01 義務の値の項

- 目的: Lean の推論が元の式の値の項で篩を導入する位置（`coerceExpr` の `E_Refine`）の流れに、値の式（局所の名前・リテラル・符号付きリテラル・Unit・引数の無い構成子）の項の候補を持たせる。値を新しい変数へ束縛する位置（呼び出しの引数・パイプの左辺・リストの要素・record の欄・演算子の被演算子・文字列補間）には持たせない。
- 読むもの: signatures.md 第2節・第3節（位置の表）、`S/Desugar.lean` の `Expr.valueOf?`、`S/Syntax.lean` の `Val.toTerm?`、`S/CheckInfer.lean` の `coerceExpr` とその呼び出し箇所、`src/typeck/generate.rs` の `flow`・`flow_with_reason`・`add_refine_obligation`・`bind_stmt`・`return_expr`・`lambda_result`・`block`、`src/typeck/effects/` の `resume_expr`、`src/typeck/calls.rs` の `argument_flow`、`src/typeck/context.rs` の `finish_refine_obligations`。
- 触るファイル: `src/typeck/infer.rs`（`RefineObligation` の欄）、`src/typeck/mod.rs`（`RefineOutcome` の欄と `mod refine_value;`）、新 `src/typeck/refine_value.rs`、`src/typeck/generate.rs`、`src/typeck/effects/mod.rs`（`resume` の流れ）、`src/typeck/calls.rs`（`value: None` を書くだけ）、`src/typeck/context.rs`（写しだけ）、`src/typeck/tests/refinement.rs`。
- 署名: signatures.md 第2節・第3節。
- 手順: (1) `flow_with_reason` に値の候補の引数を足す（非公開の変更）。第3節の表の「持つ」位置だけが候補を渡し、他は `None`。(2) 整数・浮動小数点のリテラルの項は、`finish_refine_obligations` で確定した `from` の型から幅を決める（`value_term`）。(3) 定数の値の流れは .23 まで値の文脈に届かないので、この単位では候補を渡す箇所だけを書き、試験は束縛・return・末尾で行う。
- 完了条件: `typeck::tests::refinement::obligation_value_term_follows_lean_value_of`（表の形。局所・整数リテラル・負の整数リテラル・Integer8 の負号・Float の負号・Decimal の負号・Unit・引数の無い構成子・括弧・二項演算（`None`）・呼び出し（`None`）の行。全て束縛の注釈の位置）、`typeck::tests::refinement::argument_obligation_has_no_value_term`（呼び出しの引数・リストの要素の義務の `value` が `None`）。受理と診断は変わらない（E0473 のまま）。R10a の反例の台本 87 件の外れが 0（取りまとめが走らせる）。
- 起こりやすい弱め方（書かない）: 値の式でない式に項を作る。幅を決めずに `Integer` として項を作る。引数の位置に項を持たせる（Lean の推論が作らない問い合わせになる）。
- 依存: .00（直列の起動の順。コードの依存は無い）。見込み: 60〜90 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refinement`。

### R10b.02 署名の引数の型を本体の局所へ移す（bindParams）

- 目的: 関数の本体とラムダの本体で、署名の引数の型の中の前の引数への参照（`Bound(o)`）を、その引数の本体の局所の束縛（`Local`）へ移す。Lean の `bindParams`（`L/Typing.lean`）と `FunDecl.tel` の束縛の順に当たる。
- 読むもの: signatures.md 第4節、`L/Typing.lean` の `bindParams`・`liftMany`、`S/Program.lean` の `BodyTy`、`r10a/r10a-e-fix/results.md` 第9.2節・第10.1節、`src/typeck/calls.rs` の `bind_parameter`・`bind_result`・`bind_ity_values`、`src/typeck/generate.rs` の `check_function`・`lambda`、`src/typeck/decls.rs` の `ValueContext`。
- 触るファイル: 新 `src/typeck/refine_ctx.rs`、`src/typeck/mod.rs`（`mod refine_ctx;` の一行）、`src/typeck/generate.rs`、`src/typeck/context.rs`、`src/typeck/tests/refinement.rs`。
- 署名: signatures.md 第4節の `bind_param_locals`・`bind_result_locals`。
- 手順: (1) `check_function` は署名の各引数の型を `bind_param_locals(k, ty, &locals)` で移してから `locals` と値の文脈へ入れる。(2) 結果型（`return` と末尾の値の行き先）は `bind_result_locals` で移す。(3) 注釈付きのラムダの引数と結果型も同じ規約で移す。(4) `bind_ity_values` の入れ子の関数型の束縛の扱い（signatures.md 第15節の 2）を読み、同じ規約にする。食い違いを見つけたら直さずに報告する。
- 完了条件: `typeck::tests::refinement::body_parameter_types_refer_to_local_parameters`（`f(n: Integer, xs: List[Integer{v | v < n}])` の本体の `xs` の型の `n` が `Local(n)`）、`typeck::tests::refinement::body_result_type_refers_to_local_parameters`、`typeck::tests::refinement::lambda_parameter_types_refer_to_local_parameters`、既存の `body_annotation_matches_signature_representation` と `dependent_function_argument_does_not_capture_outer_value` が変わらず通る。
- 起こりやすい弱め方（書かない）: 移せない番号を `Pred::True` にする。番号を移さずに `Bound` のまま比べる箇所を残す。
- 依存: .00（直列の起動の順）。見込み: 60〜90 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refinement`。

### R10b.03 二つの問い合わせと葉の位置の型

- 目的: `value_query`（値の項の頂上の述語）と `site_query`（関数型の束縛を持つ葉）を作り、`SubtypeSite`・`LeafKind`・`Mismatch` を宣言する。.05 の `check_outcome` と .07 の `decompose` の引数の型が使う `Variance`・`Polarity` とその三つの関数（`Polarity::flip`・`Polarity::compose`・`Variance::accepts`）もこの単位で置く（R3）。まだ型検査からは呼ばない。
- 読むもの: signatures.md 第5節（番号の規約）・第6節、r20/signatures.md 第19節、`src/typeck/refine_query.rs` の `leaf_query`・`open_facts`、`L/Le.lean` の `assumptions`、`L/Context.lean` の `Ctx.facts`・`Ctx.extend`、`S/CheckInferCertificates.lean` の `telescopeFuel`・`inferArg`、`S/CheckInfer.lean` の `coerceExpr`。
- 触るファイル: 新 `src/types/variance.rs`、`src/types/mod.rs`（`pub mod variance;` の一行）、`src/typeck/refine_query.rs`、新 `src/typeck/refine_check.rs`（型の宣言だけ）、`src/typeck/mod.rs`（`pub mod refine_check;`）、新 `src/typeck/tests/refine_check.rs`、`src/typeck/tests.rs`（`mod refine_check;`）、`src/typeck/tests/refine_query.rs`。
- 署名: signatures.md 第5節（`LeafKind`・`SubtypeSite`・`Mismatch` の宣言）、第6節、第9節の `src/types/variance.rs` の部分。
- 手順: (1) `value_query` の前提は文脈の各節の値域の事実と篩と `Fact` の節で、自己（`Bound(0)`）を含めない。結論は行き先の頂上の篩 `q` の自己を `outcome.value` に置き換えた述語。(2) `site_query` は signatures.md 第5節の番号の規約（`binders[i]` は `Bound(n − i)`、深さ d の型の `Bound(o)` は `Bound(o + n − d)`、外の `Fact` は n + 1 持ち上げる）で問い合わせを作る。`binders` が空なら `leaf_query` の `Leaf` と同じになる。(3) sort は `VarSorts` に `Bound(k)` で入れる。
- 完了条件: `typeck::tests::refine_query::value_query_opens_goal_with_value`（局所 `x` と整数リテラル `3` の行。前提に自己の値域の事実が無い）、`typeck::tests::refine_query::value_query_is_none_without_value_or_refinement`、`typeck::tests::refine_query::site_query_without_binders_matches_leaf_query`（R20 の `leaf_query` の試験の入力の全行で同じ `LogicQuery`）、`typeck::tests::refine_query::site_query_binders_follow_lean_extend`（二つの束縛 `a: Integer{v | 0 < v}`・`b: Integer` の下の結果の葉 `Integer{v | v == b} ≤ Integer{v | 0 < v}` の問い合わせで、`a` の事実が `Bound(2)`、`b` が `Bound(1)` にあり、`decide` が `Proved` を返さない行。番号を取り違えると `Proved` になる）、`value_query` の `x > 0 ⊢ x > 0` が `decide` で `Proved` になる行。`types::variance::tests::polarity_and_variance_follow_lean`（`flip`・`compose`・`accepts` の全ての組の表。Lean の `L/VarianceSyntax.lean` の定義と行ごとに対応させる）。
- 起こりやすい弱め方（書かない）: 結論の自己を開かずに残す。束縛の番号を外側から振る。sort の無い変数を黙って前提から落とす。
- 依存: .01。見込み: 60〜90 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_query`。

### R10b.04 反例の台本を R10b へ写し、段階の期待を表す

- 目的: R10a の段末の反例の台本（87 件）を `r10b/sweep/` へ写し、判定の接続（.05）の前に、各件の期待を Lean の規則で独立に決める。期待は「今の期待」（各単位が直す）、「R10b の終わりの期待」、「受理・符号が移る単位」の三つの列で持ち、拒否を保ちながら符号だけ変わる段階も書ける形にする。
- 読むもの: `r10a/r10a-stage-fix/sweep/`（`run.sh`・`expected.tsv`・`report.md`・`cases/`）、detail.md 第2.4節・第4.1節、`S/Rules.lean`、`S/CheckInfer.lean`。
- 触るファイル: 新 `docs/…/r10b/sweep/`（`run.sh`・`expected.tsv`・`cases/`・`ext/`・`README.md`）。`r10a/` の下は変えない。
- 手順: (1) `cases/` と `ext/` を写す。(2) `expected.tsv` の列は `case`・`now`・`now_diagnostic`・`final`・`final_diagnostic`・`moves_at`・`reason`。`now` は R10b の開始の版の今の結果（`reject E0473` など）。`final` は Lean の実入口の受理（J-R10b-1a・1b の答えで変わる件は両方の案の期待を `reason` に書き、取りまとめが答えを写す）。`moves_at` はその件が変わる単位（例: `.05:reject E0474`・`.13:accept`）。(3) `run.sh` は `now` の列で照合する。照合の規則（終了状態と最初の符号）は R10a の台本と同じ。(4) Lean の規則で決められない件は「未定」と書いて取りまとめへ返す。
- 完了条件: `bash docs/…/r10b/sweep/run.sh <benitoite>` が R10b の開始の版で `misses=0`。`final` の受理・拒否・未定の件数と、`moves_at` の単位ごとの件数を results.md に写す。
- 起こりやすい弱め方（書かない）: 期待を実装の出力に合わせて決める。E0473 で断る `reject` の 27 件を受理へ移す（受理に移すなら Lean の規則の根拠を `reason` に書く）。
- 依存: .03。見込み: 45〜75 分。途中の検査: 台本の実行。

### R10b.05 判定の接続と仮の符号

- 目的: `finish_refine_obligations` の E0473 を `check_outcome` に置き換える。この単位の `check_outcome` は、signatures.md 第7節の二つの経路のうち、(1) 値の項の経路は基の型への適合が構造の等号で確定する場合（`from` と行き先の基の型が等しい）だけ、(2) 型の経路は `leaf_query` の `Leaf` だけを扱い、どちらにも当たらない義務と、義務の型か事実が文脈に `Arg` の節の無い `ArgSlot` を参照する義務（R10a の申し送り N-5。名前付きの引数の並べ替え。.14 で閉じる）は `RefineVerdict::PendingDecomposition`（未接続の状態。R4・N6）を返して E0473 を出す。後者を問い合わせの失敗（処理系の不具合）にしない。`variances` には空の `BindingMap` を渡す。`Proved` だけを受理に使い、他は E0474・E0475・処理系の不具合にする。`TypeckOutput.refine_results` を作る。
- 読むもの: signatures.md 第2節・第7節・第13節、r20/signatures.md 第18節・第19節、r20/detail.md 第6.2節、`src/typeck/context.rs` の `finish_refine_obligations`、`src/typeck/refine_query.rs` の `function_limit`、`src/diag/codes.rs` の E0472・E0473、`S/CheckSubtyping.lean` の `classify`・`LogicCertificate.check`、`S/CheckEntrypoints.lean` の `proofFailure`、`S/CheckInfer.lean` の `coerceExpr`。
- 触るファイル: `src/typeck/refine_check.rs`、`src/typeck/context.rs`、`src/typeck/mod.rs`（`refine_results` の欄）、`src/diag/codes.rs`（E0474・E0475）、`src/typeck/tests/refine_check.rs`、E0473 を期待する既存の試験のうちこの単位で結果が変わるもの（`src/typeck/tests.rs`・`src/typeck/tests/refinement.rs`・`src/typeck/tests/refine_query.rs`。N2）、`crates/benitoite/testdata/` の該当するゴールデン、`docs/…/r10b/sweep/expected.tsv`（`moves_at` が `.05` の行の `now`）。
- 手順: (1) 上限は `function_limit`（R20 の名前と既定の上限の名前を確かめる）。(2) 診断は義務ごとに一つ、`reason.span` に置く。(3) 反例・理由・使用数の表示の文は付けない（R60）。(4) `refine_results` は `refine_obligations` と同じ番号で全ての義務に一つずつ置く。(5) E0473 を期待する既存の試験（`grep -rn 'E0473' src/typeck`。B_WORK で `tests.rs` 5・`tests/refinement.rs` 20・`tests/refine_query.rs` 1 箇所）のうち、この単位で受理か E0474・E0475 に変わるものは、期待を Lean の規則で決めて直し、旧と新の期待の表を results.md に置く（N2）。期待を実装の出力に合わせない。(6) 選別（行き先に篩が無い義務を除く）は .13 まで今のまま（関数型の比較はまだ不変の `equal` なので、行き先に篩が無い流れの篩の検査は既存の形の検査が受け持つ）。
- 完了条件: `typeck::tests::refine_check::annotation_with_matching_refinement_is_accepted`（`let y: Integer{v | 0 < v} = x`、`x: Integer{v | 0 < v}`）、`typeck::tests::refine_check::literal_satisfying_refinement_is_accepted`（`let y: Integer{v | 0 < v} = 3`）、`typeck::tests::refine_check::literal_violating_refinement_is_e0474`（`0`）、`typeck::tests::refine_check::value_route_needs_base_fit`（`xs: List[Integer]{s | len(s) == 1}` を `List[Integer{v | 0 < v}]{s | len(s) == 1}` の注釈へ流す形が受理されない。頂上の述語は証明できるが要素の篩を満たさない行。この単位では E0473、.13 で E0474）、`typeck::tests::refine_check::steps_exhausted_is_e0475`（`@proofSteps(1)`）、`typeck::tests::refine_check::only_proved_accepts`（`decide` の五つの結果を写した表で `Accepted` は全ての葉が `Proved` の行だけ）、`typeck::tests::refine_check::results_align_with_obligations`（全ての義務に結果が一つずつあり、`PendingDecomposition` の義務の数と E0473 の診断の有無が一致する）、`typeck::tests::refine_check::named_reordered_slot_obligation_stays_pending`（`f(x: x, n: n)` の並べ替えの義務が E0473 で、終了状態 3 にならない。.14 で受理か E0474 に移る。N6）。取りまとめは `crates/benitoite/testdata/` と r10b/sweep の全件で、終了状態 3 の件数が .05 の前より増えていないことを確かめる。`grep -rn 'E0473' src/typeck/context.rs` が `PendingDecomposition` の腕の一箇所だけ。r10b/sweep の外れ 0。
- 起こりやすい弱め方（書かない）: `Unknown` を受理する。`QueryError` を黙って受理する。`value_query` の `Proved` だけで受理する（基の型への適合を省く）。分解の要る義務を `Proved` 扱いにする。
- 依存: .01〜.04。見込み: 60〜90 分。超える理由: 診断の位置を定義から義務へ移すとゴールデンの期待が変わる。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check` と `cargo test -p benitoite --test golden`。

### R10b.06 反例の実現で文字列の長さの片方を補う（TODO-335）

- 目的: 2026-11-14 の設計者の決定（docs/todo の TODO-335 を「補う」）を実装する。反例の候補に文字数と byte 数の片方しか無いとき、もう片方を同じ値 n で補い、`a` を n 個並べた ASCII の文字列（文字数・byte 数ともに n）を作る。作った値は今と同じく閉じた評価で前提と結論を確かめ直し、成り立たなければ今の理由で `Unproved` のままにする。大きな n は今の steps の計上（確保の前に数える）で止める。受理と拒否は変えない。Lean は変えない。
- 読むもの: signatures.md 第12節、`src/proof/realize.rs` の `build_value`・`build_string`・`realize`、r20/units.md の R20.35 の節、r20/r20.42/correspondence.md 第5節。
- 触るファイル: `src/proof/realize.rs`、`docs/…/r20/units.md`（R20.35 の実現の表に片方だけのときの行を足し、TODO-335 の決定の日付を書く）、設計書の反例の実現の記述（`grep -rn '候補不足\|反例の候補' docs/design` で探す。無ければ results.md に「該当なし」と書く）。
- 手順: (1) `Realized::StringLengths` の腕で `(Some(c), None)` と `(None, Some(b))` を `(n, n)` にする。負の n は今と同じ `NegativeMeasure`。(2) `build_string(n, n, meter)` は ASCII だけを作る。(3) 既存の試験 `unsupported_key_and_unconstrained_atom_are_unproved` の文字列の部分を新しい期待へ直す。
- 完了条件: `proof::realize::tests::unsupported_key_and_unconstrained_atom_are_unproved`（文字列の行を取り除いた形）、`proof::realize::tests::one_string_length_is_completed_with_ascii`（文字数だけ 2 の候補が `Counterexample` になり、値が `"aa"`。byte 数だけの行も）、`proof::realize::tests::completed_string_failing_recheck_is_unproved`、`proof::realize::tests::completed_string_respects_steps`（大きな n で `StepsExhausted`、確保の前に止まる）。`proof::decide::tests::outcome_table` が通る。
- 起こりやすい弱め方（書かない）: 確かめ直しを飛ばして反例と呼ぶ。片方の値を 0 にする。上限を見ずに確保する。
- 依存: なし（.05 の後に置く）。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib proof::realize`。

## 群 B: 部分型の分解と流れの分担

### R10b.07 分解の骨格

- 目的: `decompose` と、全ての組み込みの型構成子の変性の表 `builtin_variances`（.10 の推論が読む完成した表。R3）を作る。`decompose` は Lean の `leFuel` と同じ順で、refl・convert（正規化後の等号）・forget・introduce・refine・List と Lazy の共変・Map の値の共変（鍵は正規化後の等号）・範囲の添字の被覆（scoped）を葉へ分ける。関数型と data は正規化後の等号だけにする（.08・.11 で広げる）。範囲の添字の被覆は .00 の後の通常の被覆（`RangeIndex::covers`。Top は節の範囲変数を覆わない）を使い、節の境界の被覆は使わない。
- 読むもの: signatures.md 第5節、`L/Le.lean` の `Ty.LeQ`、`S/CheckInferCertificates.lean` の `leFuel`、`S/CheckSubtyping.lean` の `LeCertificate`、`src/types/mod.rs` の `Ty`、`src/typeck/solve.rs` の `refined_norm`。
- 触るファイル: `src/typeck/refine_check.rs`、`src/typeck/tests/refine_check.rs`。
- 手順: (1) 両側の頂上の篩の扱いは Lean の順。(2) 型の入れ子は再帰で辿ってよい。大きな分岐は `#[inline(never)]` の補助へ出す。(3) 範囲の添字の被覆は .00 の後の `RangeIndex::covers` を使う。(4) `BuiltinTypeId` は列挙型でなく `u16` の newtype（`types/builtin.rs`）なので、`builtin_variances` は共変の位置を持つ構成子だけを名指しし、既定の腕を不変にする。網羅は試験で確かめる（N4）。
- 完了条件: `typeck::tests::refine_check::decompose_follows_lean_le_rules`（表の形。行ごとに Lean の構成子名をコメントに書く: refl・convert・forget・introduce・refine・list・lazy・map の値・map の鍵の不一致（`Mismatch::Invariant`）・scoped・Reference の不変・Set の不変）、`typeck::tests::refine_check::builtin_variances_match_d14`（`types/builtin.rs` の全ての `BuiltinTypeId` の定数を列挙した行。定数を足したら試験の行も足す。List・Lazy・Map の値は共変、Map の鍵・Reference・Set・辞書・Fail・継続・外部型は不変。Option・Result・Pair が組み込みの構成子なら共変）。
- 起こりやすい弱め方（書かない）: 不変の位置で篩を忘れて受理する。分解できない形を空の葉の列にする。表に無い組み込みを共変にする。
- 依存: .03。見込み: 60〜105 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`。

### R10b.07a 入れ子の関数型を越える番号の移し（RV-R10b.A の所見1。取りまとめが足した）

- 目的: 呼び出しの `bind_parameter`・`bind_result` が使う `bind_ity_values` は、入れ子の `ITy::Fn` の引数・結果・効果へ下りるときに環境を持ち上げないので、入れ子の関数型の引数どうしの参照（`Bound(1..)`）を外の呼び出しの引数のスロットへ写してしまう（RV-R10b.A の所見1。実行で確かめた例: `g(n: Integer{v | 100 < v}, f: function(a: Integer, b: Integer{v | a < v}) -> Unit)` を `g(n: m, f: …)` と呼ぶと、期待される `f` の型の `b` が `Integer{v | ArgSlot(call, 0) < v}` になる）。今は関数型の流れの E0473 に隠れて受理に届かないが、.08・.13 で関数型の分解を判定へつなぐと、`a` を指すべき番号が `n` の事実を拾って受理を広げる（P1 に反する）。.08 の前に、Lean の `Ty.bind`・`bindParams` と処理系の `Ty::bind_values` と同じ持ち上げにそろえる。同じ単位で、R10b.02 のずれ 1（`refine_ctx.rs` の本体の局所への移しが `ITy::Fn` を辿らない）も直す。
- 読むもの: RV-R10b.A の所見1・2、`r10b/r10b.02/results.md` 第10節の 1・2、`src/typeck/calls.rs` の `bind_parameter`・`bind_result`・`bind_ity_values`、`src/types/mod.rs` の `Ty::bind_values`・`shift_values`・`lifted`、`src/typeck/refine_ctx.rs`、`L/Syntax.lean`（または `L/Context.lean`）の `Ty.bind`、`S/Rules.lean` の `bindParams`。
- 触るファイル: `src/typeck/calls.rs`、`src/typeck/refine_ctx.rs`、`src/typeck/tests/refinement.rs`（`dependent_function_argument_does_not_capture_outer_value` の期待）、`src/typeck/tests/refine_check.rs`、`docs/…/r10b/sweep/run.sh`（RV-R10b.A の所見4。下の手順 (4)）。
- 手順: (1) `bind_ity_values` を `Ty::bind_values` と同じ形にする。関数型の引数 i へ下りるときは環境を `lifted()` で i 回持ち上げ、結果と効果へ下りるときは引数の数だけ持ち上げてから写す。篩の束縛を越えるときも同じく一回持ち上げる。(2) `refine_ctx.rs` の本体の局所への移しも、入れ子の関数型を同じ持ち上げで辿る。(3) `dependent_function_argument_does_not_capture_outer_value` の期待を、Lean の `bindParams` の番号の規約に合わせて改める（入れ子の中で外の引数 n を指す番号は `Local(n)` に移る）。旧と新の期待と、その根拠の Lean の規則を results.md の表に書く。(4) 反例の台本 `r10b/sweep/run.sh` に、`final_diagnostic`（と `now_diagnostic`）の符号が先頭の誤りでなくても出力のどこかに含まれることを照合する口を足す（既定は今の先頭の照合のまま。口を足すだけで期待は変えない）。
- 完了条件: `typeck::tests::refine_check::nested_function_parameter_is_not_mapped_to_outer_slot`（上の例。期待される `f` の型の `b` の述語が `a` を指し、`n` のスロットを指さないこと。受理の行と拒否の行を置く。拒否の行は、.13 の後に関数型の分解で E0474 になる形を今は E0473 で断ることを確かめる）、`typeck::tests::refine_check::nested_function_result_is_not_mapped_to_last_slot`（結果型が関数型の場合）、`typeck::tests::refine_check::nested_function_refers_to_outer_value_and_own_parameter`（入れ子の関数型が外の値と自身の引数の両方を参照する行）、既存の `typeck::tests::refinement::dependent_function_argument_does_not_capture_outer_value`（期待を改めた形）、反例の台本の `now` の列で外れ 0。
- 起こりやすい弱め方（書かない）: 入れ子の関数型の中を写さずに元の型を返して受理を広げる。持ち上げを引数の位置だけにして結果・効果を落とす。試験の期待を実装の出力に合わせて決める。
- 依存: .07。見込み: 45〜75 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`、`cargo test -p benitoite --lib typeck::tests::refinement`。

### R10b.07b 篩型を結果型に書いたラムダの構文解析（RV-R10b.A の申し送り。取りまとめが足した）

- 目的: `lambda(…) -> Integer{v | v < n}` のように明示のラムダの結果型が篩型で、本体を次の行に置くと、`src/syntax/lambda_bounds.rs` の先読みの `Cursor::ty` が `{…}` を読まず、短い本体と誤って分類して E0201（expected an expression, found a newline）になる。群 A の前の版でも同じで、元からある構文解析の不具合である（R10b.02 のずれ 4、RV-R10b.A で確認）。結果型を括弧で囲む（`-> (Integer{…})`）か `-> List[Integer{…}]` なら通る。篩型を書ける位置で書けない形を残さないため、群 D のラムダの単位（.21）の前に直す。
- 読むもの: `src/syntax/lambda_bounds.rs` の `Cursor::ty` と分類、`docs/design/01-spec/` の篩型の構文とラムダの構文の節、既存の構文解析の試験。
- 触るファイル: `src/syntax/lambda_bounds.rs`、その試験（`src/syntax/` の該当する `tests`）、必要ならゴールデン（`crates/benitoite/testdata/syntax/` の該当するもの）。
- 手順: (1) `Cursor::ty` が型の後の篩 `{ 束縛 | 述語 }` を、入れ子の波括弧を数えて読み飛ばす。(2) 篩の中に改行・入れ子の波括弧・文字列・括弧がある形でも、分類が今の括弧付きの形と同じになることを確かめる。(3) 篩を持たない型、括弧付きの篩型、`List[Integer{…}]` の分類は変えない。
- 完了条件: `syntax::…::lambda_result_refinement_on_next_line_parses`（結果型が篩型で本体が次の行の明示のラムダが、括弧付きと同じ AST になる）、篩の中に入れ子の波括弧と文字列を持つ行、篩の無い型・括弧付きの篩型・`List[Integer{…}]` の分類が変わらない行、`cargo test -p benitoite --test golden` と `--test spec_examples` が通る。試験の完全名は実装した名前で results.md に書く。
- 起こりやすい弱め方（書かない）: 誤りを出さないよう分類を広げて、本来は短い本体の形まで長い本体と読む。既存の試験の期待を変える。
- 依存: なし（.07a の後に置く。コードの依存は無い）。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib syntax::`。

### R10b.08 関数型の分解（F3）

- 目的: 関数型を Lean の規則で分解する。非依存の関数型で引数と結果が同じなら効果だけを一原子の被覆で比べる（`fn_effect`）。他は依存列へ直し、`TelLe` で引数を逆変（引数の葉は束縛の前の文脈、期待側の引数の型を `binders` に足す）、名前の一致、結果を共変、効果を被覆で比べる。
- 読むもの: signatures.md 第5節（番号の規約）、`L/Le.lean` の `TelLe`・`TelClosure`・`Eff.Covers`、`S/CheckInferCertificates.lean` の `functionFuel`・`telescopeFuel`、decisions.md の D10・D11、plan の O069 の行。
- 触るファイル: `src/typeck/refine_check.rs`、`src/typeck/tests/refine_check.rs`。
- 手順: (1) 引数の名前は Lean と同じく一致を求める。(2) 引数の葉は `from` と `to` を入れ替えて、束縛の前の文脈（深さ i）で分解する。(3) 効果の被覆は .00 の後の通常の被覆（`EffectName::covers`）を `Ty` の上で使う。部分型の比較は節の境界ではないので、節の境界の被覆を使わない。Fail の型は不変。
- 完了条件: `typeck::tests::refine_check::function_positions_follow_f3`（表の形: 引数中・結果中・型引数の中の関数・依存する引数の篩・効果の拡大・効果の縮小（`Mismatch::Effect`）・名前違い（`Mismatch::Names`）・Fail の型の不一致（`Mismatch::Invariant`）・個数違い（`Mismatch::Shape`）。O069 の位置の表と行を対応させる）、`typeck::tests::refine_check::two_parameter_result_leaf_uses_inner_binder`（`(a: Integer{v | 0 < v}, b: Integer) -> Integer{v | v == b}` ≤ `(a: Integer{v | 0 < v}, b: Integer) -> Integer{v | 0 < v}` を `decide` まで通して `Proved` にならない。外側と内側の事実を取り違えると誤って `Proved` になる行）。
- 起こりやすい弱め方（書かない）: 引数を共変で比べる。名前の違いを無視する。引数の葉を束縛の後の文脈で作る。
- 依存: .07。見込み: 60〜120 分。超える理由: 依存列の番号の移しと効果の被覆を同時に揃える。途中の検査: 同上。

### R10b.09 変性の材料の収集

- 目的: 全ての data・record について、構成子の欄・辞書制約・`@opaque` の印を集めた `DataVarianceDecl` を作る（signatures.md 第9節）。
- 読むもの: signatures.md 第9節、`L/VarianceSyntax.lean` の `DataVarianceDecl`、`S/CheckVariance.lean`、`src/types/mod.rs` の `AdtDef`・`CtorDef`、`src/syntax/ast.rs` の `DataDecl`・`RecordDecl`・`TypeParamDecl`、`src/resolve/mod.rs` の束縛の `opaque`。
- 触るファイル: 新 `src/typeck/variance.rs`、`src/typeck/mod.rs`（`mod variance;`）、新 `src/typeck/tests/variance.rs`、`src/typeck/tests.rs`（`mod variance;`）。
- 手順: (1) 欄は `AdtDef::ctors` の `fields`（全構成子）。(2) `requirements` は、`TypeParamDecl::constraints` が空でない型パラメータ i ごとに `Ty::Param(i)`。(3) `public_boundary` は J-R10b-12 の答えに従う（案 A なら空）。(4) `opaque` は `ResolveOutput` の束縛の `opaque`。(5) 標準ライブラリの宣言も含めて全件を集める。
- 完了条件: `typeck::tests::variance::collects_fields_requirements_and_opaque`（欄だけの data・辞書制約を持つ data（`T: Eq`）・`@opaque` の record・型パラメータの無い data の行）。
- 起こりやすい弱め方（書かない）: 制約を集めずに空にする。標準ライブラリの宣言を除く。
- 依存: .03（`Polarity` を使う。N4。群 B の中では .08 の後に起動する）。見込み: 45〜75 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::variance`。

### R10b.10 変性の推論と検証

- 目的: signatures.md 第9節の規則（出現の極性の格子、二度の反復、最初の反復の前に構文上の非出現と `opaque` の全ての型引数を不変に固定）と、.07 で完成した `builtin_variances` の表で変性を推論し、Lean の `CheckVariance.metadata`・`constructor` の条件（requirements は `Both`、publicBoundary は指定の極性）で検証し直して、`TypeckOutput.data_variances` に出す。
- 読むもの: signatures.md 第9節、`S/CheckVariance.lean`（`parameterAccepts`・`occursInFields`・`unusedParameters`・`metadata`・`constructor`・`check` と末尾の例）、`L/StandardVariance.lean`、`L/VarianceSyntax.lean`、decisions.md の D14・DET-L11・DET-L12。
- 触るファイル: `src/types/variance.rs`、`src/typeck/variance.rs`、`src/typeck/mod.rs`（`data_variances` の欄）、`src/typeck/tests/variance.rs`。
- 完了条件: `typeck::tests::variance::infers_lean_variances`（表の形。共変の欄・関数の引数の欄（反変）・関数の引数と結果の両方（不変。Lean の `Test.Property.Shrinker`）・Reference の欄（不変）・相互再帰の二つの data（共変。Lean の `A`・`B`）・欄に出ない引数（不変。Lean の `Phantom`）・閉路だけを通る出現（不変）・閉路の相手を通して関数の引数と結果の両方に出る引数（不変）・Map の鍵と値）、`typeck::tests::variance::requirements_force_invariance`（欄だけなら共変の引数が `T: Eq` の制約で不変になる。Lean の例 `check … (program true .covariant [.tvar 0]) = false` に当たる）、`typeck::tests::variance::opaque_invariance_propagates`（R1。`opaque` の `O[T]`（欄は `T`）は不変、それを包む非 opaque の `W[T]`（欄は `O[T]`）も不変、さらに一段包む `V[T]`（欄は `W[T]`）も不変。三つとも `verify_data_variances` が成功する）、`typeck::tests::variance::inferred_variances_verify`（全ての標準と試験の data で `verify_data_variances` が成功する）、`typeck::tests::variance::d14_standard_data_are_covariant`（Option・Result・Pair が共変）。
- 起こりやすい弱め方（書かない）: 未使用の引数を共変にする。反復を定数の回数で止める。検証の失敗を黙って不変へ直す（推論の不具合として返す）。
- 依存: .07（組み込みの表）・.09。見込み: 60〜90 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::variance`。

### R10b.11 data の型引数の分解

- 目的: `decompose` の data（名目の型）の型引数を、.10 の `data_variances` で `TypeArgsLe` の規則（共変・反変・不変は正規化後の等号）に分ける。組み込みの表は .07 で完成している。
- 読むもの: signatures.md 第5節・第9節、`L/Le.lean` の `TypeArgsLe`、`L/Syntax.lean` の `Program.varianceFor`、`S/CheckInferCertificates.lean` の `argumentsFuel`、decisions.md の D14・DET-L12。
- 触るファイル: `src/typeck/refine_check.rs`、`src/typeck/tests/refine_check.rs`。
- 手順: (1) `data_variances` に無い data・arity の合わない data は全て不変（Lean の `varianceFor` の `none`）。(2) 反変の位置は from と to を入れ替える。
- 完了条件: `typeck::tests::refine_check::data_type_arguments_follow_variance`（共変・反変・不変・変性の無い data・arity の不一致・`opaque` を包む data の行）。
- 依存: .08・.10。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`。

### R10b.12 不変の位置と Equal の篩

- 目的: 解く段の `Equal` で両側が自由な値を持つ篩型のとき、今の E0401 と処理系の不具合（`dependent refinement comparison reached type checking`、`solve.rs` の二箇所）を、正規化後の構造の等号（Lean の `convert`）に置き換える。
- 読むもの: `src/typeck/solve.rs` の `equal_after_zonk` の `(ITy::Refined, ITy::Refined)` の腕、`has_free_refinement`、`pair_failure` の二箇所、`refined_norm`、`L/Le.lean` の `convert`。
- 触るファイル: `src/typeck/solve.rs`、`src/typeck/tests/refinement.rs`。
- 手順: (1) 自由な値を持つ述語どうしも `refined_norm` の等号で比べる。等しくなければ E0401。(2) 処理系の不具合の二箇所を消す。消せない経路が残ったら報告する。
- 完了条件: `typeck::tests::refinement::dependent_refinements_compare_after_normalization`（同じ局所を指す二つの注釈は等しい、別の局所は E0401、別の呼び出しの `ArgSlot` は E0401）、`grep -rn 'dependent refinement comparison' src/typeck` が 0。R10a の反例 `e02_dependent_nested` が処理系の不具合にならない（r10b/sweep の期待の列を直す）。
- 起こりやすい弱め方（書かない）: 自由な値を消してから比べる。基の型だけで受理する。
- 依存: .02。見込み: 45〜75 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refinement`。

### R10b.13 流れの分担と分解の接続

- 目的: signatures.md 第8節の規則で `flow_pair`・`flow_inner` の `(Fn, Fn)`・`finish_refine_obligations` の選別を一体に変え、`check_outcome` を完成させる（値の項の経路の基の型への適合も `decompose` で行う）。E0473 を判定の接続から無くす。
- 読むもの: signatures.md 第7節・第8節、`src/typeck/solve.rs` の `flow_pair`・`flow_inner`・二つの後戻り、`src/typeck/context.rs` の `finish_refine_obligations`、`S/CheckSubtyping.lean` の `LeCertificate.check`、`S/CheckInfer.lean` の `coerceExpr`。
- 触るファイル: `src/typeck/solve.rs`、`src/typeck/context.rs`、`src/typeck/refine_check.rs`、`src/typeck/tests/refine_check.rs`、E0473 を期待する既存の試験のうちこの単位で結果が変わるもの（`src/typeck/tests.rs`・`src/typeck/tests/refinement.rs`・`src/typeck/tests/refine_query.rs`。N2）、ゴールデンの期待（変わるものだけ）、`docs/…/r10b/sweep/expected.tsv`。
- 手順: (1) `flow_pair` は、行き先に篩が届くか、出どころに篩が届き行き先が束縛の無い変数でないとき、両側の篩を消す。(2) `(Fn, Fn)` の引数と結果は形だけを `equal` で結ぶ。(3) 選別は、確定した `from` と `to` のどちらにも篩が無い義務だけを除く。(4) `check_outcome` の二つの経路を signatures.md 第7節のとおりに完成させ、`out.data_variances` を渡す。`PendingDecomposition` の原因 (a)（構造の分解が要る）の経路を無くす。原因 (b)（文脈に無いスロット）と構成子と E0473 の発行は .14 で撤去する（R4・N6）。(7) E0473 を期待する既存の試験のうち、この単位で受理か E0474 に変わるものを .05 と同じ規則で直す（N2）。葉の順は `decompose` の順。最初の `Proved` でない葉で止める。(5) `Mismatch` は既存の型の誤りの符号にし、同じ位置に型の誤りが既にあれば重ねない。(6) steps の上限は葉ごと（J-R20-3 の決定）。
- 完了条件: `typeck::tests::refine_check::source_only_parameter_refinement_is_rejected`（`(x: Integer{v | 0 < v}) -> Integer` の関数値を `(x: Integer) -> Integer` の位置へ流す形の E0474）、`typeck::tests::refine_check::list_forget_is_accepted`（`List[Integer{v | 0 < v}]` を `List[Integer]` へ流す形の受理）、`typeck::tests::refine_check::reference_is_invariant`（`Reference[Integer{v | 0 < v}]` を `Reference[Integer]` へ流す形の拒否）、`typeck::tests::refine_check::nested_list_refinement_is_decided`（`List[Integer{v | 0 < v}]` へ、要素の型が篩を持つ局所 `p: Integer{v | 0 < v}` の `[p, p]` を流す形の受理と、`n: Integer` の `[n]` の E0474。裸のリテラルの要素は新しい変数へ束縛されるので .15 で扱う）、`typeck::tests::refine_check::value_route_needs_base_fit` の期待を E0474 に直す、`typeck::tests::refine_check::function_argument_contravariance_is_decided`、`typeck::tests::refine_check::data_covariance_is_decided`、`typeck::tests::refine_check::no_pending_for_decomposition`（構造の分解が要る形が `PendingDecomposition` を返さない）。release_stack 10 件。r10b/sweep の外れ 0。
- 起こりやすい弱め方（書かない）: 葉の一つが `Proved` なら残りを見ずに受理する。`Mismatch` を受理にする。選別を行き先だけで行うまま残す。
- 依存: .05・.08・.11・.12。見込み: 60〜120 分。超える理由: 三つの箇所を同時に変え、ゴールデンの期待が変わる。途中の検査: 同上と `cargo test -p benitoite --test golden`。
- 群 A のレビューの申し送り（RV-R10b.A の所見3・5）: 値の項の経路の基の型への適合を `decompose(from, b)` で行うときに、経路の選び方を Lean の `coerceExpr`（値の項があって行き先の頂上が篩なら値の項の経路だけを作り、型の経路へ戻らない）にそろえる。そろえない場合は、二つの問い合わせが同値である論証を .39 の対応表に記録する。`check_outcome` の水準で、二経路の組み合わせ（値の項の経路の `NotProved` と型の経路の `QueryFailed` など）の表の試験を足し、処理系の不具合が E0474 に隠れないことを確かめる。

### R10b.13a 型変数を通って依存する引数の番号が外へ逃げる形を断る（RV-R10b.B の所見1・4。取りまとめが足した）

- 目的: R10b.13 の `flow_pair` の例外 (b)（行き先が未束縛の型変数を含み、出どころだけが篩を持つときは篩を消さない）のために、依存する関数型の引数を指す `Bound` を持つ篩型が型変数へ結ばれ、別の深さの位置で別の引数を指す型として読まれて、Lean も意味論も認めないプログラムを受理する（RV-R10b.B の所見1。実行で確かめた例は同じ記録にある `mk[T](f: function(a: Integer, b: T) -> Unit, g: function(c: Integer, d: Integer) -> T)` に `k(a: Integer, b: Integer{v | a < v})` と `h(c: Integer, d: Integer) -> Integer{v | d < v}` を渡す形。R10b.12 の版では E0473、R10b.13 の版では受理）。.14 の前にこの P1 違反を閉じる。
- 読むもの: RV-R10b.B の所見1・4・5・6・7、`r10b/r10b.13/results.md` 第8節の 1・5、`src/typeck/solve.rs` の `flow_pair`（例外 (a)・(b)）・`flow_inner` の `(Fn, Fn)`・型変数の束縛（`bind`）・`equal_after_zonk`、`src/types/mod.rs` の `shift_values`、`L/Le.lean`・`S/CheckInfer.lean` の型引数の形成（`Ty.Annotation`）。
- 触るファイル: `src/typeck/solve.rs`、`src/typeck/tests/refine_check.rs`、`src/typeck/tests/refinement.rs`（`dependent_refinements_compare_after_normalization` に行を足す）、`src/types/refine.rs`（`Pred::has_free_value` の文書コメントだけ。所見7）、`docs/…/r10b/sweep/expected.tsv`（所見6）。
- 手順: (1) 型変数を束縛するとき（`bind` か、それを呼ぶ全ての経路）、束縛する型がその位置の束縛の外を指す値の番号（`Bound(o)`。篩の自己と、その型の中で束縛された番号を除いたもの）を持つなら、その篩の層を消してから結ぶ。結んだ型の篩を消したことで受理が広がらないこと（消した篩は、流れの義務の側が検査する。P4）を確かめる。断る（E0401）形を選ぶ場合は、その理由と、Lean が型引数の形成で断ることとの対応を results.md に書く。(2) 例外 (b) は、出どころの篩が深さの外の `Bound` を持たないときに限る（(1) で外へ逃げる番号を持つ篩は型変数へ届かないので、例外 (b) の受理の範囲は R10b.13 の他の形から変わらない）。例外 (b) を外す方が簡単なら外してよい（`Reference.set` の形の符号は E0474 から E0401 に変わるが、拒否は変わらない）。どちらを選んだかを results.md に書く。(3) 所見1 の二本（二引数の `g` と、一引数の `g: function(c: Integer) -> T` と `h: -> Integer{v | c < v}` の形）と、深さ 0 へ逃げる形（`mk[T](f: function(a: Integer, b: T) -> Unit, x: T)` に `mk(f: k, x: 5)`）を試験にする。(4) 所見4: `dependent_refinements_compare_after_normalization` に、深さの違う `Bound` を持つ二つの篩型を等号に渡さない（または断る）行を足す。(5) 所見5: `tests/refine_check.rs` の二経路の表の試験から、`check_outcome` が値の項の経路の受理で返るため本番で届かない二行を除くか、`check_outcome` の水準の試験に直す。(6) 所見6: `r10b/sweep/expected.tsv` の `b03`〜`b06` の `now_diagnostic` を実測の符号（E0474・E0705・E0474・E0474）に、`c12_try` の `final_diagnostic` を `未定` に直す。(7) 所見7: `Pred::has_free_value` の文書コメントを今の用途（`calls.rs` の `ret_needs_arg_slots`）に合わせる。
- 完了条件: `typeck::tests::refine_check::dependent_binder_does_not_escape_through_type_variable`（所見1 の二本が受理されない。E0474 か E0401）、`typeck::tests::refine_check::dependent_binder_escape_to_depth_zero_is_rejected`（深さ 0 へ逃げる形が受理されず、終了状態 3 にもならない）、`typeck::tests::refinement::dependent_refinements_compare_after_normalization`（足した `Bound` の行）、R10b.13 の完了条件の試験が変わらず通ること、`Reference.set` の形が拒否のままであること、反例の台本の `now` の列で外れ 0。
- 起こりやすい弱め方（書かない）: 型変数を結ばずに残して後で `Error` に倒す。試験の再現の入力を変えて通す。`Bound` の番号を推し量って別の番号へ移す。
- 依存: .13。見込み: 45〜90 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`、`cargo test -p benitoite --lib typeck::tests::refinement`。

### R10b.13b 注釈の契約を結んだ変数の流れ（RV-R10b.B の所見2。取りまとめが足した）

- 目的: R10b.13 の `flow_pair` の例外 (a)（出どころが注釈の型を契約として結んだ変数のときは行き先の篩を消さない）は、契約の変数が未束縛のまま行き先の篩型へ結ばれ、その流れの義務が自明な一致になる（P3 が禁じる形）。健全性はパターンの `Equal(注釈, 変数)` の構造の等号に頼っており受理は広げないが、Lean が受理する形（`x: Integer{v | 5 < v}` の関数が `bind y: Integer{v | 5 < v} <- x` の後に `return y` で `-> Integer{v | 0 < v}` を返す形）を E0401 で断り、群 B では bind の位置に誤った副次の E0401（expected `Unit`）も出す。パターンの変数を生成の時点で注釈の型に結び、例外 (a) を無くす。
- 読むもの: RV-R10b.B の所見2、`r10b/r10b.13/results.md` 第8節の 1・2、`src/typeck/generate.rs` の `bind_stmt` とパターンの変数の生成、`src/typeck/solve.rs` の `flow_pair`、`src/typeck/solve/provenance.rs` の `has_binding_contract`・`binding_contracts`、`src/typeck/context.rs` の `Mismatch` の報告。
- 触るファイル: `src/typeck/generate.rs`、`src/typeck/solve.rs`、`src/typeck/solve/provenance.rs`（`has_binding_contract` が不要になれば消す）、`src/typeck/context.rs`、`src/typeck/tests/refine_check.rs`、`src/typeck/tests/refinement.rs`、`docs/…/r10b/sweep/expected.tsv`（変わる行だけ）。
- 手順: (1) 注釈を持つ束縛のパターンの変数を、生成の時点で注釈の型に結び（流れの前に確定させ）、`flow_pair` の例外 (a) を消す。(2) `Mismatch` の報告は、その本体に型の誤りが既にあるとき（同じ位置に限らない）は出さない。(3) 上の Lean 受理の形が受理になることと、bind の位置の誤った副次の E0401 が出ないことを試験にする。
- 完了条件: `typeck::tests::refine_check::annotated_binding_flows_to_weaker_return`（上の形の受理）、`typeck::tests::refine_check::mismatch_is_not_reported_after_type_error`（副次の診断が出ない）、R10b.13 の完了条件の試験と R10b.13a の試験が変わらず通ること、反例の台本の `now` の列で外れ 0（変わる行は Lean の規則で説明して直す）。
- 起こりやすい弱め方（書かない）: 注釈の篩を消して受理する。`Mismatch` を全て黙らせる。
- 依存: .13a。見込み: 45〜90 分。途中の検査: 同上。

## 群 C: 呼び出しと依存する引数

### R10b.14 名前付きの引数の同時代入

- 目的: Lean の `E_CallDirect`・`E_Call` と同じく、全ての引数を（書いた順に評価して）値の文脈へ積んでから、各引数の義務を全引数の文脈の下で作る。R10a の群 E の処置の記録の N-5 を閉じる。
- 読むもの: `S/Rules.lean` の `E_CallDirect`・`E_Call`・`ValsTel`、`S/Basic.lean` の `CallOk`・`recordFields`、`r10a/r10a-e-fix/results.md` 第10.6節、`src/typeck/calls.rs` の `resolve_arguments`・`argument_flow`。
- 触るファイル: `src/typeck/calls.rs`、`src/typeck/context.rs`（`call_contexts` と、`PendingDecomposition` の原因 (b) の撤去）、`src/typeck/refine_check.rs`（構成子の撤去）、`src/typeck/tests.rs`・`src/typeck/tests/refinement.rs`・`src/typeck/tests/refine_query.rs`（E0473 を期待する残りの試験。N2）、`src/typeck/tests/refine_check.rs`。
- 手順: (0) 全引数を先に積むので、`PendingDecomposition` の原因 (b) は起きない。構成子 `PendingDecomposition` と E0473 の発行を撤去し、E0473 を期待する残りの試験を .05 と同じ規則で直す（R4・N2・N6）。(1) `resolve_arguments` は、まず全ての引数の `ValueCtxEntry::Arg` を書いた順に積み、その文脈の id を `call_contexts` に記録する。(2) 次に各引数の流れと義務を、その文脈で作る。(3) 評価の順は変えない。
- 完了条件: `typeck::tests::refinement::named_argument_obligations_see_all_arguments`、`typeck::tests::refine_check::named_reordered_dependent_call_is_decided`（`f(n: Integer, x: Integer{v | v < n})` を、型が篩を持つ局所 `one: Integer{v | v == 1}`・`two: Integer{v | v == 2}` で `f(x: one, n: two)` と呼ぶ形の受理と、`three: Integer{v | v == 3}` で `f(x: three, n: two)` の E0474。裸のリテラルの行は .15 で足す）、`typeck::tests::refine_check::named_reordered_slot_obligation_stays_pending` の期待を受理か E0474 に直す。`grep -rn 'E0473\|PendingDecomposition' crates/benitoite/src` が 0（構成子を撤去したので、到達する経路が残ればコンパイルが失敗する。符号の表の E0473 の行は .38 で除くので、この grep は `src/diag/codes.rs` を除いて数える）。統合試験 `named_arguments` の全件が通る。
- 起こりやすい弱め方（書かない）: 評価の順を変える。後の引数の義務を前の引数の文脈だけで作るまま残す。
- 依存: .13・.13a・.13b。見込み: 60〜90 分（撤去と試験の期待の直しを足した）。途中の検査: `cargo test -p benitoite --lib typeck::tests::refinement` と `cargo test -p benitoite --test named_arguments`。
- 群 A のレビューの申し送り（RV-R10b.A の所見2）: `PendingDecomposition` を撤去するとき、.05 が未接続として写した `QueryError::OpenContext` と `IllSorted(UnboundVar)` は `QueryFailed`（処理系の不具合）へ戻す。受理にも捨てる側にも写さない。依存に .07a を足す（入れ子の関数型の番号の移しが入らないと、`dependent_function_argument_does_not_capture_outer_value` の形が終了状態 3 になる）。

### R10b.15 引数の値とスロットの関係（J-R10b-1a の案 A）

- 目的: Lean の L-R10b.a（値の式を新しい変数へ束縛する位置で、その変数を元の値との反射的な関係の篩を持つ型で束縛する推論）と同じ形を処理系に作る（R2）。対象の位置は、呼び出しの引数・パイプの左辺・リストの要素・record の欄（L-R10b.a で Lean が扱う位置と同じ集合。演算子の被演算子は .30）。値の式の引数 i について、確定した型 a と値の項 t から関係の型 `R(a, t) = Ty.refineNorm a rel`（既存の篩と `rel` を一層の連言にまとめる。下の申し送り）を作り、**そのスロットの `OutCtxEntry::Arg` の型と、そのスロットの値の義務の `from` の両方を同じ `R(a, t)` にする**（signatures.md 第2節）。義務の `value` は `None` のまま（群 A の契約を保つ）。`R(a, t)` は値自身の項だけを参照し、行き先の述語を出どころへ移さない。sort を持たない型・L-R10b.a が関係を作らない型では作らない。
- L-R10b.a の申し送り（Lean の計画（`r10b/lean/plan.md`） 第7.2.2・7.2.3・7.2.7 節。RV-L-R10b.a の所見1 の処置で取りまとめが写した）:
  - 値の式は、Lean の `S.Expr.valueOf?` と `R.Val.toTerm?` が通る式だけとする（局所参照・リテラル・符号付きリテラルの専用構文・Unit・引数なし構成子）。括弧式・定数・関数名・一般の呼び出し・一般の負号・list 式・record 式そのものは対象外。符号付きリテラルの写しは Lean の `Expr.valueOf?` の各枝（Integer の負の値、Float64 の符号反転の後のビット、Float32 の符号ビットの反転など）に合わせる。
  - `R(a, t) = Ty.refineNorm a rel`、`rel = field_relation(sort, cs, None, var 0, lift t)`（`lift` は値の番号を一つ持ち上げる。self は 0）。Rust は既存の `proof::builtin::field::field_relation`（measure=None）を再利用する。既存の篩と carrier の事実を落とさない。型変数・整数の幅・sort が確定してから作り、幅の候補を整数 0 などで埋めない。
  - 関係を作る sort と `rel` は第7.2.2節の表のとおり（整数の全幅・Byte は等号、Character は比較の等号と文字の符号の等号、String は比較の等号と二つの測度の等号、Decimal・Bool・Unit は比較の等号、Float64・Float32 は `floatFieldRelation`（IEEE の等号か両辺 NaN と六分類の同値。±0 を区別し NaN の payload は問わない）、List・Bytes・Map・Set は長さ・大きさの等号、data は所有元の `dataConstructors` を宣言順のまま全件 `cs` へ入れた構成子の判定の同値で `cs` が空なら作らない）。target と sort を持たない型（関数型・型変数・Reference・Lazy・通常の opaque）には作らない。
  - 対象の位置は第7.2.3節の表のとおり。builderOp・spread・interpolation・部分適用の固定式・演算子の被演算子には作らない。パイプの左辺は一回評価した値として同じ `R` で束縛し、動的な callee の位置と混ぜない。
  - Lean の `BuiltinLemma.valueBindingRefl`・`valueSlotTransfer` は Lean の内部の生成用であり、Rust の判定の手続きと検査器へ足さない。`src/proof/certificate.rs` の「Lean の `BuiltinLemma` と同じ 14 構成子」の注記と冒頭の一対一の対応の説明を、交換の対象の部分に限る形へ直す（Rust の 14 種類の rank・符号化・検査は保つ）。
  - 完了条件に足す: Lean の例 `S.ValueBindingInferExamples.positive_call`・`named_arguments`・`elements_and_fields`・`owner_constructor_order` と `S.ValueBindingAcceptanceExamples.dependent_named` に当たる形が、処理系でも同じ受理・拒否になる試験。
- 読むもの: Lean の計画（`r10b/lean/plan.md`） 第7.2節、signatures.md 第2節（`SlotValue`）・第3節、`src/typeck/calls.rs` の `resolve_arguments`・`argument_flow`、`src/typeck/generate.rs` の `list`、`src/typeck/records.rs`、`src/typeck/context.rs` の `finish_refine_obligations`、`src/typeck/refine_value.rs`、`S/Rules.lean` の `E_List`・`ValsTys`・`ArgVal`。
- 触るファイル: `src/typeck/calls.rs`、`src/typeck/generate.rs`（リストの要素のスロット）、`src/typeck/records.rs`（record の欄のスロット。全体の篩の義務は .26）、`src/typeck/context.rs`（`slot_values` の欄と、確定した型から `R(a, t)` を作る写し）、`src/typeck/tests/refine_check.rs`、`docs/…/r10b/sweep/expected.tsv`。
- 手順: (1) 値の式の引数・要素・欄ごとに `SlotValue`（スロット、値の候補、その値の義務の番号）を積む。(2) リストの要素は要素ごとに `Arg { call: <リストの式のノード>, index: <要素の位置> }` を値の文脈へ積む（Lean の `E_List` の `bindParams`）。record の欄のスロット `Arg { call: <record の式のノード>, index: <欄の位置> }` は、この単位で最初に作る（欄の値を書いた順に積み、欄ごとの義務をその文脈で作る。構成子の呼び出しの引数と同じ。N5）。.26 はこのスロットを全体の篩の義務に使う。(3) `finish_refine_obligations` で、`SlotValue` ごとに確定した型 a と値の項 t から `R(a, t)` を作り、そのスロットの `Arg` の型と義務の `from` を置き換える。整数のリテラルの幅は確定した型から決める（.01 の `value_term`）。(4) 後の引数の型が前の引数のスロットを参照する依存の義務は、置き換えた `Arg` の型の事実を前提にする（.14 の同時代入の文脈）。
- 完了条件: `typeck::tests::refine_check::literal_argument_satisfies_refined_parameter`（`needPositive(1)` の受理と `needPositive(0)` の E0474）、`typeck::tests::refine_check::named_reordered_literal_call_is_decided`（`f(x: 1, n: 2)` の受理と `f(x: 3, n: 2)` の E0474）、`typeck::tests::refine_check::list_literal_elements_satisfy_refined_element`（`[1, 2]` を `List[Integer{v | 0 < v}]` へ流す形の受理と `[0]` の E0474）、`typeck::tests::refine_check::record_field_literals_are_related`（欄の値のリテラルが欄の篩を満たす行と満たさない行）、`typeck::tests::refine_check::slots_of_different_calls_are_distinct`（二つの呼び出しのスロットの関係を混ぜない）、`typeck::tests::refine_check::slot_type_and_obligation_share_relation`（同じスロットの `Arg` の型と義務の `from` が同じ型で、行き先の述語を含まない）、`typeck::tests::refine_check::float_argument_relation_follows_lean`（Float の引数で L-R10b.a の規則どおり。NaN の行）。
- 起こりやすい弱め方（書かない）: `Fact(slot = t)` だけを積み、義務の自己値とスロットをつながない（自己値とスロットが別の変数のままで証明できない）。値の式でない引数に関係を作る。Float に比較の等号を前提として足す。行き先の述語を出どころの型へ写す。
- 依存: .14、L-R10b.a。見込み: 60〜120 分。超える理由: 呼び出し・リスト・record の三つの位置のスロットを同じ写しで扱う。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`。

- 取りまとめが足した（R10b.14 の取り込みの探り、2026-11-15）: `g(n: Integer, x: Integer{v | v < n})` の本体で `f(n: n, x: x)`（`f(n: Integer, x: Integer{v | v < n})`）と呼ぶ形は、書いた順でも名前を入れ替えても E0474 である（スロットと引数の値の関係が無い）。この単位で受理へ移ることを試験で確かめる。三つの依存する引数を逆順に渡す形（`f(a: Integer, b: Integer{v | a < v}, c: Integer{v | b < v})` を `f(c: z, b: y, a: x)`）も同じ。

### R10b.15L 注釈の無い束縛の値との関係（L-R10b.a の J-L3「保つ」。RV-L-R10b.a の所見1 の処置で取りまとめが足した）

- 目的: Lean の `S.LetBindingSource.eligibleLet`・`completeLetType` と同じ条件で、注釈の無い通常名の束縛（`bind x <- e`。shadow を含む）の右辺 e が値の式（.15 と同じ判定）のとき、束縛の型と局所の型を `R(a, u)` にそろえる（Lean の計画（`r10b/lean/plan.md`） 第7.2.4節）。.15 の `Arg` とは別に、既存の `Binding` を更新する。
- 読むもの: Lean の計画（`r10b/lean/plan.md`） 第7.2.4節、Lean の `S.LetBindingSource`（`LetBindingCompletion.lean`）・`S.CheckValueBinding.bindingSeed?`・`bindingAs?`、例の `S.LetBindingCases`・`LetBindingExamples`・`LetBindingProgramExamples`、`src/typeck/generate.rs` の `bind_stmt`、`ValueCtxEntry::Binding`・`OutCtxEntry::Binding`。
- 触るファイル: `src/typeck/generate.rs`、`src/typeck/context.rs`、`src/typeck/tests/refine_check.rs`。
- 手順: (1) `bind_stmt` で builder を先に分け、AST の `BindStmt.ty.is_none()` と `Pattern::Var` を直接読む。推論した後の型から注釈の有無を推し量らない。明示の注釈・wildcard・パターン・builder・定数には作らない。定数の畳み込みや括弧の除去で対象を広げない。(2) 型が確定する前は BindingId・bind のノード・元の値の候補・右辺の型（seed）を持ち、sort と幅が決まった後に `R(a, u)` を作る。`rel` の全ての連言が既に a の篩にあるときは足さない（Lean の `containsRelation`）。元の篩を捨てない。(3) 義務を判定する前に、`ValueCtxEntry::Binding` から作る `OutCtxEntry::Binding`、bind のノードと局所参照の型、続きの義務の文脈を同じ `R(a, u)` にそろえる。表だけを最後に書き換えない。局所参照の型の読者を全て挙げて results.md に書く。(4) shadow の右辺は外側の BindingId を指す。(5) 後の期待型の篩を seed へ流し込まない。
- 完了条件: `typeck::tests::refine_check::unannotated_let_literal_is_related`（`bind y <- 1` の後の `needPositive(n: y)` の受理と、`bind y <- 0` の後の E0474）、`typeck::tests::refine_check::unannotated_let_alias_keeps_relation`（`bind y <- x` の後に y を x の篩を要する位置へ流す形の受理）、`typeck::tests::refine_check::let_relation_excluded_sites`（明示の注釈・値でない右辺・パターン・builder・定数では作らない）、`typeck::tests::refine_check::let_relation_shadow`、`typeck::tests::refine_check::let_relation_float`（Float の束縛で Lean の規則どおり）。Lean の N1 の例（`S.LetBindingCases.join_completed_values`・`bool_layers`・`guard_layers`）に当たる形は .20・.29 の完了条件で確かめる。
- 起こりやすい弱め方（書かない）: 推論した後の型から注釈の有無を推し量る。表だけを書き換え、局所参照の型と義務の文脈をそろえない。後の期待型の篩を seed へ流し込む。
- 依存: .15、L-R10b.a。見込み: 能動時間 2〜4 時間（Lean の計画の仮置き）。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`。

### R10b.16 呼び出しの結果の閉じ方と期待型の下の検査

- 目的: 呼び出しの結果型がスロットを参照する篩を持つとき、(a) 結果が期待型の位置へ直接流れる（Lean の `exprAs`）なら、その義務を呼び出しの全引数の文脈（`call_contexts`）で作り、(b) それ以外の位置で使う式の型は `close_call_result` で閉じる（J-R10b-1a の案 A なら値の式のスロットを値の項へ置き換え、他のスロットを参照する頂上の層を除く。案 B なら全て除く）。
- 読むもの: signatures.md 第4節・第15節の 3、`S/CheckInfer.lean` の `outerType`・`dropBound` と `.call` の腕の `exprAs`、`src/typeck/calls.rs` の `bind_result`・`ret_needs_arg_slots`、L-R10b.a の記録（案 A のとき）。
- 触るファイル: `src/typeck/refine_ctx.rs`、`src/typeck/calls.rs`、`src/typeck/generate.rs`、`src/typeck/tests/refine_check.rs`。
- 手順: (1) 直接の流れ（第3節の表で「持つ」位置）の出どころが呼び出しの式のとき、義務の `ctx` を `call_contexts` のその呼び出しの文脈にし、`from` を閉じる前の型にする。(2) 他の位置の式の型は閉じた型にする。(3) 入れ子の位置の参照は第15節の 3 を Lean で確かめて同じにする。
- 完了条件: `typeck::tests::refine_check::dependent_result_checked_under_call_context`（`function inc(x: Integer{v | 0 < v}) -> Integer{v | v == x + 1}` を `let y: Integer{v | 1 < v} = inc(p)`（`p: Integer{v | 0 < v}`）で使う形の受理）、`typeck::tests::refine_check::escaping_dependent_result_follows_j_r10b_1a`（同じ結果を注釈の無い局所へ束縛した型。案 A なら値の項で置き換えた篩、案 B なら篩を除いた型。どちらもスロットが残らない）、`typeck::tests::refinement::refine_outcomes_contain_no_unbound_slots`。
- 起こりやすい弱め方（書かない）: 閉じない型を外へ出して後の義務で `QueryError` を受理扱いにする。閉じるときに篩を残したまま番号を消す。
- L-R10b.a の申し送り（Lean の計画（`r10b/lean/plan.md`） 第7.2.5節。RV-L-R10b.a の所見1 の処置で取りまとめが写した。上の `dropBound` の記述より優先する）: `close_call_result` は Lean の `S.CheckOuterValues.outerValues?`・`outerTypeWithValues` と同じ型を計算する。(a) 元の型の頂上の各層 p を、置換の前の元の形のまま全てのスロットへ独立に `retainableLayer`（`R.ValueSlot.retainableAt` の構文の条件。第7.2.5節の表）で判定し、満たさない層は丸ごと除く（連言の一部だけを残さない）。(b) 各スロットには元の番号・sort・所有元の全構成子の宣言順の列・元の値の項の有無を渡す。スロットの番号はソースの順の 0 始まりの位置 j を `n - j` に対応させる（self は 0、スロットは 1〜n）。(c) 残す層は、元の値の項を n+1 だけ持ち上げた像で一度だけ同時に置き換え、最後に `unshiftValue` で外側の番号へ戻す。像へ置換を再び当てない。値の項の無いスロットを整数 0 にしない。(d) 頂上より内側の型・効果・依存の列は `valueSlotsFree n 0 a.core` で判定し、消えるスロットを内側で読むなら新しい置換をしない。(e) 六つの呼び出しの経路（直接・動的・引数を持つパイプの直接と動的・パイプの apply の直接と動的）の型の列と項の列は第7.2.5節の表のとおり。(f) 直接の期待型への義務は `call_contexts` と閉じる前の型を使う。完了条件に足す: 六つの経路、名前の並べ替え、値でない引数、入れ子、スロットの残らない外側の型、像への再適用をしないことの試験（Lean の `S.OuterValueExamples`・`OuterValueCases` の形）。
- 依存: .14（案 A なら .15 も）。見込み: 60〜120 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`。

- 取りまとめが足した（R10b.14 の取り込みの探り、2026-11-15）: .14 で `QueryError::IllSorted(UnboundVar)` を処理系の不具合へ戻したので、呼び出しの結果を別の呼び出しの引数に渡す形（`function k(m: Integer) -> Integer{v | v < m}` を `f(x: k(m: n), n: n)` と渡す。`f(n: Integer, x: Integer{v | v < n})`）が、.14 の版で終了状態 3（`UnboundVar(ArgSlot)`、内側の呼び出しのスロット）になる。この単位の完了条件に、この形が終了状態 3 にならず、Lean の規則どおりに決まる（`exprAs` の下で受理）試験を足す。

### R10b.16b 名前付きの引数の呼び出しの結果を期待型の位置で検査する（R10b.16 の取り込みの探りで取りまとめが足した）

- 目的: 名前付きの引数の呼び出し（複数の引数の呼び出しは名前付きが必須）の結果を、期待型の位置へ流す形を、Lean の `E_CallDirect` と `.call` の腕の `exprAs` と同じに決める。期待型の位置は、束縛の注釈・`return`・定数の本体・本体の末尾である。今はこの形が E0401 になる（.23 の版からある）。結果型が引数に依存しない `pos(n: 1) -> Integer{v | 0 < v}` を `bind y: Integer{v | 0 < v} <- pos(n: 1)` と書く形でも同じである。Lean は受理するので、処理系の方が狭い。
- 原因（.16 の調べ。`r10b/r10b.16/results.md`「前の群のレビューと取りまとめの申し送り」）: 名前付きの引数の呼び出しは解決が後回しになる。束縛の注釈の流れ（優先度 Declared）が、結果の制約より先に、呼び出しの結果の型変数を注釈の基の型へ結ぶ。.16 が試した「呼び出し先の契約が決まっていれば生成の時点で解決する」変更では、既存の試験 11 件が落ちた（`prepared_named_calls_…`、`typeck::scope::local_tests` の 4 件、`dependent_refinement_equality_…` の 6 件）。
- 読むもの: `r10b/r10b.16/results.md`、`src/typeck/calls.rs` の名前付きの引数の解決（`PendingCall`・`resolve_arguments`）、`src/typeck/solve.rs` の流れの優先度と解く順、`src/typeck/generate.rs` の `bind_stmt`・`return` の流れ、Lean の `S/CheckInfer.lean` の `.call` の腕。
- 触るファイル: `src/typeck/calls.rs`、`src/typeck/solve.rs`、`src/typeck/generate.rs`、`src/typeck/context.rs`、`src/typeck/tests/refine_check.rs`。落ちる既存の試験を直すときは、その試験のファイル。
- 手順:
  - (1) 解く順のどこで結果の型変数が基の型へ結ばれるかを確かめ、results.md に書く。
  - (2) 直し方を選ぶ。候補は次の二つである。どちらを採ったか、採らなかった案の理由を results.md に書く。
    - 呼び出しの解決を前倒しする。
    - 期待型の位置の流れを、呼び出しの解決の後へ回す。
  - (3) 落ちる既存の試験は、Lean の規則でその変化を説明できるときだけ期待を直す。説明できなければ直し方を改める。
  - (4) .16 の直接の流れ（`call_contexts` と閉じる前の型）を、名前付きの引数の呼び出しにも当てる。
- 完了条件:
  - `typeck::tests::refine_check::named_call_result_flows_to_annotation`: `pos(n: 1)` を注釈・`return` へ流す形の受理。
  - `typeck::tests::refine_check::named_dependent_result_flows_to_annotation`: `inc(x: p)` を `Integer{v | 0 < v}` の注釈へ流す形の受理と、`Integer{v | 1 < v}` への E0474。
  - `typeck::tests::refine_check::named_dependent_result_slot_order`: `pick(a: Integer, b: Integer) -> Integer{v | v = b}` を使い、`return pick(a: 0, b: m)`（`m: Integer{v | 0 < v}`）の受理と、`return pick(a: 1, b: m)`（`m: Integer`）の E0474。名前を並べ替えた形も含める。
  - 群 A の前からある E0401 の形（`f(n: Integer{v | 100 < v}) -> Integer{v | n < v}` を `bind x <- f(n: m)` と呼ぶ形）が、Lean の規則どおりに決まる試験。
  - 落とした既存の試験が無いこと。直した試験には、Lean の規則による説明を results.md に書く。
- 起こりやすい弱め方（書かない）: 期待型の篩を呼び出しの結果型へ写して受理する。注釈の流れを落とす。E0401 を抑えるだけで義務を作らない。
- 依存: .16。見込み: 90〜180 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check` と `cargo test -p benitoite --test named_arguments`。

### R10b.17 値の関数の呼び出し・パイプ・メソッド・演算子の形

- 目的: 呼ぶ値が関数値の呼び出し（`E_Call`）、パイプ（`E_Pipe*`）、メソッドの呼び出しに .14〜.16 と同じ規則を当てる。二項演算と負号は、J-R10b-1b の答えが出るまで今の形（`Base` の制約、篩の無い結果）を保つことを試験で固定する。
- 読むもの: `S/Rules.lean` の `E_Call`・`E_PipeCallDirect`・`E_PipeCall`・`E_PipeApply*`・`E_Binary`・`E_Neg`、`S/CheckInfer.lean` の該当の腕、`src/typeck/generate.rs` の `apply`・`pipe`・`binary_constraints`・`base_result`・`unary`。
- 触るファイル: `src/typeck/generate.rs`、`src/typeck/calls.rs`、`src/typeck/tests/refine_check.rs`。
- 完了条件: `typeck::tests::refine_check::function_value_call_is_decided`、`typeck::tests::refine_check::pipe_inserts_left_at_position_zero`、`typeck::tests::refine_check::method_call_arguments_are_decided`、`typeck::tests::refine_check::operator_results_carry_no_refinement_yet`（`x + 1` と `x > 0` の結果型に篩が無い。.30 で変わりうることをコメントに書く）。R10a の反例 `e08_x_plus_1`・`t02_add1`（受理）を保つ。
- 起こりやすい弱め方（書かない）: パイプの左辺の義務を落とす。演算子の結果に Lean の規則に無い篩を付ける。
- 依存: .16。見込み: 60〜90 分。途中の検査: 同上。

### R10b.18 部分適用の依存する結果

- 目的: 部分適用（`E_PartialCall[Direct][Dep]`・`E_PartialCon`）で、結果型や効果が穴を参照するときは、穴を引数とする依存する関数型を作る（`holeTel`）。穴でない式は、生成ラムダの呼び出しごとに評価する今の意味を保つ（L70 の申し送り #4 の型の側）。
- 読むもの: `S/Rules.lean` の `E_PartialCall*`・`E_PartialCon`、`S/CheckInfer.lean` の部分適用の腕、`src/ir/desugar/exprs.rs` の `placeholder`（読むだけ）、`src/typeck/generate.rs` の部分適用の型付け。
- 触るファイル: `src/typeck/generate.rs`、`src/typeck/tests/refine_check.rs`。
- 完了条件: `typeck::tests::refine_check::partial_application_dependent_result`、`typeck::tests::refine_check::partial_application_fixed_argument_is_checked`、統合試験 `desugar_export` の部分適用の行が変わらない。
- 起こりやすい弱め方（書かない）: 穴でない式を一度だけ評価する意味に変える。依存を消して結果の篩を残す。
- 依存: .16。見込み: 60〜90 分。途中の検査: 同上と `cargo test -p benitoite --test desugar_export`。

### R10b.19 範囲パラメータを持つ関数を値として使う形と、効果だけに範囲がある呼び出し

- 目的: 処理系の不具合で止まっている二つの形を型付けるか、既存の範囲の誤りで断る。(a) 範囲パラメータを持つ利用者の関数を値として使う形と名前だけのパイプ（設計者の決定 Q3: 値にする位置で範囲を一つに決める）。(b) 範囲が効果だけに現れる関数の呼び出し（O074: 結果・許容効果から逆算しない）。
- 読むもの: `r10a/method-range-params.md` 第3.4節・第8節、`r10a/r10a.31/correspondence.md` 第5.1節、`S/Rules.lean` の `E_Fun`・`E_FunDicts`、`src/typeck/decls.rs`・`src/typeck/calls.rs` の該当箇所。
- 触るファイル: `src/typeck/decls.rs`、`src/typeck/calls.rs`、`src/typeck/scoped_calls.rs`、`src/typeck/tests/refinement.rs`。
- 完了条件: `typeck::tests::refinement::range_function_value_is_instantiated_at_use`、`typeck::tests::refinement::range_function_value_without_range_is_rejected`、`typeck::tests::refinement::effect_only_range_call_is_rejected_without_internal_error`、`typeck::tests::refinement::clause_range_does_not_escape_through_function_value`。`grep -rn 'range parameter function value reached\|was not determined by call arguments' src/typeck` が 0。
- 起こりやすい弱め方（書かない）: 決まらない範囲を `TOP` にする。結果の型や呼出し元の `uses` から範囲を推し当てる。
- 依存: .17。見込み: 45〜75 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refinement` と `cargo test -p benitoite --test scoped_calls`。

### R10b.20 合流の型（Flow→Equal の二箇所）

- 目的: if・match・ハンドラの合流の変数を、解く段の二つの後戻りの箇所（保留したハンドラの前と最後）で `join_type` により決める（J-R10b-3 の案 A）。Lean の `joinType` と同じく、二つの出どころ a・b について、a ≤ b が判定の手続きで `Proved` なら b、次に b ≤ a が `Proved` なら a、どちらでもなく篩を除いた核（core）が構造で等しければ篩を除いた a の核にする（Lean の計画（`r10b/lean/plan.md`） 第7.2.6節。RV-L-R10b.a の所見1 の処置で取りまとめが直した。三つ以上の出どころは書いた順に二つずつ畳む）。失敗した含意を新しい篩の根拠にしない。合流の変数を出どころとする義務（合流の結果を注釈の位置へ直接流す形）は、`finish_refine_obligations` で各出どころから同じ行き先への義務に分ける（Lean の `blockAs`・`exprAs`）。
- 読むもの: signatures.md 第4節・第15節の 4、`S/CheckInfer.lean` の `joinType` と if・match の腕の `blockAs`、`src/typeck/solve.rs` の二つの後戻りの箇所と `flow_inner`・`flow_pair`、`src/typeck/generate.rs` の `if_expr`・`match_expr`、`src/typeck/effects/handle.rs` の合流。
- 触るファイル: `src/typeck/refine_ctx.rs`、`src/typeck/solve.rs`、`src/typeck/generate.rs`、`src/typeck/effects/handle.rs`、`src/typeck/context.rs`、`src/typeck/tests/refine_check.rs`。
- 手順: (1) 合流の結果の変数を作る箇所で `JoinRecord` を積む（出どころの型・文脈・値の候補・理由）。(2) 二つの後戻りの箇所で、変数が `JoinRecord` の結果なら、出どころを zonk して `join_type` の型へ結ぶ。他の変数は今の `equal` のまま。二つの箇所で同じ関数を呼ぶ。(3) `from` が合流の変数である義務を、各出どころの義務に置き換える。入れ子の合流も同じ規則で展開する。
- 完了条件: `typeck::tests::refine_check::join_of_equal_refinements_keeps_refinement`、`typeck::tests::refine_check::join_of_comparable_refinements_takes_weaker`（`{v | 1 < v}` と `{v | 0 < v}` の合流が `{v | 0 < v}`）、`typeck::tests::refine_check::join_of_incomparable_refinements_forgets`（`{v | v < 5}` と `{v | 0 < v}` の合流が `Integer`）、`typeck::tests::refine_check::annotated_join_checks_each_source`（`{v | 1 < v}` と `{v | 0 < v}` の if を `Integer{v | 0 < v}` の注釈へ直接流す形の受理）、`typeck::tests::refine_check::join_does_not_make_first_branch_the_target`（R10a の反例 `b18_if_merge`・`f07_match_merge` の形）、`typeck::tests::refine_check::handler_join_uses_same_rule`、`grep -rn 'join_type' src/typeck/solve.rs` が二箇所。release_stack 10 件。
- 起こりやすい弱め方（書かない）: 合流で篩を全て保つ。一方の後戻りの箇所だけ直す。
- 合流の判定（取りまとめが足した）: 解く段の後戻りの箇所で `join_type` が判定の手続きを呼ぶときは、`JoinRecord` が持つ合流の位置の値の文脈を、確定した型で `OutCtx` へ写して問い合わせる。写せない（型が未確定・文脈が欠ける）とき、予算を使い切ったとき、`Proved` でないときは、その方向の含意を失敗として次へ進む（受理を広げない側。処理系の不具合にしない）。Lean の N1 の例 `S.LetBindingCases.join_completed_values` に当たる形（値との関係を持つ二つの束縛の合流）を完了条件に足す。
- 依存: .13、.15L（N1 の例）、L-R10b.a。見込み: 90〜150 分（判定の手続きを合流で呼ぶ分を足した）。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check` と `cargo test -p benitoite --test vm_handlers`。
- 群 A のレビューの申し送り（RV-R10b.A、R10b.01 のずれ 3）: `effects/handle.rs` の handle の本体と節の本体の末尾の流れに値の項の候補を渡す（Lean の `coerceBlock` から `blockAs`・`B_Last` を経て `coerceExpr` を呼ぶ値の位置）。`annotated_join_checks_each_source` に、リテラルの枝の行（`if c then x else 3` を `Integer{v | 0 < v}` の注釈へ流す形の受理）を足す。触るファイルに `src/typeck/effects/handle.rs` を足す。

### R10b.20a 群 C のレビューの処置（RV-R10b.C の所見1〜8。取りまとめが足した）

- 目的: 群 C のレビュー（`改造/reviews/RV-R10b.C.md`）が見つけた問題（所見 1〜8 と 10）を直す。
  - P1 の違反 2 件（所見 1・3）。部分適用の穴の篩、結果型の中の関数型の引数の篩が、逆変の位置で落ちて、Lean が断る形を受理する。実行すると宣言の契約を破る。
  - 処理系の不具合（終了状態 3）3 件（所見 2・4・5）。
  - 性能の退行（所見 6）と、match の合流の文脈（所見 7）。
  - 診断の表示（所見 8）。
- 読むもの:
  - RV-R10b.C の全文と、探りの入力 `r10b/rv-c-probes/`（台本 `run.sh` で版を並べて走らせられる）。
  - `r10b/r10b.16/`・`r10b.16b/`・`r10b.18/`・`r10b.20/` の results.md。
  - Lean の `S/CheckInfer.lean` の `inferPartialFuel`（`valTelInfo`）・`outerValues?`・`outerType`・`joinType`、Lean の計画（`r10b/lean/plan.md`）第7.2.5・7.2.6節。
- 触るファイル: `src/typeck/calls.rs`、`src/typeck/refine_ctx.rs`、`src/typeck/context.rs`、`src/typeck/solve.rs`、`src/typeck/generate.rs`、`src/typeck/tests/refine_check.rs`。診断の表示を直すなら、`src/diag/` の該当の箇所も触る。
- 手順:
  - (1) 所見 1: `HoleTelescope::ty` は、穴の型の篩が固定の引数か後の穴を読むとき、層を除かない。写しを諦め、穴を宣言の型への義務として扱う（.17 までの扱い）。Lean の `inferPartialFuel` と同じく、固定式を束縛した文脈で穴の型を宣言の依存列に照らす。固定式の値の項で置き換える写しは、Lean と照らしてから入れる。照らせないなら入れない。
  - (2) 所見 2: 固定式の篩が穴を読む形を、穴を束縛した文脈で検査するか、利用者向けの誤り（E0474）で断る。処理系の不具合にしない。
  - (3) 所見 3: `close_call_result`・`drop_slot_layers` が層を除くのは、共変の位置だけにする。逆変・不変の位置（関数型の引数、`Reference` などの不変の型引数）がスロットを読むときは、Lean の `outerValues?`・`outerType` と同じ扱いにする。Lean が断るなら断る。断るときは利用者向けの誤りにする。
  - (4) 所見 4・5: 直接の流れを、型の一致ではなく出どころの式のノード（その呼び出し自身）で見分ける。値の項の局所が呼び出しの文脈に無いときは、元の文脈と閉じた型を使う。
  - (5) 所見 6: 合流の表を変数から引く形にし、合流は内側から一巡で決める。後戻りのたびに全ての合流を回さない。
  - (6) 所見 7: match の合流の含意は、最初の腕の文脈ではなく、腕の前の文脈で判定する。
  - (7) 所見 8: 狭い E0401 の表示を、違いが読める形にする。引数の名前で篩を表示するか、注記を足す。内部の番号は出さない。
  - (8) 所見 10: ブロックの局所が閉じた型から漏れる形（`bind r <- block bind x <- 5; pick(a: 0, b: x) end block` の後の `needPositive(n: r)`。`r10b/rv-c-probes/` の `a03`・`a04`・`a07`）を、終了状態 3 にしない。閉じた型がブロックの外に無い局所を読むときは、その層を共変の位置なら除き、逆変・不変の位置なら断る（手順 (3) と同じ規則）。.21 の取り込みの後も終了状態 3 のままであることを、取りまとめが確かめた。
- 完了条件:
  - 所見 1〜5 の再現の入力（RV-R10b.C に書いた形と、`r10b/rv-c-probes/` の該当の入力）を試験にする。各試験の受理・拒否は、Lean の規則で決める。
    - 断るべき形は E0474 などの利用者向けの誤りで断る。終了状態 3 にしない。
    - 受理すべき形は受理する。
    - 群 C の前の版で受理していた形を落とさない。
  - 試験の名前は `typeck::tests::refine_check::partial_hole_refinement_reading_fixed_argument_is_checked`、`partial_fixed_refinement_reading_hole_is_not_internal`、`contravariant_slot_in_closed_result_is_not_dropped`、`bound_dependent_result_flows_to_expected_type`、`generic_constructor_with_dependent_call_under_expected_type` とする。
  - 所見 6 の性能: else if の 800 段（篩なし）と 400 段（篩付き）、match の 400 腕の時間とメモリを、.19 の版と比べて results.md に書く。退行が数倍以内に収まること。
  - 所見 7: match の guard の事実を使う形の試験は .29 で足す。この単位では、文脈を腕の前に移したことを確かめる試験を足す。
  - 群 C の各単位の完了条件の試験と、反例の台本（`misses=0`）を保つ。
  - `desugar_export`・`coverage_export` を別に一度実行し、書き出しが変わらないことを確かめる。部分適用の穴でない式の評価の回数（P5）を、実行の試験で確かめる。
- 起こりやすい弱め方（書かない）:
  - 落ちる層を、狭める側だと説明して残す。
  - 終了状態 3 を E0401 で隠すだけにする。
  - 断るべき形の試験で、別の理由の拒否に頼る。
- 依存: .20。.21 の取り込みの後に起動する（同じ作業木を使うため）。見込み: 2〜4 時間。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`。

### R10b.20b 群 C の後の性能の退行を直す（性能 short の退行の疑い 8 件。設計者の決定で足した）

- 目的: 群 C の後の性能 short（`tools/bench/results/2026-11-15-9842ebe0-comparison/`。R10b の開始 `35f7b097b` と `9842ebe01` の比較）の退行の疑い 8 件の原因を直す。
  - 退行の疑い: `interval-http-256`（0.037 秒→3.73 秒）・`interval-http-64`・`classes-300`（2.4 倍）・`interval-range-256`（2.3 倍）・`interval-range-64`・`interval-flow-256`・`higher-0-300`・`higher-1-300`（1.4 倍）。
- 取りまとめの調べ: 各単位の取り込みの後の debug の版で、`interval-http-256` の検査の時間を測った。
  - 時間は .23 で 0.21 秒、.15 で 5.11 秒、.15L で 7.92 秒、.20 で 9.33 秒、.20a で 11.88 秒だった。
  - 入力を 4 倍にすると時間は約 13.5 倍になり、二乗で育つ。
  - `classes-300` と `range-256` は、.15 で 2.5〜3 倍になり、.20a でもう一段遅くなった。
  - 主な原因の見当: `src/typeck/records.rs` の 135 行付近で、record の欄の `Arg` の節を値の文脈へ積んだ後、record の式を出るときに文脈を戻していない。record を書くたびに、後の全ての義務の前提が欄の数だけ育つ。呼び出しの引数（`calls.rs` の `saved_context`）とリストの要素（.15 の差し戻しで直した）は戻している。
- 読むもの: 性能 short の記録、`r10b/r10b.15/results.md` 第9.2節（リストの要素の文脈の直し）、`src/typeck/records.rs`・`calls.rs`（`saved_context`）・`generate.rs`（`list`）・`context.rs`（`obligation_context`・`relevant_out_context`・`close_call_results`・`collect_part_closings`）。
- 触るファイル: `src/typeck/records.rs`、`src/typeck/context.rs`、`src/typeck/generate.rs`、`src/typeck/tests/refine_check.rs`。原因が他にあれば、そのファイル。
- 手順:
  - (1) record の欄の `Arg` の節を、record の式の後の文脈に残さない。欄 `j` の義務の文脈は、record より前の文脈と自分の `Arg` の節だけにする（.15 のリストの要素と同じ形）。前提を減らすことは、受理を狭める側にだけ働く。
  - (2) .15L・.20・.20a で遅くなった分の原因を調べる。義務ごとに全ての合流・閉じた型・束縛を辿る処理があれば、表から引く形にする。直さないものは理由を results.md に書く。
  - (3) 性能 short の 8 件の入力を、取りまとめの置き場の参照用の実行ファイルで測る。比べる版は `benitoite-23`（群 C の前）と `benitoite-20a`（この単位の基準）で、この単位の版と並べる。入力は `target/bench/compare/inputs/<名前>/*/main.bnt`（取りまとめが `<scratchpad>/perf/` に写した `http256.bnt`・`http64.bnt`・`classes300.bnt`・`range256.bnt`）である。
- 完了条件:
  - `typeck::tests::refine_check::record_fields_do_not_grow_later_contexts`: record の後の束縛の義務の文脈に、その record の欄の `Arg` の節が無いことを確かめる。
  - 上の 4 本の入力の検査の時間が、群 C の前の版の数倍以内に収まること（debug の版で測る）。測った値を results.md に書く。
  - 群 C の各単位の完了条件と、反例の台本（`misses=0`）を保つ。
  - 群 C のレビューの探り（`r10b/rv-c-probes/`・`rv-c2-probes/`・`rv-c3-probes/`）の受理・拒否が、この単位の基準の版と変わらないこと。台本は `rv-c-probes/run.sh`、`VERS="20a <この単位の版>"` で比べる。
- 起こりやすい弱め方（書かない）:
  - 義務を省いて速くする。
  - 文脈の前提を落として、受理を広げる。前提を落とすのは狭める側だけにする。
- 依存: .20a。見込み: 60〜120 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`。

## 群 D: 式の形

### R10b.21 ラムダの自己契約と Fn/Var の共有の点検

- 目的: ラムダの値の型が期待する関数型との比較（`(Fn, Var)` の共有と、.13 の後の `(Fn, Fn)`）で決まるとき、(a) 本体の末尾の値と `return` から結果型への義務が残ること、(b) 期待の引数の篩がラムダの引数の型になり本体の事実になること、(c) 結果型の篩が `Equal` で出どころの値の型へ移って義務が自明になる経路が無いこと、を確かめて直す。
- 読むもの: `src/typeck/solve.rs` の `flow_inner` の `(Fn, Var)`、`src/typeck/generate.rs` の `lambda`・`lambda_result`・`block`、`S/Rules.lean` の `E_Lam`、`S/CheckInfer.lean` のラムダの腕。
- 触るファイル: `src/typeck/generate.rs`、`src/typeck/solve.rs`（必要なときだけ）、`src/typeck/tests/refine_check.rs`。
- 完了条件: `typeck::tests::refine_check::lambda_parameter_gets_expected_refinement`、`typeck::tests::refine_check::lambda_result_obligation_is_not_refl`（R10a の反例 `c16_lambda_ret_unannot`・`f08_neg_top_return_lambda_unannot`）、`typeck::tests::refine_check::function_value_flow_uses_f3`。
- 起こりやすい弱め方（書かない）: 期待の結果型をラムダの本体の型と `equal` で結んで義務を自明にする。
- 依存: .20。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`。

- 取りまとめが足した（R10b.14 の取り込みの探り、2026-11-15）: 依存する結果型を書いたラムダ（`lambda(x: Integer) -> Integer{v | x <= v} return x end lambda`）を、同じ形の関数型の引数（`hof(f: ...)`）や注釈付きの束縛（`bind h: function(x: Integer) -> Integer{v | x <= v} <- lambda ...`）へ流す形が、.14 の版で終了状態 3（`UnboundVar(Local)`）になる。`typeck::tests::refinement::sweep_counterexamples_use_lean_decisions` の「lambda result reads parameter in higher-order argument」の行も `Expected::Internal` で記録している。この単位の完了条件に、二つの形の受理（Lean の `E_Lam`）と、その行の期待を受理へ戻すことを足す。

### R10b.22 ラムダの中の開いた範囲の組み込みを推論した効果で検査する

- 目的: `uses` を書かないラムダの中の開いた範囲の組み込みを、解いた後のラムダの潜在エフェクトで検査する（J-R10b-4 の案 A）。解けない変数が残るなら今と同じ E0519。
- 読むもの: `r10a/r10a-stage-fix/results.md` 第11.4節、`src/typeck/generate.rs` の `lambda_result` の `pending_lambda_opens`、`src/typeck/scoped_calls.rs` の `open_effects_covered`、`S/Rules.lean` の `E_Lam`。
- 触るファイル: `src/typeck/generate.rs`、`src/typeck/context.rs`、`src/typeck/solve.rs`、`src/typeck/tests/refinement.rs`。
- 完了条件: `typeck::tests::refinement::unannotated_lambda_open_range_uses_inferred_effect`、`typeck::tests::refinement::unannotated_lambda_open_range_escaping_is_rejected`、`typeck::tests::refinement::unresolved_lambda_effect_is_rejected`、既存の `open_range_lambda_effect_reaches_function_type` が通る。
- 起こりやすい弱め方（書かない）: 解けない効果を覆われたとみなす。検査を外す。
- 依存: .21。見込み: 45〜75 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refinement` と `cargo test -p benitoite --test scoped_calls`。

### R10b.23 定数の篩型

- 目的: 定数の宣言の型の篩（`const c: Integer{v | true} = 1`、`const c: List[Integer{v | 0 < v}] = []`。今は処理系の不具合）を、Lean の `E_Const`（局所を全て隠した文脈で宣言の型として型付ける）で受ける。定数の値の流れを `Equal` から `flow` にする。
- 読むもの: `S/Rules.lean` の `E_Const`、`S/CheckInfer.lean` の定数の腕（`coerceExpr` に空の文脈）、`src/typeck/consts.rs`、`src/typeck/decls.rs` の定数の型の変換と `refined_type`。
- 触るファイル: `src/typeck/consts.rs`、`src/typeck/decls.rs`、`src/typeck/tests/refine_check.rs`。
- 手順: (1) 定数の型の変換に空の値の文脈を渡す。(2) 定数の値は `flow`（値の項を持つ。第3節の表）で宣言の型へ流れ、根の節 `Fact(Pred::True)` だけの文脈で判定する。(3) 定数を使う位置の型は宣言の型。
- 完了条件: `typeck::tests::refine_check::refined_constant_is_decided`（受理・`const c: Integer{v | 0 < v} = 0` の E0474・使う位置で篩を事実にする形）。
- 起こりやすい弱め方（書かない）: 定数の値から型を強める。`equal` のまま残す。
- 依存: .13。見込み: 30〜60 分。途中の検査: 同上。

### R10b.24 値の位置の Equal を流れへ

- 目的: 値の流れを `Equal` で結ぶ残りの箇所（record の更新の元）を `flow` にし、値の位置の `equal(` の呼び出しを全て棚卸しして表を results.md に置く（P3）。
- 読むもの: `r10a/r10a-stage-fix/results.md` 第10.3節（D3 の箇所の表 18 行）、`src/typeck/records.rs` の `expr`、`grep -rn 'equal(' src/typeck`。
- 触るファイル: `src/typeck/records.rs`、`src/typeck/tests/refine_check.rs`。
- 手順: (1) 棚卸しの表は「値の位置か」「篩が行き先から出どころへ移りうるか」「処置」の三列。(2) 値の位置の `Equal` は `flow` へ替える。(3) パターン・関数の形の比較の `Equal` は替えない。
- 完了条件: `typeck::tests::refine_check::record_update_base_flow_keeps_obligation`（篩を持たない record の更新で、元の値の型が行き先の型へ `Equal` で結ばれないことを、元の型の欄の篩が残る形で確かめる。全体の篩を持つ record の更新は .26）、棚卸しの表。
- 起こりやすい弱め方（書かない）: 表の「移りうる」行を処置しないまま残す。
- 依存: .23。見込み: 45〜75 分。途中の検査: 同上。

### R10b.25 try・or return・or die・mapError の期待型

- 目的: O068 を閉じる。try の対象の型の篩、Result の誤りの型の比較（Lean の `E_TryResult` は誤りの型の同一を求める）、`or return`・`or die`・`Result.mapError` を通した期待型が、内側の Result の注釈を常に要求せず、一意に決まれば受理し、最後まで決まらなければ今の符号で注釈を求めることを確かめて直す。Lean に `or return` と `mapError` の規則は無い（`mapError` は通常の関数）ので、通常の呼び出しと try の規則の合成として扱う。
- 読むもの: `S/Rules.lean` の `E_TryResult`・`E_TryOption`・`E_TryResultDie*`・`E_TryOptionDie*`、`S/CheckInfer.lean` の try の腕（`se.type.core` へ寄せる）、`src/typeck/effects/special.rs` の `solve_try`。
- 触るファイル: `src/typeck/effects/special.rs`、`src/typeck/tests/refine_check.rs`。
- 完了条件: `typeck::tests::refine_check::try_expected_types_follow_o068`（表の形。各行の受理・拒否と、注釈を求める行）。
- 起こりやすい弱め方（書かない）: 誤りの型の篩を忘れて比べる。決まらない期待型を勝手に決める。
- 依存: .16。見込み: 45〜75 分。途中の検査: 同上。

### R10b.26 record の構築と更新の義務

- 目的: 全体の篩を持つ record の構築と更新（`record refinement obligation reached type checking`）を、Lean の `E_RecordRefined`・`E_RecordUpdateRefined` の義務にする。
- 読むもの: `S/Rules.lean` の `E_RecordRefined`・`E_RecordUpdate`・`E_RecordUpdateRefined`、`S/Basic.lean` の `RecordDecl.refinement`・`fieldBase`・`fieldEnv`、`src/typeck/records.rs`、`src/typeck/generate.rs` の record の構成子を値にする箇所。
- 触るファイル: `src/typeck/records.rs`、`src/typeck/generate.rs`、`src/typeck/tests/refine_check.rs`。
- 手順: (1) 欄の値のスロット（`ValueCtxEntry::Arg`、ノードは record の式のノード）は .15 で作ってある。全体の篩の自己を、そのスロットを欄の項とする `Term::DataValue` にする。(2) 欄ごとの篩は欄ごとの義務。(3) 更新は元を先に評価し、残す欄を元の値の欄の観測で束縛してから全体の篩を確かめ直す。元の値の全体の篩を事実として使わない（Lean と同じ）。(4) 構成子を値として使う形は依存する結果を持つ関数型にする。
- 完了条件: `typeck::tests::refine_check::refined_record_construction_is_decided`、`typeck::tests::refine_check::refined_record_update_rechecks_whole`、`grep -rn 'record refinement obligation reached' src/typeck` が 0。
- 起こりやすい弱め方（書かない）: 欄の篩だけを確かめて全体の篩を飛ばす。
- 依存: .15・.24。見込み: 60〜90 分。途中の検査: 同上と `cargo test -p benitoite --test declarations`。

### R10b.27 data の構成子の欄の篩と、implement の対象の篩

- 目的: (a) data の構成子の欄の型に篩を書く形を、Lean の `ConDecl.Scoped`（欄の型は自己だけを参照する）で受け、構築は欄ごとの引数の義務、照合は束縛の型の事実（.31）にする。(b) `implement` の対象の型引数の篩（J-R10b-7）。案 A のときは、基の型の実装（`implement Show[Integer]`）が篩型の値の制約（`Show[Integer{v | 0 < v}]`）の辞書として選ばれるかを、処理系と Lean の `SatAll`（正規化した型を読む）で確かめ、結果を試験に固定して results.md に書く（選ばれないなら J-R10b-7 の実用への影響として .39 に入れる）。
- 読むもの: `L/ProgramWellFormed.lean` の `ConDecl.Scoped`・`ImplDecl.Scoped`、`S/Rules.lean` の `E_ConCall`、`src/typeck/decls.rs` の `refined_type` と構成子の欄の型の変換。
- 触るファイル: `src/typeck/decls.rs`、`src/typeck/tests/refine_check.rs`、J-R10b-7 の案 A なら `src/diag/codes.rs`（E0476）。
- 完了条件: `typeck::tests::refine_check::constructor_field_refinement_is_decided`、`typeck::tests::refine_check::constructor_field_cannot_refer_to_other_fields`、`typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7`。`grep -rn 'refined type reached type checking' src/typeck` が 0（定数は .23、構成子の欄と implement はこの単位で値の文脈を持つ）。
- 起こりやすい弱め方（書かない）: 欄の篩を消して受ける。
- 依存: .23。見込み: 45〜75 分。途中の検査: 同上と `cargo test -p benitoite --test declarations`。

### R10b.28 判定の関数と取得関数

- 目的: (a) 生成判定関数（tester）を値として使う形、結果を `not`・`and`・`=`・`match`・`Option.Some`・リストで使う形を、Lean の `E_Fun` と .12・.16・.20 の規則で型付ける。(b) 取得関数の結果型に欄の関係の篩を付ける（Lean の `accessorRet`。型検査の側。J-R10b-8）。
- 読むもの: `S/Basic.lean` の `testerDecl`・`testerPred`・`accessorRet`・`accessorPred`・`accessorObserved`、`S/Rules.lean` の `E_Fun`・`E_PredicateCall`、`r10a/r10a.31/correspondence.md` 第5.1節、`src/typeck/decls.rs` の tester と取得関数の型。
- 触るファイル: `src/typeck/decls.rs`、`src/typeck/generate.rs`、`src/typeck/tests/refine_check.rs`。
- 完了条件: `typeck::tests::refine_check::tester_value_and_results_are_typed`（R10a の一覧の五つの形）、`typeck::tests::refine_check::accessor_result_has_field_relation`（`Pair.left` の結果型の述語が Lean の `accessorPred` と同じ形）。
- 依存: .16・.20。見込み: 60〜90 分。途中の検査: 同上。

### R10b.28a 群 D のレビューの処置（RV-R10b.D の所見1〜7。取りまとめが足した）

- 目的: 群 D のレビュー（`改造/reviews/RV-R10b.D.md`）が見つけた問題（所見 1〜7）を直す。
  - P1 の違反（所見 1）。record の欄の型で、頂上でない位置（関数型の引数・`List`・`Option`・`Reference` の中）の篩が前の欄を参照する形を受理する。実行すると宣言の契約を破る（`need got -1000`）。
  - 手数の上限 E0475 に当たる狭さ 2 件（所見 2・3）。所見 3 は .25 の退行である。
  - 処理系の不具合（終了状態 3）2 件（所見 4・5）。
  - 全体の篩を持つ record を束縛してから照合・分解する形の E0401（所見 6）。
  - 診断の表示（所見 7）。
- 読むもの:
  - RV-R10b.D の全文と、探りの入力 `r10b/rv-d-probes/`（台本 `r10b/rv-c-probes/run.sh` で版を並べて走らせられる）。
  - `r10b/r10b.25/`〜`r10b/r10b.28/` の results.md。
  - Lean の `S/CheckOpen.lean`（構築・更新・構成子の前提 `cd.args.all (CheckFormation.wfTy q.formation 0 cd.ntys 0)`）、`S/Rules.lean` の `E_Record`・`E_RecordRefined`・`E_RecordUpdate`・`E_ConCall`・`E_ConValue`、`RecordDecl.conDecl`・`fieldBase`、`Context.lean` の `Ty.WF`、`S/Patterns.lean` の `PatTy.P_Refined`。
- 触るファイル: `src/typeck/decls.rs`、`src/typeck/records.rs`、`src/typeck/calls.rs`、`src/typeck/generate.rs`、`src/typeck/context.rs`、`src/typeck/refine_ctx.rs`、`src/typeck/tests/refine_check.rs`。診断の表示を直すなら、`src/diag/` の該当の箇所。新しい符号が要るなら、`src/diag/codes.rs` の表の空いている次の番号（E0480）を使い、`gen_skill` で同梱の Skill の診断の文書を作り直す。
- 手順:
  - (1) 所見 1: `check_record` で、欄の篩が前の欄を参照してよいのを、頂上の層（全体の篩へ移す層）だけにする。内側の位置（関数型の引数・結果、型引数、`Reference` など）からの参照は、利用者向けの誤りで断る。Lean の `wfTy 0` と同じ条件である。宣言で断るので、構築・更新・照合・構成子の値の全てで、その形の値が作られなくなる。照合の束縛（`records.rs` の `pattern`）で、文脈に無い欄の束縛を読む層を逆変・不変の位置で除いている箇所も、群 C の位置ごとの規則（`r10b/r10b.20a/results.md` 第6節）に揃える。
  - (2) 所見 2: 全体の篩の義務を、連言の葉ごとに分けて判定し、各葉の文脈をその葉が読むスロットに絞る。全ての葉が `Proved` のときだけ受理する（P2）。
  - (3) 所見 3: 行き先に篩の無い流れで、別名の連鎖を前提に持つ問い合わせが走らないようにする。構成子の待ちを行き先に篩がある流れに限るか、行き先に篩の無い共変の位置の葉を問い合わせずに受理する。`.25` の探り（`r10b/r10b.25/probes/`）の結果を保つ。
  - (4) 所見 4: ラムダの本体の値の文脈の根に、外の呼び出しの引数の `Arg` の節を置く（Lean の `E_CallDirect` の `bindParams` の下で型付けるのと同じ）。できないなら E0474 で断る。処理系の不具合にしない。
  - (5) 所見 5: 篩付きの結果の義務の文脈の型変数が未確定のときは、E0407 で注釈を求めるか、影響の無い型引数を既定の型にする。.19〜.21 の版が受理していた `Opt.isSome(Opt.None)` を落とさないこと（受理を保てないなら理由を書く）。
  - (6) 所見 6: 照合する値の型が型変数のときも `P_Refined`（頂上の篩を落としてパターンを型付ける）を使う。`bind` の分解のパターンにも同じ規則を当てる。
  - (7) 所見 7: 診断に `#番号` の内部の参照を出さない。結果型の全体の篩は表示を省き、欄の観測は利用者が読める形（`W.n(value)` など）で表示する。
- 完了条件:
  - 所見 1〜7 の再現の入力（RV-R10b.D に書いた形と、`r10b/rv-d-probes/` の該当の入力）を試験にする。各試験の受理・拒否は、Lean の規則で決める。
    - 断るべき形は、利用者向けの誤りで断る。終了状態 3 にしない。所見 1 の形は `run` でも契約を破る出力を出さない（宣言の検査で断る）。
    - 受理すべき形は受理する。群 D の前の版で受理していた形を落とさない。
  - 試験の名前は `typeck::tests::refine_check::record_field_inner_refinement_cannot_read_earlier_fields`、`whole_record_obligation_splits_conjuncts`、`alias_chain_into_generic_constructor_is_not_exhausted`、`lambda_against_dependent_parameter_is_not_internal`、`generic_tester_on_unresolved_constructor_is_not_internal`、`refined_record_binding_matches_with_p_refined`、`record_field_references_are_not_shown_in_diagnostics` とする。
  - `r10b/r10b.24/probes/`〜`r10b/r10b.28/probes/` と `r10b/rv-d-probes/` の結果を取り込み前の版と比べ、変わった入力と理由を results.md に書く。反例の台本は `misses=0` を保つ。
  - `desugar_export`・`coverage_export` を別に一度実行し、書き出しが変わらないことを確かめる。
- 起こりやすい弱め方（書かない）:
  - 所見 1 を、照合や構築の側だけで断って、宣言を通す（更新・構成子の値・別の経路が残る）。
  - 終了状態 3 を E0401 で隠すだけにする。
  - 断るべき形の試験で、別の理由の拒否に頼る。
  - 待ちの集合をさらに形ごとに広げる（.25 の三回の差し戻しの原因。RV-R10b.D の設計の整理）。
- 依存: .28。.29 と並行して、Lean の作業木（`../Benitoite-r10b-lean`）で走らせる。取り込みは .29 より先に行う。見込み: 2〜4 時間。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check` と `cargo test -p benitoite --test declarations`。

### R10b.28b 群 D の処置の確認の残り（RV-R10b.D の「処置の確認」の N1〜N4。取りまとめが足した）

- 目的: .28a の処置の確認が見つけた問題を直す。
  - 終了状態 3 の 2 件（N1・N2）。.28a の所見 4 の完了条件「終了状態 3 にしない」の残りである。
  - 診断の重複（N3）と、表示を省いたために比べる二つの型が同じ文字列になる形（N4）。
- 読むもの: `改造/reviews/RV-R10b.D.md` の「処置の確認」、探りの入力 `r10b/rv-d2-probes/`（台本 `r10b/rv-c-probes/run.sh`）、`r10b/r10b.28a/results.md`、`r10b/r10b.29/results.md`。
- 触るファイル: `src/typeck/context.rs`、`src/typeck/calls.rs`、`src/typeck/records.rs`、`src/types/mod.rs`、`src/typeck/tests/refine_check.rs`。
- 手順:
  - (1) N1: `relevant_out_context` の閉包で、残す `Binding` の型と `Fact` の述語が参照する引数のスロットも集め、その `Arg` の節を残す。前提を足すだけで、受理を広げない（P2）。.29 の分岐の事実の節が引数のスロットを読む形も同じく直す。
  - (2) N2: パイプの左辺を挿入した呼び出しでは、左辺の型で位置 0 の `Arg` を積み、後の引数の型付けの文脈に置く。呼び出しの後は外す（.20b の扱い）。
  - (3) N3: 全体の篩の葉が落ちたときの診断を、同じ位置・同じ文で葉の数だけ並べない。落ちた葉を一つの診断にまとめて注記で列挙するか、葉が読む欄の引数の位置を主の位置にする。
  - (4) N4: 関数型の中の値の番号は引数の名前に、構成子の値の結果の篩は欄の名前に写して表示する。名前を引けない番号（局所・引数のスロット）だけを省く。`#番号` を出さない（.28a の所見 7）を保つ。
- 完了条件:
  - 試験 `typeck::tests::refine_check::lambda_against_dependent_parameter_is_not_internal` に、N1（k37・m04・k17 の形）と N2（e06・e07 の形）の行を足す。受理・拒否は Lean の規則で決め、どの行も終了状態 3 にしない。
  - 試験 `typeck::tests::refine_check::whole_record_obligation_splits_conjuncts` に、N3 の形（c16）の診断の数と位置の行を足す。
  - 試験 `typeck::tests::refine_check::record_field_references_are_not_shown_in_diagnostics` に、N4 の形（h10）で expected と found の表示が違う行を足す。
  - `r10b/rv-d2-probes/` の 190 本と `r10b/rv-d-probes/`、`r10b/r10b.24/probes/`〜`r10b/r10b.29/probes/`・`r10b/r10b.28a/probes/` の結果を取り込み前の版と比べ、変わった入力と理由を results.md に書く。`rv-d2-probes` で終了状態 3 になる入力を 0 にする（`r10b.26/probes/phantom_param.bnt` は既知の形として残してよい）。反例の台本は `misses=0` を保つ。
  - `desugar_export`・`coverage_export` を別に一度実行する。
- 起こりやすい弱め方（書かない）:
  - 終了状態 3 を E0401 で隠すだけにする。
  - 前提の絞りを外して全ての節を残す（性能の退行。.20b の原因）。
- 依存: .28a、.29。.30 と並行して、Lean の作業木（`../Benitoite-r10b-lean`）で走らせる。見込み: 60〜120 分。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`。

### R10b.28c 定数の連鎖の確保の退行（`call_allocations`。設計者の決定で足した）

- 目的: 性能の関門の試験 `tests/call_allocations.rs` の `long_constant_chain_has_bounded_check_allocations` と `repeated_constant_diagnostics_share_bounded_origin_work` を、再び通す。二つの試験は、R10a の段末の処置（`e6d61133f`、2026-11-11）から落ちている。
  - 取りまとめが二分探索で絞った結果、退行は `a7fccee47`（R10a の段末の処置の 2 回目「全ての値の流れに篩の義務」）で入った。
  - 2 万個の `String` の定数の連鎖の確保は、510.9 MB から 702.9 MB に増えた。上限は 512 MiB である。時間は変わらない（約 8.7 秒）。
  - 定数の数を変えて測ると、確保は定数の数に比例し、定数一つあたり約 22.8 KB が約 32.4 KB に増えた（2,500・5,000・10,000・20,000 個で、前は 111.5・173.0・296.0・510.9 MB、後は 135.7・221.1・392.2・703.0 MB）。二乗の退行ではなく、定数ごとの余分な確保である。
  - 原因の候補: `a7fccee47` は `typeck/consts.rs` で、定数ごとに値の文脈（`push_value_context`）と篩の義務（今は `flow_with_reason_value`）を作るようにした。宣言の型が篩を持たない定数でも、義務と判定の仕組みを通る。
- 読むもの: `crates/benitoite/tests/call_allocations.rs`、`git show a7fccee47 -- crates/benitoite/src`（特に `typeck/consts.rs`・`typeck/generate.rs`・`typeck/solve.rs`・`typeck/context.rs`）、`src/typeck/refine_check.rs` の判定の入口、`改造/r10b/detail.md` 第2.1節（P1〜P5）。
- 触るファイル: `src/typeck/consts.rs`、`src/typeck/context.rs`、`src/typeck/solve.rs`、`src/typeck/generate.rs`、`src/typeck/refine_check.rs` のうち、原因の箇所。試験は `tests/call_allocations.rs` を変えない（上限を緩めない）。
- 手順:
  - (1) 定数一つあたりの余分な確保の出どころを特定する。定数の数を変えた測定と、義務・文脈・判定の各段を通る回数の計数で確かめ、results.md に書く。
  - (2) 確保を減らす。義務を省くのは、省いても判定の結果が変わらないと示せる場合に限る。例えば、行き先も出どころも篩・範囲・効果の範囲を持たず、分解しても葉が出ない流れである（P1・P4。不変の位置・逆変の位置・効果を省かない）。文脈や義務を作るなら、写しを作らずに共有するなど、受理を変えない直し方を優先する。
  - (3) 定数の値の篩の義務（R10a で足した、篩の位置への流れを見落とさない検査）を弱めない。宣言の型が篩を持つ定数（`const c: Integer{v | 0 < v} = 0`）は今までどおり E0474 で断る。
- 完了条件:
  - `cargo test -p benitoite --test call_allocations` の 3 件が通る（上限は変えない）。
  - 2,500・5,000・10,000・20,000 個の定数の連鎖の確保と時間を、取り込み前の版と比べて results.md に書く。
  - `r10b/r10b.23/`（定数の篩型）の試験と、`r10b/rv-c-probes/`〜`r10b/rv-d2-probes/`・`r10b/r10b.24/probes/`〜`r10b/r10b.29/probes/`・`r10b/r10b.28a/probes/`・`r10b/r10b.28b/probes/` の結果を変えない（変わるなら理由を書く）。反例の台本は `misses=0` を保つ。
- 起こりやすい弱め方（書かない）: 上限を緩める。篩を持つ定数の義務まで省く。不変の位置の比較を省く。
- 依存: .28b。.30 の差し戻しと並行して、Lean の作業木（`../Benitoite-r10b-lean`）で走らせる。見込み: 60〜120 分（原因の特定を含む。確かめていない）。途中の検査: `cargo test -p benitoite --test call_allocations` と `cargo test -p benitoite --lib typeck::consts`。
- 定数の連鎖の時間が定数の数の二乗に近く伸びること（1 万個で約 2.8 秒、2 万個で約 8.6 秒）は、R10a より前からある別の問題である。この単位では扱わない（取りまとめが docs/todo の TODO-028 の子にするかを決める）。

## 群 E: 分岐・照合・return・範囲の残り

### R10b.29 if・else if・guard・and・or の事実

- 目的: Lean の `branchFacts`（条件の型が `{Bool | p}` のとき、真の枝に `p.open true`、偽の枝に `p.open false`）と `E_And`・`E_Or` を、値の文脈の `Fact` で実装する。`if … return` の後の文には事実を足さない（`B_Seq`）。条件の型が篩を持つ形は、篩を持つ Bool の局所、判定の関数の呼び出し（.28）、.16 の結果である。比較の結果は .30。
- 読むもの: signatures.md 第10節、`S/CheckInfer.lean` の `branchFacts`・`boolHints`、`S/Rules.lean` の `E_If`・`E_ElseIf`・`E_IfOnly`・`E_And`・`E_Or`・`B_Seq`。
- 触るファイル: `src/typeck/refine_ctx.rs`、`src/typeck/generate.rs`、ガードを型付ける箇所、`src/typeck/context.rs`（確定した条件の型から事実の述語を作る写し。R8）、`src/typeck/tests/refine_check.rs`。
- 手順: (1) 条件の型は解く前に決まらないことがあるので、事実の節は条件の型の変数を持つ形で積み、`finish_refine_obligations` で確定した型から述語を作る。(2) 条件の型の基の Bool の上の全ての頂上の層を `Ty.refinementPredicates` と同じく内側から連言の原子へ分け、真の枝に `p.open true`、偽の枝に `p.open false` を足す。Bool でない核からは作らない。guard では全ての原子の連言を true で開く（Lean の計画（`r10b/lean/plan.md`） 第7.2.6節。RV-L-R10b.a の所見1 の処置で取りまとめが直した）。(3) 足した事実を使う義務は、通常の判定の手続きで全ての葉が `Proved` になったときだけ受理する（P2）。`unknown`・予算切れ・不正な証明書を事実の根拠にしない。事実を作ることと、型付けの根拠にすることを分ける。(4) 判定の関数の結果の形（`(self = true ∧ 0 < x) ∨ (self = false ∧ ¬(0 < x))`）を開いた事実から `0 < x` を要する義務は、Lean の既定の証明の生成では閉じないことがある（Lean の結果の `A2L-conditional-limit`）。処理系がこの形を受理するのは、受理の根拠になる証明書を Lean の検査器で照らせることを確かめたときだけとする。照らせない形は断る（Lean より広い受理を既知の差として残さない。P1）。
- 完了条件: `typeck::tests::refine_check::branch_facts_follow_lean`（条件が `{Bool | p}` の局所・判定の関数の呼び出し・篩の無い Bool の三行）、`typeck::tests::refine_check::short_circuit_facts`、`typeck::tests::refine_check::if_return_adds_no_fact_to_rest`、`typeck::tests::refine_check::bool_layers_follow_lean`（Lean の N1 の例 `S.LetBindingCases.bool_layers`・`guard_layers` に当たる形。篩付きの Bool の別名の後の真偽の枝と、入れ子と一層の guard）、`typeck::tests::refine_check::predicate_function_fact_follows_lean`（上の (4) の形の判定が Lean と同じ）。
- 依存: .28、.15L（N1 の例）、L-R10b.a。見込み: 60〜90 分。途中の検査: 同上。

### R10b.30 比較・算術・負号の結果の篩（J-R10b-1b の案 A のときだけ）

- 目的: Lean の L-R10b.b（`E_Binary`・`E_Neg` と推論の変更）と同じ形を処理系に作る。値の式の被演算子の関係を保ち、比較・算術・負号の結果の篩を Lean の新しい規則の範囲で外へ残す。`if x > 0` の真の枝で `0 < x` を事実にする。
- 読むもの: L-R10b.b の取り込みの記録（Lean の新しい規則と推論の定義名）、`src/typeck/generate.rs` の `binary_constraints`・`base_result`・`unary`。
- 触るファイル: `src/typeck/generate.rs`、`src/typeck/refine_ctx.rs`、`src/typeck/tests/refine_check.rs`、`docs/…/r10b/sweep/expected.tsv`。
- 完了条件: `typeck::tests::refine_check::comparison_condition_gives_branch_fact`（`if x > 0 { needPositive(x) }` の受理と、else の枝での拒否）、`typeck::tests::refine_check::arithmetic_result_relation_follows_lean`（`let y: Integer{v | v > x} = x + 1` の行と、幅の溢れの Stop を区別する行）、`typeck::tests::refine_check::float_comparison_follows_lean`（NaN の行）。
- 起こりやすい弱め方（書かない）: Lean の新しい規則の範囲の外の演算子・型に篩を付ける。
- 依存: .29、L-R10b.b。見込み: 60〜90 分。途中の検査: 同上。
- L-R10b.b の全体のレビュー（RV-L-R10b.b の所見1）の申し送り（取りまとめが写した）: この単位の後 R50 までは、処理系の型検査が内部で精密名を選ぶ。そのため、比較から枝の事実や算術の関係を使う形（例: `if x > 0 then needPositive(n: x)`）を処理系が受理し、同じソースの旧名の書き出しを Lean が検査すると拒否する差が生じうる。この差を既知の差として扱う。この単位が新しく受理する形の試料と、全比較のコーパスの入力のうちこの差に当たるものを、入力と原因（旧名の書き出しでは精密な関係が無いこと）で期待値に固定して記録する。R50 の切り替えの後の全比較で差が消えることを確かめる。差の記録の無い不一致は失敗とする（Lean の計画 第7.2.12節）。

### R10b.31 match の腕の事実と腕の束縛の文脈

- 目的: Lean の `HasArmsQ` を実装する。全ての match の対象に新しい値の文脈の節（対象のスロット。signatures.md 第2節）を設け、その節から事実を作る（外側の局所との同一性は Lean と同じく使わない）。各腕に構成子の判定（`pathFacts`）・欄の関係（`fieldFacts`。signatures.md 第10節の表、Lean の `fieldRelation`・`FieldLink.Valid`）・ガードの `q.open true`、後の腕に前のガードの無い腕の `excludedTests` を足す。腕のガードと本体は対象の束縛の下で読む（L70 の申し送り #5）。`C_Match` の `Ty.Declared` を一致させる（申し送り #7）。ハンドラの節の引数とリストのパターンの残りの束縛を値の文脈へ積む。
- 読むもの: `S/Rules.lean` の `HasArmsQ`・`E_Match`・`scrutObs`、`S/CheckInfer.lean` の `.matchE` の腕、`L/FieldRelationSyntax.lean` の `fieldRelation`、`L/FieldFacts.lean` の `FieldLink.Valid`、l70/stage-results.md の申し送り #5・#7、`src/typeck/generate.rs` の `match_expr`・`pattern`、`src/typeck/effects/handle.rs` の節の引数。
- 触るファイル: `src/typeck/refine_ctx.rs`、`src/typeck/generate.rs`、`src/typeck/patterns.rs`（読み出しだけ）、`src/typeck/effects/handle.rs`、`src/typeck/tests/refine_check.rs`。
- 完了条件: `typeck::tests::refine_check::match_arm_facts_follow_lean`（構成子・欄・ガード・前の腕の除外・呼び出しの結果を直接照合する対象の行）、`typeck::tests::refine_check::field_relations_follow_lean`（整数の等号・Character の比較の等号と `characterCode` の測度の等号（R7）・Float の NaN と ±0 の分類・String の二つの長さ・List と Map の測度・data の構成子の判定・複数の選択肢を持つパターンの行。Float に比較の等号だけを前提として足すと誤って受理する行を含む）、`typeck::tests::refine_check::handler_clause_parameters_enter_context`、`typeck::tests::refine_check::list_rest_pattern_enters_context`、`typeck::tests::refine_check::match_declared_type_agrees_with_c_match`。
- 起こりやすい弱め方（書かない）: ガードのある腕の否定を後の腕へ足す。欄の関係を全て等号にする。
- 依存: .29。見込み: 60〜120 分。超える理由: 四つの申し送りと欄の関係の表を一つの単位で閉じる。途中の検査: 同上と `cargo test -p benitoite --test vm_handlers`。

### R10b.32 網羅性に篩を使う

- 目的: O079。Lean の `initialDomain` が篩から認める四つの形（`{a | false}`、月の 1..12、`0 < len`、`len == n`）を、照合する式の型から網羅性の初期の領域へ写す。文脈の事実は読まない。unknown で腕を除かない。不可能な腕も名前・型・効果を検査する。
- 読むもの: `L/Coverage.lean` の `initialDomain`、`L/CoverageInitial.lean`、`L/CoverageRefinement.lean`、`S/CheckPatterns.lean` の `exhaustiveWithView`、`src/typeck/patterns.rs`・`src/typeck/pattern_ext.rs`。
- 触るファイル: `src/typeck/patterns.rs`、`src/typeck/pattern_ext.rs`、`src/typeck/tests/refine_check.rs`。
- 完了条件: `typeck::tests::refine_check::coverage_reads_four_refinement_shapes`、`typeck::tests::refine_check::impossible_arm_is_still_checked`。
- 依存: .13。見込み: 45〜75 分。途中の検査: `cargo test -p benitoite --lib typeck::`。

### R10b.33 return の篩と区間解析の境界

- 目的: (a) `return` の値の義務が .29・.31 の事実を使って判定されることを確かめる。(b) O090・O169 の R10b の分: 区間解析の共通の値の近似が、篩型を持つ型検査の出力の下でも Lean の `IntKind.ofType`（篩型を認めない）と同じ入力を読み、篩の事実と区間の結果を互いに入れないことを固定する（J-R10b-9）。
- 読むもの: `S/Rules.lean` の `E_ReturnTail`・`E_ReturnOther`、`formal/Benitoite/Interval/TypeAdapter.lean`、`src/typeck/interval/domain.rs`、`src/typeck/interval/flow.rs` の `Approx`・`returned`、decisions.md の D64・D65。
- 触るファイル: `src/typeck/tests/refine_check.rs`、`src/typeck/interval/` の試験（本体は変えない計画）。
- 完了条件: `typeck::tests::refine_check::return_uses_branch_facts`、`typeck::interval::tests::refined_values_follow_lean_type_adapter`、統合試験 `desugar_export` の区間の書き出しの行が変わらない。
- 依存: .31。見込み: 45〜75 分。途中の検査: `cargo test -p benitoite --lib typeck::interval` と `cargo test -p benitoite --test desugar_export`。

### R10b.34 範囲の残り

- 目的: (a) `uses File.Read`（`TOP`）を宣言した関数が範囲パラメータの値を開いた範囲の組み込みへ渡す形の E0519 が、Lean と同じ判定であることを試験で固定し、R10a の対応表の「Lean より狭い」の記録を直す（detail.md 第8節の J-R10b-5 の処分）。(b) match の腕の束縛と呼び出しの結果を開いた範囲の組み込みへ渡す形（E0519）を、O074 の規則で読み直す。(c) O165: 異なる起点の対象を、同じ実体に解決されても静的に同一視しないことを試験に固定する。
- 読むもの: `L/Atoms.lean` の `Atom.Covers`（固定の Top は範囲変数を覆わない）、`S/ClauseCoverage.lean`、`r10a/r10a-e-fix/results.md` 第10.6節、`r10a/r10a.31/correspondence.md` の `RangeSignature::admits_indices` の行、`src/typeck/scoped_calls.rs`。
- 触るファイル: `src/typeck/scoped_calls.rs`（(b) で必要なときだけ）、`src/typeck/scoped_calls_tests.rs`、`docs/…/r10b/r10b.34/results.md`（対応表の記録の直しの案。対応表そのものは .39 で直す）。
- 完了条件: `typeck::scoped_calls_tests::top_caller_with_range_variable_follows_lean`（E0519 のまま）、`typeck::scoped_calls_tests::match_binding_to_open_builtin_follows_o074`、`typeck::scoped_calls_tests::call_result_to_open_builtin_follows_o074`、`typeck::tests::refine_check::different_path_bases_are_not_identified`。
- 起こりやすい弱め方（書かない）: Lean を確かめずに受理を広げる。
- 依存: .22。見込み: 45〜75 分。途中の検査: `cargo test -p benitoite --lib typeck::scoped_calls_tests` と `cargo test -p benitoite --test scoped_calls`。

### R10b.34a 群 E のレビューの処置（RV-R10b.E の所見1・2・3・6。取りまとめが足した）

- 目的: 群 E のレビュー（`改造/reviews/RV-R10b.E.md`）が見つけた退行と表示を直す。どれも受理を広げない側の問題だが、前の版が受理していたか E0474 で断っていたプログラムを悪くしている。
  - 所見 1: ハンドラの節が前の引数に依存する篩の引数を持つ操作を受けると、節の本体のどの義務でも終了状態 3（`refine obligation query failed: OpenContext`）になる（.31 の退行）。前からある関連の終了 3（操作の結果型が引数に依存する形など）も同じ原因の見込みである。
  - 所見 2: 前提の事実と束縛を絞らないため、関係の無い枝の事実や前の腕の除外で証明の手数が尽き、受理していた形が E0475 になる（.30・.31 の退行）。腕の除外は腕の数の二乗で積まれる。
  - 所見 3: 診断に内部の範囲変数 `rvar 0` が出て、help が書けない構文を勧める。
  - 所見 6: 篩で網羅と判定した match に篩を満たさない値が届いた場合（処理系の不具合のときだけ）、定数・範囲・長さの分岐は別の腕を実行し、構成子の分岐だけが止まる。
- 読むもの:
  - RV-R10b.E の全文と、探りの入力 `r10b/rv-e-probes/`（台本 `rv-e-probes/bin/cmp.sh`）。特に `p/h01`〜`h22`、`perf/elifp_*`・`nestp_*`・`ctor1_*`、`p/s05`・`s08`・`s12`。
  - `r10b/r10b.29/`〜`r10b/r10b.34/` の results.md。
  - Lean の `S/Rules.lean` の `HasClausesQ.cons`（`sg.context Γ t ε`）・`E_Lam`、`ClauseSig`、`HasArmsQ`（前の腕の除外の積み方）。
- 触るファイル: `src/typeck/effects/handle.rs`、`src/typeck/context.rs`、`src/typeck/generate.rs`、`src/typeck/refine_ctx.rs`、`src/types/mod.rs`（範囲変数の表示）、`src/ir/decision.rs` と `src/bytecode/codegen/`（所見 6）、`src/typeck/tests/refine_check.rs`。範囲変数の表示を直すために診断の文言が変わるなら、`src/diag/` の該当の箇所と `gen_skill`。
- 手順:
  - (1) 所見 1: 節の引数の型の前の引数への参照を、節の引数の束縛の項で置き換えてから値の文脈へ積む（Lean の `HasClausesQ.cons` の `sg.context Γ t ε`、ラムダの `bindParams` と同じ扱い）。操作の結果型が引数に依存する形（`resume` の値の義務）も同じ置き換えで閉じる。置き換えられない形は、処理系の不具合にせず E0474 で断る。
  - (2) 所見 2: 義務の前提を、ゴールの自由な局所とスロットから辿る連結の閉包に絞る（`Binding` は同じ局所を、`Fact` は自由な変数を共有するときだけ残す）。前提を減らすだけなので受理を広げない。ただし、矛盾する事実から受理する形（`rv-d-probes/p13`。対象の型の事実と腕の事実が矛盾する腕）を落とさないこと。絞った前提で証明できないときに全ての前提で試し直すなど、方法は任せる。前の腕の除外は腕ごとに写さず、前の腕の節を親として鎖に積む。
  - (3) 所見 3: 範囲変数を、宣言の名前（`R`）で表示する。help が勧める `uses` の書き方も、利用者が書ける形にする。
  - (4) 所見 6: `narrowed` の match の行の無い枝は、定数・範囲・長さの分岐でも、構成子の分岐と同じく止まる（`Stop::Internal`）ようにする。`narrowed` でない match のコード生成は変えない。
- 完了条件:
  - 所見 1・2・3・6 の再現の入力を試験にする。試験の名前は `typeck::tests::refine_check::handler_clause_dependent_parameters_are_closed`、`unrelated_branch_facts_do_not_exhaust_obligations`、`arm_exclusions_do_not_grow_quadratically`、`range_variables_are_shown_by_name`、およびコード生成か判定の木の段の試験 `narrowed_unreachable_branches_stop`（置き場は任せる）とする。
    - `p/h08` は受理する。`p/h01` は受理する（Lean は受理する）。`h02`〜`h04`・`h06`・`h07`・`h09`・`h22` は Lean の規則で受理か E0474 を決め、終了状態 3 にしない。
    - `perf/elifp_70`・`elifp_100`・`nestp_70` は受理する。`perf/ctor1_400` は受理し、時間と確保を .30 の版（0.46 秒・62 MB）と同程度に戻す。
    - `p/s05`・`s08`・`s12` の診断に `rvar` を出さない。
  - `r10b/r10b.24/probes/`〜`r10b/r10b.36/probes/`、`r10b/rv-d-probes/`、`r10b/rv-e-probes/p/` の結果を取り込み前の版と比べ、変わった入力と理由を results.md に書く。反例の台本は `misses=0` を保つ。
  - `call_allocations` の 3 件が通り、繰り返しの診断の試験の確保（267,838,779 バイト）を増やさない。
- 起こりやすい弱め方（書かない）:
  - 終了状態 3 を E0401 や E0474 で隠すだけにして、Lean が受理する `h01`・`h08` を断る。
  - 前提を絞って、矛盾から受理していた形を落とす。
  - 手数の上限を上げて E0475 を避ける。
- 依存: .34。.37 と並行して、Lean の作業木（`../Benitoite-r10b-lean`）で走らせる。見込み: 2〜3 時間。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`、`cargo test -p benitoite --test vm_handlers`、`cargo test -p benitoite --test call_allocations`。

### R10b.34b 演算の結果を束縛した値の退行の処置（取りまとめが足した）

- 目的: .30 から入った退行を直す。篩を一つも書かないプログラムで、演算（比較・算術・負号）の結果を注釈なしで束縛した値を使う形が断られる。性能の比較（`tools/bench/compare/run.py` の short）の入力 `functions-args-1000-0` で見つかった。golden・統合試験・各単位とレビューの探りには、この形が無かった。
  - `bind y <- x + 1` の後の `return y`（戻り値の型 `Integer`）が E0401 `expected Integer, found Integer`（注記 `the refinement of this value depends on a call argument and is not shown`）。`bind y <- 1 + 2` の後でも同じ。
  - `bind y <- x + 1` の後の `bind z: Integer <- y` が E0401。
  - `bind y <- x + 1` の後の `if y > 0 then` が E0405 `` `>` cannot be applied to `Integer` ``。
  - `bind y <- x < 1` の後の `return y`（`Boolean`）、`bind y <- -x` の後の `return y`、`bind y <- x + z` の後の `return y` も E0401。
  - 一方で、`return g(n: y)`・`return [y]`・`return P(a: y)`・`bind w <- y * 2` の後の `return w`・`return x + 1` は受理する。
  - 取りまとめの見立て（確かめていない）: 注釈の無い束縛の型の変数が、関係の篩を持つ型（被演算子の局所やスロットを読む）に解ける。その後の流れの一部が、層を除く共変の流れでなく芯の等号で比べられて E0401 になる。演算子の多重定義の解決が、篩を除いた芯の型を見ないので E0405 になる。
- 読むもの: `改造/r10b/r10b.30/results.md`（比較・算術・負号の結果の関係の篩）、`src/typeck/generate.rs` の `binary_constraints`・`unary`・`bind_stmt`・`return_expr`・`flow_value`、演算子の多重定義の解決（`src/typeck/` の演算子の制約の解き方）、Lean の `S/Rules.lean` の `E_Let`・`E_Binary`・`E_Neg`・`E_ReturnTail`（束縛の型は式の型で、流れは `Ty.LeQ` で層を除く）。
- 触るファイル: `src/typeck/generate.rs`、`src/typeck/solve.rs`、`src/typeck/context.rs`、演算子の制約を解くファイル、`src/typeck/tests/refine_check.rs`、新しい golden（`crates/benitoite/testdata/` の下。篩を書かない演算の束縛の形を並べ、`run` の出力も確かめる）。
- 手順:
  - (1) 上の形が断られる原因を、型の形（zonk の後）と流れの種類で確かめ、results.md に書く。
  - (2) 束縛した値の型が関係の篩を持つときも、篩の無い型の行き先への流れは層を除く共変の流れにする（.20a の位置ごとの規則の共変の位置）。逆変・不変の位置（関数型の引数・`Reference`・型引数の不変の位置）では層を除かない（E0474 で断る）規則を変えない。
  - (3) 演算子の多重定義と型クラスの制約の解決は、篩を除いた芯の型で行う。篩を持つ被演算子の結果の関係は .30 のまま付ける。
  - (4) 同じ原因の形を自分で探して直す（`match` の対象・`if` の条件・named argument・パイプの左辺・`for` などの位置、比較の結果の `Boolean` を `and`・`or`・`not` へ渡す形、文字列の補間など）。
- 完了条件:
  - 試験 `typeck::tests::refine_check::operator_result_bindings_flow_to_base_types`（上の全ての形の受理と、逆変・不変の位置で層を除かない拒否の行）。
  - 新しい golden（篩を書かない演算の束縛の形。`run` の出力を期待に持つ）。
  - `改造/r10b/r10b.34b/probes/` の `c-r01`〜`c-r12` のうち、.29 の版が受理した形は全て受理する（`c-r11` は .29 の版でも E0416 で、その診断を変えない）。
  - `r10b/r10b.24/probes/`〜`r10b/r10b.34a/probes/`、`r10b/rv-c-probes/`〜`rv-e-probes/` の結果を取り込み前の版と比べ、変わった入力と理由を results.md に書く。受理が広がった入力は、Lean が受理する理由を書く。反例の台本は `misses=0` を保つ。
  - `call_allocations` の 3 件が通り、繰り返しの診断の試験の確保（267,836,731 バイト）を増やさない。
- 起こりやすい弱め方（書かない）:
  - 演算の結果の関係の篩（.30）を、束縛のときに全て消す（.30 の受理を落とす。`c5-*` と `rv-c-probes/l11`・`y23`・`k28` などが E0474 に戻る）。
  - 逆変・不変の位置でも層を除く。
  - 形ごとの特別扱いを足す。
- 依存: .34a。見込み: 1〜3 時間。途中の検査: `cargo test -p benitoite --lib typeck::tests::refine_check`、`cargo test -p benitoite --test golden`、`cargo test -p benitoite --test call_allocations`。

### R10b.35 （.00 へ移した）

旧 .35（節の範囲変数を Top が覆う比較を節の境界に限る）は、各単位の後に原則 P1 を保つため、群 A の最初の単位 R10b.00 へ前倒しした（処置の確認の所見 R6）。番号は振り直さずに欠番として残す。

## 群 F: 照合と段末

### R10b.36 領域ごとの受理と拒否の表

- 目的: O124〜O144 の Rust の R10b の分を、領域ごとの独立の期待（受理・拒否と符号）の表の試験で示す。
- 読むもの: plan の O124〜O144 の行、decisions.md の D02・D03・DET-L01〜L31、各領域の Lean の例。
- 触るファイル: 新 `crates/benitoite/tests/refinement_domains.rs`。
- 手順: (1) 各領域に受理の行と拒否の行を少なくとも一つずつ置き、行ごとに義務の番号と Lean の宣言名をコメントに書く。(2) 標準本体の篩（R40）に依る行は「R40 で受理に移る」と書いて今の期待にする。(3) J-R10b-1a・1b の答えで期待が変わる行は、答えに従った期待にする。
- 完了条件: `cargo test -p benitoite --test refinement_domains` の全件。行の一覧を results.md に写す。
- 依存: 群 A〜E。見込み: 60〜90 分。

### R10b.37 制限の拒否と対照、旧位置の期待の直し

- 目的: O167 の R10b の分を拒否例と受理の対照で閉じる。O113・O114: 旧い位置の制限で断っていた試験の期待を新しい契約の期待へ直す。E0473 を期待する試験は .05・.13・.14 で直してあるので、この単位はゴールデン・統合試験・その他の残りだけを扱う（N2）。test-audit の手順に従う。
- 読むもの: decisions.md の DET-L 行、plan の O113・O114・O167 の行、`.claude/skills/test-audit/SKILL.md`、`grep -rn 'E0473' crates/benitoite/src crates/benitoite/tests crates/benitoite/testdata`。
- 触るファイル: `crates/benitoite/tests/refinement_domains.rs`、E0473 を期待する既存の試験とゴールデン。
- 完了条件: 制限の表の全件、直した試験の旧と新の期待の対応表（results.md）。
- 依存: .36。見込み: 45〜75 分。

### R10b.38 E0473 の撤去と依存の境界

- 目的: J-R10a-1 の完了条件（仮の符号 E0473 が消えている）を満たす。O081 の R10b の分を確かめる。
- 触るファイル: `src/diag/codes.rs`、符号の一覧を持つ文書。
- 完了条件: `grep -rn 'E0473' crates/benitoite docs/design` が 0。`grep -rnE 'wasmtime|crate::runtime|crate::external' src/typeck/refine_check.rs src/typeck/refine_ctx.rs src/typeck/refine_value.rs src/typeck/variance.rs src/types/variance.rs` が 0。
- 依存: .37。見込み: 30〜60 分。

### R10b.38c1 三相化の段1: 層の計算を影として走らせる（取りまとめが足した。設計者の決定 2026-11-16）

- 目的: 解く段の三相化（`改造/r10b/r10b.38c/design.md`）の段1。受理を変えずに、第二相（層の決定）の計算を作り、今の解き方の後で試験の構成でだけ影として走らせる。決めた層と今の束縛の差を観測し、段2 の切り替えの前に設計の誤りを見つける。
- 読むもの: `改造/r10b/r10b.38c/design.md`（設計案。この段の節と不変条件 L1〜L3・L5・L6）、`改造/reviews/RV-R10b.D.md`・`RV-R10b.E.md` の設計の整理、`改造/r10b/r10b.25/`・`r10b.30/`・`r10b.34b/` の results.md。Lean の `formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean`（`joinType`・`.list t es`・`.binary op t`・`exprAs`）。
- 触るファイル: 新 `src/typeck/solve/layers.rs`、`src/typeck/solve.rs`（保持の記録だけ）、`src/typeck/context.rs`（`pending_operators` などの材料の記録だけ）、`src/typeck/tests/`（新しい試験のファイルでもよい）。
- 手順:
  - (1) `Equal` の生成箇所（`generate.rs` などで約 21 箇所。設計案第4.2節の 3）を監査し、「同じ値の二つの記述」と「使う側の要求」に分類する。分類を results.md の表にし、分類を固定する試験を置く。
  - (2) `LayerState`（設計案第3.3節・第3.7節）を作る。保持（`pairs`）・セル・層の類の union-find・規則（演算子・合流・`ReturnErase`・行き先・try の射影）・決め方・関門（L6）。決め方は陽な積み重ねの反復で書き、再帰しない。
  - (3) 今の `Solver::solve` の後で、試験の構成（`cfg(test)`）でだけ第二相を走らせ、決めた層と今の束縛の層の差を観測する。本番の構成には差し込み口を作らない。本番の確保を増やさない（`call_allocations`）。
  - (4) 観測の結果を results.md に書く。少なくとも次の入力で、決めた層が設計案の見込み（受理へ移る形・変わらない形）と合うか: `r10b.31/probes` の `c-e01`・`e02`・`e05`・`e07`・`e08`・`e09`・`c-d09`、`r10b.30/probes` の `c5-g03`・`k02`・`k03`・`k04`・`f10`、`rv-d-probes` の `v04`・`u05`、`r10b.28/probes/c-r12`、`r10b.34a/probes/c-k04`、`r10b.34b/probes/c-r*`、`rv-d-probes` の `m05`・`m01`・`perf_bpar16`、`q11`〜`q14`。合わない入力は、原因と設計案の直しの案を書く。
- 完了条件: `typeck::tests::refine_check::equal_sites_are_classified`（(1) の分類）、`typeck::solve::layers::tests::shadow_layers_match_design_expectations`（(4) の入力のうち、段2 で受理へ移る形と変わらない形の決めた層の形）。`cargo test -p benitoite --lib` の全件と、work の 13 の統合試験が通る。受理・拒否・診断は取り込み前の版と同じ（過去の探りの全件で確かめる）。`call_allocations` の確保を増やさない。
- 起こりやすい弱め方（書かない）: 観測の差を試験の期待に合わせて隠す。影の計算を本番の解き方に混ぜる。
- 依存: .34b。見込み: 3〜6 時間（確かでない）。途中の検査: `cargo test -p benitoite --lib typeck::`、`cargo test -p benitoite --test call_allocations`。

### R10b.38c2 三相化の段2: 第一相を芯だけにし、層を第二相で決める

- 目的: 設計案の段2。第一相を芯だけにする（`bind`・`known`・`equal_after_zonk`・`flow_pair`・パターンの `Base`・try の射影）。第二相を本番で走らせ、決めた層を書き戻す。合流・`ReturnErase`・行き先の規則（今の範囲）・呼び出しの結果を第二相へ移す。演算子の関係は、生成の時点に選んだものを規則として第二相で付ける（選ぶ時期は段3 で変える）。
- 読むもの: `改造/r10b/r10b.38c/design.md`（設計案。この段の節と不変条件 L1〜L3・L5・L6）、`改造/reviews/RV-R10b.D.md`・`RV-R10b.E.md` の設計の整理、`改造/r10b/r10b.25/`・`r10b.30/`・`r10b.34b/` の results.md、`改造/r10b/r10b.38c1/results.md`（段1 の観測）。
- 触るファイル: `src/typeck/solve.rs`、`src/typeck/solve/layers.rs`、`src/typeck/generate.rs`、`src/typeck/calls.rs`、`src/typeck/refine_ctx.rs`、`src/typeck/context.rs`、`src/typeck/effects/mod.rs`・`effects/special.rs`、`src/typeck/traits/solve.rs`・`traits/mod.rs`（書き戻しの後の型クラスの解決に要る範囲だけ。一回目の後に取りまとめが足した）、試験。
- 完了条件: 不変条件 L1〜L3・L5・L6（L4 は欠番）の `debug_assert` と試験（`typeck::tests::refine_check::three_phase_invariants_hold`）。受理へ移る形（`c5-g03`・`k02`・`k03`・`f10`・`v04`・`u05`・`c-r12`・`r10b.34b/probes/c-r*`）の試験（`typeck::tests::refine_check::layers_follow_sources_after_cores`）。設計案第5節の「.30 で受理した形を保つ」と「断るべき既存の形」の結果が変わらない。同じ表示の型を並べる E0401 が増えない。篩の記法を含まない入力の結果と診断が .29 の版と同じ。`call_allocations` の確保を増やさない。
- 起こりやすい弱め方（書かない）: 行き先の層を出どころのセルへ入れる（L3 の違反）。待ちの集合を新しく足して順序で合わせる。形ごとの特別扱い。
- 依存: .38c1。見込み: 6〜12 時間（確かでない。差し戻しが一度以上ある見込み）。途中の検査: 同上と `cargo test -p benitoite --test declarations`・`--test golden`。

### R10b.38c3 三相化の段3: 演算子の関係の選択を第二相へ移す

- 目的: 設計案の段3。演算子の関係を、第一相の後の被演算子の芯で選ぶ（`precise_binary`・`precise_negate_result`）。注釈の無い束縛・パターンの変数・名前付き呼び出しの結果・効果の操作の結果を比べた条件の事実が使えるようになる。
- 読むもの: `改造/r10b/r10b.38c/design.md`（設計案。この段の節と不変条件 L1〜L3・L5・L6）、`改造/reviews/RV-R10b.D.md`・`RV-R10b.E.md` の設計の整理、`改造/r10b/r10b.25/`・`r10b.30/`・`r10b.34b/` の results.md、`改造/r10b/r10b.38c2/results.md`。
- 触るファイル: `src/typeck/generate.rs`、`src/typeck/solve/layers.rs`、`src/typeck/context.rs`、試験。
- 完了条件: `typeck::tests::refine_check::operator_relations_follow_solved_cores`（`c-e01`・`e02`・`e05`・`e07`・`e08`・`e09`・`c-d09`・`c-k04` の受理と、Lean が断る形の拒否）。.30 の比較・算術・負号の試験と c5 の探りの結果が変わらない。
- 依存: .38c2。段2 が一回で通れば、段2 の依頼に足してよい。見込み: 1〜3 時間。
- 追加（取りまとめの判断 2026-11-16、段3 の実装の途中）: 段3 で演算子の関係の付く場所が増え、今の版で受理する形が二つ狭まった（`Trait.Show.show(after >= before)` の E0705、`Reference.new(x + z)` の E0401）。次の二つをこの段に入れた。(1) J-R10b-7 の推論の選び方（.39 の (b)、設計者の決定 2026-11-15）を前倒しする。型クラスの制約を持つ型の変数で、層を重ねた型に合う実装が無く芯の型に合う実装があるときは、その類を層なしに決める。(2) 不変の位置のセルの類では、演算子の関係に由来する層を採らない（設計案第4.2節の 6 の層を落とす選択）。どちらも Lean へ書き出す型引数を基の型にし、P1 を保つ。経緯は `改造/r10b/r10b.38c3/results.md`。

### R10b.38c4 三相化の段4: 待ちの集合を消す

- 目的: 設計案の段4（第3.6節の表）。三相で要らなくなった待ちの集合を一つずつ消し、そのたびに篩を書かない入力と全ての探りの結果が変わらないことを確かめる。
- 読むもの: `改造/r10b/r10b.38c/design.md`（設計案。この段の節と不変条件 L1〜L3・L5・L6）、`改造/reviews/RV-R10b.D.md`・`RV-R10b.E.md` の設計の整理、`改造/r10b/r10b.25/`・`r10b.30/`・`r10b.34b/` の results.md、`改造/r10b/r10b.38c3/results.md`。
- 触るファイル: `src/typeck/solve.rs`、`src/typeck/calls.rs`、`src/typeck/context.rs`、`src/typeck/generate.rs`。
- 完了条件: 設計案第3.6節で「要らない」とした名前が無くなる（`grep` で 0 件）か、残す理由を results.md に書く。全ての探りと試験の結果が段3 の後と同じ。
- 完了条件（性能、設計者の決定 2026-11-16）: 群 E の後の性能の short の比較（`tools/bench/results/2026-11-16-0ce2765c-comparison`）で退行の疑いになった `functions-args-1000-0`・`functions-args-1000-1`（群 C の前の版の 1.63 倍。群 D の後は 1.04 倍）を、群 C の前の版の 1.1 倍以内へ戻す。取りまとめが段4 の後に short を走らせて確かめる。`interval-width-*`・`property-distinct-24-20-1000-all-ok` の疑いは同じ short で確かめ直し、残れば原因を調べる。
- 依存: .38c3。見込み: 2〜4 時間。

### R10b.38c5 三相化の段5: 行き先の規則の一般化（設計者の決定で入れる）

- 目的: 設計案第3.4節。検査の位置の構成子と総称の呼び出しの型引数とリストの式の要素型で、行き先の型の層を採る。条件は、類へ入る値の辺が全て義務を持つことと、注釈の無い束縛やパターンの変数と `Equal` でつながらないこと（P3）。リストに限り、値の項を使う合流を足す（`c5-k04`）。
- 読むもの: `改造/r10b/r10b.38c/design.md`（設計案。この段の節と不変条件 L1〜L3・L5・L6）、`改造/reviews/RV-R10b.D.md`・`RV-R10b.E.md` の設計の整理、`改造/r10b/r10b.25/`・`r10b.30/`・`r10b.34b/` の results.md、`改造/r10b/r10b.38c4/results.md`。
- 完了条件: `typeck::tests::refine_check::destination_rule_follows_lean`（`q12`〜`q14`・`r10b.28c/probes` の `c-h01`・`c-h03`・`c-h04`・`c5-k04` の受理と、条件を満たさない形の拒否）。取り込みの前に、P3 の観点で Opus のレビューを一回行う（取りまとめが頼む）。
- 依存: .38c4。見込み: 3〜6 時間。

### R10b.39 Lean との対応表

- 目的: R10b の型と関数と Lean の定義の対応表、Lean より狭い点の一覧（R50 の差分照合の入力、D10 の 07-04 の節の入力。J-R10b-3・7・12 と、案 B を選んだ判断の分）、O070 の独立の変更の受理の差の一覧を作る。R10a の対応表の「Lean より狭い」の記録の直し（.34）を写す。Lean より広く受理する点が 0 であることを、各判断の処分とともに確かめる。
- 目的（b、設計者の決定 2026-11-15。2026-11-16 に .38c3 へ前倒しして実装した。.39 では対応表に載せる）: J-R10b-7 の実用への影響を、型引数の推論の選び方で除く（detail.md の J-R10b-7 の「推論の選び方」）。型クラスの制約を持つ型の変数の解が篩型で、それに合う実装が無いときは、型の変数を基の型に決める。先に Lean の呼び出しの規則がこの型引数で受けることを確かめ、受けないなら直さずに Lean より狭い点として一覧に書く。
- 触るファイル: 新 `docs/…/r10b/r10b.39/correspondence.md`。(b) は `src/typeck/` の制約の解き方（ファイルは .39 の依頼のときに決める）と `src/typeck/tests/refine_check.rs`。
- 完了条件: 対応表の行の集合と signatures.md 第15節の件数が一致する。Lean の名前を `grep` で確かめた件数を書く。(b) は `describe(v)`（`v: Integer{x | 0 < x}`、`implement Show[Integer]` だけ）の受理と、`T` を返すメソッドで篩を満たさない値が出ないことの試験。
- 依存: .38。見込み: 45〜75 分（(b) を除く。(b) の見込みは確かめていない）。

### R10b.40 設計書への反映

- 目的: J-R10b-10 の案 A。02-05 に、篩の義務の作り方・値の項・同時代入・結果の閉じ方・合流・分岐と照合の事実・構造の分解・変性の推論・判定の接続・診断の符号（仮）の節を書く。R20 の判定の手続きの節も同じ変更で書く。
- 読むもの: AGENTS.md「設計書の規約」、スキル `japanese-tech-writing`、`docs/design/02-impl/02-05-typechecker.md`、`docs/design/00-overview/00-04-glossary.md`、r10b の各 results.md。
- 触るファイル: `docs/design/02-impl/02-05-typechecker.md`、`docs/design/00-overview/00-04-glossary.md`（新しい術語があれば）。
- 完了条件: `cargo test --test spec_examples`（text の例を変えたときだけ）、見出しの参照の `git grep`。
- 依存: .39。見込み: 45〜75 分。

### R10b.41 再帰の測り直しと段の最後の検査

- 目的: 型の分解・事実の積み重ね・合流・変性の推論の再帰を、stack_probe の既存の形と新しい形で測り直し、段の最後の work と S-T を走らせる。
- 触るファイル: `crates/benitoite/examples/stack_probe.rs`・`stack_probe/support.rs`。
- 完了条件: detail.md 第7.3節の全ての形の最小のスタックが R20 の段の終わりの値と同じか小さい（大きくなった形は理由を書く）、work に release_stack を足して終了 0、S-T の終了 0、r10b/sweep の `final` の列で外れ 0。
- 依存: .40。見込み: 45〜75 分。

### R10b.42 段末レビューの処置（RV-R10b-stage-chatgpt の所見1〜7。取りまとめが足した）

- 目的: 段末レビュー（`改造/reviews/RV-R10b-stage-chatgpt.md`）の重い所見6件（P1 違反5件・P3 違反1件）を直し、所見7を対応表へ記録する。処置の判断は `改造/reviews/RV-R10b-stage-chatgpt-handling.md` に従う。
- 反例と対照: `r10b/r10b.42/probes/`。`f1`（関数値をブロックで包む）・`f1r`（`Reference` をブロックで包む）・`f2`（部分適用の穴）・`f3`・`f3u`（依存する欄の構築・更新）・`f4`・`f4m`（`Set`・`Map` の鍵の `=`）・`f5`（`try … or die` の辞書）・`f6`（`try … or return` の逆流）は今の版で終了0で、断るように直す。`f1c`・`f1rc`・`f5c`・`f6c` は今の版で断る対照。`f4l`（`List` の `=`）・`f4s`・`f6d`・`f6a` は今の版で受理し、受理のまま保つ対照（`f6d` は Lean の規則で受理を確かめ、Lean が断るなら理由を書いて断ってよい）。`f7` は Lean より狭い形の記録用で、受理を広げない。
- 触るファイル: `crates/benitoite/src/typeck/` の `calls.rs`・`solve.rs`・`solve/layers.rs`・`generate.rs`・`records.rs`・`effects/special.rs` ほか所見の場所、試験 `typeck/tests/refine_check.rs`、`r10b/sweep/`（反例の行を足す）、`r10b/r10b.39/correspondence.md`、設計書 `docs/design/02-impl/02-05-typechecker.md`。
- 完了条件: 処置の表の6件の反例が断られ、対照が上の期待のとおりになる。所見ごとの回帰試験（反例と対照の両方。所見2は入れ子の関数が自身の第2引数を参照する形と外側の穴の並べ替えの組、所見4は不変の位置と共変の位置、所見5は直接・無注釈のコピー・注釈付きのコピー）。処置の文書の「同じ形の見直し」の四つの形の調べの結果。探りの全比較で受理から拒否へ移る入力の全てに Lean の根拠、r10b/sweep の `final` の列で外れ 0。対応表と設計書 02-05 の更新。`call_allocations` の 2 値と性能の 6 入力の確認。
- 依存: .41。見込み: 2〜4 時間。

### R10b.43 段末レビュー二回目の処置（RV-R10b-stage-chatgpt-2 の R1・R2。取りまとめが足した）

- 目的: 二回目の段末レビュー（`改造/reviews/RV-R10b-stage-chatgpt-2.md`）の R1（重、P1: `try … or return` の失敗型の検査が頂上の篩で抜ける）と R2（中: 後から層を得る呼び出しの結果を閉じず終了 3）を直す。処置の判断は `改造/reviews/RV-R10b-stage-chatgpt-2-handling.md` に従う。
- 反例と対照: `r10b/r10b.43/probes/`。`r1`・`r1a`・`r1s`・`r1l` は今の版で終了0で、断るように直す（`r1l` は Lean の再検査で期待を確かめる）。`r1c`・`r1d` は E0442 の対照。`r2`・`r2b`・`r2alias` は今の版で終了3で、受理するように直す。`r2n` は終了3で、通常の篩の誤り（E0474）で断るように直す。`r2a` は受理を保つ。
- 触るファイル: `crates/benitoite/src/typeck/` の `effects/special.rs`・`solve/layers.rs`・`calls.rs`・`context.rs` ほか所見の場所、試験 `typeck/tests/refine_check.rs`、`r10b/sweep/`、`r10b/r10b.39/correspondence.md`、設計書 `docs/design/02-impl/02-05-typechecker.md`。
- 完了条件: 上の反例と対照の期待。所見ごとの回帰試験（R1 は対象の直接・無注釈の写し・注釈付きの写し、篩だけ違う誤り型、芯の違う誤り型、頂上の篩付きの戻り値のラムダと関数、`Option` と `try … or die` の同じ形。R2 は正例と負例の組を、別名・部分適用・注釈の有無・局所への束縛で）。処置の文書の「同じ形の見直し」の二つの形の調べの結果。探りの全比較で受理から拒否へ移る入力の全てに Lean の根拠、r10b/sweep の `final` の列で外れ 0。対応表と設計書 02-05 の更新。`call_allocations` の 2 値と性能の 6 入力の確認。
- 依存: .42a。見込み: 1〜3 時間。

### R10b.44 段末レビュー三回目の処置（RV-R10b-stage-chatgpt-3 の R3。取りまとめが足した）

- 目的: 三回目の段末レビュー（`改造/reviews/RV-R10b-stage-chatgpt-3.md`）の R3（中: 生成の時点で署名を読めない関数の部分適用で、穴の `ArgSlot` が結果型に残り終了 3）を直す。処置の判断は `改造/reviews/RV-R10b-stage-chatgpt-3-handling.md` に従う。
- 反例と対照: `r10b/r10b.44/probes/`。`r3`・`r3hann`・`r3p` は今の版で終了3で、受理するように直す。`r3n`・`r3hannn`・`r3pn` は終了3で、通常の篩の誤り（E0474）で断るように直す。`r3same` の受理と `r3samen` の E0474 を保つ。`r3fann`（今は E0474）は原因を調べて記録する。
- 触るファイル: `crates/benitoite/src/typeck/` の `calls.rs`（`prepare_partial`・`generate`・`resolve_arguments`）・`solve/layers.rs`（`CallSignature` の規則）ほか、試験 `typeck/tests/refine_check.rs`、`r10b/sweep/`、`r10b/r10b.39/correspondence.md`、`r10b/r10b.43/results.md`（追記）、設計書 `docs/design/02-impl/02-05-typechecker.md`。
- 完了条件: 上の反例と対照の期待。正例と負例の組の回帰試験（`f` の出どころ: 関数名・呼び出しの結果・部分適用の結果・関数の別名。`f`・`h` の注釈の有無。穴が複数・穴の並べ替え・固定引数への依存・内側の依存する引数と結果と失敗型）。写像を遅らせた経路で、穴から元の署名への義務と既存の穴の検査が写像済みの経路と同じに働くこと。探りの全比較で受理から拒否へ移る入力の全てに Lean の根拠、終了 3 から変わる入力の全てに理由、r10b/sweep の `final` の列で外れ 0。対応表・R10b.43 の記録・設計書 02-05 の更新。`call_allocations` の 2 値と性能の 6 入力の確認。
- 依存: .43。見込み: 1〜3 時間。
