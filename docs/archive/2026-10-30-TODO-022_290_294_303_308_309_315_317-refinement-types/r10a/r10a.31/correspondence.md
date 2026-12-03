# R10a Lean との対応表と義務の記録

## 1. 型と関数の対応

### 1.1 新規の型（24）

| # | Rust の名前 | Lean の名前 | テストの完全名 |
|---|---|---|---|
| 1 | `types::refine::Sort` | `«Sort»`（`formal/Benitoite/Release/Refinement/ScopeSyntax.lean:188`） | `typeck::tests::refinement::linear_terms_are_lowered` |
| 2 | `types::refine::Measure` | `Measure`（`formal/Benitoite/Release/Refinement/ScopeSyntax.lean:201`） | `typeck::tests::refinement::nested_measure_is_rejected` |
| 3 | `types::refine::FieldRef` | `FieldRef`（`formal/Benitoite/Release/Refinement/ScopeSyntax.lean:194`） | `typeck::tests::refinement::projection_route_is_not_a_nested_measure` |
| 4 | `types::refine::Comparison` | `Comparison`（`formal/Benitoite/Release/Refinement/ScopeSyntax.lean:216`） | `typeck::tests::refinement::comparison_and_logic_are_lowered` |
| 5 | `types::refine::FloatWidth` | `FloatWidth`（`formal/Benitoite/Release/Refinement/ScopeSyntax.lean:222`） | `typeck::tests::refinement::float_class_names_map_one_to_one` |
| 6 | `types::refine::FloatClass` | `FloatClass`（`formal/Benitoite/Release/Refinement/ScopeSyntax.lean:219`） | `typeck::tests::refinement::float_class_names_map_one_to_one` |
| 7 | `types::refine::TermVar` | `Term.var`（`formal/Benitoite/Release/Refinement/TermSyntax.lean:11`） | `typeck::tests::refinement::dependent_parameter_index_outside_refinement` |
| 8 | `types::refine::Term` | `Term`（`formal/Benitoite/Release/Refinement/TermSyntax.lean:10`） | `typeck::tests::refinement::linear_terms_are_lowered` |
| 9 | `types::refine::Pred` | `Pred`（`formal/Benitoite/Release/Refinement/TermSyntax.lean:35`） | `typeck::tests::refinement::comparison_and_logic_are_lowered` |
| 10 | `types::refine::BinderName` | 対応なし（Lean は束縛名を持たない） | `typeck::tests::refinement::body_annotation_uses_local_value_ids` |
| 11 | `types::refine::ValueEnv` | 対応なし（Lean の `SubstEnv` の値像に当たる） | `typeck::tests::refinement::dependent_argument_expected_type_uses_arg_slots` |
| 12 | `types::refine::SortError` | 対応なし（Lean は sort の誤りを表に持たない） | `typeck::tests::refinement::dependent_parameter_index_inside_nested_refinement` |
| 13 | `types::RefinedTy` | `Ty.refined`（`formal/Benitoite/Release/Refinement/Types.lean` の構成子 `refined`、`formal/Benitoite/Release/Refinement/Types.lean:71`） | `typeck::tests::refinement::equal_refined_types_compare_after_norm` |
| 14 | `types::refine::ProofSteps` | 対応なし（交換の注釈の歩数は R60） | `typeck::tests::refinement::proof_steps_only_on_top_level_functions` |
| 15 | `typeck::infer::IRefinedTy` | 対応なし（推論の中だけの型） | `typeck::tests::refinement::dependent_refinement_comparison_is_not_structural` |
| 16 | `typeck::RefineObligation` | 対応なし（処理系の義務の記録） | `typeck::tests::refinement::refine_obligations_record_reasons_and_contexts` |
| 17 | `typeck::ValueCtxId` | 対応なし（処理系の値の文脈の番号） | `typeck::tests::refinement::refine_obligation_context_records_evaluated_args` |
| 18 | `typeck::ValueCtx` | 対応なし（同上） | `typeck::tests::refinement::value_context_lists_bindings_in_scope` |
| 19 | `typeck::ValueCtxEntry` | 対応なし（同上） | `typeck::tests::refinement::refine_obligation_context_excludes_match_arm_bindings` |
| 20 | `typeck::RefineOutcome` | 対応なし（処理系の出力） | `typeck::tests::refinement::refine_outcomes_contain_no_type_variables` |
| 21 | `typeck::OutCtxEntry` | 対応なし（同上） | `typeck::tests::refinement::refine_obligation_context_excludes_closed_and_later_bindings` |
| 22 | `typeck::TesterInfo` | `TesterEntry`（`formal/Benitoite/Exchange/Syntax.lean:888`） | `typeck::tests::refinement::tester_scheme_has_lean_tester_pred` |
| 23 | `syntax::ast::RefinedType` | 対応なし（表層の構文。`Ty.refined` は `formal/Benitoite/Release/Refinement/Types.lean:71` の構成子） | `typeck::tests::refinement::record_refinement_matches_lean_field_env` |
| 24 | `syntax::ast::IntArg` | 対応なし（表層の `@proofSteps(n)` の数字の AST。Lean の `proofSteps` は `formal/Benitoite/Exchange/CheckInput.lean:75` の `defaultProofSteps`） | `typeck::tests::refinement::constant_outside_width_is_rejected` |

