# R40 の後の再棚卸しの表（R40.27）

2026-11-20。作業木 `<repo>`（ブランチ `m014/r40.e`）、基準 B_WORK `c12350057356a5eb90f9c3b0db570250980c42c0` の版で、[inventory.md](../inventory.md) の全行と [obligations.md](../obligations.md) の22義務・17申し送り・R50 へ送った義務の各行に、R40 の後の入口（処理系の宣言・組込みの表・Lean の参照先）と試験の完全名を書いた。`src/` は `crates/benitoite/src/`、`std/` は `src/prelude/stdlib/`、`L/` は `formal/Benitoite/Release/Refinement/` を指す。

試験の完全名は次の形で書く。存在と成功の確かめは [results.md](results.md) 第3節・第4節にある。

- `lib: <模塊の経路>::<関数名>` は `cargo test -p benitoite --lib -- --exact <模塊の経路>::<関数名>`。
- `<ターゲット>: <関数名>` は `cargo test -p benitoite --test <ターゲット> -- --exact <関数名>`。
- `test_derive: <クラス>.<メソッド>` は `python3 -B tools/derive/test_derive.py -v <クラス>.<メソッド>`（unittest の名前）。
- `golden: golden_suite[<filter>]` は環境変数 `BENITOITE_GOLDEN_FILTER=<filter>` を付けた `cargo test -p benitoite --test golden -- --exact golden_suite`。

全標準本体の回帰の四件（`lib: typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics`、`lib: ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names`、`lib: resolve::tests::all_stdlib_sources_resolve`、`lib: pipeline::tests::cli_entry_checks_reachable_standard_bodies_only`）は、標準の本体の全ての行に共通する。下の表では「四件」と略す。

「残る段」は、R40 の後に残る分を受け持つ段である。「R50/V10 に残す」は obligations.md の「残る段」の欄と同じ意味で使う。

## 1. inventory.md 第2節（九モジュールの関数）

### 1.1 Range（`std/Range.bnt`）

| 関数・型 | R40 の後の入口 | 試験の完全名 | 残る段 |
|---|---|---|---|
| `record CheckedInteger` | 欄 `minimum <= value <= maximum` の篩付きの opaque record。Lean `InternalContracts.checkedIntegerType` | `lib: typeck::tests::refinement::range_checked_records_match_lean_predicates`、`lib: typeck::tests::refinement::checked_names_denote_lean_refined_types`、`checked_args: range_checked_integer_hides_all_representation_operations`、`desugar_export: export_checked_records_match_lean_types` | R50（篩付きの欄の交換。第7節） |
| `data RangeError` | 変更なし（DET-L21） | `refinement_domains: range_integer_boundaries_and_error_show_are_preserved` | なし |
| `checkInteger` | 本体 b016、成功値は篩付きの `CheckedInteger` | `refinement_domains: range_integer_boundaries_and_error_show_are_preserved`、`refinement_domains: range_checked_type_positions_follow_lean_entry`、四件 | なし |
| `minimum`・`maximum`・`value` | 精密 `Integer{r \| r = CheckedInteger.<欄>(checked)}`（引数名 `checked`）。Lean `%Range.minimum.refined` 等 | `lib: typeck::tests::refinement::range_projection_signatures_match_lean`、`lib: typeck::tests::refinement::collision_names_point_to_refined_definitions`、`refinement_domains: range_checked_projection_facts_follow_lean_entry`、`lib: typeck::tests::refinement::public_projections_follow_lean_rows` | 設計書 03-06 の引数名は R40.28 |
| `record CheckedLength[T]` | 欄の依存 `length = List.length(values)` と端点の篩付き。Lean `checkedLengthType` | `lib: typeck::tests::refinement::range_checked_records_match_lean_predicates`、`declarations: checked_lists_hide_representation_and_bind_indices_to_their_list`、`desugar_export: export_checked_records_match_lean_types` | R50（同上） |
| `data LengthError` | 変更なし | `runtime_builtins: checked_lists_preserve_inputs_and_error_boundaries` | なし |
| `checkLength` | 本体 b020、成功値は篩付き | `runtime_builtins: checked_lists_preserve_inputs_and_error_boundaries`、`refinement_domains: range_checked_type_positions_follow_lean_entry`、四件 | なし |
| `lengthMinimum`・`lengthMaximum`・`checkedLength`・`lengthValues` | 精密（b021〜b024 の精密側） | `lib: typeck::tests::refinement::range_projection_signatures_match_lean`、`lib: typeck::tests::refinement::collision_names_point_to_refined_definitions`、`refinement_domains: range_checked_projection_facts_follow_lean_entry`、`refinement_domains: range_public_projection_parameters_follow_lean_entry` | なし |
| `record CheckedIndex[T]` | 欄 `0 <= index < List.length(values)` の篩付き。Lean `checkedIndexType` | `lib: typeck::tests::refinement::range_checked_records_match_lean_predicates`、`desugar_export: export_checked_records_match_lean_types` | R50（同上） |
| `data IndexError` | 変更なし | `runtime_builtins: checked_lists_preserve_inputs_and_error_boundaries` | なし |
| `checkIndex` | 本体 b025、成功値は篩付き | `runtime_builtins: checked_lists_preserve_inputs_and_error_boundaries`、`refinement_domains: range_checked_type_positions_follow_lean_entry` | なし |
| `indexValue`・`indexValues` | 精密（b026・b027 の精密側） | `lib: typeck::tests::refinement::range_projection_signatures_match_lean`、`refinement_domains: range_public_projection_annotations_follow_lean_entry`、`refinement_domains: range_checked_annotations_follow_lean_entry` | なし |
| `get` | 精密（`Internal.CheckedIndex.get`、本体は非公開の `getFront`） | `refinement_domains: range_get_matches_the_retained_list_index`、`lib: typeck::tests::refinement::collision_names_point_to_refined_definitions` | なし |
| `implement Show`（3件） | 変更なし | `refinement_domains: range_integer_boundaries_and_error_show_are_preserved`、`stdlib_doc_examples: standard_doc_examples_behave_as_written` | なし |
| （新）`getFrom[T, U]` | `Internal.sameLengthGet`（公開名 `Range.getFrom`）。依存列は元の値で具体化（J-R40-22） | `refinement_domains: range_get_from_calls_follow_lean_entry`、`refinement_domains: range_get_from_projection_rows_follow_lean_entry`、`refinement_domains: value_arguments_instantiate_dependent_calls`、`refinement_domains: o143_same_length_index_is_usable` | なし |
| 読者: 区間解析の function summary | `src/typeck/interval/` の `checkInteger`・`value` の認定は名前と引数の対応のまま | `lib: typeck::interval::tests::range_calls::range_projection_matches_lean_bounds_and_following_arithmetic`、`lib: typeck::interval::tests::range_calls::range_projection_preserves_original_binding_and_distinct_nested_origins`、`lib: typeck::interval::tests::range_calls::user_range_module_alias_is_not_the_standard_declaration`、`desugar_export: interval::export_interval_range` | R50（区間の比較の除外を戻す。第7節） |

### 1.2 NonEmptyList（`std/NonEmptyList.bnt`）

