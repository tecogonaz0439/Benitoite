# R40.03 実装と検査の結果

2026-11-18。非公開の組込み `Map.replaceValues`、標準の非公開宣言、指定テスト3件を追加した。指定の完了条件のテスト、gc-stress、標準の本体の検査4件、build・clippy・fmt は成功した。最後に lib 全件を一度実行し、2077件成功・sandbox の既知の失敗6件・既存の除外33件で終了した。既知の6件以外の失敗はない。

## 基準、最初の停止と再開

B_WORK は `62ce0cfa3985d632ec48cd6689f0d65711f3b5fc` である。`git log -1 --format='%H %s'` の出力は次だった。

```text
62ce0cfa3985d632ec48cd6689f0d65711f3b5fc R40.02: record that no surface spelling projects the Some field
```

最初は、[units.md](../units.md) の R40.03「触るファイル」に型検査の指定テスト2件の配置先が無かったため、共通指示2に従って実装前に停止した。その時点の変更は本ファイルの新規作成だけであり、検査は未実施だった。`src/typeck/tests.rs:24` の `mod refinement;` と `src/typeck/tests/refinement.rs` を読み、既存の配置先を確認した。依頼文の写しと当該の単位の節には相違がなく、両方に同じ編集範囲の不足があった。

その後、取りまとめが会話で `crates/benitoite/src/typeck/tests/refinement.rs` を編集範囲に加え、完了条件と局所の検査まで進めるよう明示したため、同じ B_WORK から再開した。本ファイルはその停止と再開を残して書き直した。git の書き込み操作は行っていない。`private/AGENTS.md` はこの worktree にはなかった。

## 変更したファイル

| ファイル（リポジトリの根から） | 変更 |
|---|---|
| `crates/benitoite/src/builtins/funcs/map.rs` | `builtin!` で純粋な `replace_values` を追加し、`DECLS` の末尾へ登録した。大きさの上限と同長性を確保前に検査し、元の鍵を鍵順に走査して値を位置で置き換える。長さ不一致は `Stop::Internal`。表の形の4行のテストを追加した |
| `crates/benitoite/src/prelude/stdlib/Map.bnt` | 署名のとおりの非公開の `@builtin("Map.replaceValues") function replaceValues` 宣言を1件追加した |
| `crates/benitoite/src/builtins/table.rs` | 試験の数の期待だけを更新した。Map の当該の部分は3→4、全体526→527、Pure 443→444、後続の `pathBases` の ID 523→524。名前・分類・内部の型の不変条件は維持した |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 非公開名を利用者から呼べないテストと、型検査した標準の宣言の署名を Lean と比べるテストを追加した |
| 本ファイル | 最初の停止と再開、実装・検査・申し送りを記録した |

本番のコードは追加42行・削除1行、テストは追加162行・削除4行である（Markdown は含めない）。削除したテストはない。既存のテストの意味を変えたのは、宣言1件の追加に伴う表の数の期待だけである。

## 名前、署名、P1 の確認

案 (i) の名前 `Map.replaceValues` は、`builtin_kind` が純粋な `Declared` として扱う。内部の型を持つのは `%` で始まる名前だけ、IO は `Benitoite.` で始まる名前だけ、という表の不変条件に適合する。表の全6件を個別の完全名で実行して確かめた。`std/Map.bnt` の実ファイルは `crates/benitoite/src/prelude/stdlib/Map.bnt` である。

Lean の `Surface/CheckAccept.lean` の `checkProgramAccepted` は `checkProgram` と `acceptProgram` の両方に成功を要求する。標準表の該当行は `StandardModelSignatures.lean` の `Primitive.name`・`Primitive.signature` の p076 であり、`source1 = precisionProvider` を通じて `StandardMapReplaceValues.signature` と `delta` を使う。この単位では型検査の受理規則と判定の受理規則を変更せず、この署名を持つ非公開宣言を追加した。