### 1.2 変更の型（10）

| # | Rust の名前 | Lean の名前 | テストの完全名 |
|---|---|---|---|
| 25 | `types::Ty` | `Ty`（`formal/Benitoite/Release/Refinement/Types.lean:55`） | `typeck::tests::refinement::equal_refined_types_compare_after_norm` |
| 26 | `typeck::infer::ITy` | 対応なし（推論の中だけの型） | `typeck::tests::refinement::dependent_argument_expected_type_uses_arg_slots` |
| 27 | `typeck::infer::Constraint` | 対応なし（制約の生成は処理系の出力） | `ir::desugar::tests::open_range_reference_passes_core_check` |
| 28 | `typeck::TypeckOutput` | 対応なし（処理系の出力） | `typeck::tests::refinement::refine_obligations_record_reasons_and_contexts` |
| 29 | `syntax::ast::TypeExpr` | 対応なし（表層の構文） | `typeck::tests::refinement::range_parameter_alias_expands_like_lean_path_alias` |
| 30 | `types::NamedType` | 対応なし（表層の名前の型） | `typeck::tests::refinement::record_declared_after_function_is_visible_in_signature` |
| 31 | `syntax::ast::AliasDecl` | 対応なし（表層の別名） | `typeck::tests::refinement::refined_alias_expands_like_lean_window_example` |
| 32 | `types::TypeParamKind` | 対応なし（表層の kind） | `typeck::tests::refinement::alias_range_argument_kind_mismatch_is_rejected` |
| 33 | `syntax::ast::Attribute` | 対応なし（表層の注釈） | `typeck::tests::refinement::proof_steps_only_on_top_level_functions` |
| 34 | `resolve::BindingKind` | 対応なし（名前解決の種類） | `typeck::tests::refinement::range_parameter_function_as_value_is_not_widened` |

### 1.3 公開の関数とトレイト（18）