| 関数・型 | R40 の後の入口 | 試験の完全名 | 残る段 |
|---|---|---|---|
| `type NonEmptyList[T] = List[T]{xs \| 0 < List.length(xs)}` | 篩付きの List の別名（Lean `nonemptyType`）。名目の record から移した（D33・J-R40-4） | `refinement_domains: o142_nonempty_list_is_usable`、`lib: typeck::tests::variance::inferred_variances_verify`、`declarations: checked_lists_hide_representation_and_bind_indices_to_their_list`、`refinement_domains: expected_branch_merges_keep_nonempty_type_arguments` | D10（名目・表示の差の案内）、CHANGELOG は R40.28 か段の締め |
| `data EmptyListError` | 変更なし | `runtime_builtins: checked_lists_preserve_inputs_and_error_boundaries` | なし |
| `fromList` | 本体 b029（`match values with [] -> Error / [_, .._] -> Ok(values)`） | `runtime_builtins: checked_lists_preserve_inputs_and_error_boundaries`、`refinement_domains: o142_nonempty_list_is_usable`、`refinement_domains: value_arguments_instantiate_dependent_calls` | なし |
| `toList` | 本体 b030、精密 `List[T]{r \| 0 < L(r) and L(r) = L(value)}` | `lib: typeck::tests::refinement::collision_names_point_to_refined_definitions`、`refinement_domains: o142_nonempty_list_is_usable` | なし |
| `head` | 本体 b031、非空の List を受け T を返す | `refinement_domains: o142_nonempty_list_is_usable`、`lib: typeck::tests::refinement::collision_names_point_to_refined_definitions` | なし |
| `tail` | 本体 b032、精密 `List[T]{r \| L(r) = L(value) - 1}` | `refinement_domains: o142_nonempty_list_is_usable`、`lib: typeck::tests::refinement::collision_names_point_to_refined_definitions` | なし |
| `map` | 本体 b033・b105（`List.map` の一行）、精密 `List[U]{r \| 0 < L(r) and L(r) = L(value)}` | `lib: typeck::tests::refinement::collision_names_point_to_refined_definitions`、`runtime_builtins: checked_lists_share_elements_and_map_effects_in_order`、`lib: pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | なし |
| `implement Show[EmptyListError]` | 変更なし | `stdlib_doc_examples: standard_doc_examples_behave_as_written` | なし |

### 1.3 List（`std/List.bnt`）

| 関数 | R40 の後の入口 | 試験の完全名 | 残る段 |
|---|---|---|---|
| `length` | 精密 `Integer{r \| r = List.length(xs)}`（p262 の精密側） | `lib: typeck::tests::refinement::list_length_signature_and_local_return_certificate`、`refinement_domains: list_length_precise_result_positions`、`refinement_domains: o131_list_length` | R50（`outsideDependentFunction` の除外。第7節） |
| `isEmpty` | 精密 `r = true ⇔ L(xs) = 0`（J-R40-2 案 A、R40.30） | `lib: typeck::tests::refinement::list_length_relation_signatures_match_lean`、`refinement_domains: list_length_relations_follow_lean_entry` | docs/todo の候補（if の枝で使えない。第7節） |
| `head` | 組込みの表の精密な型（`source0`、J-R40-14） | `lib: typeck::tests::refinement::precise_builtin_schemes_match_lean`、`lib: typeck::tests::refinement::precise_builtin_constructor_facts_are_used`、`refinement_domains: list_head_tail_append_precise_results` | なし |
| `tail` | 同上 | `lib: typeck::tests::refinement::precise_builtin_schemes_match_lean`、`lib: typeck::tests::refinement::precise_builtin_empty_tail_through_map_preserves_inference`、`refinement_domains: list_head_tail_append_precise_results` | なし |
| `get` | 変更なし（K09）。宣言は `Option[T]` のまま（`std/List.bnt` 28行を読んで確かめた） | `lib: builtins::table::tests::precise_scheme_bases_match_declarations`、`lib: builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent` | なし（署名が変わらないことを直接確かめる行は無い。第8節の申し送り） |
| `prepend` | 精密（R40.30） | `lib: typeck::tests::refinement::list_length_relation_signatures_match_lean`、`refinement_domains: list_length_relations_follow_lean_entry` | なし |
| `append` | 精密 `List[T]{L(r) = L(xs) + 1}`（`.bnt` の宣言） | `lib: typeck::tests::refinement::list_append_signature_matches_lean`、`refinement_domains: list_append_closing_rows_follow_lean_entry`、`refinement_domains: list_head_tail_append_precise_results` | なし |
| `concatenate` | 精密（R40.30） | `lib: typeck::tests::refinement::list_length_relation_signatures_match_lean`、`refinement_domains: list_length_relations_follow_lean_entry` | なし |
| `reverse` | 精密（R40.30） | 同上 | なし |
| `take`・`drop`・`range`・`contains`・`sort` | 変更なし | `lib: builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent`、四件 | なし |
| `map` | 本体 b001・b103（head・tail と rest）、精密 | `lib: typeck::tests::refinement::list_map_filter_signatures_match_lean`、`refinement_domains: list_map_filter_precise_results`、`refinement_domains: list_map_filter_bodies_check_as_user_definitions`、`runtime_builtins: list_map_filter_callbacks_run_once_in_order` | 性能 short は取りまとめ（第5節の申し送り3） |
| `mapFrom`（非公開） | 本体 b101・b129、精密 | `lib: typeck::tests::refinement::list_map_filter_signatures_match_lean`、`lib: typeck::tests::refinement::collision_names_point_to_refined_definitions` | なし |
| `filter` | 本体 b002・b104、精密 | `lib: typeck::tests::refinement::list_map_filter_signatures_match_lean`、`refinement_domains: list_map_filter_precise_results`、`runtime_builtins: list_map_filter_callbacks_run_once_in_order` | 同上 |
| `filterFrom`（非公開） | 本体 b102・b130、精密 | `lib: typeck::tests::refinement::list_map_filter_signatures_match_lean` | なし |
| `fold`・`forEach`・`any`・`all`・`find` と非公開の `…From` 5件 | 変更なし（添字 `i` と `get` の本体） | 四件 | なし |
| （新）`at[T]` | `Internal.safeGet`（公開名 `List.at`）、本体は非公開の `getFront`（p377） | `refinement_domains: list_at_calls_follow_lean_entry`、`refinement_domains: safe_list_access_returns_the_selected_element`、`refinement_domains: and_condition_boundaries_follow_lean_entry` | なし |
| （新・非公開）`getFront` | p377 `%List.getFront`、`StandardSafe.frontSig` | `lib: typeck::tests::refinement::front_getter_signature_matches_lean`、`lib: typeck::tests::refinement::private_front_getter_is_not_callable`、`lib: builtins::funcs::list::tests::front_getters_match_lean_reply` | なし |

### 1.4 Bytes（`std/Bytes.bnt`）

| 関数 | R40 の後の入口 | 試験の完全名 | 残る段 |
|---|---|---|---|
| `empty` | 変更なし（p121） | `lib: builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent` | なし |
| `fromList`・`toList`・`length` | 精密（J-R40-2 案 A、R40.31。p125・p135・p129 の精密側） | `lib: typeck::tests::refinement::bytes_string_length_signatures_match_lean`、`refinement_domains: bytes_string_length_relations_follow_lean_entry`、`refinement_domains: o132_bytes_length` | なし |
| ほか12関数 | 変更なし | `lib: builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent`、四件 | なし |

### 1.5 String（`std/String.bnt`）

| 関数 | R40 の後の入口 | 試験の完全名 | 残る段 |
|---|---|---|---|
| `byteLength`・`characterCount` | 精密（結果と measure の等号。R40.31） | `lib: typeck::tests::refinement::bytes_string_length_signatures_match_lean`、`refinement_domains: bytes_string_length_relations_follow_lean_entry`、`refinement_domains: o130_string_lengths` | R50（PureJson の4定義の区間の比較。第7節） |
| `fromCharacters` | 精密 `String{r \| String.characterCount(r) = List.length(cs)}`（J-R40-18 案 A、R40.37） | `lib: typeck::tests::refinement::from_characters_signature_matches_lean`、`refinement_domains: from_characters_conversion_follows_lean_rows` | なし |
| ほか25関数 | 変更なし | `lib: builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent`、四件 | なし |
| （新）`charactersIn` | p380、宣言・δ・結果の篩（R40.18） | `lib: builtins::funcs::string::tests::characters_in_follows_lean_run`、`refinement_domains: characters_in_branches_follow_lean_rows`、`refinement_domains: o127_string_character_range` | なし |

### 1.6 Map（`std/Map.bnt`）

| 関数 | R40 の後の入口 | 試験の完全名 | 残る段 |
|---|---|---|---|
| `empty`・`get`・`contains` | 変更なし | `lib: builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent` | なし |
| `size`・`set`・`remove`・`keys`・`values` | 精密（J-R40-2 案 A、R40.32） | `lib: typeck::tests::refinement::map_size_relation_signatures_match_lean`、`refinement_domains: map_size_relations_match_lean_entry`、`refinement_domains: o133_map_size_and_variance` | なし |
| `fromList`・`toList` | 精密（`precisionProvider`） | `lib: typeck::tests::refinement::map_set_list_conversions_match_lean`、`refinement_domains: map_set_list_conversion_contracts`、`refinement_domains: map_set_from_list_type_argument_inference` | なし |
| `map` | 本体（`replaceValues` を使う）b008・b108、精密 | `lib: typeck::tests::refinement::map_set_higher_signatures_match_lean`、`refinement_domains: map_set_higher_precise_results`、`runtime_builtins: map_set_map_filter_callbacks_keep_key_order` | なし |
| `filter` | 本体（bind の列）b009・b109、精密 | 同上 | なし |
| `fold`・`forEach` | 変更なし | `runtime_builtins: map_and_set_source_functions_call_in_key_order_once_and_use_the_results`、四件 | なし |
| （新・非公開）`replaceValues` | 組込み p076 `%Map.replaceValues`（非公開の `@builtin` 宣言に篩付きの署名） | `lib: typeck::tests::refinement::replace_values_signature_matches_lean`、`lib: typeck::tests::refinement::private_replace_values_is_not_callable`、`lib: typeck::tests::refinement::replace_values_rejects_filtered_values`、`lib: builtins::funcs::map::tests::replace_values_keeps_keys_and_order` | なし |

### 1.7 Set（`std/Set.bnt`）

| 関数 | R40 の後の入口 | 試験の完全名 | 残る段 |
|---|---|---|---|
| `empty`・`contains` | 変更なし | `lib: builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent` | なし |
| `size`・`add`・`remove`・`union`・`intersection`・`difference` | 精密（J-R40-2 案 A、R40.33。union は右結合の上下限） | `lib: typeck::tests::refinement::set_size_relation_signatures_match_lean`、`refinement_domains: set_size_relations_match_lean_entry`、`refinement_domains: o134_set_size_and_invariance` | なし |
| `fromList`・`toList` | 精密（`precisionProvider`） | `lib: typeck::tests::refinement::map_set_list_conversions_match_lean`、`refinement_domains: map_set_list_conversion_contracts` | なし |
| `map`・`filter` | 本体（`toList` → `List.map`/`filter` → `fromList`）b012・b013・b110・b111、精密 | `lib: typeck::tests::refinement::map_set_higher_signatures_match_lean`、`refinement_domains: map_set_higher_precise_results`、`runtime_builtins: map_set_map_filter_callbacks_keep_key_order` | なし |
| `fold`・`forEach` | 変更なし | `runtime_builtins: map_and_set_source_functions_call_in_key_order_once_and_use_the_results`、`runtime_builtins: map_and_set_standard_traits_show_combine_and_empty` | なし |

### 1.8 Codec（`std/Json/Codec.bnt`）

Codec の公開の関数の署名と本体は変えていない。篩を持つ欄の decode は、生成器が通常の decode の後に置く後処理で扱う（L40 の `StandardDecode.decodeThen`）。

| 関数・型 | R40 の後の入口 | 試験の完全名 | 残る段 |
|---|---|---|---|
| `data PathPart`・`record ConversionError` | 変更なし。篩の検査の失敗も同じ record で返す（J-R40-6） | `l21_json: refined_decode_rejects_first_failing_field`、`l21_json: codec_extra_key_path_escapes_untrusted_key` | docs/todo の候補（`expected` の表示。第7節） |
| `kind`〜`rejectExtra`（7）と非公開7 | 変更なし。後処理は全欄の通常の decode の後に lo → hi → 全体の順 | `l21_json: refined_record_decode_checks_in_order`、`lib: typeck::tests::trust_boundary::refined_record_decode_postprocess_checks`、`l21_json: codec_roundtrips_strict_numbers_and_relative_paths` | なし |
| `encodeString`〜`decodeFloat`（8）、容器の6 | 変更なし | `l21_json: codec_roundtrips_strict_numbers_and_relative_paths` | なし |
| `implement Show[ConversionError]` | 変更なし | `l21_json: refined_decode_rejects_first_failing_field` | なし |
| 後処理と `Refinement.check` | 検査の前の値に篩を入れない（P3 の第10節行3・4） | `l21_json: refinement_check_does_not_refine_source_before_match` | なし |

### 1.9 Property（`std/Test/Property.bnt`）

| 関数・型 | R40 の後の入口 | 試験の完全名 | 残る段 |
|---|---|---|---|
| `record Gen`・`Shrinker`・`data ShrinkStep` | 変更なし | `property_library: shrink_steps_preserve_single_transitions_and_defer_callbacks` | なし |
| `record Config`・`Counterexample`・`data CheckFailure` | 変更なし（J-R40-7 案 B: 生成不能は構築時の `Result.Error`） | `property_library: configuration_is_validated_before_any_callback`、`property_library: bounded_generators_meet_their_refinements` | なし |
| `mapSteps`・`appendSteps`・`constant`・`map`・`both` | 変更なし | `property_library: deeply_composed_skip_sequences_advance_without_stack_growth` | なし |
| `integer(low, high)` | 精密（結果の要素の型に区間の篩。乱数を比較の枝で端点の中へ収める本体） | `property_library: bounded_generators_meet_their_refinements`、`property_library: refined_generator_shapes_typecheck` | なし |
| `boolean`・`float`・`string`・`list`・`option`・`stringMap` | 変更なし | `property_library: inclusive_integers_finite_floats_unicode_and_empty_containers` | なし |
| `shrinkInteger`〜`shrinkStringMap`（7） | 変更なし | `property_library: builtin_shrinkers_have_ordered_distinct_candidates` | なし |
| `check`・`formatFailure` | 変更なし。試行と縮小の上限を保つ | `property_library: shrinking_preserves_messages_counts_all_candidates_and_replays`、`property_library: work_budget_counts_generation_continuations_and_trials_without_peeking` | なし |
| 非公開28 | 変更なし（Skip も `shrinkWork` を数える） | `property_library: unknown_continuation_at_exact_budget_reports_limit`（長い試験の `maximum_work_budget_advances_skip_sequences_without_stack_growth` は走らせていない） | なし |
| （新）`listOfLength`・`stringOfLength`・`refineShrinker` | 篩付きの生成器と縮小器（O119） | `property_library: bounded_generators_meet_their_refinements`、`property_library: refine_shrinker_skips_failing_candidates`、`property_library: refined_generator_shapes_typecheck` | なし |

## 2. inventory.md 第3節（R40 で足した関数）

| 関数 | R40 の後の入口 | 試験の完全名 | 残る段 |
|---|---|---|---|
| `Float.isFinite` ほか6、`Float32.isFinite` ほか5 | p381〜p391、宣言・δ・結果の篩・篩の中の写し（R40.17） | `lib: builtins::funcs::float::tests::classification_follows_ieee_class`、`lib: builtins::funcs::float32::tests::classification_follows_ieee_class`、`lib: typeck::tests::refinement::float_classification_results_follow_lean_rows`、`refinement_domains: float_classification_branches_follow_lean_rows`、`lib: typeck::tests::refinement::float_class_names_map_one_to_one`、`refinement_domains: o128_float_and_float32` | なし |
| `String.charactersIn` | p380（R40.18） | 第1.5節の行 | なし |
| `Scope.pathMatches`・`Scope.hostMatches` | p378・p379（R40.19） | `lib: builtins::funcs::scope::tests::path_and_host_matches_follow_lean_run`、`refinement_domains: scope_matches_branches_follow_lean_rows`、`lib: typeck::tests::refinement::path_matches_literal_absolute_pattern_maps_to_member`、`lib: typeck::tests::refinement::relative_path_pattern_in_refinement_is_rejected` | なし |
| `List.at` | 第1.3節の行 | 同 | なし |
| 非公開 `List.getFront`（と Range の非公開 `getFront`） | p377 | 第1.3節の行 | なし |
| Property の `listOfLength`・`stringOfLength`・`refineShrinker` | 第1.9節の行 | 同 | なし |
| `Range.getFrom` | 第1.1節の行 | 同 | なし |
| 非公開 `Map.replaceValues` | 第1.6節の行 | 同 | なし |
| 合成済みの名前の一覧 | `StandardModel.Completion` の合成済みの名前と処理系の登録（R40.16） | `lib: prelude::tests::composed_names_cover_standard_registrations` | なし |
| 届く範囲の計算 | `StdlibBodies::Reachable`（R40.26） | `lib: pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | なし |

