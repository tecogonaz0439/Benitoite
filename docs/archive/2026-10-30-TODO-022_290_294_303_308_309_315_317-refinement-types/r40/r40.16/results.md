# R40.16 実装の結果

第1〜10節は初回の実行時点の記録である。現在の結果は第11節「続き1」に記す。

2026-11-20。B_WORK と検査時の HEAD は `dc87e1520c76976a63a1aa483dbb9a276bbdf48d`、作業木は `<repo>`、ブランチは `m014/r40.16` である。git の書き込み操作は行っていない。`private/AGENTS.md` はこの worktree に存在しなかった。

## 1. 結論と停止の理由

**未完了・取り込み不可。** 名前の一覧の照合は成功したが、衝突18名のうち `NonEmptyList.map` の tel が Lean と一致しない。期待を現在の Rust に合わせて弱めず、追加した `typeck::tests::refinement::collision_names_point_to_refined_definitions` はこの不一致で失敗する状態を残した。

Lean の `StandardModelComposedRows.collisionBody` はこの公開名を b105 へ写す。`StandardModelDeclarations.Body.original` の b105 は `StandardCollectionRefinedBodies.program.defs "NonEmptyList.map"`、その `coreRows` は `StandardHeadTail.nonemptyPublicRow` を使う。`nonemptyPublicTel` の結果は `List[U]{r | 0 < List.length(r) and List.length(r) = List.length(value)}` である。Rust の実宣言の結果は `NonEmptyList[U]` であり、展開すると非空の述語だけである。

| 項目 | Rust の実出力 | Lean b105 の期待 |
|---|---|---|
| 引数・型パラメータ・効果 | value、f、T・U、E。比較で一致 | 同じ |
| 結果の芯 | List[U] | List[U] |
| 結果の述語 | `0 < length(r)` | `0 < length(r) and length(r) = length(value)` |
| 本体 | List.map の結果を返す | 同じ呼び出しの構造 |

[signatures.md 第2.4節](../signatures.md) は結果を別名のままにする選択を許し、R40.14 はその選択を採っている。一方、[units.md の R40.16](../units.md) は同じ tel の照合を要求する。依頼文の写しと単位の原文の相違ではなく、単位の要求と許可された既存の署名の間の不整合である。署名を変えると呼び出し側に渡る事実と公開 API が変わり、本単位の範囲を越えるため変更していない。取りまとめへ判断を返す。

## 2. 変更したファイルと境界

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/typeck/tests/refinement.rs` | 衝突18名の本体と tel の照合。既存の List・Map/Set・Range の署名の期待を三つの共用の補助へ移した。既存試験の期待は変更していない |
| `crates/benitoite/src/prelude/mod.rs` | `#[cfg(test)] mod tests;` を追加。試験の置き場を接続する |
| `crates/benitoite/src/prelude/tests.rs`（新規） | Lean の合成済み459名、理由と出典を持つ差の表、実登録との両方向の集合差の照合 |
| `r40/r40.16/results.md`・`verification.log`（新規） | 本記録と、完全名ごとのコマンド・出力 |

処理系の受理、診断、公開 API、標準のソース、標準本体の `skip_provenance` は変更していない。許可されたファイルの外のコードの変更はない。標準のソースを変更していないため `gen_skill` と `desugar_export` 全件は本単位では実行していない。

衝突試験は本物の読み込み・名前解決・型検査・脱糖をつなぐ。非公開の mapFrom/filterFrom は、公開の List.map と同じモジュールの実束縛から引く。本体の比較は局所の番号と管理用の return の束縛を揃え、呼び出し・引数・分岐・パターンの捕捉を保持する。Range の欄を取り出す呼び出しは、Lean の PreciseGetter.body が持つ一欄の射影として比較する。未対応の計算・値・パターンは panic で試験を失敗させる。型引数・辞書までを含む交換による全比較は R50 の範囲であり、本試験の構造の比較をその全比較と同一視しない。

## 3. 完了条件の個別の実行

存在の確認は `cargo test -p benitoite --lib -- --list` と `cargo test -p benitoite --test refinement_domains -- --list` で行った。以下はその実際の行である。成功の確認は一覧と分け、次の各コマンドの出力で行った。

| 完全名 | 対象 | 一覧の出力の行 |
|---|---|---|
| `typeck::tests::refinement::collision_names_point_to_refined_definitions` | `lib` | `typeck::tests::refinement::collision_names_point_to_refined_definitions: test` |
| `typeck::tests::refinement::list_map_filter_signatures_match_lean` | `lib` | `typeck::tests::refinement::list_map_filter_signatures_match_lean: test` |
| `typeck::tests::refinement::map_set_higher_signatures_match_lean` | `lib` | `typeck::tests::refinement::map_set_higher_signatures_match_lean: test` |
| `typeck::tests::refinement::range_projection_signatures_match_lean` | `lib` | `typeck::tests::refinement::range_projection_signatures_match_lean: test` |
| `prelude::tests::composed_names_cover_standard_registrations` | `lib` | `prelude::tests::composed_names_cover_standard_registrations: test` |
| `typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `lib` | `typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test` |
| `ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `lib` | `ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test` |
| `resolve::tests::all_stdlib_sources_resolve` | `lib` | `resolve::tests::all_stdlib_sources_resolve: test` |
| `pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `lib` | `pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test` |
| `typeck::tests::refinement::precise_builtin_schemes_match_lean` | `lib` | `typeck::tests::refinement::precise_builtin_schemes_match_lean: test` |
| `typeck::tests::refinement::list_append_signature_matches_lean` | `lib` | `typeck::tests::refinement::list_append_signature_matches_lean: test` |
| `typeck::tests::refinement::map_set_list_conversions_match_lean` | `lib` | `typeck::tests::refinement::map_set_list_conversions_match_lean: test` |
| `typeck::tests::refinement::front_getter_signature_matches_lean` | `lib` | `typeck::tests::refinement::front_getter_signature_matches_lean: test` |
| `typeck::tests::refinement::checked_names_denote_lean_refined_types` | `lib` | `typeck::tests::refinement::checked_names_denote_lean_refined_types: test` |
| `list_head_tail_append_precise_results` | `refinement_domains` | `list_head_tail_append_precise_results: test` |
| `list_map_filter_precise_results` | `refinement_domains` | `list_map_filter_precise_results: test` |
| `list_map_filter_bodies_check_as_user_definitions` | `refinement_domains` | `list_map_filter_bodies_check_as_user_definitions: test` |
| `map_set_list_conversion_contracts` | `refinement_domains` | `map_set_list_conversion_contracts: test` |
| `map_set_higher_precise_results` | `refinement_domains` | `map_set_higher_precise_results: test` |
| `o142_nonempty_list_is_usable` | `refinement_domains` | `o142_nonempty_list_is_usable: test` |
| `range_get_matches_the_retained_list_index` | `refinement_domains` | `range_get_matches_the_retained_list_index: test` |
| `range_checked_annotations_follow_lean_entry` | `refinement_domains` | `range_checked_annotations_follow_lean_entry: test` |
| `typeck::tests::refinement::replace_values_signature_matches_lean` | `lib` | `typeck::tests::refinement::replace_values_signature_matches_lean: test` |

個別の実行のコマンドと出力は [verification.log](verification.log) に置く。次表も実際の出力の `test result` を写したものである。

| コマンド | 出力の行 | 判定 |
|---|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::collision_names_point_to_refined_definitions` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.23s` | 失敗: tel 不一致 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::list_map_filter_signatures_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.10s` | 済み |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::map_set_higher_signatures_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.13s` | 済み |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_projection_signatures_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.27s` | 済み |
| `cargo test -p benitoite --lib -- --exact prelude::tests::composed_names_cover_standard_registrations` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.10s` | 済み |
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.38s` | 済み |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.42s` | 済み |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.06s` | 済み |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.11s` | 済み |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_schemes_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.23s` | 済み |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::list_append_signature_matches_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.09s` | 済み |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::map_set_list_conversions_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.09s` | 済み |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::front_getter_signature_matches_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.10s` | 済み |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::checked_names_denote_lean_refined_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.21s` | 済み |
| `cargo test -p benitoite --test refinement_domains -- --exact list_head_tail_append_precise_results` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 0.83s` | 済み |
| `cargo test -p benitoite --test refinement_domains -- --exact list_map_filter_precise_results` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 0.72s` | 済み |
| `cargo test -p benitoite --test refinement_domains -- --exact list_map_filter_bodies_check_as_user_definitions` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 0.49s` | 済み |
| `cargo test -p benitoite --test refinement_domains -- --exact map_set_list_conversion_contracts` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 0.55s` | 済み |
| `cargo test -p benitoite --test refinement_domains -- --exact map_set_higher_precise_results` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 0.76s` | 済み |
| `cargo test -p benitoite --test refinement_domains -- --exact o142_nonempty_list_is_usable` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 1.67s` | 済み |
| `cargo test -p benitoite --test refinement_domains -- --exact range_get_matches_the_retained_list_index` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 0.22s` | 済み |
| `cargo test -p benitoite --test refinement_domains -- --exact range_checked_annotations_follow_lean_entry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 0.79s` | 済み |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::replace_values_signature_matches_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.10s` | 済み |

失敗の根拠（実出力から抜粋）:

```text
collision bodies: 18 matched; List/Map/Set/Range telescopes: 17 matched
assertion `left == right` failed: NonEmptyList.map: b105 の精密な依存列
  left: Some(Scheme { param_names: ["value", "f"], type_params: [TypeParamInfo { name: "T", kind: Value, builtin: None }, TypeParamInfo { name: "U", kind: Value, builtin: None }], effect_params: ["E"], no_fail: [], class_constraints: [], params: [Refined(RefinedTy { base: Con(Builtin(BuiltinTypeId(8)), [Param(0)], RangeIndex(None)), binder: BinderName("xs"), pred: Lt(Integer(0), Measure(ListLength, Var(Bound(0)))) }), Fn(FnTy { param_names: ["value"], params: [Param(0)], ret: Param(1), effects: EffectSet { failures: [], names: [], vars: [EffVar(0)] } })], ret: Refined(RefinedTy { base: Con(Builtin(BuiltinTypeId(8)), [Param(1)], RangeIndex(None)), binder: BinderName("xs"), pred: Lt(Integer(0), Measure(ListLength, Var(Bound(0)))) }), effects: EffectSet { failures: [], names: [], vars: [EffVar(0)] }, wrote_io_all: false })
 right: Some(Scheme { param_names: ["value", "f"], type_params: [TypeParamInfo { name: "T", kind: Value, builtin: None }, TypeParamInfo { name: "U", kind: Value, builtin: None }], effect_params: ["E"], no_fail: [], class_constraints: [], params: [Refined(RefinedTy { base: Con(Builtin(BuiltinTypeId(8)), [Param(0)], RangeIndex(None)), binder: BinderName("xs"), pred: Lt(Integer(0), Measure(ListLength, Var(Bound(0)))) }), Fn(FnTy { param_names: ["value"], params: [Param(0)], ret: Param(1), effects: EffectSet { failures: [], names: [], vars: [EffVar(0)] } })], ret: Refined(RefinedTy { base: Con(Builtin(BuiltinTypeId(8)), [Param(1)], RangeIndex(None)), binder: BinderName("r"), pred: And(Lt(Integer(0), Measure(ListLength, Var(Bound(0)))), Eq(Measure(ListLength, Var(Bound(0))), Measure(ListLength, Var(Bound(2))))) }), effects: EffectSet { failures: [], names: [], vars: [EffVar(0)] }, wrote_io_all: false })
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.23s
```

