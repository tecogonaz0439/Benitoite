# R40.17 Float・Float32 の分類と結果の一致の篩

基準 B_WORK は `bfa2b4137f121601e070af19156c93663e5962ff` である。開始時の HEAD は同じコミットで、差分は無かった。先に `../r40.11/results.md` を読んだ。`private/AGENTS.md` はこの作業木に無かった。依頼に写された units.md の共通指示と R40.17 の節は、実際の文書と一致していた。work の実行を取りまとめに任せ、担当は局所検査と最後の lib 全件を行うという依頼の補足を優先した。git の書き込み操作は行っていない。

続きの依頼で許可された組込み表の固定値を更新し、組込み表の全6試験・build・clippy・fmtを再確認した。最後のlib全件は2,083件成功・6件失敗・33件ignoredで、失敗はsandboxの既知のHTTP 6件だけである。担当の実装と検査は完了した。

## 変更したファイル

| ファイル（`<repo>` からの相対パス） | 変更 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Float.bnt` | 通常の Boolean を返す分類6関数を追加した。 |
| `crates/benitoite/src/prelude/stdlib/Float32.bnt` | 分類5関数を追加した。既存の isInfinite と合わせて6分類を使う。 |
| `crates/benitoite/src/builtins/funcs/float.rs` | 純粋な組込み6関数と分類の表の試験を追加した。DECLS の末尾へ登録した。 |
| `crates/benitoite/src/builtins/funcs/float32.rs` | 純粋な組込み5関数と同じ分類の試験を追加した。DECLS の末尾へ登録した。 |
| `crates/benitoite/src/builtins/table.rs` | 続きの依頼で許可された試験の固定値5箇所を、新規11関数の登録に合わせて更新した。 |
| `crates/benitoite/src/typeck/calls.rs` | 解決済みの標準名による直接の呼び出しの結果へ、一致の篩を付ける非公開の補助関数を追加した。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 結果型・通常の標準署名・篩を付けない呼び出し・誤った sort の拒否を表で検査した。 |
| `crates/benitoite/tests/refinement_domains.rs` | 真偽の枝の受理と拒否、否定の事実、スロットを参照する関数の引数の逆変を検査した。 |
| `crates/benitoite/skill/references/stdlib/Float.md` | gen_skill で生成した。 |
| `crates/benitoite/skill/references/stdlib/Float32.md` | gen_skill で生成した。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40.17/results.md` | 本記録を新規に作成した。 |

最初の依頼で指定されたファイル、共通指示7で含める生成物、および続きの依頼で許可された table.rs の試験の固定値だけを変更した。標準の文書の実行例は追加・変更していないため、stdlib_doc_examples の件数の表は変更していない。新しい組込みは bool を返すだけで言語の値をヒープへ確保しない。大きさの上限を検査すべき可変長の値は作らない。実行時の値の走査・VM・回収・根の保存は変更していない。

`src/typeck/calls.rs` の変更は、[units.md の R40.17](../units.md) の「触るファイル」にある「上の読みで決めた `src/typeck/` の一ファイル」に含まれる。[signatures.md 第3.3節](../signatures.md) も置く場所を calls.rs と指定している。最初の読みで、利用者の data の判定の一致の篩は decls.rs の tester_pred と生成した署名にあり、標準の通常の Boolean の署名に対して共有できる呼び出し専用の表は無いと確認した。そのため、署名自体を精密にせず、直接の呼び出しの結果だけを Entry.result と同じ形にする非公開の補助を calls.rs に置いた。型検査の本番の変更はこの一ファイルに限り、単位の変更範囲に収まる。

## 最初の読みと P1 の照合

`PredicateRows.lean` の `Entry.result` は、Boolean の結果 r と対象の述語 p の一致を `(r = true and p) or (not (r = true) and not p)` として表す。`Entry.signature` は対象を一つ受ける内部行で、結果の自己束縛が0、対象が1である。`PredicateRowsTable.lean` の `assumed`・`lookup_signature`・`row_conditions` は同じ行の署名と応答を登録・証明する。`BooleanResult.lean` の `accepts` は各篩を検査し、`typed` は受理した Boolean に同じ篩付きの型を与える。