## 3. inventory.md 第4節（道具と生成物の読者）

基準の版の grep（`git grep -l 'derive_inventory\|tools/derive\|generated\.json\|benitoite-derive' -- ':!docs/archive' ':!docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types'`）は、inventory.md の27ファイルから30ファイルに増えた（R40 が足した `tests/l21_json.rs`・`tests/property_library.rs`・`tools/derive/examples/Bounded.bnt`）。grep の語を含まない9ファイルを足し、39ファイルを読者として扱う。

| 読者 | R40 の後の入口 | 試験の完全名 | 残る段 |
|---|---|---|---|
| `crates/benitoite/examples/derive_inventory.rs` | 在庫の版の切り替え（R40.06b）と欄・全体・別名の読み出し（R40.06c） | `declarations: inventory_writes_refined_signatures`、`declarations: inventory_reads_refined_fields_and_aliases` | なし |
| `crates/benitoite/examples/derive_inventory/mod.rs` | 同上 | `declarations: inventory_json_preserves_resolved_types_order_spans_and_input_hashes`、`declarations: inventory_v2_preserves_kinds_anonymous_implementations_and_opaque_boundaries` | なし |
| `crates/benitoite/examples/derive_inventory/schema.rs` | 篩型の行（`Ty::Refined` を断らない） | `declarations: inventory_writes_refined_signatures` | なし |
| `crates/benitoite/examples/derive_inventory/ranges.rs` | 範囲付きの標準署名 | `declarations: inventory_preserves_ranges_and_standard_signature_relationships` | なし |
| `crates/benitoite/examples/derive_inventory/config.rs` | 設定の読み込み | `declarations: config_rejects_duplicate_unknown_and_incomplete_settings` | なし |
| `crates/benitoite/examples/derive_inventory/text.rs` | 在庫の JSON の文言 | `declarations: inventory_json_keeps_user_key_mappings_as_strings` | なし |
| `crates/benitoite/examples/derive_inventory/README.md` | 篩型の行の形の文書 | 文書のため試験なし | R40.28（設計書・文書の反映） |
| `tools/derive/derive.py` | 在庫・意味ハッシュ・生成・記録（版の番号と篩の欄） | `test_derive: Management.test_refined_inventory_reader_and_predicate_semantic_hash`、`test_derive: Management.test_record_refinement_inventory_hashes_and_edges`、`test_derive: Management.test_v4_reader_and_semantic_hash_contract`、`test_derive: Management.test_ordinary_generation_and_record_keep_baseline` | なし |
| `tools/derive/property_gen.py` | 篩の欄の生成（区間・長さ・非空・文字数） | `test_derive: PropertyGeneration.test_independent_refinements_generate_checked_values_at_zero_size`、`test_derive: PropertyGeneration.test_refined_dependency_generation`、`test_derive: PropertyGeneration.test_empty_and_unsupported_refinements_refuse_without_writes` | 生成器の篩の示し方は第4節の O119 (2) |
| `tools/derive/property_shrink.py` | 縮小の候補の篩の維持と予算 | `test_derive: PropertyGeneration.test_refined_shrink_candidates_keep_all_fields_and_work_budget` | なし |
| `tools/derive/type_graph.py` | 型の辺（別名・篩付きの容器・有限基底） | `test_derive: FiniteBases.test_refined_container_finite_bases`、`test_derive: RecursiveGeneration.test_refined_list_minimum_reserves_recursive_children_at_zero_size` | なし |
| `tools/derive/test_derive.py` | 道具の自己検査 | 全件: 67件中66件成功、`test_derive: PropertyGeneration.test_json_and_property_two_modules_all_basic_types_and_containers` が失敗（[results.md](results.md) 第5節） | 取りまとめ（失敗の処置。第8節） |
| `tools/derive/README.md` | 文書 | 文書のため試験なし | R40.28 |
| `tools/derive/config.example.json` | 設定の例 | `test_derive: Management.test_public_cli_refuses_unsupported_types_and_invalid_config` | なし |
| `tools/derive/examples/People.bnt`・`Address.bnt` | 例（篩付きの欄なし） | 例のコマンド（`derive.py check`、`benitoite check`・`test People.bnt`。[results.md](results.md) 第5節）、`desugar_export: named::export_generated_record_property` | R50（F-CONN の入力） |
| `tools/derive/examples/Bounded.bnt`（R40.24 で新規） | 区間・長さ・文字数の欄と、前の欄を参照する record・篩付きの別名 | 例のコマンド（`benitoite check`・`test Bounded.bnt`）、`l21_json: refined_decode_rejects_first_failing_field`、`property_library: refined_roundtrip_holds_for_generated_values` | なし |
| `tools/derive/examples/derive.json`・`derive.generated.json` | 例の設定と生成記録（版3の記録へ移行済み） | `derive.py check` の成功（[results.md](results.md) 第5節） | 上の test_derive の失敗の原因（第8節） |
| `crates/benitoite/tests/declarations.rs` | 在庫の統合試験 | 本表の declarations の各行 | なし |
| `crates/benitoite/tests/desugar_export/named.rs` | People.bnt の書き出し | `desugar_export: named::export_generated_record_property` | R50 |
| `crates/benitoite/tests/l21_json.rs`（新しい読者） | Bounded.bnt を読む Codec の後処理の試験 | `l21_json: refined_decode_rejects_first_failing_field` | なし |
| `crates/benitoite/tests/property_library.rs`（新しい読者） | Bounded.bnt を読む生成と往復の試験 | `property_library: refined_roundtrip_holds_for_generated_values` | なし |
| `crates/benitoite/src/typeck/tests/trust_boundary.rs` | 生成器が書く通常の関数の型検査 | `lib: typeck::tests::trust_boundary::refined_record_decode_postprocess_checks` | なし |
| `scripts/check.sh` | python_syntax の対象に `tools/derive/*.py`（構文だけ。test_derive.py は走らせない） | `check.sh` の python_syntax（取りまとめの work） | なし |
| 設計書 `03-06`・`03-08`・`06-04`・`06-06`・`07-04`（5ファイル） | 契約の説明 | 文書のため試験なし | R40.28 |
| `docs/reference/benitoite.md`・`install.md`、`docs/ja/reference/benitoite.md`・`install.md`、`docs/ja/skill/SKILL.md`、`crates/benitoite/skill/SKILL.md`、`README.md`・`CHANGELOG.md`・`AGENTS.md`（9ファイル） | 説明 | Range の引数名は `reference_examples: code_examples_in_the_language_reference_behave_as_written` が確かめる（`docs/reference/benitoite.md`）。ほかは文書のため試験なし | D10・V10（CHANGELOG の群 C の行は R40.28 か段の締め） |