18行の本体と、衝突名のうち List の4行・Map/Set の4行・Range の9行の依存列の照合の後に、b105 の比較で止まっている。この不一致を sandbox の既知の失敗に含めない。

## 4. 合成済みの名前の一覧と既知の差

Lean の正は `StandardModelCompletion.nameLists.composed = Primitive.all.map Primitive.name` であり、`Primitive.all = primitiveTree.rows` は p001〜p377 の459行である。期待値は `StandardModelSignatures.Primitive.name` を読んで試験に写した。実行時に Lean の字面を検索して期待を作っていない。

Rust の側は、すべての埋込み標準モジュールを実際に import し、名前解決が返す `Fn`・`BuiltinFn` の名前と、`builtins::funcs::PARTS` の名前との和集合である。非公開の宣言も含む。レコードの自動の欄関数・自動の構成子の判定・実装の中のメソッドはこの二種のモジュール関数ではなく、R50 の実登録の全比較に残る。IO と Network の根だけを対応させ、`%` と `.refined` は差として保持する。

| 集合 | 名前の数 |
|---|---:|
| Lean の合成済み | 459 |
| Rust の関数・組込みの和集合 | 805 |
| 共通 | 386 |
| Lean だけ | 73 |
| Rust だけ | 419 |

Lean だけの73行は、精密側の内部名66行、`%Map.replaceValues`、模型専用の `Example.pathBases`、模型の補助名 `print`・`exit`、まだこの基準には無い判定 API の `String.charactersIn`・`Scope.pathMatches`・`Scope.hostMatches` である。それぞれの p 番号と理由を `MODEL_ONLY` の各行に記した。Rust だけの419行は `REGISTRATION_ONLY` に出典のソース・理由・全名前を明記した。Lean の Body の関数本体、仮定側の delta/io/state、形式化の外の Task、合成行を持たない標準関数と内部補助を区別している。

差の表は取りまとめのレビューに回す。比較は両方向で集合の完全一致を要求し、未調査の名前を読み飛ばす条件や任意の前置きの除外はない。仮の名前の追加と、実在する List.map の削除で同じ集合差の比較が失敗することも確かめる。初回の準備で検出したテスト専用の組込み・書式の文字列・効果の操作の抽出漏れは、独立したソースの確認で期待値の転記を直したものであり、処理系の差として登録していない。

`List.at` と `Range.getFrom` は R40.15 で追加する残りであり、既知の差の表には加えていない。取り込みの後に取りまとめが行を足す。名前の集合の一致は各行の δ・署名・応答の全比較の完了を意味しない。

## 5. 群 B: 精密 tel の17行と安全な入口19行

以下は対応する試験の完全名である。`refinement_domains::` は統合ターゲット `refinement_domains` の中の完全名を示し、実際の `--exact` には接頭辞を付けない。上の個別の実行の表に、それぞれの実コマンドと出力を置いた。

| L40 の精密 tel | 処理系の試験の完全名 | 状態 |
|---|---|---|
| `List.head` | `typeck::tests::refinement::precise_builtin_schemes_match_lean` | 1件成功 |
| `List.tail` | `typeck::tests::refinement::precise_builtin_schemes_match_lean` | 1件成功 |
| `List.append` | `typeck::tests::refinement::list_append_signature_matches_lean` | 1件成功 |
| `List.map` | `typeck::tests::refinement::list_map_filter_signatures_match_lean` | 1件成功 |
| `List.filter` | `typeck::tests::refinement::list_map_filter_signatures_match_lean` | 1件成功 |
| `Map.toList` | `typeck::tests::refinement::map_set_list_conversions_match_lean` | 1件成功 |
| `Map.fromList` | `typeck::tests::refinement::map_set_list_conversions_match_lean` | 1件成功 |
| `Set.toList` | `typeck::tests::refinement::map_set_list_conversions_match_lean` | 1件成功 |
| `Set.fromList` | `typeck::tests::refinement::map_set_list_conversions_match_lean` | 1件成功 |
| `Map.map` | `typeck::tests::refinement::map_set_higher_signatures_match_lean` | 1件成功 |
| `Map.filter` | `typeck::tests::refinement::map_set_higher_signatures_match_lean` | 1件成功 |
| `Set.map` | `typeck::tests::refinement::map_set_higher_signatures_match_lean` | 1件成功 |
| `Set.filter` | `typeck::tests::refinement::map_set_higher_signatures_match_lean` | 1件成功 |
| `NonEmptyList.map` | `typeck::tests::refinement::collision_names_point_to_refined_definitions` | 未達: 結果の長さの等号が無い |
| `List.mapFrom` | `typeck::tests::refinement::list_map_filter_signatures_match_lean` | 1件成功 |
| `List.filterFrom` | `typeck::tests::refinement::list_map_filter_signatures_match_lean` | 1件成功 |
| `%Map.replaceValues` | `typeck::tests::refinement::replace_values_signature_matches_lean` | 1件成功 |

| 安全な入口の内部の行 | 公開名 | 処理系の試験の完全名 | 状態 |
|---|---|---|---|
| `safeHead` | `NonEmptyList.head` | `refinement_domains::o142_nonempty_list_is_usable` | 対応する実利用の試験は1件成功 |
| `safeGet` | `List.at` | 未実施 | 未達: R40.15 の取り込み待ち |
| `safeTail` | `NonEmptyList.tail` | `refinement_domains::o142_nonempty_list_is_usable` | 対応する実利用の試験は1件成功 |
| `CheckedIndex.get` | `Range.get` | `typeck::tests::refinement::range_projection_signatures_match_lean` | 依存列の構造比較は1件成功 |
| `sameLengthGet` | `Range.getFrom` | 未実施 | 未達: R40.15 の取り込み待ち |
| `Range.minimum` | `Range.minimum` | `typeck::tests::refinement::range_projection_signatures_match_lean` | 依存列の構造比較は1件成功 |
| `Range.maximum` | `Range.maximum` | `typeck::tests::refinement::range_projection_signatures_match_lean` | 依存列の構造比較は1件成功 |
| `Range.value` | `Range.value` | `typeck::tests::refinement::range_projection_signatures_match_lean` | 依存列の構造比較は1件成功 |
| `Range.lengthMinimum` | `Range.lengthMinimum` | `typeck::tests::refinement::range_projection_signatures_match_lean` | 依存列の構造比較は1件成功 |
| `Range.lengthMaximum` | `Range.lengthMaximum` | `typeck::tests::refinement::range_projection_signatures_match_lean` | 依存列の構造比較は1件成功 |
| `Range.checkedLength` | `Range.checkedLength` | `typeck::tests::refinement::range_projection_signatures_match_lean` | 依存列の構造比較は1件成功 |
| `Range.lengthValues` | `Range.lengthValues` | `typeck::tests::refinement::range_projection_signatures_match_lean` | 依存列の構造比較は1件成功 |
| `Range.indexValue` | `Range.indexValue` | `typeck::tests::refinement::range_projection_signatures_match_lean` | 依存列の構造比較は1件成功 |
| `Range.indexValues` | `Range.indexValues` | `typeck::tests::refinement::range_projection_signatures_match_lean` | 依存列の構造比較は1件成功 |
| `NonEmptyList.fromList` | `NonEmptyList.fromList` | `refinement_domains::o142_nonempty_list_is_usable` | 対応する実利用の試験は1件成功 |
| `NonEmptyList.toList` | `NonEmptyList.toList` | `refinement_domains::o142_nonempty_list_is_usable` | 対応する実利用の試験は1件成功 |
| `NonEmptyList.head` | `NonEmptyList.head` | `refinement_domains::o142_nonempty_list_is_usable` | 対応する実利用の試験は1件成功 |
| `NonEmptyList.tail` | `NonEmptyList.tail` | `refinement_domains::o142_nonempty_list_is_usable` | 対応する実利用の試験は1件成功 |
| `NonEmptyList.map` | `NonEmptyList.map` | `typeck::tests::refinement::collision_names_point_to_refined_definitions` | 未達: b105 の tel 不一致 |

NonEmptyList の fromList/toList/head/tail の行は、ここでは既存の実利用の受理・拒否の検査への対応を示す。これを19行すべての tel の構造の等号が済んだとの主張にはしない。特に map の差は閉じていない。標準本体を全件検査する共通の四件は第3節のとおりすべて `test result: ok. 1 passed`。取りまとめの short（List.map・filter・Map.map の確保の回数を含む）は未実施・取りまとめの担当である。

## 6. 再帰の深さの検査

実行:

```sh
python3 -B scripts/check/run_ignored.py --kind release-stack --configuration release
```

出力:

```text
    Finished `release` profile [optimized] target(s) in 2m 46s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 18.24s
completed 10 release-stack tests
```

成功した完全名:

```text
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ok
```

stack_probe は、以下の各形で `cargo run --release -p benitoite --example stack_probe -- measure <形> max all` を実行した。出力の列は「形、段、最大深さ、半分の深さの最小バイト数、最大深さの最小バイト数、一段のバイト数」である。

```text
call,all,996,3260416,6488064,6481
binary-right,all,498,573440,1114112,2171
binary-left,all,996,1114112,2211840,2204
pipe,all,996,1130496,2244608,2237
unary,all,996,835584,1654784,1644
parentheses,all,996,262144,491520,460
list-type,all,997,573440,1130496,1116
function-type,all,997,475136,933888,919
refined-type,all,499,262144,524288,1048
refinement-predicate,all,993,65536,81920,32
refinement-decomposition,all,995,884736,1753088,1743
named-refinement-arguments,all,997,65536,65536,0
mutual-data-variance,all,1000,131072,262144,262
```

R30.31 の CSV と比べた最大深さの値は、pipe が一刻み（16,384バイト）増えた。call・list-type・refinement-decomposition は減り、ほかは同じである。refined-type は半分の深さの値が一刻み減ったため一段の推定が983から1,048になったが、最大深さの値は524,288で同じである。

ただし R30.36 が更新した call の一段6,250との比較では今回は6,481（+231、約3.7%）である。R30.36 はcallの半分・最大深さの生の値を記載していないため、その記録との刻み三つの直接比較を確認済みとはしない。本単位の本番のビルドに入る差分はゼロ（モジュールの追加も cfg(test)）であり、測定した処理系は B_WORK と同じである。差は取り込まれた依存の版の測定として取りまとめへ返す。再帰の関数や枠の変更によって今回の試験を通す変更はしていない。

13形は終了0。初回の call のコマンドには最適化した example のビルドとロック待ちが含まれ、約142秒。named-refinement-arguments は約73秒、ほかの形は約1〜6秒であった。一つのコマンドで20分を超えたものはない。Lean のビルドと `scripts/check-formal.sh` は実行していない。