`PredicateCalls.lean` の `identifyCore` の floating の腕は任意の対象を選ぶ。`resolvedCall` は対象の `valueOf?` と `toTerm?` の成功を要求し、対象がリテラルであることは要求しない。このため、局所の変数でも結果の篩を作る。signatures.md 第2.5節の「リテラルの引数のとき」という説明は floating の対象の限定を表していない。実際の Lean の分岐と、単位の目的（リテラルでない引数）を根拠にした。署名の欄や文書は変更していない。

P1 は `StandardModelSignatures.lean` の p381〜p391 の `Primitive.provider` → `predicateProvider` → `PredicateResponse.API.signature`・`delta` と、同じ行の `Primitive.signature` まで辿った。公開の署名は全て通常の Boolean である。判定の真偽は `PredicateResponse.FloatTest.test`・`FloatTest.predicate`・`ClosedEvaluation.ieeeClass` と `PublicNames.floatPredicate` を読んだ。有限値には±0と非正規数を含み、NaNは符号・payloadにかかわらず6関数の全てで偽である。正負の零はビット列で区別する。

実入口については `CheckAccept.checkProgramAccepted` が checkProgram と acceptProgram の両方を要求すること、`CheckPreparation.resolveProgram` → `PredicateProjectionCalls.resolveCall` → `PredicateCalls.apiOfName`・`identify`・`resolvedCall` が同じ公開名を内部行へ写すことまで読んだ。今回の対象の分類は組込みの行であり、合成した本体の差し替えは無い。Lean のビルド、Lean の #guard の追加・実行、Rust と Lean の全比較は未実施である。

構成子の判定を探したコマンドと出力は次のとおりである。

```text
git grep -n Tester -- crates/benitoite/src/typeck
crates/benitoite/src/typeck/context.rs:461:                | BindingKind::Tester { .. }
crates/benitoite/src/typeck/decls.rs:2173:            BindingKind::Tester { .. } => {
crates/benitoite/src/typeck/decls.rs:2283:                | BindingKind::Tester { .. }
crates/benitoite/src/typeck/decls.rs:2356:                BindingKind::Tester { constructor: c } if c == constructor
crates/benitoite/src/typeck/decls.rs:2449:                    super::TesterInfo {
crates/benitoite/src/typeck/decls.rs:2922:                                BindingKind::Tester { constructor } => {
crates/benitoite/src/typeck/decls.rs:3090:                    | BindingKind::Tester { .. }
crates/benitoite/src/typeck/effects/handle.rs:803:            | BindingKind::Tester { .. }
crates/benitoite/src/typeck/generate.rs:521:        BindingKind::Tester { .. } => {
crates/benitoite/src/typeck/interval/flow.rs:1151:            BindingKind::Tester { .. }
crates/benitoite/src/typeck/interval/identity.rs:482:            BindingKind::Tester { .. } => Ok(F::FunName),
crates/benitoite/src/typeck/mod.rs:194:pub struct TesterInfo {
crates/benitoite/src/typeck/mod.rs:250:    pub testers: BindingMap<TesterInfo>,
crates/benitoite/src/typeck/refine_lower.rs:125:        | BindingKind::Tester { .. }
crates/benitoite/src/typeck/refine_lower.rs:974:        && let BindingKind::Tester { constructor } = info.kind
crates/benitoite/src/typeck/refine_value.rs:136:        | BindingKind::Tester { .. }
crates/benitoite/src/typeck/scope/lower.rs:88:                | BindingKind::Tester { .. }
crates/benitoite/src/typeck/tests/refinement.rs:2287:            matches!(binding.kind, BindingKind::Tester { constructor } if constructor == circle)
crates/benitoite/src/typeck/tests/refinement.rs:2293:        Some(&crate::typeck::TesterInfo {
```