## 4. obligations.md 第1節（22義務）

| 義務 | R40 の後の入口 | 試験の完全名 | 残る段 |
|---|---|---|---|
| O067 | 在庫（R40.06b・.06c）、生成器（R40.20〜.24）、Codec の後処理（R40.04・.21・.25） | 第3節の全行。`declarations: inventory_writes_refined_signatures`、`declarations: inventory_reads_refined_fields_and_aliases`、`l21_json: refined_record_decode_checks_in_order`、`l21_json: refined_decode_rejects_first_failing_field`、`test_derive.py` の全件（**67件中1件失敗**）と例の三コマンド（成功）、R40.03 の work で落ちた在庫の4件（`declarations: inventory_json_keeps_user_key_mappings_as_strings`、`declarations: inventory_json_preserves_resolved_types_order_spans_and_input_hashes`、`declarations: inventory_preserves_ranges_and_standard_signature_relationships`、`declarations: inventory_v2_preserves_kinds_anonymous_implementations_and_opaque_boundaries`） | **未完**: `test_derive.py` の1件（第8節）。それ以外はなし |
| O080 | Checked* の篩付きの record と射影、NonEmptyList の別名、map の本体、旧 Range Error の保持 | `lib: typeck::tests::refinement::range_checked_records_match_lean_predicates`、`lib: typeck::tests::refinement::range_projection_signatures_match_lean`、`runtime_builtins: checked_lists_preserve_inputs_and_error_boundaries`（lengthValues の元の List）、`refinement_domains: range_get_matches_the_retained_list_index`（element と添字の一致）、`runtime_builtins: checked_lists_share_elements_and_map_effects_in_order`（共有と map の順）、`golden: golden_suite[test/opaque-wrapper]`（等値・鍵の順）、`refinement_domains: range_integer_boundaries_and_error_show_are_preserved`（旧の失敗の値と Show）、`lib: typeck::tests::variance::inferred_variances_verify`、`declarations: checked_lists_hide_representation_and_bind_indices_to_their_list`。Lean は R40-L.01c・.02b2 の `#guard`（`r40-l.01c/`・`r40-l.02b2/results.md`） | D10 |
| O119 | 篩付きの生成器・縮小器（R40.05a・.05b）、derive の生成と縮小（R40.06d・.22・.23） | (1) `property_library: bounded_generators_meet_their_refinements`。(2) 標準の関数は型付けで示す: `property_library: refined_generator_shapes_typecheck`。derive の生成物は実行時の `Refinement.check` と失敗時の停止で示す（下の注）: `test_derive: PropertyGeneration.test_independent_refinements_generate_checked_values_at_zero_size`。(3) `property_library: refine_shrinker_skips_failing_candidates`、`property_library: bounded_shrinkers_keep_refinements`、`test_derive: PropertyGeneration.test_refined_shrink_candidates_keep_all_fields_and_work_budget`。(4) `property_library: handwritten_whole_condition_generator_rechecks`、`test_derive: Management.test_property_whole_record_and_alias_refusals_without_refined_fields`。(5) `test_derive: FiniteBases.test_refined_container_finite_bases`、`test_derive: RecursiveGeneration.test_refined_list_minimum_reserves_recursive_children_at_zero_size`。(6) J-R40-18 案 A: `refinement_domains: from_characters_conversion_follows_lean_rows`、`test_derive: PropertyGeneration.test_empty_and_unsupported_refinements_refuse_without_writes`（`byteLength` の拒否の行） | なし（(2) の derive の分の閉じ方は取りまとめが obligations.md に書くかを決める。第8節） |
| O124 | 変更しない契約（幅ごとの標準のモジュール） | `refinement_domains: o124_integer_widths_and_signs`、四件 | R40.29（段の work での再実行）、R50・V10 |
| O125 | 変更しない契約（`Byte.bnt`）。Bytes の長さの行は R40.31 | `refinement_domains: o125_byte_value_range`、`refinement_domains: o132_bytes_length`、四件 | R40.29、R50・V10 |
| O126 | `String.charactersIn` の本体 | `lib: builtins::funcs::string::tests::characters_in_follows_lean_run`、`refinement_domains: o126_character_value_range` | R50・V10 |
| O127 | `charactersIn` の宣言・δ・結果の篩・篩の中の写し | `refinement_domains: o127_string_character_range`、`refinement_domains: characters_in_branches_follow_lean_rows` | R50・V10 |
| O128 | Float・Float32 の分類11関数 | `refinement_domains: o128_float_and_float32`、`lib: builtins::funcs::float::tests::classification_follows_ieee_class`、`lib: builtins::funcs::float32::tests::classification_follows_ieee_class`、`lib: typeck::tests::refinement::float_classification_results_follow_lean_rows` | R50・V10 |
| O129 | 変更しない契約（Decimal） | `refinement_domains: o129_decimal_range_and_comparison`、四件 | R40.29、R50・V10 |
| O130 | 案 A: `byteLength`・`characterCount` の結果と measure の等号（R40.31）、`fromCharacters`（R40.37）、derive の文字数の生成と `byteLength` の拒否（R40.22） | `refinement_domains: o130_string_lengths`、`refinement_domains: bytes_string_length_relations_follow_lean_entry`、`lib: typeck::tests::refinement::bytes_string_length_signatures_match_lean`、`refinement_domains: from_characters_conversion_follows_lean_rows`、`test_derive: PropertyGeneration.test_empty_and_unsupported_refinements_refuse_without_writes` | R50・V10 |
| O131 | head・tail・append・map・filter・length と案 A の reverse・prepend・concatenate・isEmpty | `refinement_domains: o131_list_length`、`lib: typeck::tests::refinement::precise_builtin_schemes_match_lean`、`lib: typeck::tests::refinement::list_append_signature_matches_lean`、`lib: typeck::tests::refinement::list_map_filter_signatures_match_lean`、`lib: typeck::tests::refinement::list_length_signature_and_local_return_certificate`、`lib: typeck::tests::refinement::list_length_relation_signatures_match_lean`、`refinement_domains: list_length_relations_follow_lean_entry` | R50・V10 |
| O132 | 案 A: Bytes の fromList・toList・length | `refinement_domains: o132_bytes_length`、`lib: typeck::tests::refinement::bytes_string_length_signatures_match_lean`、`refinement_domains: bytes_string_length_relations_follow_lean_entry` | R50・V10 |
| O133 | Map の toList・fromList・map・filter と案 A の size・set・remove・keys・values、P3 の行7・8 | `refinement_domains: o133_map_size_and_variance`、`lib: typeck::tests::refinement::map_set_list_conversions_match_lean`、`lib: typeck::tests::refinement::map_set_higher_signatures_match_lean`、`lib: typeck::tests::refinement::map_size_relation_signatures_match_lean`、`refinement_domains: map_size_relations_match_lean_entry` | R50・V10 |
| O134 | Set の同じ行と P3 の行9 | `refinement_domains: o134_set_size_and_invariance`、`lib: typeck::tests::refinement::set_size_relation_signatures_match_lean`、`refinement_domains: set_size_relations_match_lean_entry` | R50・V10 |
| O135 | Checked* の欄の依存の構築、Codec の後処理、在庫の欄と全体の篩 | `refinement_domains: o135_record_fields_and_whole_condition`、`lib: typeck::tests::refinement::range_checked_records_match_lean_predicates`、`l21_json: refined_record_decode_checks_in_order`、`lib: typeck::tests::trust_boundary::refined_record_decode_postprocess_checks`、`test_derive: JsonGeneration.test_refined_alias_decode_checks_fields_then_whole`、`test_derive: JsonGeneration.test_json_record_predicate_without_refined_fields_is_checked`、`declarations: inventory_reads_refined_fields_and_aliases` | R50・V10 |
| O137 | 変更しない契約（算術） | `refinement_domains: o137_arithmetic_contracts`、四件 | R40.29、R50・V10 |
| O140 | callback の順・回数・効果・失敗と、引数の篩を持つ callback の逆変の探り | `refinement_domains: o140_higher_order_contracts`、`runtime_builtins: list_map_filter_callbacks_run_once_in_order`、`runtime_builtins: map_set_map_filter_callbacks_keep_key_order`、`refinement_domains: map_set_higher_precise_results` | R50・V10 |
| O142 | 非空の取り方（`fromList` の `Ok`、精密な `append`、引数の篩、リテラル、`prepend`）と拒否 | `refinement_domains: o142_nonempty_list_is_usable`、`refinement_domains: list_literal_lengths_follow_lean_entry`、`refinement_domains: list_length_relations_follow_lean_entry`（prepend）、`refinement_domains: value_arguments_instantiate_dependent_calls`（`fromList` の `Ok` を渡す行、R40.38）。Lean は R40-L.02b2・.13b〜.13d の `#guard` | R50・V10。`isEmpty` を if の枝で使う形は docs/todo の候補（第7節） |
| O143 | `Range.getFrom`・`List.at` の受理と拒否、検査済みの値の本来の使い方 | `refinement_domains: o143_same_length_index_is_usable`、`refinement_domains: range_get_from_calls_follow_lean_entry`、`refinement_domains: range_get_from_projection_rows_follow_lean_entry`、`refinement_domains: list_at_calls_follow_lean_entry`、`refinement_domains: value_arguments_instantiate_dependent_calls`、`refinement_domains: range_checked_annotations_follow_lean_entry`（R40.40 の申し送りの直接の形の行は R40.12 で走らせた） | R50・V10 |
| O144 | 判定14関数の写しと利用者の measure の拒否、J-R40-13 案 A の R11 | `refinement_domains: o144_logic_measure_and_target_membership`、`lib: typeck::tests::refinement::user_option_testers_in_refinements_remain_rejected`、`lib: typeck::tests::refinement::public_projections_follow_lean_rows`、`lib: typeck::tests::refinement::float_class_names_map_one_to_one`、`lib: typeck::tests::refinement::path_matches_literal_absolute_pattern_maps_to_member` | R50・V10 |
| O166 | 旧 `checkPath`・`checkPathIn` を絶対形だけの純粋 API として残す | `lib: typeck::scoped_calls_tests::legacy_check_path_in_rejects_based_bound`、`lib: typeck::scoped_calls_tests::legacy_check_path_rejects_relative_literal`、`lib: typeck::scoped_calls_tests::legacy_check_stays_pure`、`lib: typeck::scoped_calls_tests::legacy_check_path_in_range_variable_index`、`scoped_calls: legacy_relative_dynamic_input_is_invalid_target`（r30.28 の DET-R13 の行の完全名） | D10・V10 |
| O167 | R40 が受け持つ DET-L の行 | 第6節の表 | R60・V10 |

