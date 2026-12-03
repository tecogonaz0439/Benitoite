# R30 の作業単位（群 D・E）

2026-11-17。[units.md](units.md) が再開3で 100 KB を超えたため、群 D・E の節をこのファイルへ分けた。各単位の依頼には、units.md の冒頭の六段落と、本書の当該の節を写す。`L/`・`S/`・`src/`・`tests/` の略記は units.md の冒頭と同じである。

## 群 D: 篩の実行時の検査

### R30.23 Refinement モジュールの宣言・型付けと脱糖での計画の作成

- 群 A のレビューの後の追記（2026-11-17、`改造/reviews/RV-R30.A.md` の所見1）: この単位で、R30.10 の `src/types/mod.rs` の `#[cfg(test)] pub mod check_plan;` と `src/typeck/mod.rs` の `#[cfg(test)] mod check_plan_view;` の `#[cfg(test)]` を外す（脱糖が本番で計画を作るため）。両ファイルを触るファイルに足す。
- 目的: `Refinement.check(value:)` と `Refinement.CheckError` を宣言し、結果の篩付きの型を期待型から一意に決める（DET-L23）。一意でなければ注釈を求める（E0407、J-R30-2）。脱糖で、篩を消す前の型引数 `U` から計画を作り、IR の `ValKind::RefineCheck` に保存し、環境の局所の値を引数の後ろへ並べる（所見1・3）。関数値として使う形はラムダに包む。
- 読むもの: signatures.md 第8.0節・第8.2節・第8.3節・第8.6節、[l70/signatures.md](../l70/signatures.md) 第1節の `Refinement.check` の行、[u02/candidates.md](../u02/candidates.md) S11、decisions.md の DET-L23・D32、`L/RefinementCheck.lean` の `signature`・`instantiated`、`L/PublicNames.lean` の `checkName`・`checkErrorDecl`、`src/typeck/` の組込みの型引数の推論（`calls.rs`・`solve.rs`）、`src/ir/desugar.rs` の `targs`・`builtin`・`locals`、`src/ir/desugar/exprs.rs` の呼び出しの脱糖、`src/ir/core_ir.rs` の `ValKind::External`（同じ扱いの前例）、`ValKind` の網羅的な照合（signatures.md 第8.3節の14箇所）、`src/prelude/mod.rs`。
- 触るファイル: 新 `src/prelude/stdlib/Refinement.bnt`、`src/prelude/mod.rs`、`src/builtins/table.rs`（宣言の登録）、`src/typeck/`（許容の検査。場所は読んで決め results.md に書く）、`src/ir/core_ir.rs`、`src/ir/desugar.rs`・`desugar/exprs.rs`、`ValKind` の照合の14箇所のうち IR の検査と脱糖の側（`ir/check.rs`・`ir/decision.rs`・`ir/desugar/decls.rs`。コード生成と参照インタプリタの側は .24・.25 で本体を書き、この単位では `InternalError`・`fault` で止める腕を置く）、試験、生成 Skill。
- 署名: signatures.md 第8.3節・第8.6節（宣言の型引数の形は未確定）。
- 手順: (1) 宣言。(2) `U` の許容と E0407。(3) 脱糖で `self.types.type_args` の消す前の `U` から `check_plan::build(.., self.types（DeclaredTypes）, outer_only: true, ..)` を呼び、`EnvBinding::Locals` に局所の束縛・隠れた値の番号・IR の変数の型（`EnvLocal`）を渡す。`PlanError` は `InternalError`。(4) 関数値の `Refinement.check` はラムダに包む。
- 完了条件: `typeck::tests::refinement_check_result_comes_from_expected_type`、`refinement_check_needs_annotation_when_ambiguous`（E0407）、`refinement_check_through_try_and_map_error`、`refinement_check_rejects_unrelated_target`、`ir::desugar::tests::refine_check_plan_keeps_layers`（通常のソースから脱糖まで通し、`U` が別名 `Pos`・`List[Integer]{xs | 0 < List.length(xs)}`・record 全体の篩のとき、IR の計画に層が残る。所見1の「篩の情報を失わない」）、`ir::desugar::tests::refine_check_passes_environment_values`（`Integer{x | x < n}` の `n` が引数の後ろに並ぶ。関数値の形は捕えたラムダになる）、`ir::desugar::tests::refine_check_polymorphic_environment_is_unobserved`（多相関数の `xs: List[T]` を環境に持つ `Refinement.check` の計画の写す形が `List(Unobserved)`。再開3）、`ir::desugar::tests::refine_check_environment_carries_types`（`Integer{x | x < List.length(xs)}` の `xs: List[Shape]` の `EnvSlot` の写す形が `Shape` の宣言の行を指す。再所見2）。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: 期待型が無いときに `T` を `U` とする。消した後の型から計画を作る（篩が無く見えて None になる）。環境の変数を捨てる。
- 依存: .10。見込み: 120〜180 分。超える理由: 宣言・型付け・脱糖・IR の網羅的な照合を一度にそろえないとコンパイルできない。超えたら宣言と型付け（.23）と脱糖（.23b）に分ける区切りで止める。途中の検査: `cargo test -p benitoite --lib typeck::tests`、`cargo test -p benitoite --lib ir::`、`cargo test -p benitoite --lib`。
### R30.24 Refinement.check の δ（VM とコード生成）