## 7. 局所の検査と lib 全件

| コマンド | 実出力の行 | 結果 |
|---|---|---|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 22.48s`` | 終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.93s`` | 終了0 |
| `cargo fmt --all -- --check` | `出力なし` | 終了0 |

fmt の差は `cargo fmt --all` で直した。初回の clippy は試験の enum の網羅と if の形の4指摘で終了101になり、すべて試験の中で修正した。上の行は修正後の実行である。

build・clippy・fmt の後、最後の lib 全件として `cargo test -p benitoite --lib` を一度実行した。

```text
test result: FAILED. 2111 passed; 7 failed; 33 ignored; 0 measured; 0 filtered out; finished in 105.13s
```

lib の失敗の完全名（実出力）:

```text
    runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
    runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
    runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
    runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
    runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
    runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
    typeck::tests::refinement::collision_names_point_to_refined_definitions
```

`runtime::io::http::tests` の6件はソケットの操作が `Operation not permitted (os error 1)` になる sandbox の既知の失敗である。衝突名の新しい試験の失敗は第1節の tel 不一致であり、既知の6件と分けて扱う。golden の network の10入力は本単位では実行していない。`scripts/check.sh --level work` は依頼の上書きに従い取りまとめへ委ねた。

## 8. test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   衝突試験は、公開名から実際に解決した標準の定義が、Lean の精密側の依存列と本体の構造を持つという接続を守る。名前の試験は、Lean の合成済みの名前と実際に読み込まれる標準モジュール・組込みの名前との両方向の差が、理由を明記した全差の表に一致するという独立した照合の契約を守る。固定した一覧を自分自身と比べる試験ではなく、独立した Lean の表と本物の公開入口の出力を比較している。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   公開名を通常側の定義へ戻す、map/filter の本体の順序・再帰の引数・分岐・欄の位置を変える、署名の篩を落とす、標準モジュールや PARTS の関数名を追加・削除・改名する場合に失敗する。実際に既存の NonEmptyList.map の長さの等号の欠落を検出した。これは本単位で修正した退行ではなく、要求された照合による既存の不一致の再現である。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   個々の署名や実行の試験は、18名を FunctionNames.rename true が選ぶ精密側へまとめて照合する契約を持たず、459名との全差も比較しない。既存の三つの署名の期待は複写せず、同じ変更で共用の補助へ移した。本体の期待は Lean の定義から書き、Rust の出力を期待値に写していない。初回の試行で分かった管理用の束縛の追加は、局所名の正規化を直して除いた。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の試験用の読み込みと公開の名前解決・型検査・脱糖を使う。追加した補助と表は cfg(test) のモジュールの中だけである。試験のために標準の写しを差し替えていない。

新しい二試験の時間はそれぞれ約0.1秒と0.2〜0.3秒である。深い構造や長いリストを追加していないため、gc-stress 用の規模の分岐と長い試験の追加は不要である。既存の試験の削除・ignore の追加・期待の弱化はゼロ。本番の実装の増減はゼロで、既存の三試験の期待を補助へ移す以外は試験の追加である。

## 9. 共通の指示10の grep

実行:

```sh
git diff dc87e1520c76976a63a1aa483dbb9a276bbdf48d -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

実出力:

```diff
+    let core = crate::ir::desugar::desugar(&load.modules, &load.asts, &resolved, &types).unwrap();
+        let (module_name, local) = name.rsplit_once('.').unwrap();
+                    .unwrap(),
+            .unwrap()
+            .unwrap()
+        let def = core.defs.iter().find(|d| d.binding == binding).unwrap();
+        let scheme = types.decl_types.get(binding).unwrap();
+    let map = resolved.stdlib("Benitoite.NonEmptyList.map").unwrap();
+                    resolved.bindings.get(*def).unwrap().kind
+                assert_eq!(usize::try_from(row.arm).unwrap(), i);
+                    .unwrap()
+                        CorePat::Var(id) => inner.iter().find(|(v, _)| v == id).unwrap().1.clone(),
+    let binding = resolved.bindings.get(id).unwrap();
+    let module = &load.modules.modules[usize::try_from(binding.module.0).unwrap()];
+        ValKind::Var(id) => env.iter().rev().find(|(v, _)| v == id).unwrap().1.clone(),
+            .unwrap()
+        .unwrap_or(0);
```

上の全行は `typeck::tests::refinement` の試験の中である。表や型の欄が無い場合は試験を失敗させる unwrap、局所の番号の初期値だけの unwrap_or であり、処理系の事実や義務を落とさない。試験のモジュールの外に該当する行はない。

新規ファイルは git の index に追加していないため、上の git diff に含まれない。`crates/benitoite/src/prelude/tests.rs` を別に同じ式で照合した行は次である。

```text
    let name = name.strip_prefix("Benitoite.").unwrap_or(name);
    let name = name.strip_prefix("IO.").unwrap_or(name);
    name.strip_prefix("Network.").unwrap_or(name).into()
            let module = &load.modules.modules[usize::try_from(binding.module.0).unwrap()];
```

いずれも試験の中で、名前を正規化する際に接頭辞が無い場合は元の名前をそのまま保つ処理、または実表の欠落を試験の失敗にする処理である。事実も義務も落とさない。`git diff --check B_WORK` は終了0であった。

## 10. 計画からのずれと申し送り

- 衝突18名の tel の全一致は未達である。NonEmptyList.map の公開結果に長さの等号を足すか、R40.16 の完了条件を署名の許可された差として明示的に改めるかは取りまとめ・設計者の判断とする。本単位ではどちらも行っていない。
- R40.15 の List.at・Range.getFrom は未取り込みであり、安全な入口19行の2行が残る。既知の差の表へ移して閉じていない。
- NonEmptyList の実利用の試験への対応と、19行すべての tel の構造の等号の証拠は区別した。後者の不足を既存の成功だけで完了扱いにしていない。
- 名前の差の表の73行・419行は本単位で記録したレビュー対象である。合成表の完全なモデルと実登録の全対応の完了は R50 へ残す。
- stack_probe の R30.36 との call の差と、生の値の欠けは第6節のとおり取りまとめへ返す。
- work と short（確保の回数を含む）、取り込み・独立レビュー・受け入れは取りまとめの担当であり未実施。長い形式化の検査と Lean のビルドは実行していない。

lib 全件の生出力は 197,515 bytes、SHA-256 は `f4dca002d00540e464b38c825f4be1ba0b6b684a3f306ba2c6cecc3ca5193ba9`。上の件数と失敗の完全名は、この出力から写した。

行数の増減: 既存の試験のファイルは417行追加・1行削除、新しい試験のファイルは1,566行、cfg(test) の接続は3行追加である。試験本体の削除はなく、削除の1行は署名の共用化に伴う import の移動である。

## 11. 続き1（2026-11-20）

### 11.1 判断と変更

取りまとめの2026-11-20の判断に従い、NonEmptyList.map の結果を `List[U]{r | 0 < List.length(r) and List.length(r) = List.length(value)}` とした。B_WORK と HEAD は引き続き `dc87e1520c76976a63a1aa483dbb9a276bbdf48d`、作業木は `<repo>` である。git の書き込み操作は行っていない。

| 変更したファイル | 内容 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/NonEmptyList.bnt` | map の結果の宣言の1行を変更。本体とその注釈は変更不要であった |
| `crates/benitoite/tests/refinement_domains.rs` | o142_nonempty_list_is_usable に束縛の注釈で長さを使う受理と拒否の2行を追加 |
| `crates/benitoite/skill/references/stdlib/NonEmptyList.md` | gen_skill で再生成した署名の1行。生成物は手で直していない |
| `r40/r40.16/results.md`・`verification-continuation1.log` | 続きの証拠と、名前の差492名の理由・出どころの全表 |

既存の期待や拒否の行を変更・削除していない。標準本体の `skip_provenance`、型検査器、公開 API 以外の受理の規則、再帰の関数は変更していない。最初の手番で追加した試験と共用の補助はそのままである。

signatures.md 第2.4節の map の行は弱い `NonEmptyList[U]` を載せ、続く段落で二つの選択を許している。今回の判断は長さの等号を持つ形へ確定したので、該当の行は実装と食い違う。依頼どおり本文はここでは直さず、設計書の反映の段で直す対象として残す。

Lean の接続先は b105.original → StandardCollectionRefinedBodies.coreRows → StandardHeadTail.nonemptyPublicRow → nonemptyPublicTel である。衝突の試験は同じ入力・結果の依存列を構造で比較し、18名すべて成功した。標準本体を検査する共通の四件も成功し、本体の検査を外す変更はない。

### 11.2 追加した入力と Lean の予定の行

| Rust の行 | 期待 | Lean の予定の定義と状態 |
|---|---|---|
| map result has the original length | 受理 | `nonemptyMapLengthDef`。**Lean で確かめる** |
| map result cannot have one extra element | E0474 | `nonemptyMapLengthBeyondDef`。**Lean で確かめる** |

二つの入力は次の形で、拒否の行だけ右辺を `List.length(ne) + 1` にする。

```benitoite
import Benitoite.Unofficial.NonEmptyList
function use(ne: NonEmptyList.NonEmptyList[Integer], f: function(value: Integer) -> Integer) -> Unit
  bind mapped: List[Integer]{r | List.length(r) = List.length(ne)} <- NonEmptyList.map(value: ne, f: f)
  ()
end function
```

各行のコメントにも予定の定義名と「Lean で確かめる」を書いた。この作業木には同名の #guard はまだ無く、取りまとめが Lean の単位で追加するとの指示を根拠に、この二入力を実装した。Lean の実入口での確認済みとは書かない。既存の nonemptyPublicTel の定義があることと、これら二入力の #guard の確認とは区別する。

修正前に、新しい受理の行が意図した E0474 で失敗することを確認した。修正後は同じ試験で受理・拒否の両行が通った。

```sh
cargo test -p benitoite --test refinement_domains -- --exact o142_nonempty_list_is_usable
```

```text
O142/map result has the original length: expected acceptance, got [
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 56 filtered out; finished in 0.94s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 1.80s
```

### 11.3 検査

存在の確認と成功の確認を分けた。一覧のコマンドは `cargo test -p benitoite --lib -- --list` と、各統合ターゲットの `cargo test -p benitoite --test <ターゲット> -- --list` である。対象は refinement_domains・golden・stdlib_doc_examples・desugar_export。

```text
typeck::tests::refinement::collision_names_point_to_refined_definitions: test
prelude::tests::composed_names_cover_standard_registrations: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
resolve::tests::all_stdlib_sources_resolve: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
o142_nonempty_list_is_usable: test
golden_suite: test
standard_doc_examples_behave_as_written: test
batch3::export_batch4_checked_lists: test
```

コマンドと実出力の行。個別の生出力は [verification-continuation1.log](verification-continuation1.log) に置く。