宣言の型のテストは、本物の標準ライブラリを読み込んで型検査した `Scheme` を、`StandardMapReplaceValues.signature` を読んで組み立てた期待と比較する。型引数は `[key, value, value]`、引数名は `m`・`values`、`values` の篩は `L(Bound(0)) = M(Bound(1))`、結果の篩は `M(Bound(0)) = M(Bound(2))` である。前の引数 `m` を参照する引数位置の篩を含め、欄・制約・エフェクトも比較した。

利用者のファイルでは、公開の `Map.values(m)` の受理と `Map.replaceValues(m: m, values: [])` の拒否を同じ表で確かめた。後者は名前解決の **E0330**（別のモジュールの非公開宣言への参照）を1件返す。テストは名前解決の出力で符号と件数を検査しており、型検査の別の拒否を代用していない。

実行の期待は `StandardMapReplaceValues.replace`・`delta`・`delta_aligned` から定めた。4行は、重複の無い小数の鍵3つ、文字列の鍵、空の Map、長さ不一致である。長さ不一致の行は値が短い場合と長い場合を両方含む。小数の鍵は結果が `1.0`・`2.0`・`3.0` の表現を保つこと、元の Map が変わらないことも検査した。結果の構築は元の鍵を既存の `map_insert` へ渡す。鍵と値を `zip` で切り詰める処理はない。

## 途中の検査と修正

途中の検査は指定のコマンドで行った。最初は表の後続 ID の期待を更新し忘れていたため、次の失敗を得た。

```text
rtk proxy cargo test -p benitoite --lib -- builtins::funcs::map builtins::table
left: Some(BuiltinId(524))
right: Some(BuiltinId(523))
test result: FAILED. 10 passed; 1 failed; 0 ignored; 0 measured; 2105 filtered out; finished in 1.33s
```

当該の部分の末尾に宣言を1件追加したことで後続の ID が一つ進むため、表の数の期待を更新して再実行した。表の不変条件の検査は外していない。

```text
rtk proxy cargo test -p benitoite --lib -- builtins::funcs::map builtins::table
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 2105 filtered out; finished in 1.30s
```

非公開名のテストの最初の実行では、比較用の公開関数の結果を式文で捨てる入力が E0416（使われない非 Unit 値）になった。入力を `bind _ <- ...` へ直し、公開名の受理と非公開名の E0330 の拒否を共に確かめ直した。期待する拒否の符号や件数を実装の出力へ合わせる変更ではなく、比較用の受理入力の修正である。

## 完了条件と標準の本体の個別検査

以下は最終のソースで実行したコマンドと出力の行である。`rtk proxy` は出力を加工せず cargo を実行する。

```text
rtk proxy cargo test -p benitoite --lib -- --exact builtins::funcs::map::tests::replace_values_keeps_keys_and_order
test builtins::funcs::map::tests::replace_values_keeps_keys_and_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.01s
```

```text
rtk proxy cargo test -p benitoite --lib -- --exact typeck::tests::refinement::private_replace_values_is_not_callable
test typeck::tests::refinement::private_replace_values_is_not_callable ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.11s
```

```text
rtk proxy cargo test -p benitoite --lib -- --exact typeck::tests::refinement::replace_values_signature_matches_lean
test typeck::tests::refinement::replace_values_signature_matches_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.07s
```

```text
rtk proxy cargo test -p benitoite --lib -- --exact builtins::table::tests::scope_error_tags_match_declaration_order
test builtins::table::tests::scope_error_tags_match_declaration_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.08s
```

```text
rtk proxy cargo test -p benitoite --lib -- --exact builtins::table::tests::range_positioned_builtins_are_inventoried
test builtins::table::tests::range_positioned_builtins_are_inventoried ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.15s
```

```text
rtk proxy cargo test -p benitoite --lib -- --exact builtins::table::tests::range_positioned_builtins_have_no_type_arguments
test builtins::table::tests::range_positioned_builtins_have_no_type_arguments ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.15s
```