既存の実装は `decls.rs` の `tester_pred` と check_data 内の `tester_scheme.ret` であった。Tester の署名に同じ一致を持たせ、calls.rs の通常の依存する結果の具体化で対象へ結ぶ。今回の標準の宣言は通常の Boolean のままにし、calls.rs の `predicate_callee` と `float_call_predicate` が、直接の呼び出しだけに同じ形を渡す。両補助は `#[inline(never)]` である。再帰する generate の局所の型や構造体の欄は増やしていない。

結果型の対象は、既存の依存する結果型と同じ `ArgSlot { call, index: 0 }` で表す。表の型検査の試験ではこの表現で Entry.result の述語と比較し、実入口の試験では枝で元の x を使えることを確認した。局所の値・リテラルからなる対象だけを選び、計算式の対象（別の呼び出しや -x）、間接呼び出し、パイプ、部分適用には新しい篩を付けない。対象を写せない場合は追加の事実を作らず、元の呼び出しの型・引数・義務を通常どおり検査する。

`Float.isNaN`・`Float32.isNaN` は `PredicateCalls.apiOfName` に無いので結果を精密にしない。既存の `Float32.isInfinite` は同表にあるため同じ結果の篩を付け、試験にも含めた。`Float64.isNaN` は Float.isNaN を呼ぶ既存の委譲関数である。R40.17 の触るファイルの指定に従い Float64.bnt は変更せず、分類関数の別名も追加していない。

checks.md 第10節に R40.17 の担当行は無い。共通指示4に従って追加した逆変の探りは、callback の引数の篩が外側の x を参照する形である。有限な x の枝であっても、その callback の独立した引数 y まで有限とは扱わない。通常の Float を受ける broad は受理し、有限値だけを受ける narrow は E0474 で拒否する。

## 完全名の存在の確認

存在の確認は成功の確認と分けた。次のコマンドは終了0だった。

```text
$ cargo test -p benitoite --lib -- --list
builtins::funcs::float32::tests::classification_follows_ieee_class: test
builtins::funcs::float::tests::classification_follows_ieee_class: test
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
resolve::tests::all_stdlib_sources_resolve: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
typeck::tests::refinement::float_classification_results_follow_lean_rows: test
2122 tests, 0 benchmarks
```

```text
$ cargo test -p benitoite --test refinement_domains -- --list
float_classification_branches_follow_lean_rows: test
41 tests, 0 benchmarks
```

```text
$ cargo test -p benitoite --test desugar_export -- --list
60 tests, 0 benchmarks
```

## 完了条件ごとの個別の実行

次の8件は、それぞれ完全名を指定して実行し終了0だった。最終の型検査の match の列挙を直した後の結果である。

```text
$ cargo test -p benitoite --lib -- --exact builtins::funcs::float::tests::classification_follows_ieee_class
test builtins::funcs::float::tests::classification_follows_ieee_class ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2121 filtered out; finished in 0.00s
```