| コマンド | 出力の行 | 結果 |
|---|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::collision_names_point_to_refined_definitions` | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.20s`` | 終了0 |
| `cargo test -p benitoite --lib -- --exact prelude::tests::composed_names_cover_standard_registrations` | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.06s`` | 終了0 |
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.36s`` | 終了0 |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.40s`` | 終了0 |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.06s`` | 終了0 |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.11s`` | 終了0 |
| `BENITOITE_GOLDEN_FILTER=test/opaque-wrapper cargo test -p benitoite --test golden -- --exact golden_suite` | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.47s`` | 終了0 |
| `cargo test -p benitoite --test stdlib_doc_examples` | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.52s`` | 終了0 |
| `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch4_checked_lists` | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 1.13s`` | 終了0 |
| `cargo test -p benitoite --test desugar_export` | ``test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.77s`` | 終了0 |
| `cargo test -p benitoite --test refinement_domains` | ``test result: ok. 57 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.02s`` | 終了0 |
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.97s`` | 終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.08s`` | 終了0 |
| `cargo fmt --all -- --check` | ``出力なし`` | 終了0 |

Skill の再生成は `cargo run -p benitoite --example gen_skill`、終了0である。生成物の実差分は NonEmptyList.md の map の署名だけである。

golden のフィルタが選ぶ入力は `testdata/test/opaque-wrapper-equality.bnt` と `testdata/test/opaque-wrapper-key.bnt` の2本である。期待値を変更せず成功した。文書の例の件数も変えていない。desugar_export は通常の全件68件が成功し、既存の `export_desugar_corpus` 1件は `formal: scripts/check-formal.sh が走らせる` の印どおり ignored である。長い形式化の検査を走らせない依頼に従い、この1件は実行していない。新しい ignore はない。

release_stack は `python3 -B scripts/check/run_ignored.py --kind release-stack --configuration release` を再実行した。

```text
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 19.00s
completed 10 release-stack tests
```

stack_probe も同じ13形を再実行した。各行のコマンドは `cargo run --release -p benitoite --example stack_probe -- measure <形> max all` である。

```text
call,all,996,3260416,6488064,6481
binary-right,all,498,573440,1114112,2171
binary-left,all,996,1114112,2211840,2204
pipe,all,996,1130496,2244608,2237
unary,all,996,835584,1654784,1644
parentheses,all,996,262144,491520,460
list-type,all,997,573440,1130496,1116
function-type,all,997,475136,933888,919
refined-type,all,499,262144,524288,1048
refinement-predicate,all,993,65536,81920,32
refinement-decomposition,all,995,884736,1753088,1743
named-refinement-arguments,all,997,65536,65536,0
mutual-data-variance,all,1000,131072,262144,262
```

13形すべて終了0で、出力の全列が初回の測定と一致した。R30.36 の call の値との比較については、第6節の記録と取りまとめへの申し送りを維持する。この続きによる枠の増加は観測されなかった。

最後に `cargo test -p benitoite --lib` を一度実行した。

```text
test result: FAILED. 2112 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 106.37s
```

失敗は下記の HTTP の既知の6件だけで、すべてソケットの操作が Operation not permitted (os error 1) となる sandbox の既知の失敗である。その他の失敗は0件で、衝突の試験も lib 全件で成功した。失敗の完全名:

```text
    runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
    runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
    runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
    runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
    runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
    runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

### 11.4 合成済みの名前との差の全行

以下は試験の `MODEL_ONLY` と `REGISTRATION_ONLY` の全行を展開した表である。旧記録の73名・419名から、第12節で R40.15 の記載漏れ3名を補い、73名・422名へ更新した。試験に無い差は追加していない。取りまとめが群のレビューに回す。

出どころの記号は次表のファイルを指す。L1 の p 番号は `Primitive.name` と同じ行の `Primitive.provider`・`Primitive.signature` である。L2 は関数本体の名前、L3 は合成済みと分離した名前の区分を示す。各 S 番号は Rust の宣言または登録のある実ソースである。

| 記号 | 出どころ |
|---|---|
| L1 | `formal/Benitoite/Release/Refinement/StandardModelSignatures.lean` の Primitive.name/provider/signature |
| L2 | `formal/Benitoite/Release/Refinement/StandardModelDeclarations.lean` の Body.name |
| L3 | `formal/Benitoite/Release/Refinement/StandardModelNameLists.lean` の deltaNames/ioNames/stateNames/outsideNames |
| S01 | `crates/benitoite/src/builtins/funcs/assert.rs` |
| S02 | `crates/benitoite/src/builtins/funcs/boolean.rs` |
| S03 | `crates/benitoite/src/builtins/funcs/clock.rs` |
| S04 | `crates/benitoite/src/builtins/funcs/console.rs` |
| S05 | `crates/benitoite/src/builtins/funcs/csv.rs` |
| S06 | `crates/benitoite/src/builtins/funcs/encoding.rs` |
| S07 | `crates/benitoite/src/builtins/funcs/file.rs` |
| S08 | `crates/benitoite/src/builtins/funcs/format.rs` |
| S09 | `crates/benitoite/src/builtins/funcs/hash.rs` |
| S10 | `crates/benitoite/src/builtins/funcs/http_client.rs` |
| S11 | `crates/benitoite/src/builtins/funcs/http_server.rs` |
| S12 | `crates/benitoite/src/builtins/funcs/http_util.rs` |
| S13 | `crates/benitoite/src/builtins/funcs/io_error.rs` |
| S14 | `crates/benitoite/src/builtins/funcs/json.rs` |
| S15 | `crates/benitoite/src/builtins/funcs/list.rs` |
| S16 | `crates/benitoite/src/builtins/funcs/log.rs` |
| S17 | `crates/benitoite/src/builtins/funcs/map.rs` |
| S18 | `crates/benitoite/src/builtins/funcs/network_error.rs` |
| S19 | `crates/benitoite/src/builtins/funcs/path.rs` |
| S20 | `crates/benitoite/src/builtins/funcs/process.rs` |
| S21 | `crates/benitoite/src/builtins/funcs/random.rs` |
| S22 | `crates/benitoite/src/builtins/funcs/regex.rs` |
| S23 | `crates/benitoite/src/builtins/funcs/scope.rs` |
| S24 | `crates/benitoite/src/builtins/funcs/task.rs` |
| S25 | `crates/benitoite/src/builtins/funcs/task_group.rs` |
| S26 | `crates/benitoite/src/builtins/funcs/time.rs` |
| S27 | `crates/benitoite/src/builtins/funcs/traits.rs` |
| S28 | `crates/benitoite/src/prelude/stdlib/Failure.bnt` |
| S29 | `crates/benitoite/src/prelude/stdlib/Float64.bnt` |
| S30 | `crates/benitoite/src/prelude/stdlib/IO/File.bnt` |
| S31 | `crates/benitoite/src/prelude/stdlib/IO/Process.bnt` |
| S32 | `crates/benitoite/src/prelude/stdlib/Integer64.bnt` |
| S33 | `crates/benitoite/src/prelude/stdlib/Json.bnt` |
| S34 | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt` |
| S35 | `crates/benitoite/src/prelude/stdlib/List.bnt` |
| S36 | `crates/benitoite/src/prelude/stdlib/Log.bnt` |
| S37 | `crates/benitoite/src/prelude/stdlib/Map.bnt` |
| S38 | `crates/benitoite/src/prelude/stdlib/Network/Http.bnt` |
| S39 | `crates/benitoite/src/prelude/stdlib/NonEmptyList.bnt` |
| S40 | `crates/benitoite/src/prelude/stdlib/Option.bnt` |
| S41 | `crates/benitoite/src/prelude/stdlib/Pair.bnt` |
| S42 | `crates/benitoite/src/prelude/stdlib/Range.bnt` |
| S43 | `crates/benitoite/src/prelude/stdlib/Regex.bnt` |
| S44 | `crates/benitoite/src/prelude/stdlib/Result.bnt` |
| S45 | `crates/benitoite/src/prelude/stdlib/Scope.bnt` |
| S46 | `crates/benitoite/src/prelude/stdlib/Set.bnt` |
| S47 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt` |
| S48 | `crates/benitoite/src/prelude/stdlib/Trait.bnt` |
| S49 | `crates/benitoite/src/prelude/stdlib/Triple.bnt` |
| S50 | `crates/benitoite/src/prelude/stdlib/UnsignedInteger.bnt` |
| S51 | `crates/benitoite/src/prelude/stdlib/UnsignedInteger8.bnt` |

Lean だけの73名:

| 名前 | 理由 | 出どころ |
|---|---|---|
| `%Map.replaceValues` | 模型の内部名。Rust の宣言名は Map.replaceValues | L1 `p076` |
| `Example.pathBases` | 模型専用の発行例。Rust の実入口は Process.pathBases | L1 `p156` |
| `exit` | 模型の補助名。Rust の終了の入口は Process.exit | L1 `p372` |
| `print` | 模型の補助名。Rust の標準出力の入口は Console.writeLine | L1 `p373` |
| `Scope.pathMatches` | PredicateResponse の行はあるが、この基準の Rust には未登録。判定 API の追加は別単位 | L1 `p378` |
| `Scope.hostMatches` | PredicateResponse の行はあるが、この基準の Rust には未登録。判定 API の追加は別単位 | L1 `p379` |
| `String.charactersIn` | PredicateResponse の行はあるが、この基準の Rust には未登録。判定 API の追加は別単位 | L1 `p380` |
| `%Integer8.less.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p393` |
| `%Integer8.lessOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p394` |
| `%Integer8.greater.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p395` |
| `%Integer8.greaterOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p396` |
| `%Integer16.less.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p397` |
| `%Integer16.lessOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p398` |
| `%Integer16.greater.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p399` |
| `%Integer16.greaterOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p400` |
| `%Integer32.less.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p401` |
| `%Integer32.lessOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p402` |
| `%Integer32.greater.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p403` |
| `%Integer32.greaterOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p404` |
| `%Integer.less.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p405` |
| `%Integer.lessOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p406` |
| `%Integer.greater.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p407` |
| `%Integer.greaterOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p408` |
| `%UnsignedInteger16.less.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p409` |
| `%UnsignedInteger16.lessOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p410` |
| `%UnsignedInteger16.greater.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p411` |
| `%UnsignedInteger16.greaterOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p412` |
| `%UnsignedInteger32.less.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p413` |
| `%UnsignedInteger32.lessOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p414` |
| `%UnsignedInteger32.greater.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p415` |
| `%UnsignedInteger32.greaterOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p416` |
| `%UnsignedInteger64.less.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p417` |
| `%UnsignedInteger64.lessOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p418` |
| `%UnsignedInteger64.greater.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p419` |
| `%UnsignedInteger64.greaterOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p420` |
| `%Byte.less.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p421` |
| `%Byte.lessOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p422` |
| `%Byte.greater.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p423` |
| `%Byte.greaterOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p424` |
| `%Character.less.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p425` |
| `%Character.lessOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p426` |
| `%Character.greater.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p427` |
| `%Character.greaterOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p428` |
| `%Float32.less.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p429` |
| `%Float32.lessOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p430` |
| `%Float32.greater.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p431` |
| `%Float32.greaterOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p432` |
| `%Float.less.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p433` |
| `%Float.lessOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p434` |
| `%Float.greater.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p435` |
| `%Float.greaterOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p436` |
| `%Decimal.less.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p437` |
| `%Decimal.lessOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p438` |
| `%Decimal.greater.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p439` |
| `%Decimal.greaterOrEqual.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p440` |
| `%Integer8.add.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p441` |
| `%Integer8.subtract.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p442` |
| `%Integer16.add.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p443` |
| `%Integer16.subtract.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p444` |
| `%Integer32.add.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p445` |
| `%Integer32.subtract.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p446` |
| `%Integer.add.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p447` |
| `%Integer.subtract.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p448` |
| `%UnsignedInteger16.add.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p449` |
| `%UnsignedInteger16.subtract.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p450` |
| `%UnsignedInteger32.add.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p451` |
| `%UnsignedInteger32.subtract.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p452` |
| `%UnsignedInteger64.add.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p453` |
| `%UnsignedInteger64.subtract.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p454` |
| `%Integer8.negate.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p455` |
| `%Integer16.negate.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p456` |
| `%Integer32.negate.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p457` |
| `%Integer.negate.refined` | 精密側の内部名。Rust は元の番号に精密署名を付ける | L1 `p458` |