- 群 A のレビューの後の追記（2026-11-17、`改造/reviews/RV-R30.A.md` の所見1）: この単位で、R30.10a の `src/runtime/mod.rs` の `#[cfg(test)] pub mod refine_check;` の `#[cfg(test)]` を外す（δ が本番で評価するため）。`src/runtime/mod.rs` を触るファイルに足す。
- 目的: Lean の `RefinementCheck.delta` と同じく、外側の篩の層を閉じた評価で確かめ、真なら `Ok(value)`、偽なら `Err(CheckError { expected })` を返す。`T` と `U` の芯が違う入力は型検査の後に来ないので `Stop::Internal`（J-R30-7）。
- 読むもの: signatures.md 第4.1節（`BuiltinRef::refine`・`hidden`、`PureCtx::refine_plan`・`hidden_values`）・第8.3節・第8.4節、`L/RefinementCheck.lean` の `run`・`delta`・`errorValue`・`ok`、`src/bytecode/codegen/tables.rs` の `scoped_builtin`、`src/bytecode/codegen/emit.rs`、`src/bytecode/liveness.rs`。
- 触るファイル: `src/bytecode/program.rs`、`src/bytecode/codegen/tables.rs`・`emit.rs`・`analysis.rs`（`ValKind::RefineCheck` の腕）、`src/builtins/iface.rs`、新 `src/builtins/funcs/refinement.rs`、`src/builtins/funcs/mod.rs`・`table.rs`、試験。
- 署名: signatures.md 第4.1節・第8.4節。
- 手順: (1) コード生成は IR の計画を `BuiltinRef::refine` に写し（鍵に計画の `Arc` の同一性を含める）、環境の値を `hidden` に数える。(2) 本体は `environment` と `accepts`。(3) `CheckError` の値は確保の前に大きさを確かめる。
- 完了条件: 統合 `--test refinement_domains` の `refinement_check_runs`（443 は Ok、0 は Err で `expected` が型の表示）、`refinement_check_on_list_length`、`refinement_check_on_record_refinement`、`refinement_check_value_evaluated_once`（D32）、`refinement_check_uses_runtime_environment`（同じ呼び出し箇所・同じ検査の値 4 で、`n` が 5 と 3 の二度の呼び出しが Ok と Err。所見3）、`refinement_check_captured_environment`（`n` を捕えた関数値の `Refinement.check` を後で呼ぶ。所見3）、`refinement_check_polymorphic_set_and_map_environment`（多相関数 `function sized[K: Key, V](s: Set[K], m: Map[K, V], n: Integer)` の中で `Integer{x | x <= Set.size(s)}` と `Integer{x | x <= Map.size(m)}` を検査し、`K` を Integer と data（`Shape`）の二つで呼ぶ。大きさどおりに Ok と Err が分かれる。RV-R30-plan-claude の所見1）、`refinement_check_none_sort_target`（多相関数の中の目標型 `T{x | 0 < List.length(xs)}` を `T := Integer` と関数型で呼び、`xs` の長さで Ok と Err が分かれる。目標型 `(Integer -> Integer){g | 0 < n}` も同じ。所見2）、`refinement_check_polymorphic_function_value`（`boundedBy[T]` の中で `Refinement.check` を関数値として局所に束縛して呼ぶ変種と、高階の関数へ渡す変種と、`xs: List[T]` を捕えて検査を行う閉包を `boundedBy` から返して後で呼ぶ変種。どれも計画の写す形が `List(Unobserved)` で、結果が長さどおり。所見9）、`refinement_check_polymorphic_environment_two_data_types`（同じ多相関数 `function boundedBy[T](xs: List[T], n: Integer) -> Result[Integer{x | x < List.length(xs)}, Refinement.CheckError]` を、`List[Shape]` と `List[Color]`（二つの別の data 型。どちらもタグ 0 の構成子を持つ）で呼び、結果が長さどおり。直接の呼び出しと、`xs` を捕えた関数値（`lambda(n: Integer) -> boundedBy(xs: xs, n: n)` を返して後で呼ぶ）の両方。再開3）、`refinement_check_environment_with_data_collection`（環境の `xs: List[Shape]` を参照する篩を、直接の呼び出しと、`xs` を捕えた関数値の両方で検査する。再所見2）、`refinement_check_on_recursive_data`（`Tree` の record 全体の篩。所見4）。lib の全件の失敗0。heap-verify の `builtins::funcs::refinement`。
- 起こりやすい弱め方（書かない）: 評価不能を Ok にする。`expected` を空文字列にする。環境の値を読まずに評価して偽とする。
- 依存: .23・.10a。見込み: 105〜135 分。途中の検査: `cargo test -p benitoite --test refinement_domains`、`cargo test -p benitoite --lib`。
### R30.25 Refinement.check の δ（参照インタプリタ）と VM との照合