```text
$ cargo test -p benitoite --lib -- --exact builtins::funcs::float32::tests::classification_follows_ieee_class
test builtins::funcs::float32::tests::classification_follows_ieee_class ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2121 filtered out; finished in 0.00s
```

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refinement::float_classification_results_follow_lean_rows
test typeck::tests::refinement::float_classification_results_follow_lean_rows ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2121 filtered out; finished in 1.24s
```

```text
$ cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2121 filtered out; finished in 0.35s
```

```text
$ cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
test ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2121 filtered out; finished in 0.40s
```

```text
$ cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
test resolve::tests::all_stdlib_sources_resolve ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2121 filtered out; finished in 0.06s
```

```text
$ cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2121 filtered out; finished in 0.10s
```

```text
$ cargo test -p benitoite --test refinement_domains -- --exact float_classification_branches_follow_lean_rows
test float_classification_branches_follow_lean_rows ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 40 filtered out; finished in 0.65s
```

分類の各試験は、±0・±∞・NaN（異なる符号・payloadを含む2行）・最小の非正規数・最大の有限数の8行について6関数を比較した。期待値は FloatTest.test と ieeeClass を読んで固定した。型検査の表は、両幅の6関数、両幅の isNaN の通常の結果、値へ写せない2形、異なる sort の拒否を含む。実入口の試験は、有限性と負の零の真偽の枝の4行、否定の事実の受理・拒否の2行、逆変の受理・拒否の2行を含む。

## 途中の検査・交換の書き出し・生成物

指定の途中検査の最終の成功は次のとおりである。

```text
$ cargo test -p benitoite --lib -- builtins::funcs::float builtins::funcs::float32 typeck::tests::refinement
test result: ok. 117 passed; 0 failed; 0 ignored; 0 measured; 2005 filtered out; finished in 6.52s
```

改造 detail.md 第7.2節の R40.17〜.19 の行に従い、実際の標準のソースで desugar_export の全件を実行した。終了0であり、1件の ignored は既存の export_desugar_corpus である。この行に別に名指しされた既存の個別の交換試験は無い。

```text
$ cargo test -p benitoite --test desugar_export
test result: ok. 59 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 17.37s
```

gen_skill は終了0であった。出力のうち実際の差分がある生成物の行を写す。生成物は手で直していない。

```text
$ cargo run -p benitoite --example gen_skill
wrote <repo>/crates/benitoite/skill/references/stdlib/Float.md
wrote <repo>/crates/benitoite/skill/references/stdlib/Float32.md
```

## 初回の局所の検査と lib 全件

初回の build・clippy・fmt は全て終了0だった。その後、その作業の局所検査の最後に lib 全件を一度実行した。全ての Cargo コマンドは rtk proxy 経由で実行し、子プロセスも停止する1,200秒の上限を付けた。上限に達したコマンドは無い。

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.67s
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.30s
```

```text
$ cargo fmt --all -- --check
```

```text
$ cargo test -p benitoite --lib
test result: FAILED. 2082 passed; 7 failed; 33 ignored; 0 measured; 0 filtered out; finished in 115.05s
```

次の6件は **sandbox の既知の失敗** である。ソケットの操作を断られた失敗であり、それ以外の失敗とは分けた。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

lib 全件は終了101であり、全件成功とは記録しない。新しい3試験は全件実行でも成功した。前単位 R40.11 は2,080件成功・6件失敗・33件 ignored だった。今回は新しい3件が成功し、既存の組込み表の試験が1件失敗したので、2,082件成功・7件失敗・33件 ignored となった。この初回の時点では既知のHTTP 6件とは別に、次節の1件が未解決であった。golden の network/ 10入力は今回未実施である。

## 初回の停止と更新が必要な固定値

初回に未解決だった失敗は `builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent` である。`crates/benitoite/src/builtins/table.rs:1452` の部分ごとの件数の比較が失敗した。出力は次のとおりである。

```text
test builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent ... FAILED
thread 'builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent' (31709476) panicked at crates/benitoite/src/builtins/table.rs:1452:9:
assertion `left == right` failed
  left: [43, 15, 15, 5, 18, 1, 9, 8, 18, 3, 3, 2, 4, 1, 5, 2, 2, 6, 6, 2, 2, 4, 7, 2, 7, 7, 2, 16, 2, 2, 3, 2, 13, 6, 3, 9, 10, 3, 12, 5, 11, 4, 1, 7, 1, 1, 18, 15, 5, 35, 45, 11, 16, 39, 6, 4, 6, 14, 3, 6, 1, 1, 1, 1]
 right: [43, 15, 9, 5, 18, 1, 9, 8, 18, 3, 3, 2, 4, 1, 5, 2, 2, 6, 6, 2, 2, 4, 7, 2, 7, 7, 2, 16, 2, 2, 3, 2, 13, 6, 3, 9, 10, 3, 12, 5, 11, 4, 1, 7, 1, 1, 18, 15, 5, 35, 45, 11, 11, 39, 6, 4, 6, 14, 3, 6, 1, 1, 1, 1]
```