Rust だけの422名（第12節の再照合後）。L2・L3 の行を合成済みと主張せず、合成済みの組込みの一覧に含まれない理由を示す。合成行を持たない追加の関数・補助については、行ごとに実ソース、header の信頼、本体の有無、呼出元を示す。これらの名の意味・署名・δ の全比較は R50 に残る。

| 名前 | 理由 | 出どころ |
|---|---|---|
| `%Boolean.toString` | 仮定側の純粋応答（deltaNames） | S02・L3 |
| `%Format.Boolean` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.Byte` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.Character` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.Decimal` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.Float` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.Float32` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.Integer` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.Integer16` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.Integer32` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.Integer8` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.String` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.UnsignedInteger16` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.UnsignedInteger32` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%Format.UnsignedInteger64` | 仮定側の純粋応答（deltaNames） | S08・L3 |
| `%List.getBack` | 仮定側の純粋応答（deltaNames） | S15・L3 |
| `%List.length` | 仮定側の純粋応答（deltaNames） | S15・L3 |
| `%List.slice` | 仮定側の純粋応答（deltaNames） | S15・L3 |
| `Assert.equal` | 仮定側の IO 応答（ioNames） | S01・L3 |
| `Assert.fail` | 仮定側の IO 応答（ioNames） | S01・L3 |
| `Assert.isTrue` | 仮定側の IO 応答（ioNames） | S01・L3 |
| `Assert.notEqual` | 仮定側の IO 応答（ioNames） | S01・L3 |
| `Clock.localOffsetMinutes` | 仮定側の IO 応答（ioNames） | S03・L3 |
| `Clock.monotonicMilliseconds` | 仮定側の IO 応答（ioNames） | S03・L3 |
| `Clock.now` | 仮定側の IO 応答（ioNames） | S03・L3 |
| `Clock.sleep` | 仮定側の IO 応答（ioNames） | S03・L3 |
| `Console.readAll` | 仮定側の IO 応答（ioNames） | S04・L3 |
| `Console.readAllBytes` | 仮定側の IO 応答（ioNames） | S04・L3 |
| `Console.readAllLines` | 仮定側の IO 応答（ioNames） | S04・L3 |
| `Console.readLine` | 仮定側の IO 応答（ioNames） | S04・L3 |
| `Console.write` | 仮定側の IO 応答（ioNames） | S04・L3 |
| `Console.writeError` | 仮定側の IO 応答（ioNames） | S04・L3 |
| `Console.writeErrorLine` | 仮定側の IO 応答（ioNames） | S04・L3 |
| `Console.writeLine` | 仮定側の IO 応答（ioNames） | S04・L3 |
| `Csv.format` | 仮定側の純粋応答（deltaNames） | S05・L3 |
| `Csv.formatWith` | 仮定側の純粋応答（deltaNames） | S05・L3 |
| `Csv.parse` | 仮定側の純粋応答（deltaNames） | S05・L3 |
| `Csv.parseWith` | 仮定側の純粋応答（deltaNames） | S05・L3 |
| `Csv.parseWithHeader` | 仮定側の純粋応答（deltaNames） | S05・L3 |
| `Encoding.base64Decode` | 仮定側の純粋応答（deltaNames） | S06・L3 |
| `Encoding.base64Encode` | 仮定側の純粋応答（deltaNames） | S06・L3 |
| `Encoding.base64UrlDecode` | 仮定側の純粋応答（deltaNames） | S06・L3 |
| `Encoding.base64UrlEncode` | 仮定側の純粋応答（deltaNames） | S06・L3 |
| `Failure.fromResult` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Failure.bnt:32` |
| `Failure.toResult` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Failure.bnt:41` |
| `File.appendBytes` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.appendText` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.canonicalize` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.closeReader` | 仮定側の通常資源の操作（stateNames） | S07・L3 |
| `File.closeWriter` | 仮定側の通常資源の操作（stateNames） | S07・L3 |
| `File.copy` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/IO/File.bnt:80` |
| `File.createDirectory` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.exists` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.info` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.listDirectory` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.openReader` | 仮定側の通常資源の操作（stateNames） | S07・L3 |
| `File.openWriter` | 仮定側の通常資源の操作（stateNames） | S07・L3 |
| `File.readBytes` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.readChunk` | 仮定側の通常資源の操作（stateNames） | S07・L3 |
| `File.readLine` | 仮定側の通常資源の操作（stateNames） | S07・L3 |
| `File.readLines` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.remove` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.removeTree` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.rename` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.walk` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.write` | 仮定側の通常資源の操作（stateNames） | S07・L3 |
| `File.writeBytes` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `File.writeChunk` | 仮定側の通常資源の操作（stateNames） | S07・L3 |
| `File.writeLine` | 仮定側の通常資源の操作（stateNames） | S07・L3 |
| `File.writeText` | 仮定側の IO 応答（ioNames） | S07・L3 |
| `Float64.absolute` | 関数本体（組込みの合成一覧外） | S29・L2 |
| `Float64.ceiling` | 関数本体（組込みの合成一覧外） | S29・L2 |
| `Float64.floor` | 関数本体（組込みの合成一覧外） | S29・L2 |
| `Float64.isNaN` | 関数本体（組込みの合成一覧外） | S29・L2 |
| `Float64.parse` | 関数本体（組込みの合成一覧外） | S29・L2 |
| `Float64.round` | 関数本体（組込みの合成一覧外） | S29・L2 |
| `Float64.squareRoot` | 関数本体（組込みの合成一覧外） | S29・L2 |
| `Float64.toString` | 関数本体（組込みの合成一覧外） | S29・L2 |
| `Float64.truncate` | 関数本体（組込みの合成一覧外） | S29・L2 |
| `Hash.sha256` | 仮定側の純粋応答（deltaNames） | S09・L3 |
| `Http.accept` | 仮定側の通常資源の操作（stateNames） | S11・L3 |
| `Http.clientRequest` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Network/Http.bnt:141` |
| `Http.closeExchange` | 仮定側の通常資源の操作（stateNames） | S11・L3 |
| `Http.closeListener` | 仮定側の通常資源の操作（stateNames） | S11・L3 |
| `Http.get` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Network/Http.bnt:146` |
| `Http.header` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Network/Http.bnt:132` |
| `Http.html` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Network/Http.bnt:122` |
| `Http.json` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Network/Http.bnt:127` |
| `Http.listen` | 仮定側の通常資源の操作（stateNames） | S11・L3 |
| `Http.listenerPort` | 仮定側の通常資源の操作（stateNames） | S11・L3 |
| `Http.pathSegments` | 仮定側の純粋応答（deltaNames） | S12・L3 |
| `Http.requestOf` | 仮定側の通常資源の操作（stateNames） | S11・L3 |
| `Http.respond` | 仮定側の通常資源の操作（stateNames） | S11・L3 |
| `Http.send` | 仮定側の IO 応答（ioNames） | S10・L3 |
| `Http.serve` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Network/Http.bnt:99` |
| `Http.serveLoop` | 非公開の補助: Body.name に本体なし。呼出元 serve。公開の入口 serve から使用 | `crates/benitoite/src/prelude/stdlib/Network/Http.bnt:106` |
| `Http.text` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Network/Http.bnt:117` |
| `IOError.kind` | 仮定側の純粋応答（deltaNames） | S13・L3 |
| `IOError.message` | 仮定側の純粋応答（deltaNames） | S13・L3 |
| `Integer64.absolute` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.bitwiseAnd` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.bitwiseExclusiveOr` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.bitwiseNot` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.bitwiseOr` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.floorDivide` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.floorModulo` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.maximum` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.minimum` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.parse` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.shiftLeft` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.shiftRight` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.shiftRightUnsigned` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.toFloat` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Integer64.toString` | 関数本体（組込みの合成一覧外） | S32・L2 |
| `Json.Codec.array` | 非公開の補助: Body.name に本体なし。呼出元 encodeList。公開の入口 encodeList から使用 | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:227` |
| `Json.Codec.convertList` | 非公開の補助: Body.name に本体なし。呼出元 encodeList・decodeList。公開の入口 decodeList・encodeList から使用 | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:178` |
| `Json.Codec.convertMap` | 非公開の補助: Body.name に本体なし。呼出元 encodeMap・decodeMap。公開の入口 decodeMap・encodeMap から使用 | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:200` |
| `Json.Codec.decodeBoolean` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:104` |
| `Json.Codec.decodeField` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:54` |
| `Json.Codec.decodeFloat` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:133` |
| `Json.Codec.decodeInteger` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:117` |
| `Json.Codec.decodeList` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:171` |
| `Json.Codec.decodeMap` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:193` |
| `Json.Codec.decodeObject` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:46` |
| `Json.Codec.decodeOption` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:158` |
| `Json.Codec.decodeString` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:91` |
| `Json.Codec.encodeBoolean` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:99` |
| `Json.Codec.encodeFloat` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:125` |
| `Json.Codec.encodeInteger` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:112` |
| `Json.Codec.encodeList` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:166` |
| `Json.Codec.encodeMap` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:188` |
| `Json.Codec.encodeOption` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:150` |
| `Json.Codec.encodeString` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:86` |
| `Json.Codec.error` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:36` |
| `Json.Codec.finite` | 非公開の補助: Body.name に本体なし。呼出元 encodeFloat・decodeFloat。公開の入口 decodeFloat・encodeFloat から使用 | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:145` |
| `Json.Codec.kind` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:23` |
| `Json.Codec.missing` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:63` |
| `Json.Codec.object` | 非公開の補助: Body.name に本体なし。呼出元 encodeMap。公開の入口 encodeMap から使用 | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:231` |
| `Json.Codec.prepend` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:41` |
| `Json.Codec.rejectExtra` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:69` |
| `Json.Codec.rejectExtraFrom` | 非公開の補助: Body.name に本体なし。呼出元 rejectExtra。公開の入口 rejectExtra から使用 | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:73` |
| `Json.Codec.some` | 非公開の補助: Body.name に本体なし。呼出元 decodeOption。公開の入口 decodeOption から使用 | `crates/benitoite/src/prelude/stdlib/Json/Codec.bnt:223` |
| `Json.asArray` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json.bnt:86` |
| `Json.asBoolean` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json.bnt:78` |
| `Json.asFloat` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json.bnt:69` |
| `Json.asInteger` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json.bnt:61` |
| `Json.asObject` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json.bnt:94` |
| `Json.asString` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json.bnt:53` |
| `Json.at` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json.bnt:45` |
| `Json.get` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Json.bnt:37` |
| `Json.parse` | 仮定側の純粋応答（deltaNames） | S14・L3 |
| `Json.stringify` | 仮定側の純粋応答（deltaNames） | S14・L3 |
| `Json.stringifyPretty` | 仮定側の純粋応答（deltaNames） | S14・L3 |
| `List.all` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.allFrom` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.any` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.anyFrom` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.filter` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.filterFrom` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.find` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.findFrom` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.fold` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.foldFrom` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.forEach` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.forEachFrom` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.getFront` | 名前の対応・非公開: R40.15a。%List.getFront（Primitive.p377）と同じ get_front の本体を List.at が呼ぶ | `crates/benitoite/src/builtins/funcs/list.rs` |
| `List.map` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `List.mapFrom` | 関数本体（組込みの合成一覧外） | S35・L2 |
| `Log.attribute` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Log.bnt:124` |
| `Log.debug` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Log.bnt:129` |
| `Log.emit` | 仮定側の IO 応答（ioNames） | S16・L3 |
| `Log.enabled` | 仮定側の IO 応答（ioNames） | S16・L3 |
| `Log.error` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Log.bnt:144` |
| `Log.formatRecord` | 仮定側の純粋応答（deltaNames） | S16・L3 |
| `Log.info` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Log.bnt:134` |
| `Log.rank` | 非公開の補助: Body.name に本体なし。呼出元 withTextLogger・withSinks。公開の入口 withSinks・withTextLogger から使用 | `crates/benitoite/src/prelude/stdlib/Log.bnt:148` |
| `Log.warn` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Log.bnt:139` |
| `Log.withAttributes` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Log.bnt:177` |
| `Log.withSinks` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Log.bnt:200` |
| `Log.withTextLogger` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Log.bnt:187` |
| `Map.filter` | 関数本体（組込みの合成一覧外） | S37・L2 |
| `Map.fold` | 関数本体（組込みの合成一覧外） | S37・L2 |
| `Map.forEach` | 関数本体（組込みの合成一覧外） | S37・L2 |
| `Map.map` | 関数本体（組込みの合成一覧外） | S37・L2 |
| `Map.replaceValues` | 名前の対応・非公開: Primitive.p076 の %Map.replaceValues。公開 Map.map が同じ長さの values を渡す | `crates/benitoite/src/builtins/funcs/map.rs` |
| `NetworkError.kind` | 仮定側の純粋応答（deltaNames） | S18・L3 |
| `NetworkError.message` | 仮定側の純粋応答（deltaNames） | S18・L3 |
| `NonEmptyList.fromList` | 関数本体（組込みの合成一覧外） | S39・L2 |
| `NonEmptyList.head` | 関数本体（組込みの合成一覧外） | S39・L2 |
| `NonEmptyList.map` | 関数本体（組込みの合成一覧外） | S39・L2 |
| `NonEmptyList.tail` | 関数本体（組込みの合成一覧外） | S39・L2 |
| `NonEmptyList.toList` | 関数本体（組込みの合成一覧外） | S39・L2 |
| `Option.andThen` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Option.bnt:26` |
| `Option.isNone` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Option.bnt:50` |
| `Option.isSome` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Option.bnt:42` |
| `Option.map` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Option.bnt:18` |
| `Option.okOr` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Option.bnt:58` |
| `Option.unwrapOr` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Option.bnt:34` |
| `Pair.first` | 関数本体（組込みの合成一覧外） | S41・L2 |
| `Pair.second` | 関数本体（組込みの合成一覧外） | S41・L2 |
| `Path.components` | 仮定側の純粋応答（deltaNames） | S19・L3 |
| `Path.extension` | 仮定側の純粋応答（deltaNames） | S19・L3 |
| `Path.fileName` | 仮定側の純粋応答（deltaNames） | S19・L3 |
| `Path.isAbsolute` | 仮定側の純粋応答（deltaNames） | S19・L3 |
| `Path.join` | 仮定側の純粋応答（deltaNames） | S19・L3 |
| `Path.joinAll` | 仮定側の純粋応答（deltaNames） | S19・L3 |
| `Path.normalize` | 仮定側の純粋応答（deltaNames） | S19・L3 |
| `Path.parent` | 仮定側の純粋応答（deltaNames） | S19・L3 |
| `Path.stem` | 仮定側の純粋応答（deltaNames） | S19・L3 |
| `Path.withExtension` | 仮定側の純粋応答（deltaNames） | S19・L3 |
| `Process.arguments` | 仮定側の IO 応答（ioNames） | S20・L3 |
| `Process.command` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/IO/Process.bnt:61` |
| `Process.environmentVariable` | 仮定側の IO 応答（ioNames） | S20・L3 |
| `Process.exit` | 仮定側の IO 応答（ioNames） | S20・L3 |
| `Process.pathBases` | 名前の対応: Primitive.p156 の Example.pathBases。IO/Process.bnt の公開 pathBases へ実登録する発行操作 | `crates/benitoite/src/builtins/funcs/process.rs` |
| `Process.run` | 仮定側の IO 応答（ioNames） | S20・L3 |
| `Process.runAttached` | 仮定側の IO 応答（ioNames） | S20・L3 |
| `Process.scriptDirectory` | 仮定側の IO 応答（ioNames） | S20・L3 |
| `Process.shell` | 仮定側の IO 応答（ioNames） | S20・L3 |
| `Process.workingDirectory` | 仮定側の IO 応答（ioNames） | S20・L3 |
| `Random.boolean` | 仮定側の IO 応答（ioNames） | S21・L3 |
| `Random.choose` | 仮定側の IO 応答（ioNames） | S21・L3 |
| `Random.float` | 仮定側の IO 応答（ioNames） | S21・L3 |
| `Random.fromSeed` | 仮定側の純粋応答（deltaNames） | S21・L3 |
| `Random.integer` | 仮定側の IO 応答（ioNames） | S21・L3 |
| `Random.nextFloat` | 仮定側の純粋応答（deltaNames） | S21・L3 |
| `Random.nextInteger` | 仮定側の純粋応答（deltaNames） | S21・L3 |
| `Random.shuffle` | 仮定側の IO 応答（ioNames） | S21・L3 |
| `Random.shuffleWith` | 仮定側の純粋応答（deltaNames） | S21・L3 |
| `Range.checkIndex` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Range.checkInteger` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Range.checkLength` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Range.checkedLength` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Range.get` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Range.indexValue` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Range.indexValues` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Range.lengthMaximum` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Range.lengthMinimum` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Range.lengthValues` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Range.maximum` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Range.minimum` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Range.value` | 関数本体（組込みの合成一覧外） | S42・L2 |
| `Regex.appendPart` | 非公開の補助: Body.name に本体なし。呼出元 replaceAllFrom・replaceFrom。公開の入口 replaceAll・replaceAllWith から使用 | `crates/benitoite/src/prelude/stdlib/Regex.bnt:106` |
| `Regex.compile` | 仮定側の純粋応答（deltaNames） | S22・L3 |
| `Regex.find` | 仮定側の純粋応答（deltaNames） | S22・L3 |
| `Regex.findAll` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Regex.bnt:17` |
| `Regex.findAllFrom` | 非公開の補助: Body.name に本体なし。呼出元 findAll。公開の入口 findAll から使用 | `crates/benitoite/src/prelude/stdlib/Regex.bnt:69` |
| `Regex.findAt` | 仮定側の純粋応答（deltaNames） | S22・L3 |
| `Regex.finishParts` | 非公開の補助: Body.name に本体なし。呼出元 replaceAllFrom・replaceFrom・appendPart。公開の入口 replaceAll・replaceAllWith から使用 | `crates/benitoite/src/prelude/stdlib/Regex.bnt:123` |
| `Regex.group` | 仮定側の純粋応答（deltaNames） | S22・L3 |
| `Regex.isMatch` | 仮定側の純粋応答（deltaNames） | S22・L3 |
| `Regex.matchByteEnd` | 仮定側の純粋応答（deltaNames） | S22・L3 |
| `Regex.matchByteStart` | 仮定側の純粋応答（deltaNames） | S22・L3 |
| `Regex.matchText` | 仮定側の純粋応答（deltaNames） | S22・L3 |
| `Regex.maxStringBytes` | 仮定側の純粋応答（deltaNames） | S22・L3 |
| `Regex.namedGroup` | 仮定側の純粋応答（deltaNames） | S22・L3 |
| `Regex.replaceAll` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Regex.bnt:46` |
| `Regex.replaceAllFrom` | 非公開の補助: Body.name に本体なし。呼出元 replaceAll。公開の入口 replaceAll から使用 | `crates/benitoite/src/prelude/stdlib/Regex.bnt:83` |
| `Regex.replaceAllWith` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Regex.bnt:56` |
| `Regex.replaceFirst` | 仮定側の純粋応答（deltaNames） | S22・L3 |
| `Regex.replaceFrom` | 非公開の補助: Body.name に本体なし。呼出元 replaceAllWith。公開の入口 replaceAllWith から使用 | `crates/benitoite/src/prelude/stdlib/Regex.bnt:92` |
| `Regex.sliceOrEmpty` | 非公開の補助: Body.name に本体なし。呼出元 splitFrom・replaceAllFrom・replaceFrom。公開の入口 replaceAll・replaceAllWith・split から使用 | `crates/benitoite/src/prelude/stdlib/Regex.bnt:128` |
| `Regex.spanAt` | 仮定側の純粋応答（deltaNames） | S22・L3 |
| `Regex.split` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Regex.bnt:51` |
| `Regex.splitFrom` | 非公開の補助: Body.name に本体なし。呼出元 split。公開の入口 split から使用 | `crates/benitoite/src/prelude/stdlib/Regex.bnt:76` |
| `Result.andThen` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Result.bnt:35` |
| `Result.isError` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Result.bnt:59` |
| `Result.isOk` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Result.bnt:51` |
| `Result.map` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Result.bnt:19` |
| `Result.mapError` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Result.bnt:27` |
| `Result.ok` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Result.bnt:67` |
| `Result.unwrapOr` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Result.bnt:43` |
| `Scope.checkEndpoint` | 仮定側の純粋応答（deltaNames） | S23・L3 |
| `Scope.checkHost` | 仮定側の純粋応答（deltaNames） | S23・L3 |
| `Scope.checkPath` | 仮定側の純粋応答（deltaNames） | S23・L3 |
| `Scope.endpointHost` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Scope.bnt:277` |
| `Scope.endpointHostPattern` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Scope.bnt:282` |
| `Scope.endpointMaximumPort` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Scope.bnt:297` |
| `Scope.endpointMinimumPort` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Scope.bnt:292` |
| `Scope.endpointPort` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Scope.bnt:287` |
| `Scope.host` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Scope.bnt:257` |
| `Scope.hostPattern` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Scope.bnt:262` |
| `Scope.inspectEndpoint` | 非公開の補助: Body.name に本体なし。呼出元 checkEndpoint。公開の入口 checkEndpoint から使用 | `crates/benitoite/src/prelude/stdlib/Scope.bnt:308` |
| `Scope.inspectHost` | 非公開の補助: Body.name に本体なし。呼出元 checkHost。公開の入口 checkHost から使用 | `crates/benitoite/src/prelude/stdlib/Scope.bnt:302` |
| `Scope.inspectPath` | 非公開の補助: Body.name に本体なし。呼出元 checkPath。公開の入口 checkPath から使用 | `crates/benitoite/src/prelude/stdlib/Scope.bnt:305` |
| `Scope.path` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Scope.bnt:267` |
| `Scope.pathPattern` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Scope.bnt:272` |
| `Scope.stringError` | 非公開の補助: Body.name に本体なし。呼出元 checkHost・checkPath・checkEndpoint。公開の入口 checkEndpoint・checkHost・checkPath から使用 | `crates/benitoite/src/prelude/stdlib/Scope.bnt:310` |
| `Set.filter` | 関数本体（組込みの合成一覧外） | S46・L2 |
| `Set.fold` | 関数本体（組込みの合成一覧外） | S46・L2 |
| `Set.forEach` | 関数本体（組込みの合成一覧外） | S46・L2 |
| `Set.map` | 関数本体（組込みの合成一覧外） | S46・L2 |
| `SourceLocation.here` | 仮定側の純粋応答（deltaNames） | S16・L3 |
| `Task.all` | 形式化の外の Task の操作（outsideNames） | S24・L3 |
| `Task.allOk` | 形式化の外の Task の操作（outsideNames） | S24・L3 |
| `Task.await` | 形式化の外の Task の操作（outsideNames） | S24・L3 |
| `Task.race` | 形式化の外の Task の操作（outsideNames） | S24・L3 |
| `Task.withTimeout` | 形式化の外の Task の操作（outsideNames） | S24・L3 |
| `TaskGroup.open` | 形式化の外の Task の操作（outsideNames） | S25・L3 |
| `TaskGroup.spawn` | 形式化の外の Task の操作（outsideNames） | S25・L3 |
| `Test.Property.advance` | 非公開の補助: Body.name に本体なし。呼出元 reduce・tryCandidates。公開の入口 check から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:476` |
| `Test.Property.appendSteps` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:49` |
| `Test.Property.boolean` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:138` |
| `Test.Property.booleanSteps` | 非公開の補助: Body.name に本体なし。呼出元 shrinkBoolean。公開の入口 shrinkBoolean から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:273` |
| `Test.Property.both` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:101` |
| `Test.Property.budgetReached` | 非公開の補助: Body.name に本体なし。呼出元 advance・tryCandidates。公開の入口 check から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:469` |
| `Test.Property.character` | 非公開の補助: Body.name に本体なし。呼出元 string。公開の入口 string から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:166` |
| `Test.Property.characterSteps` | 非公開の補助: Body.name に本体なし。呼出元 shrinkString。公開の入口 shrinkString から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:376` |
| `Test.Property.charactersToString` | 非公開の補助: Body.name に本体なし。呼出元 string・shrinkString。公開の入口 shrinkString・string から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:224` |
| `Test.Property.check` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:431` |
| `Test.Property.compareSeen` | 非公開の補助: Body.name に本体なし。呼出元 uniqueSteps。公開の入口 shrinkFloat・shrinkList・shrinkOption・shrinkString・shrinkStringMap から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:352` |
| `Test.Property.constant` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:87` |
| `Test.Property.deleteMapSteps` | 非公開の補助: Body.name に本体なし。呼出元 mapShrinkSteps。公開の入口 shrinkStringMap から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:410` |
| `Test.Property.deleteSteps` | 非公開の補助: Body.name に本体なし。呼出元 listShrinkSteps。公開の入口 shrinkList・shrinkString から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:307` |
| `Test.Property.firstValues` | 非公開の補助: Body.name に本体なし。呼出元 stringMap。公開の入口 stringMap から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:210` |
| `Test.Property.firstValuesFrom` | 非公開の補助: Body.name に本体なし。呼出元 firstValues。公開の入口 stringMap から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:214` |
| `Test.Property.float` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:146` |
| `Test.Property.floatSteps` | 非公開の補助: Body.name に本体なし。呼出元 shrinkFloat。公開の入口 shrinkFloat から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:256` |
| `Test.Property.formatFailure` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:501` |
| `Test.Property.integer` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:112` |
| `Test.Property.integerHalves` | 非公開の補助: Body.name に本体なし。呼出元 integerSteps。公開の入口 shrinkInteger・shrinkString から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:244` |
| `Test.Property.integerSteps` | 非公開の補助: Body.name に本体なし。呼出元 shrinkInteger・characterSteps。公開の入口 shrinkInteger・shrinkString から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:237` |
| `Test.Property.list` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:176` |
| `Test.Property.listFrom` | 非公開の補助: Body.name に本体なし。呼出元 list。公開の入口 list から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:183` |
| `Test.Property.listShrinkSteps` | 非公開の補助: Body.name に本体なし。呼出元 shrinkList・shrinkString。公開の入口 shrinkList・shrinkString から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:298` |
| `Test.Property.map` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:92` |
| `Test.Property.mapShrinkSteps` | 非公開の補助: Body.name に本体なし。呼出元 mapShrinker。公開の入口 shrinkStringMap から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:404` |
| `Test.Property.mapShrinker` | 非公開の補助: Body.name に本体なし。呼出元 shrinkStringMap。公開の入口 shrinkStringMap から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:398` |
| `Test.Property.mapSteps` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:40` |
| `Test.Property.option` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:193` |
| `Test.Property.optionSteps` | 非公開の補助: Body.name に本体なし。呼出元 shrinkOption。公開の入口 shrinkOption から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:284` |
| `Test.Property.reduce` | 非公開の補助: Body.name に本体なし。呼出元 trials・tryCandidates。公開の入口 check から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:462` |
| `Test.Property.removePart` | 非公開の補助: Body.name に本体なし。呼出元 deleteSteps。公開の入口 shrinkList・shrinkString から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:319` |
| `Test.Property.replaceMapSteps` | 非公開の補助: Body.name に本体なし。呼出元 deleteMapSteps。公開の入口 shrinkStringMap から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:419` |
| `Test.Property.replaceSteps` | 非公開の補助: Body.name に本体なし。呼出元 deleteSteps。公開の入口 shrinkList・shrinkString から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:323` |
| `Test.Property.scalarSteps` | 非公開の補助: Body.name に本体なし。呼出元 characterSteps。公開の入口 shrinkString から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:380` |
| `Test.Property.shrinkBoolean` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:269` |
| `Test.Property.shrinkFloat` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:252` |
| `Test.Property.shrinkInteger` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:233` |
| `Test.Property.shrinkList` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:292` |
| `Test.Property.shrinkOption` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:278` |
| `Test.Property.shrinkString` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:370` |
| `Test.Property.shrinkStringMap` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:394` |
| `Test.Property.some` | 非公開の補助: Body.name に本体なし。呼出元 optionSteps。公開の入口 shrinkOption から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:228` |
| `Test.Property.string` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:162` |
| `Test.Property.stringMap` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:206` |
| `Test.Property.trials` | 非公開の補助: Body.name に本体なし。呼出元 check。公開の入口 check から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:447` |
| `Test.Property.tryCandidates` | 非公開の補助: Body.name に本体なし。呼出元 advance。公開の入口 check から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:484` |
| `Test.Property.uniqueSteps` | 非公開の補助: Body.name に本体なし。呼出元 floatSteps・optionSteps・listShrinkSteps・compareSeen・mapShrinkSteps。公開の入口 shrinkFloat・shrinkList・shrinkOption・shrinkString・shrinkStringMap から使用 | `crates/benitoite/src/prelude/stdlib/Test/Property.bnt:336` |
| `Time.addMilliseconds` | 仮定側の純粋応答（deltaNames） | S26・L3 |
| `Time.differenceMilliseconds` | 仮定側の純粋応答（deltaNames） | S26・L3 |
| `Time.format` | 仮定側の純粋応答（deltaNames） | S26・L3 |
| `Time.formatISO8601` | 仮定側の純粋応答（deltaNames） | S26・L3 |
| `Time.fromDateTime` | 仮定側の純粋応答（deltaNames） | S26・L3 |
| `Time.fromUnixMilliseconds` | 仮定側の純粋応答（deltaNames） | S26・L3 |
| `Time.fromUnixSeconds` | 仮定側の純粋応答（deltaNames） | S26・L3 |
| `Time.parseISO8601` | 仮定側の純粋応答（deltaNames） | S26・L3 |
| `Time.toDateTime` | 仮定側の純粋応答（deltaNames） | S26・L3 |
| `Time.toUnixMilliseconds` | 仮定側の純粋応答（deltaNames） | S26・L3 |
| `Time.toUnixSeconds` | 仮定側の純粋応答（deltaNames） | S26・L3 |
| `Trait.appendToList` | 非公開の補助: Body.name に本体なし。呼出元 traverseFrom。公開のメソッド Traversable[List].traverse から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:777` |
| `Trait.applyFrom` | 非公開の補助: Body.name に本体なし。呼出元 Applicative[List].apply。公開のメソッド Applicative[List].apply から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:669` |
| `Trait.atAddress` | 非公開の補助: Body.name に本体なし。呼出元 atHostTarget・atHostPattern。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:179` |
| `Trait.atAtom` | 非公開の補助: Body.name に本体なし。呼出元 atExpression・atAtoms。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:208` |
| `Trait.atAtoms` | 非公開の補助: Body.name に本体なし。呼出元 renderAt。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:253` |
| `Trait.atBase` | 非公開の補助: Body.name に本体なし。呼出元 atFailure・atExpression。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:151` |
| `Trait.atExpression` | 非公開の補助: Body.name に本体なし。呼出元 atOriginal。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:219` |
| `Trait.atFailure` | 非公開の補助: Body.name に本体なし。呼出元 renderAt。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:161` |
| `Trait.atFitQuoted` | 非公開の補助: Body.name に本体なし。呼出元 atQuoted。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:133` |
| `Trait.atHostPattern` | 非公開の補助: Body.name に本体なし。呼出元 atAtom。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:194` |
| `Trait.atHostTarget` | 非公開の補助: Body.name に本体なし。呼出元 atTarget。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:187` |
| `Trait.atOriginal` | 非公開の補助: Body.name に本体なし。呼出元 renderAt。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:227` |
| `Trait.atPath` | 非公開の補助: Body.name に本体なし。呼出元 atAtom・atExpression。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:172` |
| `Trait.atQuoted` | 非公開の補助: Body.name に本体なし。呼出元 atOriginal・renderAt。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:129` |
| `Trait.atSecrets` | 非公開の補助: Body.name に本体なし。呼出元 renderAt。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:242` |
| `Trait.atTarget` | 非公開の補助: Body.name に本体なし。呼出元 renderAt。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:234` |
| `Trait.atWords` | 非公開の補助: Body.name に本体なし。呼出元 atPath・atHostTarget・atHostPattern・atTarget。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:139` |
| `Trait.atWordsLoop` | 非公開の補助: Body.name に本体なし。呼出元 atWords。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:143` |
| `Trait.compareListsFrom` | 非公開の補助: Body.name に本体なし。呼出元 [T: Order] Order[List[T]].compare。公開のメソッド [T: Order] Order[List[T]].compare から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:530` |
| `Trait.fitQuoted` | 非公開の補助: Body.name に本体なし。呼出元 quoted。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:114` |
| `Trait.flatMapFrom` | 非公開の補助: Body.name に本体なし。呼出元 Monad[List].flatMap。公開のメソッド Monad[List].flatMap から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:682` |
| `Trait.limited` | 非公開の補助: Body.name に本体なし。呼出元 quoted・renderStrings・atQuoted・atWordsLoop・atAtoms。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:99` |
| `Trait.prefix` | 非公開の補助: Body.name に本体なし。呼出元 limited・fitQuoted・atFitQuoted。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:103` |
| `Trait.quoted` | 非公開の補助: Body.name に本体なし。呼出元 renderStrings。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:110` |
| `Trait.renderAt` | 非公開の補助: Body.name に本体なし。呼出元 Show[Scope.ScopeError].show。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:261` |
| `Trait.renderStrings` | 非公開の補助: Body.name に本体なし。呼出元 Show[Scope.ScopeError].show。公開のメソッド Show[Scope.ScopeError].show から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:120` |
| `Trait.showCharacter` | 仮定側の純粋応答（deltaNames） | S27・L3 |
| `Trait.showString` | 仮定側の純粋応答（deltaNames） | S27・L3 |
| `Trait.traverseFrom` | 非公開の補助: Body.name に本体なし。呼出元 Traversable[List].traverse。公開のメソッド Traversable[List].traverse から使用 | `crates/benitoite/src/prelude/stdlib/Trait.bnt:701` |
| `Triple.first` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Triple.bnt:9` |
| `Triple.second` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Triple.bnt:15` |
| `Triple.third` | header を信頼: Body.name に本体なし。利用時は交換の trustedFuns に宣言を渡す。宣言自身に篩なし（型引数から来る篩の検査は残る） | `crates/benitoite/src/prelude/stdlib/Triple.bnt:21` |
| `UnsignedInteger.absolute` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.bitwiseAnd` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.bitwiseExclusiveOr` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.bitwiseNot` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.bitwiseOr` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.floorDivide` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.floorModulo` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.fromDecimal` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.fromInteger` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.maximum` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.minimum` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.parse` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.shiftLeft` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.shiftRight` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.toDecimal` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.toFloat` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.toInteger` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger.toString` | 関数本体（組込みの合成一覧外） | S50・L2 |
| `UnsignedInteger8.bitwiseAnd` | 関数本体（組込みの合成一覧外） | S51・L2 |
| `UnsignedInteger8.bitwiseExclusiveOr` | 関数本体（組込みの合成一覧外） | S51・L2 |
| `UnsignedInteger8.bitwiseNot` | 関数本体（組込みの合成一覧外） | S51・L2 |
| `UnsignedInteger8.bitwiseOr` | 関数本体（組込みの合成一覧外） | S51・L2 |
| `UnsignedInteger8.fromInteger` | 関数本体（組込みの合成一覧外） | S51・L2 |
| `UnsignedInteger8.shiftLeft` | 関数本体（組込みの合成一覧外） | S51・L2 |
| `UnsignedInteger8.shiftRight` | 関数本体（組込みの合成一覧外） | S51・L2 |
| `UnsignedInteger8.toInteger` | 関数本体（組込みの合成一覧外） | S51・L2 |
| `UnsignedInteger8.toString` | 関数本体（組込みの合成一覧外） | S51・L2 |

| `List.at` | R40.15 の公開入口: PublicNames.safeEntries が Internal.safeGet（Body.b086）へ写す。safeGet の添字の篩を検査する | `crates/benitoite/src/prelude/stdlib/List.bnt:176` |

| `Range.getFrom` | R40.15 の公開入口: PublicNames.safeEntries が Internal.sameLengthGet（Body.b088）へ写す。sameLengthGet の長さの篩を検査する | `crates/benitoite/src/prelude/stdlib/Range.bnt:236` |

| `Range.getFront` | 名前の対応・非公開: R40.15。@builtin(List.getFront) が Primitive.p377 の %List.getFront と同じ本体を指す。公開 Range.getFrom が呼ぶ | `crates/benitoite/src/prelude/stdlib/Range.bnt:233` |

### 11.5 test-audit と差分の照合

第8節に四つの問いの全文を置いた。今回追加した二行への答えは次のとおりである。

1. 観察可能な契約は、map の結果の長さを束縛の注釈で入力と等しいとして使え、入力より一つ長いという義務を拒否することである。
2. 署名を非空だけへ戻すと受理の行が E0474 で落ちる。義務を捨てて通すと拒否の行が落ちる。前者は修正前の実行で再現した。
3. 既存の衝突試験は署名の構造の欠落を検出するが、呼び出し結果が束縛の注釈へ渡る受理を確認しない。既存の拒否は return の位置であり、新しい対照は同じ束縛の位置で右辺だけを変える。共有の run_rows と既存の O142 の表を使った。
4. 本番の差し込み口・フラグ・公開の拡大は不要である。実際の pipeline を使う。

既存の拒否を残し、受理と拒否を一行ずつ追加した。深い入れ子や長いリストを増やしていない。O142 は全行を含め約1.8秒で、長い試験や gc-stress の縮小の分岐は不要である。

共通の指示10のコマンドを再実行した:

```sh
git diff dc87e1520c76976a63a1aa483dbb9a276bbdf48d -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は第9節と同じ17行であり、すべて既存の本単位の試験の中である。続き1の標準の宣言の1行はこの式に該当せず、事実や義務を落とす処理を足していない。新規の prelude/tests.rs は引き続き git の index に追加していないため、第9節の別の照合も維持する。`git diff --check B_WORK` は終了0。