| # | Rust の名前 | Lean の名前 | テストの完全名 |
|---|---|---|---|
| 35 | `refine::Term::shift` | Lean の名前を確かめられない（`Term` の移動の定義は無い。値の番号のずらしは `termBind`（`TermSyntax.lean:85`）に `shiftIndex`（`ValueShiftSyntax.lean:5`）を渡す形。探した語 `Term.shift`・`shiftV`） | `typeck::tests::refinement::dependent_parameter_index_inside_nested_refinement` |
| 36 | `refine::Term::bind` | `termBind`（`formal/Benitoite/Release/Refinement/TermSyntax.lean:85`） | `typeck::tests::refinement::dependent_parameter_index_outside_refinement` |
| 37 | `refine::Term::sort` | `Term.HasSort`（`formal/Benitoite/Release/Refinement/Context.lean:102`） | `typeck::tests::refinement::alias_value_parameter_type_without_sort_is_rejected` |
| 38 | `refine::Pred::shift` | `Pred.shiftV`（`formal/Benitoite/Release/Refinement/ValueShiftSyntax.lean:46`） | `typeck::tests::refinement::dependent_function_argument_does_not_capture_outer_value` |
| 39 | `refine::Pred::bind` | `predBind`（`formal/Benitoite/Release/Refinement/TermSyntax.lean:109`） | `typeck::tests::refinement::dependent_argument_expected_type_uses_arg_slots` |
| 40 | `refine::Pred::and` | `Pred.and`（`formal/Benitoite/Release/Refinement/TermSyntax.lean:46`） | `typeck::tests::refinement::comparison_and_logic_are_lowered` |
| 41 | `refine::Pred::check_sorts` | `Pred.Sorted`（`formal/Benitoite/Release/Refinement/Context.lean:105`） | `typeck::tests::refinement::alias_value_parameter_type_without_sort_is_rejected` |
| 42 | `types::Ty::norm` | `Ty.norm`（`formal/Benitoite/Release/Refinement/Normalize.lean:16`） | `typeck::tests::refinement::equal_refined_types_compare_after_norm` |
| 43 | `types::Ty::base` | `fieldBase`（`formal/Benitoite/Release/Refinement/Surface/Basic.lean:463`） | `typeck::tests::refinement::ctor_fields_keep_only_base_types` |
| 44 | `types::Ty::shift_values` | `Ty.shiftV`（`formal/Benitoite/Release/Refinement/ValueShiftSyntax.lean:9`） | `typeck::tests::refinement::result_type_index_counts_all_parameters` |
| 45 | `types::Ty::bind_values` | `Ty.bind`（`formal/Benitoite/Release/Refinement/Context.lean:441`） | `typeck::tests::refinement::record_refinement_matches_lean_field_env` |
| 46 | `types::Ty::has_refinement` | Lean の名前を確かめられない（探した語 `has_refinement`・`HasRefinement`） | `typeck::tests::refinement::flow_to_unrefined_type_adds_no_obligation` |
| 47 | `types::Ty::refined` | `Ty.refined`（`formal/Benitoite/Release/Refinement/Types.lean:71`） | `typeck::tests::refinement::equal_refined_types_compare_after_norm` |
| 48 | `types::RefinedTy::base` | `Ty.refined` の基（`formal/Benitoite/Release/Refinement/Types.lean:71`） | `typeck::tests::refinement::equal_refined_types_compare_after_norm` |
| 49 | `types::RefinedTy::binder` | 対応なし（Lean は束縛名を持たない） | `typeck::tests::refinement::body_annotation_matches_signature_representation` |
| 50 | `types::RefinedTy::pred` | `Ty.refined` の述語（`formal/Benitoite/Release/Refinement/Types.lean:71`） | `typeck::tests::refinement::equal_refined_types_compare_after_norm` |
| 51 | `types::FnTy::is_dependent` | `Ty.dependentFn`（`formal/Benitoite/Release/Refinement/Types.lean:72`） | `typeck::tests::refinement::dependent_refinement_comparison_is_not_structural` |
| 52 | `refine::SortCtx` | Lean の名前を確かめられない（候補 `Ctx`、`Term.HasSort`（`formal/Benitoite/Release/Refinement/Context.lean:102`）。探した語 `SortCtx`・`Ctx`） | `typeck::tests::refinement::dependent_parameter_index_inside_nested_refinement` |

行数: 24＋10＋18＝52。第10節の 24＋10＋18＝52 と一致する。Lean に対応が無い行は 23 行、Lean の名前を確かめられない行は 3 行（`Term.shift`・`Ty.has_refinement`・`SortCtx`）（#10・#11・#12・#14〜#21・#23・#24・#26〜#34・#49 のうち、対応なしと書いた行）。

## 2. Lean の名前の必須の行

| Lean の名前 | Rust の名前 | テストの完全名 |
|---|---|---|
| `AliasDecl.expandOpen`（`formal/Benitoite/Release/Refinement/Surface/RangeAliases.lean:85`） | `typeck::decls::alias_type`（`crates/benitoite/src/typeck/decls.rs:1319`） | `typeck::tests::refinement::range_parameter_alias_expands_like_lean_path_alias` |
| `AliasDecl.expandOpen_annotation`（`formal/Benitoite/Release/Refinement/Surface/RangeAliases.lean:100`） | `typeck::context::Body::annotation`（`crates/benitoite/src/typeck/context.rs:544`） | `typeck::tests::refinement::body_annotation_matches_signature_representation` |
| `RangeArguments`（`formal/Benitoite/Release/Refinement/Surface/RangeAliases.lean:18`） | `types::signature::RangeSignature`（`crates/benitoite/src/types/signature.rs:35`） | `typeck::tests::refinement::user_range_parameter_is_instantiated_per_call` |
| `aliasRangeEnv`（`formal/Benitoite/Release/Refinement/Surface/RangeAliases.lean:22`） | Rust の同名の関数は無い（近い `alias_value_images`・`alias_type`） | `typeck::tests::refinement::range_parameter_alias_expands_like_lean_path_alias` |

## 3. 群 F までで足した型と関数