**O119 (2) の注（RV-R40.DF 軽-4）**: 標準の生成器（`Property.integer`・`listOfLength`・`stringOfLength`）は、結果の要素の篩を型付けで示す（`refined_generator_shapes_typecheck`）。derive が生成する Property の生成器は、篩付きの `Gen` の値を篩の無い型へ忘れ、値ごとに `Refinement.check` で欄の型へ戻し、`Error` なら停止する（`tools/derive/property_gen.py` の `refined_factory`・`checked`・`require`）。篩を満たさない値は出ないが、区間の抽出の誤りは型検査で見つからず実行時の停止で現れる。R40.27 はこの方式を変えていない。

## 5. obligations.md 第2節（17申し送り）

| # | R40 の後の入口 | 試験の完全名 | 残る段 |
|---:|---|---|---|
| 1 | 精密 tel の17行と非公開の `@builtin` 宣言 | head・tail: `lib: typeck::tests::refinement::precise_builtin_schemes_match_lean`。append: `lib: typeck::tests::refinement::list_append_signature_matches_lean`。List の map・filter・mapFrom・filterFrom: `lib: typeck::tests::refinement::list_map_filter_signatures_match_lean`。Map・Set の toList・fromList: `lib: typeck::tests::refinement::map_set_list_conversions_match_lean`。Map・Set の map・filter: `lib: typeck::tests::refinement::map_set_higher_signatures_match_lean`。NonEmptyList.map: `lib: typeck::tests::refinement::collision_names_point_to_refined_definitions`。replaceValues: `lib: typeck::tests::refinement::replace_values_signature_matches_lean`・`lib: typeck::tests::refinement::private_replace_values_is_not_callable`（E0330）。非公開の宣言の読込み: `lib: builtins::table::tests::internal_lookup_functions_supply_the_language_types_and_intrinsics` | なし |
| 2 | 欄の等号の検査の8条件（R40.11） | `lib: typeck::tests::refine_check::field_relations_follow_lean`、`lib: typeck::tests::refine_check::field_links_preserve_nested_generic_binders`、`lib: typeck::tests::refine_check::field_links_remain_in_the_successful_arm`、`lib: typeck::tests::refine_check::field_links_require_an_observable_scrutinee`、`lib: typeck::tests::refine_check::field_links_stop_at_alternatives_and_list_patterns`、`lib: typeck::tests::refine_check::match_arm_facts_follow_lean` | なし |
| 3 | head/tail の本体の callback の実行と性能 | `runtime_builtins: list_map_filter_callbacks_run_once_in_order`、`runtime_builtins: map_set_map_filter_callbacks_keep_key_order`。性能の short と確保の回数は未測定（`tools/bench/results/` に R40 の群 B の後の記録が無い） | 取りまとめの short（段の締め） |
| 4 | `decodeThen` の後処理の順（lo → hi → 全体） | `l21_json: refined_record_decode_checks_in_order`、`lib: typeck::tests::trust_boundary::refined_record_decode_postprocess_checks`、`test_derive: JsonGeneration.test_refined_alias_decode_checks_fields_then_whole` | なし |
| 5 | 生成器全体（群 D） | 第3節の test_derive の行 | 同上の test_derive の1件（第8節） |
| 6 | NonEmpty の別名・名目性・表示 | 第1.2節と O080 の行 | D10（案内） |
| 7 | Codec・Property・derive の全生成物 | 第1.8節・第1.9節・第3節 | 同上 |
| 8 | 衝突18名の公開名を精密側へ | `lib: typeck::tests::refinement::collision_names_point_to_refined_definitions` | なし |
| 9 | `Example.pathBases` の改名（J-R40-9 #16） | 案 B（改名しない。R40-L.10 は行わない）。試験なし | なし（判断で閉じた） |
| 10 | `CheckError.expected` の比べ方（J-R40-9 #17） | 案 A。試験なし | R50（比較の指定） |
| 11 | 第2.9節の新しい関数の δ | `lib: builtins::funcs::float::tests::classification_follows_ieee_class`、`lib: builtins::funcs::float32::tests::classification_follows_ieee_class`、`lib: builtins::funcs::string::tests::characters_in_follows_lean_run`、`lib: builtins::funcs::scope::tests::path_and_host_matches_follow_lean_run` | なし |
| 12 | `StandardModel.Completion` の合成済みの名前 | `lib: prelude::tests::composed_names_cover_standard_registrations` | なし |
| 13 | R10a 境界の表の標準本体の篩ほか | 第1節・第2節（群 B・C） | なし |
| 14 | 標準の署名の篩の書き出し（群 X） | `lib: exchange_tests::refinement_exchange_contracts_match_lean`、`desugar_export: export_refinement_predicates_match_lean_json`、`desugar_export: export_refinement_variables_follow_lean_closing`、`desugar_export: export_refinement_mapping_failure_stops`、`desugar_export: export_refinement_unwritable_constructor_stops`、`desugar_export: named::export_refined_stdlib_header_and_builtin`、`desugar_export: export_refined_positions_are_covered`、`desugar_export: export_checked_records_match_lean_types`、`desugar_export: export_corpus_sample_with_refined_stdlib` | R50（23入力の準備の失敗0件の確認は F-CONN） |
| 15 | 型引数を持つ単一対象の組込み | R40 は範囲を持つ新しい組込みを足していない。`lib: builtins::table::tests::range_positioned_builtins_have_no_type_arguments`、`lib: builtins::table::tests::range_positioned_builtins_are_inventoried` | なし（記録だけ） |
| 16 | R20 境界の表の標準本体の篩・衝突18名 | 第1節（群 B・F）、申し送り8 | なし |
| 17 | `Scope.pathMatches`・`hostMatches` の宣言と δ | `lib: builtins::funcs::scope::tests::path_and_host_matches_follow_lean_run`、`refinement_domains: scope_matches_branches_follow_lean_rows` | なし |