### 11.6 完了条件と申し送り

R40.15 の2名を除く本単位の実装・指定の検査を終えた。既知の sandbox の6件は上記の実出力どおり区別し、lib 全件の終了0を主張しない。

- 衝突18名の本体の構造・精密な依存列は試験で成功し、初回の b105 の未達を解消した。精密 tel 17行のうち NonEmptyList.map も成功へ更新される。
- 名前の全差の試験も成功し、492名それぞれの理由・出どころを第11.4節に記した。差の表のレビューと実登録の全比較は取りまとめ・R50 の担当である。
- 標準本体の四件、golden の2入力、文書例、交換の通常全件、refinement_domains 全件、build・clippy・fmt を実行した。R40.15 の List.at・Range.getFrom の2名は依頼どおり除外し、既知の差へ入れていない。
- 新しい二入力の Lean の #guard は「Lean で確かめる」として取りまとめに残す。signatures.md 第2.4節の弱い行は設計書の反映の段で更新する。
- work と short（確保の回数を含む）、取り込み・群のレビュー・設計者の受け入れは取りまとめの担当である。Lean のビルドと長い形式化の比較は実行していない。

続き1の lib 全件の生出力は 197,273 bytes、SHA-256 は `16ac8a5c88ee64c7006bf175a5852153a9d67ca5b7635b396781110cd74546da`。