失敗後は読み取りだけで `table.rs:1441` の試験全体と `funcs/mod.rs` の PARTS を照合した。Float と Float32 の各 DECLS の末尾へ、指定どおり6関数と5関数を追加したため、固定された件数の更新が必要となる。同じ試験の後続にも登録総数・権限別件数・平坦な表での ID の固定値がある。

| 指定外の table.rs の位置 | 読み取った既存の期待 | 新規11関数から導いた更新値 |
|---|---:|---:|
| 1443行、lengths の Float の部分 | 9 | 15（+6） |
| 1445行、lengths の Float32 の部分 | 11 | 16（+5） |
| 1541行、names.len() | 526 | 537（+11） |
| 1542行、capabilities | [443, 16, 67] | [454, 16, 67]（純粋な11関数） |
| 1545行、Process.pathBases の BuiltinId | 523 | 534（前の部分に+11） |

初回はこの更新候補を静的に照合した時点で、table.rs が触るファイルに無いため変更せず、依頼の「他のファイルを直す必要が生じたら、直さずに報告する」に従って停止した。続きの依頼で上表の固定値の更新が明示的に許可されたため、5箇所を更新した。固定の比較そのもの、名前・権限・署名の照合、異常なIDの拒否を確認する行は維持した。試験の削除、登録を隠す変更、本番の登録表の変更はいずれも行っていない。修正後の結果は次節に記す。

## 続きの依頼による固定値の更新と再検査

取りまとめから、組込みの関数を追加する単位は同じ変更で組込み表の試験の固定値も直すこと、今回の table.rs の5箇所を報告した更新候補のとおりに直すことを許可された。更新後、存在の確認と成功の確認を分けて次を実行した。

```text
$ cargo test -p benitoite --lib -- builtins::table::tests --list
builtins::table::tests::internal_lookup_functions_supply_the_language_types_and_intrinsics: test
builtins::table::tests::range_positioned_builtins_are_inventoried: test
builtins::table::tests::range_positioned_builtins_have_no_type_arguments: test
builtins::table::tests::scope_error_tags_match_declaration_order: test
builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent: test
builtins::table::tests::u3_declarations_match_the_frozen_interface: test
6 tests, 0 benchmarks
```

```text
$ cargo test -p benitoite --lib -- builtins::table::tests
test builtins::table::tests::u3_declarations_match_the_frozen_interface ... ok
test builtins::table::tests::internal_lookup_functions_supply_the_language_types_and_intrinsics ... ok
test builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent ... ok
test builtins::table::tests::scope_error_tags_match_declaration_order ... ok
test builtins::table::tests::range_positioned_builtins_have_no_type_arguments ... ok
test builtins::table::tests::range_positioned_builtins_are_inventoried ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 2116 filtered out; finished in 0.18s
```

```text
$ cargo test -p benitoite --lib -- --exact builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent
test builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2121 filtered out; finished in 0.00s
```