## 6. O167 の DET-L の行（R40 の受け持ち）

| 行 | 拒否の例 | 受理の対照 | 単位 |
|---|---|---|---|
| DET-L21（旧 Range の失敗の保持） | `refinement_domains: range_integer_boundaries_and_error_show_are_preserved`（逆転・範囲外の `Result.Error` と保存する整数、Show） | `refinement_domains: range_checked_projection_facts_follow_lean_entry`（成功値の射影の事実） | R40.12 |
| DET-L26（単純区間・長さ・非空の生成縮小だけ、関係は断る） | `test_derive: PropertyGeneration.test_empty_and_unsupported_refinements_refuse_without_writes`、`test_derive: Management.test_property_whole_record_and_alias_refusals_without_refined_fields`、`test_derive: Management.test_property_refined_target_refusal_precedes_generation_and_leaves_files` | `test_derive: PropertyGeneration.test_independent_refinements_generate_checked_values_at_zero_size`、`property_library: bounded_generators_meet_their_refinements` | R40.22・.05b |
| DET-L15（文字列の長さから所属を導かない） | `refinement_domains: scope_matches_branches_follow_lean_rows` の「path relative」「path local」「host local」の行（所属は `pathMatches` の判定の枝からだけ得る）。長さの事実から所属を導こうとする形は試験の行が無く、R40.27 で実行の探り（[probes/l15-length.bnt](probes/l15-length.bnt)、E0474）だけを行った | 同じ試験の「path true」「host true」の行、探り [probes/l15-member.bnt](probes/l15-member.bnt)（受理） | R40.19。長さの拒否の行の追加は第8節の申し送り |
| DET-L12（Map の鍵・Set の要素の不変） | `refinement_domains: o133_map_size_and_variance`（P3 の行7）、`refinement_domains: o134_set_size_and_invariance`（P3 の行9）、`refinement_domains: o167_inference_restrictions_and_their_contrasts` の「an invariant type argument is rejected」 | `refinement_domains: o133_map_size_and_variance`（P3 の行8、値は共変）、`refinement_domains: o167_inference_restrictions_and_their_contrasts` の「a covariant type argument is accepted」 | R40.09・.10 |
| 利用者の measure・一般の未解釈関数の拒否 | `lib: typeck::tests::refinement::user_option_testers_in_refinements_remain_rejected`（`Option.isNone`）、`refinement_domains: o167_inference_restrictions_and_their_contrasts` の「a user function is not a measure」 | `refinement_domains: o167_inference_restrictions_and_their_contrasts` の「a standard measure is accepted」、`lib: typeck::tests::refinement::precise_builtin_constructor_facts_are_used` | R40.02 |