## 12. 群のレビューの後（RV-R40.B 中-5）

2026-11-20、B_WORK `66fdae636b2649fcfe57deedd422aa3517b6c05a` の実登録を再照合した。第11.4節の汎用の理由を使っていた176名を、名前の対応3名、header を信頼する公開の .bnt の関数98名、非公開の補助75名へ分けた。各行の理由と処理系の出典（.bnt は宣言の行番号を含む）、補助を使う公開の入口を、試験の `REGISTRATION_ONLY` と第11.4節の表へ記した。98名はすべて `StandardModelDeclarations.Body.name` に本体の行がなく、宣言自身にも篩がない。この名前の差から、宣言固有の篩の事実が新しく加わることはない。型引数の具体化で篩が来る場合の検査まで不要とする主張ではない。交換の `CheckInput.lean` の標準宣言の変換（`s.functions.mapM`）が、参照する標準の関数の header を `Materials.trustedFuns` に置くことと、本体の型付けを Lean が証明することは区別する。

176名の中に `Body.name` の本体に一致する名前はなかった。したがって `Option.map`・`Result.mapError` などの根拠を L2（本体あり）に置いていない。非公開の補助は呼出元と公開の入口を辿り、同じモジュールのソースに照らした。標準の本体の義務を処理系が検査するとの主張は加えていない。実登録と模型の全比較は引き続き R50 の対象である。