組込み表の試験は6件全て成功し、前回失敗した試験も完全名の個別実行で成功した。次に build・clippy・fmt を再検査し、全て終了0だった。

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.53s
```

```text
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.10s
```

```text
$ cargo fmt --all -- --check
```

最後に `cargo test -p benitoite --lib` の全件を、続きの作業で一度だけ実行した。終了101、外側166.15秒で、出力は次のとおりである。

```text
$ cargo test -p benitoite --lib
test builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent ... ok
test result: FAILED. 2083 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 165.78s
```

失敗は、初回にも記録した次の **sandbox の既知の失敗6件だけ** であった。いずれもソケットの操作に対する `Operation not permitted` であり、それ以外の失敗は0件である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

初回の2,082件成功・7件失敗から、組込み表の1件が成功に変わり、2,083件成功・6件失敗となった。既存の ignored は33件で変わらず、試験の総数は2,122件である。全件成功とは記録しない。続きの依頼で要求された「sandbox の既知の6件だけが残ること」を確認し、担当の実装と検査を完了した。ソケットを利用できる環境での6件の再確認、work と取り込みは取りまとめに残る。前回成功した完了条件8件と desugar_export は、本番の実装と試験入力を変えていないため前節の結果を保持する。今回の lib 全件でも、その中のlibの7件は成功した。


## 試行の失敗と処置

| 試行 | 出力と原因 | 処置 |
|---|---|---|
| 途中検査1回目 | `test result: FAILED. 116 passed; 1 failed`。新しい結果型の試験が Local を期待したが、既存の結果型の具体化は ArgSlot を公開出力へ残す。 | 一致の述語と分類の期待は維持し、既存の bind_result の表現に合わせて対象を ArgSlot で比較した。元の引数との関係は実入口の枝の受理・拒否で確認した。 |
| 枝の試験1回目 | `test result: FAILED. 0 passed; 1 failed`。有限性の偽の枝は既定の proofSteps で E0475（証明手数の上限）となり、固定した E0474 の期待と違った。 | 試験入力に `@proofSteps(1000000)` を明示し、同じ E0474 の期待で成功した。受理・拒否の行や期待を減らしていない。処理系の既定の上限も変更していない。否定と逆変の拒否の行にも同じ上限を明示した。 |
| 初回の fmt | 終了1。追加した箇所の折り返しの差を表示した。 | cargo fmt --all で整形した。最終の fmt は終了0。 |
| 初回の clippy | 終了101。`wildcard_enum_match_arm` が float_call_predicate の式の分類を指摘した。 | 全ての Expr の構成子を列挙した。意味を変えず、最終の完了条件8件・build・clippy・fmtを確認し、最後に lib 全件を実行した。 |

## test-audit の作成時の関門

追加前に四つの問いを検討した。問いは SKILL.md の文のまま記す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   組込みの試験は FloatTest.test に定めるIEEE分類の結果を守る。型検査の試験は Entry.result と同じ公開された結果型、API.signature の通常の Boolean、対象を写せない場合の結果と異なる sort の拒否を守る。実入口の試験は E_If が作る真偽の事実と、Ty.LeQ の逆変の受理・拒否を守る。組込み表の固定値は、独立した登録件数・権限の配分・後続のIDの契約を、新たな11関数を含む表で守る。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   ±0 を == で区別する変更、無限大の符号や NaN の payload による分類の取り違え、Finite から零や非正規数を外す変更、Float32 の幅の取り違え、結果の一致の片側の欠落、標準署名への篩の混入、isNaN や値でない計算まで結果を精密にする変更、真偽の枝の混同、外側のスロットの事実を callback の独立した引数へ流す変更で失敗する。組込み表の試験は、登録の欠落・重複、権限の誤り、後続のIDの取り違えで失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   新しい11関数とその結果の精密化は従来存在しなかった。既存の述語の表の試験は、通常の呼び出しの結果や組込みのIEEE分類を検査しない。組込みの境界で実際の真偽を、型検査の公開出力で結果型を、pipeline の実入口で枝と逆変の受理・拒否をそれぞれ確認する。組込みの準備は幅ごとの一つの表で共有し、実入口は既存の run_rows を使った。新しい型検査と実入口の表には拒否の行を含めた。固定された登録の契約は既存の組込み表の試験が持つため、新しい試験は増やさず、最初に実際に失敗したその試験の固定値を新たな登録から算出して更新した。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。組込みの既存の direct!、型検査の check_files と公開出力、pipeline::check_text を使った。公開範囲・型の欄・関数の引数は増やしていない。追加した本番の非公開の補助は実際の呼び出し経路が使う。組込み表の試験の更新にも差し込み口は要さない。

新しい試験は個別実行で最長1.24秒だった。深い入れ子や長いListの試験は追加していないので、長い試験の指定や gc-stress によるサイズの調整は不要と判断した。gc-stress は未実施である。既存試験の削除・ignore の追加は無い。既存試験の期待の変更は、続きの依頼で許可された組込み表の固定値5箇所だけであり、追加した純粋な11関数から求めた件数と後続のIDへ更新した。監査による整理と本番の簡素化は行っていない。

Rust の本番の差分は追加221行・削除1行、試験は追加312行・削除5行である。標準の宣言は追加44行、生成した文書は追加66行である。

## 共通指示10の grep

次を実行した。生の差分を得るため git diff は rtk proxy 経由で実行した。grep は終了0で、19行が一致した。続きの固定値の更新後にも同じコマンドを再実行し、同じ19行であることを照合した。

```sh
git diff bfa2b4137f121601e070af19156c93663e5962ff -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```text
+                    direct!(ctx, is_finite, value).unwrap(),
+                    direct!(ctx, is_infinite, value).unwrap(),
+                    direct!(ctx, is_positive_infinity, value).unwrap(),
+                    direct!(ctx, is_negative_infinity, value).unwrap(),
+                    direct!(ctx, is_positive_zero, value).unwrap(),
+                    direct!(ctx, is_negative_zero, value).unwrap(),
+                    direct!(ctx, is_finite, value).unwrap(),
+                    direct!(ctx, is_infinite, value).unwrap(),
+                    direct!(ctx, is_positive_infinity, value).unwrap(),
+                    direct!(ctx, is_negative_infinity, value).unwrap(),
+                    direct!(ctx, is_positive_zero, value).unwrap(),
+                    direct!(ctx, is_negative_zero, value).unwrap(),
+        Expr::Lit(_) => true,
+        let start = source.find(&expression).unwrap();
+        let actual = out.expr_types.get(node).unwrap();
+            continue;
+            .unwrap();
+        assert_eq!(out.decl_types.get(*declaration).unwrap().ret, boolean_ty());
+        let start = source.find(expression).unwrap();
```