```text
rtk proxy cargo test -p benitoite --lib -- --exact builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent
test builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.00s
```

```text
rtk proxy cargo test -p benitoite --lib -- --exact builtins::table::tests::u3_declarations_match_the_frozen_interface
test builtins::table::tests::u3_declarations_match_the_frozen_interface ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.00s
```

```text
rtk proxy cargo test -p benitoite --lib -- --exact builtins::table::tests::internal_lookup_functions_supply_the_language_types_and_intrinsics
test builtins::table::tests::internal_lookup_functions_supply_the_language_types_and_intrinsics ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.00s
```

```text
rtk proxy cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.30s
```

```text
rtk proxy cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
test ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.34s
```

```text
rtk proxy cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
test resolve::tests::all_stdlib_sources_resolve ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.06s
```

```text
rtk proxy cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.09s
```

## gc-stress

指定の構成では一度実行した。

```text
rtk proxy cargo test -p benitoite --lib --features gc-stress -- --exact builtins::funcs::map::tests::replace_values_keeps_keys_and_order
Finished `test` profile [unoptimized + debuginfo] target(s) in 44.58s
test builtins::funcs::map::tests::replace_values_keeps_keys_and_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2115 filtered out; finished in 0.01s
```

追加したテストの最大の Map は3要素、値リストは4要素であり、深い入れ子や長いリストのテストは追加していない。そのため gc-stress だけ大きさを下げる分岐は不要である。追加した3テストはいずれも10秒未満で、長いテストにはしない。

## Skill の再生成と局所の検査

標準のソースを変更したため、生成器を実行した。

```text
rtk proxy cargo run -p benitoite --example gen_skill
wrote <repo>/crates/benitoite/skill/references/stdlib/Map.md
wrote <repo>/crates/benitoite/src/cli/tools/skill/bundle.rs
```

終了値は0だった。生成物の内容の差分は0である（非公開宣言は公開の Skill の参照へ増えない）。生成物は手で編集していない。標準のソースの文書の例は変更していないため、`stdlib_doc_examples` は担当では未実施である。

```text
rtk proxy cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.00s

rtk proxy cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.26s

rtk proxy cargo fmt --all -- --check
（出力なし、終了値0）
```

編集後に `rtk proxy cargo fmt --all` で書式を整えてから、上の確認を行った。

## 最後の lib 全件

局所の検査の最後に一度実行した。

```text
rtk proxy cargo test -p benitoite --lib
running 2116 tests
test result: FAILED. 2077 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 104.98s
error: test failed, to rerun pass `-p benitoite --lib`
```

終了値は101だった。sandbox の既知の失敗は次の6件である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

最初の4件は `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、最後の2件は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` でソケットの操作に失敗した。これ以外の失敗はない。33件は既存の `#[ignore]` による除外であり、この単位で除外を付け足していない。

前の単位は読みだけで停止しており、前回の lib 全件の実測件数との比較は行っていない。この単位ではテストを3件追加し、既存のテストは削除していない。

## test-audit の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 組込みの入口で元の鍵の表現と鍵順・値の位置の対応・空の結果・長さ不一致の拒否・入力の不変性を守る。型検査の入口では、非公開名の不可視性と、Lean が定める依存する篩の署名を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** `zip` による切り詰め、挿入順と鍵順の取り違え、小数の鍵の表現の変更、非公開宣言への `public` の付け足し、前の引数 `m` を参照する篩の省略や番号の誤りで失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の Map の構築・変換の試験は、新しい組込みの入口の同長性を検査しない。そのため指定の4行を同じ表へまとめ、既存の鍵と内容の補助を再利用した。名前の可視性と依存する署名は直接の組込みの呼び出しでは確認できないため、別の危険を持つ型検査の入口に2件を置いた。非公開名の試験は公開名の受理と非公開名の拒否を同じ表に持つ。署名の試験は字面の検索ではなく、標準の宣言を実際に読み込み・名前解決・型検査して得た型を Lean の契約と比較する。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の組込みのテストの `direct!`、型検査の `check_files` と `checked_scheme` を使った。本番の公開範囲や引数は増やしていない。