### この基準にある追加名と、まだない名前

| 単位 | 名前 | 現在の差の扱いと根拠 |
|---|---|---|
| R40.15a | `List.getFront` | 非公開の登録名。`Primitive.p377` の `%List.getFront` の本体を共有する。176名の名前の対応の一つ |
| R40.15 | `List.at`・`Range.getFrom` | 公開名の写し。`PublicNames.safeEntries` → `Internal.safeGet`（b086）・`Internal.sameLengthGet`（b088）。`Body.name` に公開名があるとする旧分類を訂正した |
| R40.15 | `Range.getFront` | 非公開の .bnt 宣言を `@builtin("List.getFront")` で同じ実装へ結ぶ。`Range.getFrom` が使用。旧分類の「Body.name の本体」を訂正した |
| R40.18 | `String.charactersIn` | この基準には未登録。`MODEL_ONLY` の p380 のまま。追加の差を既知に入れていない |
| R40.19 | `Scope.pathMatches`・`Scope.hostMatches` | この基準には未登録。`MODEL_ONLY` の p378・p379 のまま。追加の差を既知に入れていない |
| R40.37 | `String.fromCharacters` | この基準に既存の名前としてあり、`Primitive.name` の p309 と一致する。精密な署名への変更とは別であり、名前の差は生じない |

第11.4節の419名は旧基準の記録である。現在の試験の実登録だけの差は422名である。第11.4節へ R40.15 の `List.at`・`Range.getFront`・`Range.getFrom` の3名を補い、全422名とした（試験にはこの基準ですでに存在していた）。試験の名前の集合・一致条件は変更せず、理由と出どころを細分化した。

### 未分類

未分類は0名である。対象176名の全行と R40.15 の3宣言を分類し、R40.18・.19 の未登録3名は未登録として残した。今後新しい差をこの表へ足す場合も、理由と出どころが分からない行を既知扱いしない。

R40-L.16 の後、SafeGetEntryExamples の `nonemptyMapLengthDef` は証明書なし・付きで受理、`nonemptyMapLengthBeyondDef` は `proofRejected` となった。第11.2節の「Lean で確かめる」と第11.6節の予定はこの確認で更新する。処理系の該当行のコメントも確認済みの定義名へ直した。