## 7. R40 で R50 へ送った義務と申し送り（R50/V10 に残す）

obligations.md の末尾の表と、取りまとめの申し送りの控え（以下「控え」。git の外の作業用の文書で、2026-11-20 の時点の内容を読んだ）の R50 への申し送りを全て拾った。控えの行の内容は、本表の行に写した。

| 項目 | 出どころ | 閉じる段 | 閉じる条件・今の状態 |
|---|---|---|---|
| 区間の比較の除外を戻す | R40.12（設計者の決定 2026-11-20）、R40.01b・.07・.09・.31（RV-R40.DF 軽-2） | R50 | `export_interval_identity` の range の30定義と `interval::vm::export_interval_vm` の32定義に加え、`export_interval_manifest` が数える除外（今の合計30。外部型などの別の理由を含む）のうち `outsideDependentFunction` の全件（PureJson の `Parser.ident`・`Scan.input`・`Numbers.written`・`Numbers.trimZeros` を含む）を戻す。今の固定: `desugar_export: export_interval_identity`、`desugar_export: interval::vm::export_interval_vm`、`desugar_export: export_interval_manifest` |
| 解き手の含意の証明書の書き出し | R40.01b・.12・.13・.15・.15b、群 F（R40.30〜.33。RV-R40.DF 軽-1） | R50 | 処理系の交換の書き出しが証明書を Lean の鍵（R40-L.13f・R40-L.16b の規則）で `logicCertificates` に載せる。(a) 処理系が載せるか (b) Lean の自動の候補に線形の結合を足すかは R50 で決める（設計者へ報告済み） |
| `List.length` の精密化で増えた除外（`export_interval_manifest` の合計が21→26、後に R40.31 で30） | R40.01b の申し送り | R50 | 上の「区間の比較の除外を戻す」に含める |
| 証明書の鍵の規則 | R40-L.13f（実引数の義務の鍵）、R40-L.16b（偽の枝の事実の鍵、joinType の番号） | R50 | R50 の証明書の書き出しは `r40-l.13f/results.md`・`r40-l.16b/results.md` の規則に従う |
| `pos_effect.bnt` の P1 の確かめ | 控え（R10b の record の欄の篩の機能） | R50 | 篩付きの欄を持つ record は交換の版の外なので、Lean の実入口との照合は R50 |
| `CheckError.expected` の比べ方 | 申し送り10（J-R40-9 #17 案 A） | R50 | 比較の指定へ |
| 23入力の準備の失敗0件 | 申し送り14 | R50（F-CONN） | R40.29 は書き出しの件数を記録する |
| People.bnt の書き出し | inventory.md 第4節 | R50（F-CONN の入力） | `desugar_export: named::export_generated_record_property` が今の書き出しを固定する |
| Checked* の篩付きの欄の交換 | 第1.1節 | R50 | `desugar_export: export_checked_records_match_lean_types` |
| 各義務の「R50・V10」の分 | obligations.md 第1節の残る段の欄 | R50・V10 | 第4節の表のとおり |