| Rust の名前 | Lean の名前 | テストの完全名 |
|---|---|---|
| `types::Ty::erase_refinements` | 対応なし（IR の型を作る処理系の関数） | `types::erase_refinement_tests::erase_refinements_removes_nested_refinements` |
| `types::builtin::RangeIndex::instantiate_indices` | `RangeIx.inst`（`formal/Benitoite/Release/Refinement/ScopeSyntax.lean:84`） | `ir::desugar::tests::open_range_reference_passes_core_check` |
| `types::signature::RangeSignature::admits_indices` | 範囲の列の個数と種類は `Surface.RangeArguments`（`formal/Benitoite/Release/Refinement/Surface/RangeAliases.lean:18`）、標準の組み込みの追加の条件は `Surface.RangeStandard.RangeCheck`（`Surface/RangeStandard.lean:119`）、全ての具体化についての意味の条件は `Surface.OpenSurface.RangesAdmit`（`Surface/OpenSurface.lean:59`。前の二つから `RangeStandard.ranges_of_check`（同 129 行）で導く）。同値ではない: Rust は外側が `TOP` で内側が範囲変数の組を保守的に断る（Lean より狭い）。Lean の `OpenLeafFormation.AdmitsCheck`（型引数の制約・型と行の形成など）は別の概念で、この関数の対応ではない（段末レビュー RV-R10a-stage の所見 13 で直した。取りまとめ） | `ir::desugar::tests::core_rejects_range_counterexamples` |
| `types::signature::RangeSignature::instantiate_indices` | `RangeIx.inst`（`formal/Benitoite/Release/Refinement/ScopeSyntax.lean:84`） | `ir::desugar::tests::open_range_reference_passes_core_check` |
| `ir::core_ir::ValKind::Builtin.ranges` | `Val.prim` の範囲引数（`formal/Benitoite/Release/Refinement/ApplicationInputs.lean:64`） | `ir::desugar::tests::open_range_reference_passes_core_check` |
| `ir::core_ir::ValKind::TopFn.ranges` | `Val.fnRef` の範囲引数（`formal/Benitoite/Release/Refinement/Typing.lean:171`） | `ir::desugar::tests::core_rejects_range_variables_outside_and_wrong_length` |

## 4. 義務の段別の判定

| # | 義務 | R10a の判定 | 根拠 | 残り |
|---|---|---|---|---|
| #1 | 表層の構文・型付け・別名・record・判定の関数・署名を同じ形に作る | 一部 | `r10a.23`・`.25`・`.29`、`typeck::tests::refinement::range_parameter_alias_expands_like_lean_path_alias`、`ir::desugar::tests::tester_lowers_to_constructor_test` | R50・R10b |
| #2 | 別名の型引数の捕獲 | 満たした | `typeck::tests::refinement::alias_type_argument_capturing_a_local_value_is_rejected` | R50 |
| #36 | 07-04 の範囲の記述と処理系の整合 | 満たした | R10a は義務の残る篩を受理せず、義務の無い篩型・生成判定関数・利用者の範囲パラメータを受理する。07-04 の範囲の段落（`RangeTyping`・`Surface.OpenSurface`）と受理の形が食い違わないことを `r10a.31/results.md` に記録した | 各 R 段 |
| O124 | 篩の整数の定数と項の sort が全幅を表し、範囲外を表現外で断る | 満たした | `types::refine::tests::integer_constants_cover_all_widths` と `typeck::tests::refinement::constant_outside_width_is_rejected` | R10b・R40・R50・V10 |
| O146 | `@proofSteps(n)` の構文・置ける宣言・値の形・表 | 一部 | `typeck::tests::refinement::proof_steps_only_on_top_level_functions` | R60・R70・V10 |
| O167 | 構文・名前解決・述語の写しで断る制限 | 一部 | `typeck::tests::refinement::comparison_and_logic_are_lowered`、各制限のゴールデン | R20・R10b・R40・R60・V10 |
| O170 | 確定した構文・署名を parser へ反映する | 満たした | `cargo test -p benitoite --test spec_examples` | R60・D10 |

## 5. R10b 以降へ送る一覧

| 形 | 今の結果 | 出どころ | 担当 |
|---|---|---|---|
| 束縛の注釈の義務 | E0473 | `r10a.28` 第7節 | R10b |
| 呼び出しの引数の義務 | E0473 | 同上 | R10b |
| 戻り値の Flow の義務 | E0473 | 同上 | R10b |
| 篩付きの record の構築 | 処理系の不具合 | `r10a.24` | R10b |
| 依存する篩の比較 | 処理系の不具合 | `r10a.28` | R10b |
| 判定の関数を値として使う形 | E0401 | `r10a.29` | R10b |
| `match` の腕の束縛を開いた範囲の組み込みへ渡す形 | E0519 | `r10a.29a` | R10b |
| `uses File.Read`（`TOP`）と範囲変数の組 | E0519（Lean より狭い） | `r10a-e-fix` | R10b |
| 名前付きの引数の `ArgSlot` が文脈に無い形 | E0473 の文脈不足 | `r10a-e-fix` | R10b |
| ハンドラの節の引数・リストのパターンの残りの文脈 | 文脈に入らない | `r10a-e-fix` | R10b |
| `bindParams` に当たる引数の移し | 未実装 | `r10a-e-fix` | R10b |
| 篩を持つ record の欄の交換の書き出し | 処理系の不具合 | `r10a.30` | R50 |
| 開いた範囲の `prim`・`fnRef` の交換の書き出し | 版の外として停止 | `r10a.30` | R50 |
| 範囲の変数を含む型の交換の書き出し | `rvar outside signature/rkinds` | `r10a.30` | R50 |