試験のモジュールの外は `Expr::Lit(_) => true,` の1行だけである。これは対象がリテラルの形であるかの選択であり、評価や篩の検査の成功を表さない。通常の引数の型・幅・値の検査を保ったまま、同じ引数を分類する追加の事実を作る。義務を落とさず、事実を既定の値や Top に置き換えない。観測できない対象では追加の事実を作らないだけであり、元の呼び出しの検査を省かない。

残る18行は試験内である。12行の unwrap は組込みが成功して真偽を返すことを要求し、残る unwrap は試験の入力の式・公開出力・宣言の存在を要求する。continue は isNaN の通常の Boolean を assert_eq! で確認した後にだけ実行する。試験でも事実や義務の欠落を成功として扱う行は無い。

## 計画からのずれと申し送り

- 最初の触るファイルに含まれなかった table.rs の試験の固定値は、続きの依頼で許可された範囲として更新した。公開の型・署名や、設計者の判断 J-R40-1〜11 に依存する変更は無い。
- 型検査の対象は指定どおり calls.rs の一ファイルとした。共通指示7に従い gen_skill の差分2ファイルを含めた。
- 既定の証明手数では偽の枝の拒否が E0475 になる場合がある。試験は上限を明示して E0474 を確認した。受理の範囲を広げるために既定の上限や証明器を変えていない。
- work、stage、change、release、Lean のビルド、check-formal.sh、ベンチマークは未実施である。依頼の補足どおり取りまとめの作業に残す。
- この枝の取り込みは R40.35a〜.35c の後である。desugar_export は実際の標準ソースで成功したが、今回の入力には新しい分類関数を呼ぶ交換の固定入力は無い。交換の読者の篩型への対応を済んだものとは扱わない。
- 組込みの関数を追加する単位では、組込み表の試験が固定する部分の件数・登録総数・権限別件数・後続のIDも同じ変更で更新する。初回の停止は、続きの依頼で許可された固定値の更新により解消した。
- sandbox の HTTP 6件は、ソケットを利用できる取りまとめの環境で再確認する。