- 目的: 参照インタプリタでも IR の `ValKind::RefineCheck` の同じ計画で δ を実行し、VM と同じ結果を出す（所見2の「両方の実行経路へ届く」を Refinement.check の側で確かめる）。
- 読むもの: `src/refinterp/convert.rs`・`eval.rs`・`index.rs`、.24 の試験。
- 触るファイル: `src/refinterp/convert.rs`・`eval.rs`・`index.rs`、`src/refinterp/tests.rs`。
- 署名: 変えない（計画は IR から読む。参照インタプリタで計画を作り直さない）。
- 完了条件: `refinterp::tests::refinement_check_matches_vm`（.24 の入力で、結果と `expected` が同じ。再開3の二つの data 型の多相関数の直接の呼び出しと関数値、再開4の Set・Map の大きさ、sort の無い目標型、多相関数の中の関数値の `Refinement.check` の三変種を含む）。
- 依存: .24。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib refinterp::`。
### R30.26 @external の結果型の篩の実行時の検査と E0821 の撤去

- 目的: 外部の宣言の照合で、篩を消す前の結果型から全入れ子の検査の計画を作り、共有の `ExternalSpec::result_check` に置く（所見1・2）。VM と参照インタプリタの外部の呼び出しの唯一の入口 `external::runtime::call` の下の `call_with_usage` で、`call_inner` の `Ok` の直後に検査し（typed・dynamic・stateful・adapter の全経路）、不成立なら `ExternalRefinement` で止める（Lean の `externalCheckedOutcome`）。E0821 を外す（J-R10b-6 の案 A）。
- 読むもの: signatures.md 第8.0節・第8.5節、`L/ExternalCheck.lean`、`src/typeck/external.rs`、`src/external/check.rs` の `check_all`（`ExternalSpec` を作るところと、`TypeckOutput` の `decl_types`・`adts`）、`src/external/mod.rs` の `ExternalSpec`（初期化は `src` に11箇所）、`src/external/runtime.rs` の `call`・`call_with_fuel`・`call_with_usage`・`call_inner`（`adapter` の早期の戻りを含む）、`src/refinterp/convert.rs` の外部の表（IR の `spec` から作る）、`crates/benitoite/testdata/external/README.md`、`typeck::tests::refinement::external_result_refinement_is_rejected`。
- 触るファイル: `src/typeck/external.rs`、`src/external/mod.rs`・`check.rs`・`runtime.rs`、`ExternalSpec {` の初期化の全箇所（`git grep -n 'ExternalSpec {'` で数え直す）、`src/runtime/mod.rs`（`RuntimeError::ExternalRefinement`）、`src/diag/codes.rs`（E0821 の撤去）、`src/cli/text.rs`（報告の文言）、`src/typeck/tests/refinement.rs`、`src/external/tests.rs`、`src/refinterp/tests.rs`、`crates/benitoite/testdata/external/` の新しい入力。
- 署名: signatures.md 第8.5節。
- 手順: (1) `check_all` が `ExternalSpec` を作るときに、宣言の結果型（篩付き）から `check_plan::build(.., types（DeclaredTypes としての &TypeckOutput）, outer_only: false, EnvBinding::ExternalParams(&scheme.params))` を呼ぶ。(2) `call_with_usage` で `check_result`。(3) E0821 を外し、既存の拒否の試験を受理の試験へ置き換える。
- 完了条件（所見2のとおり二つに分ける）:
  - 篩の情報を失わない: `external::check::tests::result_check_plan_keeps_nested_layers`（通常のソースの外部の宣言で、結果型の外側の篩・`List[Pos]` の型引数・別名・record の欄の内側の篩・引数に依存する篩が `ExternalSpec::result_check` に残り、篩の無い結果型は None）、`external::check::tests::data_field_only_refinement_reaches_spec`（外側に篩が無く data の構成子の欄だけに篩がある結果型 `Box` の宣言で、欄の述語が計画に残る。再所見1）。
  - 両方の実行経路へ届く: golden `testdata/external/` の新しい入力三つ（成立する結果の受理、外側の篩を満たさない結果の `ExternalRefinement`、外側に篩が無く data の欄の篩だけを満たさない結果の `ExternalRefinement`。再所見1）を VM で、`refinterp::tests::external_refinement_matches_vm`（同じ三つの入力を参照インタプリタで実行し、同じ終わり方）。既存の部品で成立しない結果を返す外部の関数を作れなければ止めて報告する。
  - 受信の経路: `external::tests::refinement_is_checked_on_every_route`（typed・dynamic・stateful・adapter の各経路の試験の部品で、同じ不成立の結果が止まる。部品が無い経路は results.md に書き、止めて報告する）。
  - `typeck::tests::refinement::external_result_refinement_is_accepted`。lib の全件の失敗0。heap-verify の `external::`。
- 起こりやすい弱め方（書かない）: 外側の層だけを確かめる。消した後の型から計画を作る。VM のコード生成だけで計画を設定する。E0821 を残したまま受理の試験を置く。検査の位置を `from_wasm` の一部の経路だけに置く。
- 依存: .10a。見込み: 135〜195 分。超える理由: 照合・実行・二つの経路の試験・撤去を一度にそろえる。途中の検査: `cargo test -p benitoite --lib external::`、`cargo test -p benitoite --lib refinterp::`、`cargo test -p benitoite --test golden`、`cargo test -p benitoite --lib`。
### R30.27 実行時の検査の失敗の報告

- 目的: `RuntimeError::ExternalRefinement` の報告（終了状態・文言の場所）と、`ScopeError.At` の Show を、既存の報告の規則に合わせる（J-R30-3・J-R30-4）。文言の照合は R60。
- 読むもの: `src/runtime/report.rs`、`src/cli/text.rs`、`src/diag/codes.rs`、`src/prelude/stdlib/Trait.bnt`。
- 触るファイル: `src/runtime/report.rs`、`src/cli/text.rs`、試験。
- 署名: 変えない。
- 完了条件: `runtime::report::tests::external_refinement_report`（終了状態と報告の行）、`--test stdlib_doc_examples` の At の Show の例（.09 で置いた例の出力）。
- 依存: .26・.09。見込み: 30〜45 分。途中の検査: `cargo test -p benitoite --lib runtime::report`。

### R30.27a 群 D のレビューの処置（引数の位置の Refinement.check、対象型の許容、診断の重なり、偽造の表）

- 出どころ: 群 D の独立レビュー [RV-R30.D](../reviews/RV-R30.D.md) の所見1〜4（2026-11-18）。所見2 は設計者が R30 で Lean に合わせて広げると決めた（2026-11-18）。
- 目的: (1) 囲む呼び出しの前の引数に依存する期待型で `Refinement.check` を引数（値か関数値）に書く形の実行時の処理系の不具合（脱糖の `UnboundVariable(ArgSlot)`、終了 3）を直す。(2) `Refinement.check` の対象型の許容を Lean の `PublicNames.checkAdmits` と同じにする（篩の無い目標型、篩付きの引数を篩を外した型へ上げて渡す形）。(3) E0469 に重なる E0407 を出さない。(4) R30.22 の偽造の表に `Refinement.check` の U に対象型を置く行を足す。
- 読むもの: RV-R30.D.md の所見1〜4、`L/PublicNames.lean` の `checkAdmits`、`L/RefinementCheck.lean` の `signature`・`instantiated`、`Tel.instantiate`、`src/typeck/refinement_check.rs`、`src/ir/desugar/refinement_check.rs`、R30.23〜.25 の results.md。
- 触るファイル: `src/typeck/refinement_check.rs`、`src/ir/desugar/refinement_check.rs`、`src/typeck/tests.rs`・`tests/refinement.rs`・`tests/trust_boundary.rs`、`src/ir/desugar/tests.rs`、`src/refinterp/tests.rs`、`tests/refinement_domains.rs`。
- 署名: 変えない。
- 完了条件: RV-R30.D の b4・b5 の形が VM と参照インタプリタで篩の成立・不成立どおりに Ok・Error を返す試験。所見2 の (a)・(b) の受理の行（Lean の定義名を添える）と、芯の違う対象型の拒否の行。E0469 だけが出る行。偽造の表の U の行。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: 拒否の行を減らす。`checkAdmits` を越えて受理する。ArgSlot を Top や既定値に落とす。
- 依存: .27。見込み: 60〜90 分。途中の検査: `cargo test -p benitoite --lib typeck::tests`、`cargo test -p benitoite --lib ir::`、`cargo test -p benitoite --test refinement_domains`。

### R30.27b 篩の義務の照会と篩の注釈の処理系の不具合

- 出どころ: 群 D の独立レビュー [RV-R30.D](../reviews/RV-R30.D.md) の所見5・6（2026-11-18）。どちらも R30 の開始版（`46f3ff1ea`）でも終了 3 であり、R10b からある。篩の型の自然な書き方で処理系の不具合になるので、この版で直す（取りまとめの判断。受理の範囲は Lean の判定で決める）。
- 目的: 次の二つの入力の処理系の不具合（終了 3）を直し、Lean の実入口が受理する形は受理し、断る形は利用者の診断で断る。
  - e2（所見5）: 依存する篩の結果を持つ関数値（`h(n: Integer) -> function(v: Integer) -> Integer{x | x < n}`）を呼び、結果を注釈なしで局所に束縛して汎用の関数 `same[T](r: T) -> T` へ渡す。`refine obligation query failed: IllSorted(UnboundVar(ArgSlot { .. }))`。
  - h0（所見6）: `bind xs <- [1, 2]` の後の `bind a: Integer{x | x <= List.length(xs)} <- 0`。`refinement predicate has an unbound variable`（`src/typeck/refine_lower.rs`）。
- 読むもの: RV-R30.D.md の所見5・6、`src/typeck/refine_lower.rs`、`src/proof/query.rs`・`decide.rs`、義務の文脈を作る箇所、docs/todo の TODO-337（型の決まらない値が義務の文脈に残る別の不具合。関係があれば results.md に書く）、Lean の該当の規則（局所の束縛を参照する篩の注釈、依存する関数の結果の具体化）。
- 触るファイル: `src/typeck/refine_lower.rs` と義務の文脈・照会の作成の箇所（読んで決め results.md に書く）、試験。
- 署名: 変えない。
- 完了条件: e2・h0 とその変種（関数値を直接渡す形、`List.length` 以外の局所を参照する形）が終了 3 にならない。各形の期待（受理か、どの診断か）を Lean の実入口の判定で決め、根拠の定義名を試験のコメントに書く。受理する形は `run` まで通す。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: 義務を捨てて受理する（篩を検査しないで通す）。内部の不具合を利用者の診断に言い換えるだけで、Lean が受理する形を断る。
- 依存: .27a。見込み: 60〜120 分。途中の検査: `cargo test -p benitoite --lib typeck::`、`cargo test -p benitoite --lib proof::`、`cargo test -p benitoite --test refinement_domains`。

### R30.33 Lean L1 との接続と全比較（At の受理の照合）

- 出どころ: 群 C のレビュー [RV-R30.C](../reviews/RV-R30.C.md) の所見1 と設計者の決定（2026-11-18、[plan.md](../plan.md)）。Lean の作業 L1（[lean-l1/design.md](lean-l1/design.md)、[lean-l1/results.md](lean-l1/results.md)、段 D1〜D4b、独立レビュー [RV-R30-L1](../reviews/RV-R30-L1.md)）は、標準表に `Scope.checkPathInAt` の一行と、At の必須の規則を足した。この単位は、処理系の側の接続と全比較で L1 を閉じる（設計の第6節の D5 の処理系の分）。
- 目的: (1) 処理系の交換の書き出しと比較器（`crates/benitoite/tests/desugar_export/`、`scripts/check-formal.sh` が使う入口）に At の対応を接続する。新しい純粋 δ を使う表層と、処理系が書き出す専用の核の At は構文が異なるので、`AtDelta.core_agrees` が定める対応を比較器に明示する。(2) 設計の第5.2節の比較入力の表の入力群を、処理系の受理と Lean の実入口の受理の比較として加える。(3) 処理系が新しい Lean の規則を越える形が見つかったら、具体の入力で再現し、処理系の由来の認定を狭める案を示して止める（Top への丸め、Lean の検査対象からの除外、期待の緩和で埋めない）。(4) `scripts/check-formal.sh` の全体はこの単位で行わず、R50 の末の F-CONN に任せる（設計者の決定 2026-11-18）。
- 読むもの: `lean-l1/design.md` の第5節、`lean-l1/results.md` の D4・D4b の申し送り、`reviews/RV-R30-L1.md`、`scripts/check-formal.sh`、`tests/desugar_export/`、[07-04](../../../../docs/design/07-quality/07-04-formal-semantics.md)「01-12 との対応」、[07-03](../../../../docs/design/07-quality/07-03-compiler-testing.md)「実装の規約と静的な検査」、`r30/r30.32/with-at-value.bnt`（RV-R30-L1 の所見1の形。処理系は受理する）。
- 触るファイル: `tests/desugar_export/`、`scripts/check-formal.sh` の入力の表（要るとき）、`tests/scoped_calls/at.rs`（比較の対照の試験）、改造の `r30/r30.33/`。処理系の受理の規則（`src/typeck/scope/`・`src/typeck/scoped_calls.rs`）は、越える形を再現して設計者が決めた場合だけ変える。`formal/` は変えない（Lean の側の直しが要るなら止めて報告する）。
- 完了条件: 第5.2節の表の各入力群に、処理系と Lean の実入口の受理が一致する比較の行がある（`excluded`・`outOfScope`・常に Top の入力で通したものは数えない）。`with-at-value.bnt` の形が両方で受理される。`scripts/check-formal.sh` の全体はこの単位の完了条件に含めない（R50 の F-CONN）。処理系が越える形の有無とその処置。
- 起こりやすい弱め方（書かない）: 比較の対象から At の行を外す。比較器の対応を未実装のまま成功と数える。期待を実装の出力に合わせる。
- 依存: L1 の D4b、.32。見込み: 不明（全比較の所要が不明。先に短い署名の照合などで見込みを測る）。途中の検査: `cargo test -p benitoite --test desugar_export`、`cargo test -p benitoite --test scoped_calls`。

### R30.34 群 E のレビューの処置

- 出どころ: 群 E の独立レビュー [RV-R30.E](../reviews/RV-R30.E.md)（2026-11-18、条件付き可、P1 の違反は見つからない）の所見1〜7。所見1・2 は `check` が通るのに処理系の不具合（終了 3）になる形で、書ける形を狭めない修正で直す（取りまとめの判断）。
- 目的: (1) 所見1: 名前付き引数を宣言と逆の順に書き、`Refinement.check` が後の引数に依存する形（`g(r: Refinement.check(value: 4), n: 5)`、関数値の形、依存先が呼び出しの式の形）の脱糖の `UnboundVariable(ArgSlot)` を直す。依存する引数を、記述の順でなく宣言の位置で対応付ける（レビューの修正案 A）。評価の順は記述の順のまま保つ（01-02 の名前付き引数の規則）。(2) 所見2: 汎用の関数の結果を束縛した局所（`same[T]`・`pick[T]` の結果、標準の `Pair.first` の結果）を篩の注釈で読む形の、check の段の `refinement predicate has an unbound variable` を直す。Lean の実入口の判定（レビューの読みは受理。`declaredTerm` の `.var` と measure の非負）を確かめて、受理する形は受理し、断る形は利用者の診断で断る。(3) 所見3〜7 の文書と記録を直す。
- 読むもの: RV-R30.E.md の所見1〜7 の詳細と再現の入力、R30.27a・.27b の results.md、`src/ir/desugar/refinement_check.rs`・`exprs.rs` の `refinement_check_arguments`、`src/typeck/context.rs`・`calls.rs` の `PendingCall::annotation_result`、01-02 の名前付き引数の節、Lean の該当の定義。
- 触るファイル: 上の本番のファイル、試験（`tests/refinement_domains.rs`・`src/typeck/tests/refinement.rs`・`src/refinterp/tests.rs`）、`docs/design/07-quality/07-04-formal-semantics.md`（所見3）、`docs/design/00-overview/00-04-glossary.md` と At・起点を使う章（所見7）、改造の `r30/r30.28/inventory.md`・`denials.md`（所見4）、`r30/r30.33/results.md`（所見5・6 の記録の補い）、`r30/results.md`（所見6）。
- 完了条件: 所見1 の三形が VM と参照インタプリタで篩どおりに Ok・Error を返す試験。所見2 の各形が終了 3 にならず、期待（受理か、どの診断か）を Lean の実入口の判定で決めた試験。所見3〜7 の文書の直し。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: 引数の順を並べ替えて評価の順を変える。義務を捨てて受理する。内部の不具合を利用者の診断に言い換えるだけで、Lean が受理する形を断る。
- 依存: .31。見込み: 90〜150 分。途中の検査: `cargo test -p benitoite --lib typeck::`・`ir::`・`refinterp::`、`cargo test -p benitoite --test refinement_domains`。

### R30.35 兄弟の引数に依存する型引数を Lean に合わせる

- 出どころ: 群 E のレビューの処置の確認（[RV-R30.E](../reviews/RV-R30.E.md) の末尾、N1〜N3）と、取りまとめが文脈なしの担当に読ませた Lean の判定（2026-11-18）。**設計者の決定（2026-11-18）: 処理系を Lean に合わせる。**
- Lean の判定（読み）: Lean の実入口の呼び出しの型付けは、名前付き引数を宣言の順へ並べ替え（`recordFields`・`fieldAt`）、宣言の順に後ろの引数の型へ値を代入する（`inferValsTel`・`bindValueTel`）。逆順の名前付き引数は、宣言の順の呼び出しと同じ判断になる。型引数（汎用の関数の `T`、`Refinement.check` の `U`）は外の文脈 Γ で閉じた型として形成し（`CheckArguments.lean` の `head`、`signatureInstance`）、兄弟の引数の位置を指す型を表せない。型引数の形成で前提に入る兄弟の引数の事実は、値の引数（`CheckValueBinding.lean` の `bindingAt?`、`e.valueOf?`）に限る（型引数の具体化を含まない依存する引数の義務は、依存先の型の篩から示す別の経路で、この単位の外。`reviews/RV-R30.E.md` の N5）。したがって、依存先の引数が値なら、その値を代入した閉じた型（`Integer{x | x < 5}`）で受理し、値でなければ断る。N3（型変数が引数の型の入れ子にだけ現れる汎用の関数の結果を篩の注釈で読む形）は受理する（`declaredTerm` の `.var`）。
- 目的: (1) 依存する引数の位置の型引数（汎用の関数の型引数、`Refinement.check` の目標型 `U`）を、兄弟の引数の位置（`ArgSlot`）を指す型にしない。依存先の引数が Lean の意味で値なら、その値を代入した閉じた型にする。値でなければ利用者の診断で断る（どの診断かは既存の診断から選び、理由を results.md に書く）。(2) 逆順の名前付き引数を、宣言の順の呼び出しと同じ規則で扱い、N1（入れ子・パイプ・部分適用・関数値の `Refinement.check`）と N2（`Refinement.check` を使わない形）の処理系の不具合（終了 3）をなくす。(3) N3 の形を受理する。
- 読むもの: RV-R30.E.md の末尾の N1〜N3 と再現の入力、R30.27a・.27b・.34 の results.md、`src/typeck/calls.rs`・`context.rs`・`refinement_check.rs`、`src/ir/desugar/refinement_check.rs`・`exprs.rs`、Lean の上の定義と `CheckInferCertificates.lean` の `inferArg`、`RefinementCheck.lean`・`PublicNames.lean` の `checkAdmits`。
- 触るファイル: 上の本番のファイル、試験（`tests/refinement_domains.rs`・`src/typeck/tests/refinement.rs`・`src/refinterp/tests.rs`・`src/ir/desugar/tests.rs`）。受理を狭めるので、既存の試験のうち兄弟の引数が値でない形を受理している行（`tests/refinement_domains.rs` の `observed(...)` の行など）を、Lean の判定に合わせて拒否の行へ直す（設計者の決定で了承済み）。設計書（02-05・02-06 の該当の節）を今の実装に合わせる。
- 完了条件: 宣言の順と逆順の両方で、依存先が値（リテラル）の形は受理して VM と参照インタプリタで篩どおりに Ok・Error を返し、依存先が値でない形は利用者の診断で断る。N1〜N3 の再現の入力が終了 3 にならない。N3 は受理する。期待は Lean の判定で決め、根拠の定義名を試験のコメントに書く。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: 依存先が値でない形を、型引数を基の型（`Integer`）に落として受理する。義務を捨てる。評価の順を変える。
- 依存: .34。見込み: 90〜150 分。途中の検査: `cargo test -p benitoite --lib typeck::`・`ir::`・`refinterp::`、`cargo test -p benitoite --test refinement_domains`。

### R30.36 段末レビューの処置

- 出どころ: R30 の段末レビュー [RV-R30-stage-claude](../reviews/RV-R30-stage-claude.md)（2026-11-18、Claude Opus 5.5 のサブエージェント、条件付き可、P1 の違反なし）の所見1〜4。所見1 は設計者が R30 で直すと決めた（2026-11-18）。
- 目的:
  - (1) 所見1: 引数に依存する結果の型を持つ関数値（`make(n: Integer) -> function(value: Integer) -> Result[Integer{x | x < n}, String]` の結果）を呼び、その結果を汎用の関数（`Result.isOk` など）へ渡す形の、check の段の `refine obligation query failed: IllSorted(UnboundVar(ArgSlot { … }))`（終了 3。R30 の開始版でも起きる R10b からの不具合）を直す。R30.35 と同じく、汎用の関数の型引数に兄弟の引数の位置（`ArgSlot`）を残さず、依存先の引数が Lean の意味で値ならその値を代入した閉じた型、値でなければ利用者の診断にする（Lean の判定は R30.35 の節の「Lean の判定（読み）」と `bindValueTel` の読み。食い違いがあれば止めて報告する）。
  - (2) 所見2・3: 処理系が Lean より少なく受理する点（節の `resume` の引数・式の中の `lazy`・`handle`・`with` の本体の中の At の成功値の射影、リテラルのパターンで At の添字を固定するので別の添字の注釈を断る J-R30-8 の案 A）を、`r30/r30.28/denials.md` の「処理系が Lean より少なく受理する行」に足す。受け持ちは docs/todo の新しい項目にする（取りまとめが項目の番号を決めて渡す: 所見2 は TODO-345、所見3 は TODO-346）。
  - (3) 所見2: 01-12「At の成功値の局所解析と受理」を、Lean の `AtScopeLower.lowerExpr` の定義のとおりに直す（01-12 は形式化の規則の写しなので、処理系の狭さではなく Lean の定義を書く。処理系の狭さは 02-05 か denials.md に書く）。
  - (4) 所見4: 07-04 の対応の表の「At の成功値の局所解析と受理」の行を、同じ章の他の記述（交換の書き出しと比較器は接続済み、37 入力の受理の比較は済み、全比較の成功は未確認）に揃える。
- 読むもの: RV-R30-stage-claude.md の所見1〜4 と再現の入力の全文、R30.35 の節と results.md、`src/typeck/calls.rs`・`context.rs`、Lean の `CheckInferCertificates.lean` の `bindValueTel` と `S/AtScopeLower.lean` の `lowerExpr`、01-12・07-04 の該当の節、`r30/r30.28/denials.md`。
- 触るファイル: 上の本番のファイル、試験（`tests/refinement_domains.rs`・`src/typeck/tests/refinement.rs`）、`docs/design/01-spec/01-12-core-calculus.md`（ただし 01-12 は Lean の写しなので、Lean の定義に合わせる直しだけ）、`docs/design/07-quality/07-04-formal-semantics.md`、`docs/design/02-impl/02-05-typechecker.md`（処理系の狭さを書くなら）、`r30/r30.28/denials.md`。
- 完了条件: 所見1 の入力（r26・r28・r23）が終了 3 にならず、期待（受理か診断か）を Lean の判定で決めた試験の行。所見2〜4 の文書の直し。lib の全件の失敗0。
- 依存: .35。見込み: 60〜120 分。途中の検査: `cargo test -p benitoite --lib typeck::`、`cargo test -p benitoite --test refinement_domains`、01-12 を変えたら `cargo test --test spec_examples`。

群 D の完了条件: 上の5単位の完了条件。R10b.39 の対応表第3.1節「外部関数の結果に篩」の最小入力 `external-result` が受理（終了0）になったことを取りまとめが確かめる。群のレビュー。見込み: 群の単位の和 6時間45分〜9時間45分。

## 群 E: 段の締め

### R30.28 再棚卸しの表と否定の制限の表

- 目的: detail.md 第2節の全行を、R30 の後の入口と試験の完全名で閉じる（O073）。DET-R の Rust の分の行を試験の完全名で並べる（O168）。
- 読むもの: detail.md 第2節・第3.5節、各単位の results.md。
- 触るファイル: `r30/r30.28/inventory.md`・`denials.md`、`src/builtins/table.rs` の試験（`range_positioned_builtins_are_inventoried`・`range_positioned_builtins_have_no_type_arguments`）。
- 完了条件: inventory.md の行数が第2.1節14・第2.2節14・第2.3節6の計34で、各行に完全名がある。denials.md の各行に DET-R の番号と完全名、R30 の外の行は受け持つ段。二つの試験が通る。
- 依存: 群 D まで。見込み: 45〜60 分。

### R30.29 依存の境界と組込み構成

- 目的: O081 の R30 の分。中核（`types`・`proof`）から実行時・外部への依存を足していないこと、範囲の表の番号を `u32` で持つこと、64ビットだけを前提にするコードを足していないことを確かめる。
- 完了条件: `grep -rnE 'crate::(runtime|external|builtins|cli|vm|bytecode|refinterp)' crates/benitoite/src/types crates/benitoite/src/proof` が0行。`git diff <R30 の開始> -- crates/benitoite/src | grep -E '^\+.*\bas (usize|u64|i64)\b'` の各行に理由。結果を results.md に書く。
- 依存: .28。見込み: 30 分。

### R30.30 設計書への反映

- 目的: R30 で実装した内容だけを設計書に書く（AGENTS.md「設計書の規約」）。01-07「閉じた範囲引数」（起点・secrets・相対形）、03-06「Scope」（At・PathBases・ScopeError.At）、03-07「File」「Process」（pathBases）、02-05（範囲の式の型の表現）、02-08（実行時の範囲の列・組込みの範囲の値）、02-09（σ・準備）、07-04 の R30 の範囲（L70 の申し送り #36）、用語集（PathBases・入口のルートディレクトリ・パス変数）、ハンドラの差し引きの規則（J-R30-10 の案 A。発行を含む効果はどのハンドラも差し引かない）を書いた 01-06「エフェクトの宣言とハンドラの型付け（初回リリース版）」・01-07 の【決定】（すべての操作の節がそろったエフェクトの名前だけを除く）・02-05 の `handled(H)` の定義（01-12 と 07-04 には `issuesSelected` が既にある）。利用者向けの `docs/reference/benitoite.md`「Complete and partial handlers」に Environment には差し引く完全なハンドラが無いことを書くのは、公開の準備（D10）へ申し送る。
- 読むもの: AGENTS.md「設計書の規約」「文章の規範」、スキル japanese-tech-writing、各章の該当の節、各単位の results.md。
- 触るファイル: `docs/design/` の該当の章、`docs/design/00-overview/00-04-glossary.md`。`01-spec/` の text の例を変えたら `cargo test --test spec_examples`。
- 完了条件: W-D の work。見出しを変えたら `git grep` で参照を直す。
- 依存: .29。見込み: 105〜165 分。

### R30.31 段の最後の work と段の検査

- 設計者の指示（2026-11-17）: 段末のレビューの前に、性能の対策（docs/todo の TODO-340 の起動の退行、`改造/reviews/RV-R30.A.md` の所見4・5 の確保、ほか段の中で見つかった性能の課題）を R30 のうちに実施するかを設計者に問い合わせる。stack_probe は、R10b の最後の値から形ごとに測りの刻み三つ（約 5%）以内なら記録だけにし、超えたら原因の関数を特定して直す（設計者の決定 2026-11-17）。
- 目的: 段の最後の work（取りまとめが最大常駐量を計測）と、release_stack・stack_probe・S-V・局所 heap/stress・doc_default の判断・short を行う（detail.md 第7節）。担当は work を実行し、取りまとめが段の検査を行う。
- 依存: .30。見込み: 担当 30 分（待ちを除く）。

群 E の完了条件: 上の4単位の完了条件と detail.md 第7.6節の段の検査の成功。段末のレビュー（担当は設計者が決める。J-R30-6）。