### 5.1 群 F の確かめで足した形

| 形 | 今の結果 | 出どころ | 担当 |
|---|---|---|---|
| 判定の関数の結果を `not`・`and`・`=` の被演算子にする | E0401 | RV-R10a.F の F-6 | R10b |
| 判定の関数の結果を `match`・`Option.Some` で照合する | E0401 | 同 | R10b |
| 判定の関数の結果を二つ並べたリスト | 処理系の不具合（`dependent refinement comparison reached type checking`、終了状態 3） | 同 | R10b |
| 判定の関数を呼ぶラムダを結果型なしで `List.filter` へ渡す | E0401 | 同 | R10b |
| 範囲パラメータを持つ利用者の関数を値として使う・名前だけのパイプ | 処理系の不具合（`range parameter function value reached type checking`、終了状態 3） | 同 | R10b・R30 |
| 範囲が効果だけに現れる関数を呼ぶ | 処理系の不具合（`user range parameter was not determined by call arguments`、終了状態 3） | 同 | R10b |
| 関数型の引数の潜在エフェクトにだけ範囲がある呼び出し（`invoke[range R: path](f: function() -> Unit uses File.Read[R])` に `read` を渡す。実引数の型に範囲の像がある） | 処理系の不具合（`user range parameter was not determined by call arguments`、終了状態 3。`collect_range_indices` が関数型の潜在エフェクトを読まない） | RV-R10a-stage の所見 6 | 段末の処置で直した（その3。範囲の像が値引数の型にも関数型の潜在エフェクトにも無い形は、上の行のとおり R10b） |
| data の構成子の欄に篩型（`data Box` の `Box(Integer{v \| 0 < v})`。構成子を呼ばなくても止まる） | 処理系の不具合（`refined type reached type checking`、終了状態 3） | RV-R10a-stage の所見 12 | R10b（欄の型の変換、構築の時の義務、照合の側の事実） |
| `implement` の対象の型引数に篩型（`implement C[Integer{v \| 0 < v}]`） | 処理系の不具合（`refined type reached type checking`、終了状態 3） | RV-R10a-stage の所見 12 | R10b（実装の対象の型の形成、メソッドの署名の照合での篩の扱い） |
| 呼び出しの結果を開いた範囲の組み込みへ直接渡す | E0519 | 同 | R10b |
| 篩型の引数を持つ利用者の関数（呼ばれない） | コア IR の検査を通る（F-2 の後） | F-2 | R10b |
| 篩型の定数（`const c: Integer{v \| true} = 1`、`const c: List[Integer{v \| 0 < v}] = []`） | 処理系の不具合（`refined type reached type checking`、終了状態 3。`typeck/decls.rs` の定数の型） | RV-R10a.F-confirm（取りまとめが一覧に足した） | R10b |
| 出どころの正しい値の、篩の位置への流れ（`Reference.set(value: x)`、`needl([x])` など。`x` は篩型の引数） | E0473（利用者のモジュールの全ての値の流れに義務を付けたため） | RV-R10a-stage の所見 1 の後の洗い出しの D3（設計者の決定 (b)） | R10b（含意の判定） |
| `@external` の結果型（入れ子を含む）に篩を書いた宣言 | E0821 | 同じ洗い出しの D4 | R10b（外部の結果の述語を確かめるか、断ったままにするか） |
| `uses` を書かないラムダの中で開いた範囲の組み込みを呼ぶ（外側の関数が `uses File.Read[R]` を宣言していても） | E0519（ラムダの潜在エフェクトを宣言で比べるため） | RV-R10a-stage の所見 7 の処置 | R10b（ラムダの効果を推論で決める形を受けるか） |
| 範囲パラメータを持つ関数の本体に、開いた範囲の列を持つ利用者の関数の参照が残るプログラムを、閉じた範囲で呼んで実行する | 処理系の不具合（実行の段、終了状態 3） | RV-R10a-stage の所見 8 の処置 | R30（実行時の範囲の列の表現） |