### 7.1 docs/todo へ回す候補（登録は取りまとめ）

控えの「docs/todo の候補」の行と、控えで TODO の候補として挙げた行である。

| 候補 | 出どころ |
|---|---|
| 篩の中の射影の引数名を照合しない | RV-R40.CX 軽-3 |
| ラムダの `return` で期待の型が if の枝へ渡らない（Lean より狭い） | RV-R40.CX 軽-4 |
| Lean の証明書の鍵の残る重なり（inferLe の内側、record の篩の義務と期待の型の部分型の義務、inferElems の要素の内側、篩が連言の条件、joinType） | R40-L.13f・R40-L.16b の読み |
| 文脈の未確定の節を除いて受理する改善 | R40.15c |
| 精密な `List.isEmpty` の結果を if の枝で使えない（O142 の実用） | RV-R40.DF 情報-1 |
| handle で受けた失敗の値の篩を使えるようにする | R40.31b の三つの版の比較 |
| Codec の失敗の `expected` が表層にない名前（`String.characters`）と `and(…)` を示す | RV-R40.DF 軽-5 |
| リストのリテラルを値として扱う拡張（R40-L.12b の申し送り。R40-L.07c で引数の位置だけ値になった） | 控えの R40-L.12b の申し送り |
| TODO-337 の追記と閉鎖（R40.15c で内部エラーは E0407 になった） | 控えの TODO-337 の行 |

### 7.2 R40.28 へ残す項目（参考）

控えの「R40.28（設計書の反映）へ」の行（03-06・signatures.md・docs/ja の Range の引数名、NonEmptyList.map の署名、02-05 の J-R40-23 (d)・効果の型引数・パイプの穴、02-01 の record-base のスタックの記録、CHANGELOG の群 C の行）と、R40.08 の申し送り（03-06「List」の表の map・filter の型）は R40.28 が受け持つ。本表は R40.28 の作業木の内容を確かめていない。

## 8. 表から見つかった欠けと申し送り

1. **`test_derive.py` の1件の失敗**: `PropertyGeneration.test_json_and_property_two_modules_all_basic_types_and_containers` は、保存した例の4ファイル（`People.bnt`・`Address.bnt`・`derive.json`・`derive.generated.json`）を一時の作業場へ写す。R40.24（`9be268c59`）で `derive.json` が `Bounded.bnt` を対象に加え、`derive.generated.json` を版3の記録へ移行した。このため、写さない `Bounded.bnt` を読んで `No such file or directory` になる。試しに `Bounded.bnt` を写す行を足すと、次の `assertRaisesRegex(ValueError, 'derive.migration_required')` が「保存した版4の記録は旧承認」という前提の崩れで通らない（`ValueError not raised`）。直すには既存の試験の期待を変える必要があるので、補足12に従い試験を元に戻して止め、取りまとめへ返す。`scripts/check.sh` は `tools/derive/*.py` の構文だけを検査し、test_derive.py を走らせないので、R40.24 の work では見つからなかった。
2. **O119 (2) の閉じ方**: derive の生成物の篩は実行時の検査で示している（第4節の注）。obligations.md の O119 の完了の判定を「標準の関数は型付け、derive の生成物は実行時の検査」に分けて書くか、生成器を欄の型を期待型に置く形へ直すかは取りまとめが決める（RV-R40.DF 軽-4）。
3. **DET-L15 の長さの拒否の行**: 長さの事実から所属を導こうとする形の試験の行が無い。実行の探り（第6節）は E0474 で断ることを確かめた。`scope_matches_branches_follow_lean_rows` に行を足すかは群のレビューか後の単位で決める。
4. **`List.get` の署名の維持**: 申し送り3の「`List.get` の署名が変わらないこと」を直接確かめる試験の行が無い。今の宣言は `std/List.bnt` 28行の `Option[T]` のままである。
5. **性能**: 申し送り3の short と確保の回数は未測定である。