## 共通指示10の grep

次を実行した。

```sh
git diff 62ce0cfa3985d632ec48cd6689f0d65711f3b5fc -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は次の6行、終了値は0である。

```diff
+                    m = map::map_insert(ctx, m, key(ctx, kind, n), Value::Int(-n), "test").unwrap();
+                let values = list::from_values(ctx, &values, "test").unwrap();
+                        let result = result.unwrap();
+                                .unwrap()
+                                .map(|(k, _)| ctx.decimal(k).unwrap().to_text())
+                        let longer = list::from_values(ctx, &[Value::Int(1); 4], "test").unwrap();
```

すべて `map.rs` の `#[cfg(test)]` のモジュールの中であり、試験の準備または観測の失敗を試験の失敗として扱う行である。本番のコードに該当行はない。事実や義務を捨てる処理は足していない。最初の停止時はソースの差分が無かったため、同じ grep は0行・終了値1だった。

## 計画からのずれと申し送り

最初の停止は編集範囲の不足によるものであり、取りまとめの明示の追加で解消した。そのほかに署名・受理の規則・型検査器の本体は変更していない。再帰の関数に局所や欄を追加していない。実行時の走査には既存のカーソルを使い、結果は既存の `map_insert` で構築した。大きさの上限、長さの照合、走査時の欠落と余りの検出を省いていない。

Rust 側の名前 `Map.replaceValues` と Lean の p076 の交換名 `%Map.replaceValues` の対応は、計画どおり R50 へ申し送る。`Map.map` の本体はこの単位では変更しておらず、計画どおり R40.10 の対象である。

`scripts/check.sh --level work` と関係する統合テストは取りまとめへ委ね、担当では未実施である。Lean のビルド、`check-formal.sh`、長い検査は行っていない。golden の network/ の10入力も担当では実行していない。レビューと受け入れは取りまとめが行う。

## 取りまとめの work（2026-11-18）

別機で `scripts/check.sh --level work --base 62ce0cfa3985d632ec48cd6689f0d65711f3b5fc`（版 `f9e5c5139`、自動の選択）を走らせ、外側 302 秒、終了 1 だった。fmt・lint_default・lib_default は成功した。tests_related の `declarations` で 4 件が失敗した（`inventory_json_keeps_user_key_mappings_as_strings`・`inventory_json_preserves_resolved_types_order_spans_and_input_hashes`・`inventory_preserves_ranges_and_standard_signature_relationships`・`inventory_v2_preserves_kinds_anonymous_implementations_and_opaque_boundaries`）。どれも `derive_inventory::inventory` が `invalid declaration inventory type, kind, or signature` を返した。

原因: derive の在庫（`examples/derive_inventory/mod.rs` の関数の表）は、読み込んだ全てのモジュールの関数を、標準のモジュールの非公開の関数も含めて表にする。型の写し（`examples/derive_inventory/schema.rs` の `Ty::Refined(_) => Err(text::INVALID_SCHEMA)`）は篩型を断る。このため、標準の宣言に篩付きの署名を一つ置くと（ここでは非公開の `Map.replaceValues`）、`Map` を読み込む在庫が全て失敗する。`declarations` より後の統合テストと、source_rules・skill_generated・spec_tally は、check.sh が止まったので走っていない。

扱い: 在庫を篩型へ広げる単位（R40.06、A7）を、標準の署名に篩を置く単位（この単位と群 B）より前に置く必要がある。R40 の詳細の依存の順の誤りであり、計画の直しに渡した。この単位のコミットは、在庫の対応が入るまで取り込まない。
