# R40.12 の実装の結果（続き1に R40.12a の結果）

現在の6形の判断は末尾の「R40-L.13f の後」を参照する。それより前の節は各単位を実施した当時の記録である。

最新の結果は第9節「続き1（R40.12a）」である。第1〜8節は前回の未完・停止時点の記録として残す。

2026-11-20。B_WORK と確認した HEAD はともに `0940a0c818ed3b732360bb5ea8832f409e1edb43` である。作業木は `<repo>`、ブランチは依頼された `m014/r40.12` である。git の書き込み操作は行っていない。

**本単位は未完である。精密な9射影の署名を試行したが、Lean の10行の引数型との不一致と、成功値から下限の事実を使う行の E0474 が残った。型検査器・受理規則・既存の試験の期待を変更せず停止した。現状の差分は取り込み可能な完成品ではない。**

## 1. 変更したファイル

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Range.bnt` | signatures.md 第2.3節の9射影の結果型を試行。引数・get・検査関数・実行時の本体は不変 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `range_projection_signatures_match_lean` を追加。10行の結果と引数の公開出力を照合し、不一致を失敗として残す |
| `crates/benitoite/tests/refinement_domains.rs` | 公開射影から下限を使う受理と、それを超える主張の拒否の表を追加。先頭の受理行で失敗する |
| `crates/benitoite/skill/references/stdlib/Range.md` | gen_skill の再生成による9署名の追随。手で編集していない |
| `r40/r40.12/results.md` と同じ場所の3ログ | 本書と、署名・下限の利用・交換全件の失敗を再現する出力。手元の絶対パスを `<repo>` に置換した |

生成物は共通の指示7で許可された追随である。ほかの単位の本番のソース・公開 API・既存の試験の期待は変更していない。文書の例の数は変えていないので、`tests/stdlib_doc_examples.rs` の固定件数も不変である。再帰の関数への局所・欄の追加はない。

`private/AGENTS.md` はこの作業木にはなかった。units.md の R40.12 の節と依頼文の写しに食い違いは見つからなかった。了承前とする古い補足は、依頼の後続の補足に従って適用していない。

## 2. R40.01b の申し送りと停止の判断

### 2.1 精密な結果だけでは残る欠け

9射影の結果型は、`StandardSafeContracts.lean` の次の定義から書いた。`checkedLength` の4条件・`lengthValues` の3条件・`indexValue` の3条件は、等号の向きと右入れ子も独立に書いた期待と一致した。`get` の結果は `T` のままである。

一方、10行の実際の引数型は、いずれも `Con(Adt(Checked*), ...)` である。Lean の `checkedIntegerType`・`checkedLengthType`・`checkedIndexType` は `refined (data ...) ...` である。record の全体の述語が `record_refinements` にあることと、関数の宣言の引数型にそれが入っていることを区別すると、後者が満たされていない。10行の試験は結果を全行で照合してから、引数の不一致をまとめて失敗させる。[署名の全出力](signatures.log)に全10行がある。

例（束縛番号はその実行の出力）:

```text
minimum: actual=[Con(Adt(BindingId(530)), [], RangeIndex(None))]
```

この行の Lean の期待は、`checkedIntegerProjection n 0` の第一引数 `checkedIntegerType n` である。試験では、既存の `range_checked_records_match_lean_predicates` が独立に照合する三つの record の述語を、引数の基の data 型へ付けた型を要求した。binder の名前に関係なく、現在の引数は篩型の外形そのものを持っていない。

加えて、次の入力は E0474 になる。署名の結果の等号が正しいことだけでは、この入力の受理に足りない。

```benitoite
import Benitoite.Unofficial.Range
function probe(v: Integer) -> Boolean
  return match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) ->
      bind low <- Range.minimum(c)
      bind n: Integer{q | low <= q} <- Range.value(c)
      low <= n
    case Result.Error(_) -> false
  end match
end function
```

[診断の全出力](projection-facts.log)の該当行:

```text
Range projections/minimum is a lower bound of the checked value: expected acceptance, got [
    Diagnostic {
        kind: Check,
        severity: Error,
        code: Some(
            E0474,
        ),
        message: "the refinement condition is not satisfied",
```

R40.01b の申し送りにある自動取得関数の結果の接続について、利用者は公開射影の等号を使えるが、それだけで下限まで利用できるとは判断できなかった。少なくとも `Checked*` の篩を実際の引数型へ反映する接続が欠けている。上の拒否の原因を自動取得関数の呼び出しの処理だけに限定したものではない。型の出力から読み取った不一致と、実行して確認した E0474 を分けて記録する。

依頼の停止条件（「射影の精密な署名だけでは利用者の行が受理されない」と分かったら、型検査器を変えずに止める）に従い、引数への篩の付与・成功値の型の接続・篩の事実を渡す検査器の修正は行わなかった。署名表の nominal な引数を独自の別の公開署名に変えることもしなかった。取りまとめには、この接続を追加単位で扱うか、この単位の範囲を改めるかの判断が必要である。

### 2.2 Lean の実入口との照合の範囲

`PublicNames.safeEntries` の `Range.minimum` から `Range.indexValues` は `%Range.*.refined`、`Range.get` は `Internal.CheckedIndex.get` を指す。`StandardModelDeclarations.Body.definition` の b092〜b100 は `StandardSafe.PreciseGetter.*.row.definition`、b087 は `StandardSafe.checkedRow.definition` である。`PreciseGetter.row` は `PreciseGetter.tel` を使い、`tel` が上記の `InternalContracts` の定義を選ぶ。`PreciseGetter.body` と `checkedGetBody` は構成子を照合して欄を返す本体である。契約の存在だけを実入口での受理と取り違えていない。

この作業木の `Surface/CheckedRangeEntryExamples.lean` は `standardDecl` で実際の合成表を読み、`accepted` は `CheckAccept.checkProgramAccepted (certifiedInput defs) accept (source defs)` を呼ぶ。次の #guard の字面を読んだ。Lean のビルドは実行していない。

| Lean の入力 | 現行 #guard の期待 | 本単位の実行・対応の限界 |
|---|---|---|
| `integerUseDef` | 受理。`Range.minimum(c) <= Range.value(c)` を Boolean の式として返す | 上の探索入力は局所の `low` と下限を要求する注釈も足したものであり、同じ入力の #guard ではない。元の Boolean の比較だけの行は未追加。探索入力の失敗を Lean の受理との厳密な同形比較とは扱わない |
| `integerClaimDef false` / `true` | 成功値そのものへ下限を要求する形を受理し、過剰な篩を拒否 | 元の Checked 値への注釈の形は未追加。探索入力は射影した Integer への注釈であり異なる。追加した拒否行は受理行で止まるため未実行 |
| `lengthDef` / `lengthBoundDef` | 直接・局所束縛の両方を受理 | 未追加 |
| `indexDef` / `indexBoundDef` | 直接・局所束縛の両方を受理 | 未追加。実際の `Range.getFrom` がこの作業木にない |
| `lengthOtherCheckedDef` / `indexOtherCheckedDef` / `indexWrongDirectDef` / `indexWrongDef` | 拒否 | 未追加・未実施。R40.40 の申し送りを完了扱いにしない |

線形の証明書付きの例と、規則そのものの差を混同していない。今回の探索入力と同じ Lean の #guard は見つけていない。新しく受理する入力の対応確認も終えていないので、P1 を満たす完成品と報告しない。

### 2.3 getFrom の依存関係の欠け

この作業木の Range.bnt に `getFrom` はない。units.md は R40.15 がこれを足し、R40.15 は R40.12 に依存すると定める。一方、R40.12 の完了条件は実際の `getFrom` の呼び出しを要求している。非同期の質問で、同じ署名の利用者関数で引数の義務を確かめて実呼び出しを R40.15 へ申し送る案を提示したが、許可を仮定して公開 API を追加していない。上の別の停止条件により、その代替の試験も作成していない。この依存の順序は取りまとめへ申し送る。

## 3. 完了条件ごとの状況

| 完了条件 | 結果 |
|---|---|
| 10行の `range_projection_signatures_match_lean` | 未完。結果型10行は一致、引数型10行は不一致。完全名で失敗 |
| 検査の成功値から下限を利用する受理 | 未完。局所の下限を注釈へ使う探索入力が E0474。直接の Boolean の式だけの形は未追加 |
| `lengthValues` を長さの篩付き引数へ渡す受理 | 未追加・未実施 |
| 別の CheckedInteger の端点を混ぜる拒否 | 未追加・未実施。追加した同じ値での過剰な主張も、先頭行で止まるため未実行 |
| 旧の RangeError・LengthError・IndexError の値と Show | 済み。下記の文書の例、整数の境界の試験、`checked_lists_preserve_inputs_and_error_boundaries` の各完全名が成功 |
| 既存の区間解析 | 済み。一括62件成功。checkInteger を含むファイルで定義する22件は存在を一覧で確認し、各完全名が成功（第5節） |
| 標準の全本体の4件 | 済み。各完全名が成功（第4節） |
| lengthValues の元の List との構造の等値 | 済み。既存の `checked_lists_preserve_inputs_and_error_boundaries` が固定した入力の全保存欄と構造の等値を確認 |
| get と List.get の Some の値の一致 | 専用の新しい行は未追加・未実施。既存の固定要素との一致の試験を、この対照式の実施と取り違えない |
| 要素内の Reference の共有 | 済み。既存の `checked_lists_share_elements_and_map_effects_in_order` の完全名が成功 |
| Checked* の等値と鍵の順 | 既存の試験への完全名の対応付けは未完。新しい試験も未追加 |
| desugar_export 全件と指定4件 | 未完。全件66成功・2失敗・既存1無視。指定4件のうち identity が失敗、残る3件は完全名で成功 |
| checks.md 第10節の行16 | 専用の行は未追加・未実施 |
| L.13b・L.13d の直接・局所束縛、過剰な篩の拒否 | 未追加・未実施。getFrom の依存の順序にも欠けがある |
| gen_skill | 済み。終了0。Range.md の9署名が変化 |

## 4. 実行したコマンドと出力

コマンドはすべて `<repo>` で実行した。シェルでは `rtk proxy` を前置したが、以下は実際に実行された cargo の引数で示す。ログをファイルへ保存して、終了コードと生の `test result:` の行を読んだ。各コマンドは20分以内に完了した。取りまとめの work は実行していない。

存在の確認と、完全名の成功・失敗の確認を分けた。存在の確認:

- `cargo test -p benitoite --lib -- --list` → `2142 tests, 0 benchmarks`（終了0）。
- `cargo test -p benitoite --test refinement_domains -- --list` → `51 tests, 0 benchmarks`（終了0）。
- `cargo test -p benitoite --test desugar_export -- --list` → `69 tests, 0 benchmarks`（終了0）。
- `cargo test -p benitoite --test runtime_builtins -- --list` → `34 tests, 0 benchmarks`（終了0）。
- `cargo test -p benitoite --test stdlib_doc_examples -- --list` → `1 test, 0 benchmarks`（終了0）。

下の完全名の試験は、それぞれ該当する一覧に `<完全名>: test` が一度出ることを確認した。区間解析の22件は第5節に一覧の行を写した。

| 実行したコマンド | 終了 | 出力の行 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.38s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.33s` |
| `cargo fmt --all -- --check` | 0 | `出力なし（rtk の案内を除く）` |
| `cargo test -p benitoite --lib -- typeck::interval` | 0 | `test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 2080 filtered out; finished in 13.45s` |
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.35s` |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.40s` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.06s` |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.11s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_projection_signatures_match_lean` | 101 | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.17s` |
| `cargo test -p benitoite --test refinement_domains -- --exact range_checked_projection_facts_follow_lean_entry` | 101 | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 50 filtered out; finished in 0.16s` |
| `cargo test -p benitoite --test stdlib_doc_examples -- --exact standard_doc_examples_behave_as_written` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.52s` |
| `cargo test -p benitoite --test desugar_export` | 101 | `test result: FAILED. 66 passed; 2 failed; 1 ignored; 0 measured; 0 filtered out; finished in 17.55s` |
| `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch3_range` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.55s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_identity` | 101 | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 68 filtered out; finished in 5.20s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 12.16s` |
| `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch4_checked_lists` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 1.13s` |
| `cargo test -p benitoite --test runtime_builtins -- --exact checked_lists_preserve_inputs_and_error_boundaries` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.32s` |
| `cargo test -p benitoite --test runtime_builtins -- --exact checked_lists_share_elements_and_map_effects_in_order` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.31s` |
| `cargo test -p benitoite --test refinement_domains -- --exact range_integer_boundaries_and_error_show_are_preserved` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 50 filtered out; finished in 0.20s` |
| `cargo test -p benitoite --lib` | 101 | `test result: FAILED. 2102 passed; 7 failed; 33 ignored; 0 measured; 0 filtered out; finished in 111.04s` |

途中の検査:

```sh
cargo test -p benitoite --test refinement_domains
```

```text
test result: FAILED. 50 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.40s
```

失敗は新しく追加した `range_checked_projection_facts_follow_lean_entry` である。既存の50件の期待は不変で、すべて成功した。表の二つ目の拒否行が走ったとは報告しない。

生成物の再生成:

```sh
cargo run -p benitoite --example gen_skill
```

終了0。`wrote <repo>/crates/benitoite/skill/references/stdlib/Range.md`。同じ道具が他の生成物も書き出すが、git diff 上の差分は Range.md だけである。

初回の `cargo fmt --all -- --check` は、新しく追加した署名の試験の折り返しを指摘して終了1だった。`cargo fmt --all` で整え、上の局所の fmt は終了0となった。署名の試験の初回は Range の import がない準備の誤りで `resolved.stdlib` の unwrap に失敗した。import を追加した後、結果の述語の一致と引数10行の不一致を確認した。試験の期待を実装の出力へ変更していない。

### 4.1 最後の lib 全件と sandbox の既知の失敗

局所検査の最後に `cargo test -p benitoite --lib` を一度実行した。終了101、111.04秒。

```text
test result: FAILED. 2102 passed; 7 failed; 33 ignored; 0 measured; 0 filtered out; finished in 111.04s
```

7失敗のうち、次の6件は依頼で指定された sandbox の既知の失敗である。全6件に `Operation not permitted` が出ており、そのうち2件には `PermissionDenied` も出た。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once` — sandbox の既知の失敗。
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit` — sandbox の既知の失敗。
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write` — sandbox の既知の失敗。
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry` — sandbox の既知の失敗。
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes` — sandbox の既知の失敗。
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting` — sandbox の既知の失敗。

残る1件は、新しく追加した `typeck::tests::refinement::range_projection_signatures_match_lean` であり、第2節の引数10行の不一致による失敗である。これを sandbox の既知の失敗には含めない。lib 全件にこれ以外の失敗はなかった。

### 4.2 交換試験の失敗

[交換全件の出力](export.log)の二つの失敗は同じ箇所である。

```text
thread 'interval::vm::export_interval_vm' (...) panicked at crates/benitoite/tests/desugar_export/interval/source.rs:305:5:
assertion `left == right` failed: out-of-scope Surface ".lowerValue"
  left: Array [String("dependent function type")]
 right: Array []
```

`export_interval_identity` も同じ `.lowerValue` と同じ left/right で失敗する。identity は完全名でも再現した。`interval::vm::export_interval_vm` は全件の中での失敗であり、完全名での再実行は未実施である。sandbox の既知の失敗には含めない。B_WORK へソースを戻しての比較実行は行っておらず、この記録だけから基準版の成否を断定しない。対象外を黙って増やしたり、既存の期待一覧へ dependent function type を足したりして通していない。

## 5. 区間解析の既存の試験の完全名

棚卸しのコマンド:

```sh
git grep -ln 'checkInteger' -- crates/benitoite/src/typeck/interval
```

出力:

```text
crates/benitoite/src/typeck/interval/flow/range.rs
crates/benitoite/src/typeck/interval/flow/range/tables_tests.rs
crates/benitoite/src/typeck/interval/tests/range_calls.rs
```

この3ファイルから `#[test]` の付いた関数を取り出し、lib の一覧で完全名を確かめた。range.rs 自体に試験の定義はなく、tables_tests.rs の3件と range_calls.rs の19件、計22件である。各行に対して `cargo test -p benitoite --lib -- --exact <完全名>` を実行した。

| 存在の確認の出力（完全名） | 完全名で実行した出力の行 |
|---|---|
| `typeck::interval::flow::range::tables_tests::shift_tables_identify_all_resolved_declarations_and_lean_contracts: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.18s` |
| `typeck::interval::flow::range::tables_tests::shift_tables_leave_unrelated_bodies_and_unloaded_modules_unchanged: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.17s` |
| `typeck::interval::flow::range::tables_tests::shift_recognition_requires_both_tables_and_the_original_name_key: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.08s` |
| `typeck::interval::tests::range_calls::range_call_arguments_match_lean_parent_and_independent_warning_examples: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.42s` |
| `typeck::interval::tests::range_calls::range_call_arguments_keep_parent_facts_without_marking_unknown: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.34s` |
| `typeck::interval::tests::range_calls::range_calls_skip_remaining_arguments_after_abrupt_value_in_source_order: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.50s` |
| `typeck::interval::tests::range_calls::range_value_argument_uses_parent_environment_without_projecting_bounds: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.17s` |
| `typeck::interval::tests::range_calls::range_calls_exclude_function_values_holes_pipes_and_parenthesized_callees: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.66s` |
| `typeck::interval::tests::range_calls::nested_unrecognized_call_keeps_its_warning_in_the_independent_input: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.09s` |
| `typeck::interval::tests::range_calls::user_range_module_alias_is_not_the_standard_declaration: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.17s` |
| `typeck::interval::tests::range_calls::range_result_matches_analyze_ok_error_guards_and_whole_patterns: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 1.33s` |
| `typeck::interval::tests::range_calls::range_result_origin_survives_one_save_but_not_aliases_or_repackaging: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 1.67s` |
| `typeck::interval::tests::range_calls::range_result_arm_bindings_are_unknown_and_do_not_replace_outer_facts: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.67s` |
| `typeck::interval::tests::range_calls::range_result_match_in_independent_input_keeps_warnings_out_of_parent: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.17s` |
| `typeck::interval::tests::range_calls::range_result_report_counts_only_user_bodies_and_actual_unsupported_inputs: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.67s` |
| `typeck::interval::tests::range_calls::range_result_skips_arms_after_abrupt_scrutinee: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.17s` |
| `typeck::interval::tests::range_calls::range_projection_matches_lean_bounds_and_following_arithmetic: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 5.15s` |
| `typeck::interval::tests::range_calls::range_projection_preserves_original_binding_and_distinct_nested_origins: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 3.71s` |
| `typeck::interval::tests::range_calls::range_projection_forgets_aliases_boundaries_and_both_kinds_of_merge: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 3.02s` |
| `typeck::interval::tests::range_calls::range_projection_independent_child_forgets_outer_success_but_restores_parent: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.19s` |
| `typeck::interval::tests::range_calls::range_projection_reaches_public_overflow_diagnostics_only_for_the_same_value: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.54s` |
| `typeck::interval::tests::range_calls::range_projection_does_not_warn_on_error_reversed_or_out_of_range: test` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2141 filtered out; finished in 0.71s` |

## 6. test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   署名の試験は型検査の公開出力の実際の引数・結果型が Lean の安全な入口の契約に合うことを守る。領域の試験は公開の pipeline 入口で、検査の成功値から得た射影の事実を使えることと、契約を超える主張を断ることを守る。現在は正の行が失敗するので、完成した退行テストとは呼ばない。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   射影の結果の篩を外す、欄番号や等号の向きを変える、長さと整数の観測を取り違える、record の metadata があれば実際の宣言にも篩が入っているとみなす変更を検出する。事実の利用の試験は、公開射影の等号又は Checked の下限の事実を伝えない場合に失敗する。今はその不足を確認している。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の `range_checked_records_match_lean_predicates` は record の metadata を照合し、公開射影の宣言の引数型を照合しない。実行の既存試験は保存した値・Show・共有を確認し、静的な事実の利用の可否を確認しない。10宣言を一つの表にし、pipeline の受理・拒否も既存の `run_rows` を使った。標準の本体を差し替える準備は追加していない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。実際の標準のソースを公開の型検査と pipeline の入口で確認する。本番の API・フラグ・ラッパーは追加していない。

既存の試験は削除・ignore の追加・期待の変更をしていない。新しい深い入れ子又は長いリストの試験はない。新しい試験はそれぞれ1秒未満なので、長い試験の指定も不要である。既存の実行の契約を重複して試す新しい runtime 試験は足していない。

## 7. 共通の指示10の grep と差分の監査

実行したコマンド:

```sh
git diff 0940a0c818ed3b732360bb5ea8832f409e1edb43 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力:

```diff
+            .unwrap();
+        let binding = resolved.stdlib(&format!("Benitoite.Range.{name}")).unwrap();
+        let actual = out.decl_types.get(binding).unwrap();
+            out.record_refinements.get(record).unwrap().clone(),
```

4行すべて試験モジュールの中の unwrap である。標準の宣言・型検査の出力・record の述語が存在しなければ失敗する用途であり、事実も義務も落としていない。試験モジュールの外の該当行は0である。本番の Rust の処理・検査の解き方は不変である。`git diff --check` は終了0だった。

本番の標準宣言は追加9・削除9、Rust の試験は追加153・削除0、生成文書は追加9・削除9である。試験の削除又は本番のコードの簡素化は行っていない。

## 8. 計画からのずれと申し送り

- 精密な署名だけでは、引数10行の Lean との一致と、下限の事実の利用が完成しなかった。明示された停止条件に従い、型検査器と受理規則を変更せず、未完の署名と再現試験を作業木へ残した。
- 必須の同形の #guard の全入力への対応付けは終えていない。探索入力は局所の注釈を加えた別の形であることを明記した。P1 の確認前に取り込まない。
- `getFrom` の実呼び出しは、その実装を R40.15 に置く依存の順序と両立していない。公開 API を先行して追加していない。
- 既存の交換試験2件の `.lowerValue` の対象外判定は未解決である。既存の期待を変えて解決していない。
- `cargo build --all-targets`・clippy・fmt と最後の lib 全件を実行した。work は取りまとめが行う。Lean のビルド、check-formal、長い形式化の検査、golden の network/ の10入力、gc-stress の追加実行は行っていない。

次は、Checked の篩を実際の型へ接続する範囲と、交換の `.lowerValue` の扱いを取りまとめが決め、その許可された範囲で実装を再開する必要がある。停止の条件を独自に解除したり、未実施の完了条件を受け入れ済みとしたりしていない。


## 9. 続き1（R40.12a、2026-11-20）

### 9.1 結果と判断の範囲

取りまとめの2026-11-20の判断に従い、R40.12 の差分の上で R40.12a を実装した。**担当する実装と検査を終えた。** 前回の引数10行の不一致と、下限を使う行の E0474 は解消した。篩を標準の三つの Checked 型の名前の意味へ反映する案 (i) を採り、利用者の record の名前の意味は変えていない。

依頼の B_WORK は `0940a0c818ed3b732360bb5ea8832f409e1edb43` のまま監査に使った。最終の HEAD は `e4dd7db81f02e4b3756b5c3d6f7ca5cdf73f5a45`（取りまとめによる R40.01b の property と golden の期待の追随）であり、今回の最終検査はそのコミットと本単位の未コミット差分を対象にした。この担当は git の書き込み操作を行っていない。第1〜8節の「未完・停止」と3ログは前回時点の記録として残す。今回の実行の出力の行は [continuation-checks.log](continuation-checks.log)、コマンド・終了値・経過秒は [continuation-commands.json](continuation-commands.json) にまとめた。

局所束縛の受理・別の検査済み値の端点の拒否は、依頼の明示に従い **R40-L.13e で確かめる**。予定の定義名は `integerLocalBoundDef`・`integerLocalOtherCheckedDef` であり、処理系の行にもこの名前を書いた。この Lean の2行を今回実行済みとは報告しない。取り込みの前に、それらの入力と #guard を取りまとめが照合する。Lean のビルドと長い形式化の検査は実行していない。

### 9.2 実装と、触るファイルの追随

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/typeck/decls.rs` | 三つの標準の束縛の表を持ち、named で全体の篩を付ける。三つの record だけ別名の準備より先に検査し、通常の一巡では二重に検査しない |
| `crates/benitoite/src/typeck/text.rs` | 必須の record の篩が欠けた際の処理系の不具合の文言を集めた。英語の文を本体へ直接足さないための追随 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 10署名の引数の binder を構築の式と同じ value に揃え、5位置の型・標準表との一致・利用者の opaque 型を対象にしない試験を追加 |
| `crates/benitoite/tests/refinement_domains.rs` | 成功値の比較、局所束縛を介した下限の利用、別の値の端点・未分岐の Result の拒否、4位置、P3 行16、get と List.get の実行上の一致 |
| `crates/benitoite/tests/desugar_export/interval.rs` | identity の除外する30定義を固定。checkInteger の型引数・value の引数が Lean の checkedIntegerType と同じ JSON になる期待へ追随 |
| `crates/benitoite/tests/desugar_export/interval/vm.rs` | VM の除外する32定義を固定。理由が dependent function type だけのものを数え、固定した名前の一覧との一致を必須にする |
| `crates/benitoite/tests/desugar_export/batch4/checked-lists.bnt` | checkedLength と checkedIndex の2束縛に明示の Checked 型を付けた。Result.mapError の型引数の推論で篩を忘れないための注釈で、実行の期待と本体の義務は保つ |
| `crates/benitoite/src/runtime/assert.rs` | Assert の値の表示は篩の基の型から record 名・欄を読む。既存の opaque-wrapper-equality の失敗表示を復元するための追随。型検査の受理・義務には関与しない |
| `crates/benitoite/src/prelude/stdlib/Range.bnt`・生成された `skill/references/stdlib/Range.md` | 前回の9署名を保ち、gen_skill を再実行。今回これらに追加の変更はない |
| `r40/r40.12/results.md`・続き1の2記録 | 判断・完了条件・各コマンドの証拠・除外と申し送り |

取りまとめの e4dd7db8 に含まれる `tests/property_library.rs`・`testdata/names/prelude_only_hidden.diag.json`・`r40/r40.01b/results.md` の3ファイルは、この担当の変更ではない。コミット時刻は2026-11-20 08:17:19 JST、今回の最終の一覧確認と全件検査はその後である。property の精密な長さの受理と golden の宣言位置の補正を含む状態で、今回の全件を実行した。

触るファイルの外の追随は、文言、交換の期待、検査入力の注釈、実行時の失敗表示である。既存の試験の成功・失敗の期待を反転させたり、golden の期待値を変更したりしていない。許可された区間比較の除外を、名前と理由を固定して追加した。標準の本体・skip_provenance・StdlibBodies の方針は変更していない。

`named` には大きな局所を追加していない。述語を複製して篩を作る処理は `#[inline(never)]` の `checked_record_type` に出した。標準を読み込まない構成では表の各要素が None のままであり、同じ綴りの利用者の型には一致しない。表にある型の述語が欠けたり True だったりすれば、処理系の不具合の診断を出す。黙って基の型に落として受理する経路は追加していない。

構成子と自動取得関数の宣言、projection_hint は基の型のままである。使用位置だけを精密化する。binder は構築の式の型と同じ `"value"` とした。三つの record の欄の型は基本型・List[T]・T・前の欄の観測だけを読み、別名に依存しないので、先に検査する順序を選べる。

### 9.3 型・受理・拒否と Lean の対応

| 担当する完了条件 | 処理系の試験と結果 | Lean と判断の根拠 |
|---|---|---|
| 9射影と get の引数・結果の10行 | range_projection_signatures_match_lean、完全名で成功 | InternalContracts.checkedIntegerProjection n 0〜2、checkedLengthProjection n a 0〜1、checkedLength、checkedLengthValues、checkedIndexProjection、checkedIndexValues、checkedGet。前回の結果の述語に加え、引数も checked*Type と一致 |
| 名前の正規化の5位置 | checked_names_denote_lean_refined_types、完全名で成功 | CheckedDataEntryExamples の4位置に加え、別名と利用者の record の欄で型を確認。引数は別名 C を通し、明示の bind の後にその局所を読む式の型、Some の型引数、record_field_types で観察 |
| 対象の表と標準の opaque・非自明な篩の集合 | 同じ内部表の試験で成功 | resolved の標準の Record だけを集計すると CheckedInteger・CheckedLength・CheckedIndex の3束縛。Scope と NonEmptyList も読み込んだ上で一致を確認 |
| 利用者の opaque の record の名前は基の型 | 同じ内部表の試験で成功 | 利用者の Local は欄の篩を持つが、ordinary 引数の型は Con(Adt(...))。名前の正規化を一般化していない |
| 成功値の比較 | range_checked_projection_facts_follow_lean_entry の受理行が成功 | CheckedRangeEntryExamples.integerUseDef と同じ、Ok(c) の腕で minimum(c) <= value(c) を返す形 |
| 局所の下限を射影した値へ要求 | 同試験の受理行が成功 | integerLocalBoundDef。R40-L.13e で確かめる。前回と同じ入力を保持 |
| 別の検査済み値から取った端点を混ぜる | 同試験の拒否行が E0474 で成功 | integerLocalOtherCheckedDef。R40-L.13e で確かめる |
| 契約を超える、下限未満の主張 | 同試験の拒否行が E0474 で成功 | checkedIntegerType は value < minimum を含意しない。成功値そのものへの integerClaimDef とは異なる入力 |
| 未分岐の Result | 上の試験と range_checked_type_positions_follow_lean_entry の拒否が E0401 で成功 | CheckedRangeEntryExamples.uncheckedDef |
| 標準 header・利用者 header・Ok の注釈・Some の型引数 | range_checked_type_positions_follow_lean_entry、完全名で成功 | CheckedDataEntryExamples.standardHeaderJson・userHeaderJson・okBindingJson・typeArgumentJson。型を書く4位置が同じ checked*Type を指すことを確認。user header の処理系の行は射影を呼ぶ lengthSummary であり、Lean の JSON の本体（注釈付き bind と Unit）をそのまま写したものではない |
| P3 行16 | 同試験の Set の受理行が成功 | CheckArguments.head / TypeArgsLe.invariant_cons。Ok(c) の value を Set.fromList に入れ、Set[Integer] を要求する |
| 旧の失敗値と Show、List の保存、Reference の共有 | 文書の例、range_integer_boundaries_and_error_show_are_preserved、runtime_builtins の既存2件が各完全名で成功 | 既存の期待を維持 |
| get が保存した List・添字の Some の値と同じ | range_get_matches_the_retained_list_index、完全名で成功 | checkedIndexType は element = values[index] を型に持たないため、VM の Direct・Request の両方で実行し、先頭と末尾を確認 |
| Checked* の構造の等値と鍵の順 | golden_suite に2入力を各フィルタで指定して成功 | test/opaque-wrapper-equality.bnt・test/opaque-wrapper-key.bnt の既存の出力の期待を維持 |
| 区間解析の既存の62件と棚卸しした22件 | 一括62件と各完全名22件が成功 | 第5節の同じ棚卸し。今回の型の正規化後に再実行 |
| 標準の全本体の4件 | 各完全名で成功 | 共通の指示9。全標準の本体の検査を外していない |
| 交換の全件と既存の指定4件 | 全件68成功・既存1無視、指定4件と interval_range・interval_vm の6件は各完全名で成功 | 除外と精密な型の期待の追随は9.5節 |

新しく受理される局所の2入力を、既に Lean で確認済みと取り違えない。R40-L.13e の受理・拒否の #guard と照合してから取り込む条件は残る。

### 9.4 移した行と、射影の形 B・E

取りまとめの指示により、次をこの単位の完了条件から外した。未実施のまま完了と数えたものではない。

- R40.15 へ: getFrom の indexDef・indexBoundDef・indexWrongDef・indexOtherCheckedDef・indexWrongDirectDef の5行。
- R40.13 へ: requireLength の lengthDef・lengthBoundDef・lengthOtherCheckedDef の3行と、integerClaimDef false・true の2行。公開射影を利用者の篩の中へ写す処理と一緒に確認する。
- standardMissingJson・typeArgumentMissingJson のように「篩の無い Checked を表層の型として書く」形は、今回の named の正規化後には書けない。userBeyondJson・okBeyondJson の欄の観測による過剰な篩は R40.13 へ残す。

R40-L.08a の指定コミット `9816b89d4c3db33ab291ab97db2c1181a9a2d3f6` にある `RangeProjectionEntryExamples.lean` と reading.md を読み、読み取り用の作業木のファイルが指定コミットの内容と同じことも確認した。SHA-256 は順に `3bc8fd4a8514bf829cd96e11f9bd2901477a48224aea13085247b06fcb58326b` と `4dd34f3a92a7753e89ed86088444c4013642b969a9cd2f110407fad007c5f44f` であった。

形 B（精密な射影を局所へ束縛して返す）は9行とも受理、形 E（射影との等号を結果に要求し直接返す）は minimum・maximum・value・lengthMinimum・lengthMaximum・indexValues の6行を受理し、checkedLength・indexValue・lengthValues の3行を拒否するという #guard を正とした。今回の利用者の新しい事実の利用は局所へ束縛する形であり、直接の return に過剰な受理を期待していない。利用者の結果の篩に Range.NAME(c) を書く B・E の全表の実行は、公開射影の篩の写しを実装する R40.13 の対象であり、今回は行っていない。したがって、Lean が拒否する E の3行を処理系が受理したという実測はない。

名前の正規化は型と篩を作るだけで、証明の判定・交換の証明書の書き出しは変更していない。R40-L.13e の局所入力が線形の証明書を要する場合、証明書を交換へ載せる作業は従来どおり R50 へ残す。標準の射影の引数名 value と Lean の checked の照合は、設計の下書きが指定した R40.36 の確認事項として残す。

### 9.5 区間比較で固定した除外と、途中の失敗への対応

identity と VM の両方で、outside が `["dependent function type"]` だけの定義を比較から外し、実際に外した名前の列全体を固定した期待と照合する。理由が増えた場合、別の名前が外れた場合、固定した名前が除外されなくなった場合は試験が失敗する。source::connect 自体の outside が空であるという検査は保ち、除外を通った定義には適用しない。各実行の出力には outside-dependent.json も保存する。

identity の range-identity 入力で外す30定義は次のとおりである。VM の range 入力も同じ30定義を外し、さらに `.importedAlias`・`.savedResult` を外すので32定義である。設計下書きの「vm-range.bnt の1か所」は実際のソースと異なり、同ファイルにはこの2定義がある。

```text
.lowerValue
.upperValue
.singletonValue
.integerMinValue
.integerMaxValue
.reversedBetweenValue
.reversedOutsideValue
.belowValue
.aboveValue
.nestedInner
.nestedOuter
.unrelated
.threeFields
.increment
.incrementOverflow
.lowerOnlyOk
.upperOnlyOk
.singletonOnlyOk
.integerMinOnlyOk
.integerMaxOnlyOk
.incrementOnlyOk
.incrementOverflowOnlyOk
.lowerFields
.upperFields
.singletonFields
.integerMinFields
.integerMaxFields
.nestedInnerOnlyOk
.nestedOuterOnlyOk
.unrelatedOnlyOk
```

これらの区間の材料の比較を、依存する関数の型の交換の対応（R50）で戻す必要がある。通常の脱糖の交換、型検査の全本体、実行時の Range の検査は外していない。

途中の desugar_export 全件では、上の除外が通った後に2件の追随の欠けが出た。batch4/checked-lists.bnt は Result.mapError を挟む2つの束縛で、後の lengthSummary・indexSummary の引数に E0474 が出た。明示の Checked 型の注釈を置くと、同じ成功の型引数を要求し、期待の出力を維持して通った。義務を外したのではない。interval_range の型照合は、篩の無い成功型を期待していたため失敗した。期待を Lean の checkedIntegerType の2つの比較を独立に書いた JSON へ揃えた。この2件は完全名で再確認し成功した。

opaque-wrapper-equality の失敗表示は、篩型を render_typed が扱わず、unknown type の構成子を出してしまう退行であった。render_typed が ty.base() を読む一行の変更で record 名と欄の表示を復元した。既存の golden の期待は変更していない。この入力は修正前に失敗し、修正後に同じ期待で成功した。

内部表の新しい試験には準備の誤りもあった。利用者の @opaque 宣言に public が欠けていた E0820、通常の型検査の出力に別名キャッシュや局所の宣言の scheme があるとする誤った参照、Some の型引数の鍵を呼び出しの節点とする誤りを直した。確認する契約は変えず、別名を通した引数、注釈後の局所を読む式、callee の名前の型引数という公開出力を観察する形に揃えた。

### 9.6 存在の確認と、完全名による成功の確認

各対象の --list を、完全名の実行と別に実行した。次は存在確認のコマンドと出力の件数である。実行した各完全名が該当する一覧に `<完全名>: test` として一度だけ現れることも照合した。

- `cargo test -p benitoite --lib -- --list` → `2143 tests, 0 benchmarks`。
- `cargo test -p benitoite --test refinement_domains -- --list` → `53 tests, 0 benchmarks`。
- `cargo test -p benitoite --test desugar_export -- --list` → `69 tests, 0 benchmarks`。
- `cargo test -p benitoite --test runtime_builtins -- --list` → `34 tests, 0 benchmarks`。
- `cargo test -p benitoite --test stdlib_doc_examples -- --list` → `1 test, 0 benchmarks`。
- `cargo test -p benitoite --test declarations -- --list` → `37 tests, 0 benchmarks`。
- `cargo test -p benitoite --test checked_args -- --list` → `11 tests, 0 benchmarks`。
- `cargo test -p benitoite --test golden -- --list` → `2 tests, 0 benchmarks`。
- `cargo test -p benitoite --test property_library -- --list` → `18 tests, 0 benchmarks`。

次は完了条件の完全名・各全件・局所の検査のコマンドと、実際の出力の行である。シェルでは rtk proxy を前置し、生の出力を保存した。20分を超えたコマンドはない。

| コマンド | 終了 | 出力の行 |
|---|---:|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_projection_signatures_match_lean` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.16s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::checked_names_denote_lean_refined_types` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.16s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_checked_records_match_lean_predicates` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.61s` |
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.32s` |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.37s` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.06s` |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.10s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::variance::inferred_variances_verify` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.06s` |
| `cargo test -p benitoite --test refinement_domains -- --exact range_checked_projection_facts_follow_lean_entry` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 52 filtered out; finished in 0.67s` |
| `cargo test -p benitoite --test refinement_domains -- --exact range_checked_type_positions_follow_lean_entry` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 52 filtered out; finished in 0.79s` |
| `cargo test -p benitoite --test refinement_domains -- --exact range_get_matches_the_retained_list_index` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 52 filtered out; finished in 0.18s` |
| `cargo test -p benitoite --test refinement_domains -- --exact range_integer_boundaries_and_error_show_are_preserved` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 52 filtered out; finished in 0.18s` |
| `cargo test -p benitoite --test stdlib_doc_examples -- --exact standard_doc_examples_behave_as_written` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.34s` |
| `cargo test -p benitoite --test runtime_builtins -- --exact checked_lists_preserve_inputs_and_error_boundaries` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.31s` |
| `cargo test -p benitoite --test runtime_builtins -- --exact checked_lists_share_elements_and_map_effects_in_order` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.24s` |
| `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch3_range` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.51s` |
| `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch4_checked_lists` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 1.00s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_identity` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 5.57s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 9.81s` |
| `cargo test -p benitoite --test desugar_export -- --exact interval::export_interval_range` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 4.21s` |
| `cargo test -p benitoite --test desugar_export -- --exact interval::vm::export_interval_vm` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 4.47s` |
| `cargo test -p benitoite --test declarations -- --exact checked_lists_hide_representation_and_bind_indices_to_their_list` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.91s` |
| `cargo test -p benitoite --test checked_args -- --exact range_checked_integer_hides_all_representation_operations` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 10 filtered out; finished in 0.26s` |
| `BENITOITE_GOLDEN_FILTER=test/opaque-wrapper-equality.bnt cargo test -p benitoite --test golden -- --exact golden_suite` | 101 | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.23s` |
| `BENITOITE_GOLDEN_FILTER=test/opaque-wrapper-key.bnt cargo test -p benitoite --test golden -- --exact golden_suite` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.43s` |
| `cargo test -p benitoite --test refinement_domains` | 0 | `test result: ok. 53 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.31s` |
| `cargo test -p benitoite --test desugar_export` | 0 | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.37s` |
| `cargo test -p benitoite --test property_library` | 0 | `test result: ok. 16 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 7.95s` |
| `cargo test -p benitoite --test golden` | 101 | `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 81.78s` |
| `cargo test -p benitoite --lib -- typeck::interval` | 0 | `test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 2081 filtered out; finished in 24.22s` |
| `cargo build -p benitoite --all-targets` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 30.71s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.51s` |
| `cargo fmt --all -- --check` | 0 | `出力なし（rtk の案内を除く）` |
| `cargo test -p benitoite --lib` | 101 | `test result: FAILED. 2104 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 141.19s` |

上の最初の golden 全件と equality のフィルタは、表示修正前の失敗を含む。表示修正後の再実行は次である。

```sh
BENITOITE_GOLDEN_FILTER=test/opaque-wrapper-equality.bnt cargo test -p benitoite --test golden -- --exact golden_suite
```

```text
test golden_suite ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.23s
```

```sh
cargo test -p benitoite --test golden
```

```text
test testdata_components_match_their_text ... ok
test golden_suite has been running for over 60 seconds
test golden_suite ... FAILED
golden: 845 cases; differential (golden run and bench): 296 matched
check mode core IR: 71 matched
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 126.39s
```

gen_skill は `cargo run -p benitoite --example gen_skill` を再実行し、終了0であった。生成物を手で編集していない。文書の例の数は変えていない。

区間の22件についても、第5節と同じ完全名を今回の型の正規化後に実行した。下の各行に対して `cargo test -p benitoite --lib -- --exact <完全名>` を実行した結果である。

| 完全名（--list にも各1件） | 実行の出力 |
|---|---|
| `typeck::interval::flow::range::tables_tests::shift_tables_identify_all_resolved_declarations_and_lean_contracts` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.18s` |
| `typeck::interval::flow::range::tables_tests::shift_tables_leave_unrelated_bodies_and_unloaded_modules_unchanged` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.17s` |
| `typeck::interval::flow::range::tables_tests::shift_recognition_requires_both_tables_and_the_original_name_key` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.08s` |
| `typeck::interval::tests::range_calls::range_call_arguments_match_lean_parent_and_independent_warning_examples` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.41s` |
| `typeck::interval::tests::range_calls::range_call_arguments_keep_parent_facts_without_marking_unknown` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.33s` |
| `typeck::interval::tests::range_calls::range_calls_skip_remaining_arguments_after_abrupt_value_in_source_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.50s` |
| `typeck::interval::tests::range_calls::range_value_argument_uses_parent_environment_without_projecting_bounds` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.17s` |
| `typeck::interval::tests::range_calls::range_calls_exclude_function_values_holes_pipes_and_parenthesized_callees` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.66s` |
| `typeck::interval::tests::range_calls::nested_unrecognized_call_keeps_its_warning_in_the_independent_input` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.08s` |
| `typeck::interval::tests::range_calls::user_range_module_alias_is_not_the_standard_declaration` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.17s` |
| `typeck::interval::tests::range_calls::range_result_matches_analyze_ok_error_guards_and_whole_patterns` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 1.33s` |
| `typeck::interval::tests::range_calls::range_result_origin_survives_one_save_but_not_aliases_or_repackaging` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 1.66s` |
| `typeck::interval::tests::range_calls::range_result_arm_bindings_are_unknown_and_do_not_replace_outer_facts` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.67s` |
| `typeck::interval::tests::range_calls::range_result_match_in_independent_input_keeps_warnings_out_of_parent` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.17s` |
| `typeck::interval::tests::range_calls::range_result_report_counts_only_user_bodies_and_actual_unsupported_inputs` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.66s` |
| `typeck::interval::tests::range_calls::range_result_skips_arms_after_abrupt_scrutinee` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.17s` |
| `typeck::interval::tests::range_calls::range_projection_matches_lean_bounds_and_following_arithmetic` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 2.36s` |
| `typeck::interval::tests::range_calls::range_projection_preserves_original_binding_and_distinct_nested_origins` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 3.24s` |
| `typeck::interval::tests::range_calls::range_projection_forgets_aliases_boundaries_and_both_kinds_of_merge` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 2.62s` |
| `typeck::interval::tests::range_calls::range_projection_independent_child_forgets_outer_success_but_restores_parent` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.17s` |
| `typeck::interval::tests::range_calls::range_projection_reaches_public_overflow_diagnostics_only_for_the_same_value` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.50s` |
| `typeck::interval::tests::range_calls::range_projection_does_not_warn_on_error_reversed_or_out_of_range` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 1.66s` |

### 9.7 sandbox の既知の失敗と、検査の範囲

最後に lib 全件を一度実行した。今回の続きでの lib 全件の実行はこの一度である。

```sh
cargo test -p benitoite --lib
```

```text
test result: FAILED. 2104 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 141.19s
```

6失敗は、すべてソケットの `Operation not permitted` による次の sandbox の既知の失敗である。これ以外の lib の失敗はない。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`。
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`。
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`。
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`。
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`。
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`。

表示修正後の golden 全件は845入力を実行し、差分比較296件、check のコア IR 71件を確認した。失敗した入力は次の network の10入力だけである。golden_suite の1失敗の中にこれらの入力の Direct・Request の失敗がまとまるので、「golden の失敗は1入力」とは数えない。

- `testdata/network/address-in-use.bnt` — sandbox の既知の失敗。
- `testdata/network/redirect.bnt` — sandbox の既知の失敗。
- `testdata/network/respond-twice.bnt` — sandbox の既知の失敗。
- `testdata/network/routes-and-post.bnt` — sandbox の既知の失敗。
- `testdata/network/status-above-range.bnt` — sandbox の既知の失敗。
- `testdata/network/status-below-range.bnt` — sandbox の既知の失敗。
- `testdata/network/status-informational.bnt` — sandbox の既知の失敗。
- `testdata/network/todo194-json-parse-server.bnt` — sandbox の既知の失敗。
- `testdata/network/todo198-cancelled-accept-reregisters.bnt` — sandbox の既知の失敗。
- `testdata/network/unanswered-exchange.bnt` — sandbox の既知の失敗。

property_library の2件と desugar_export の1件の ignore は既存の指定である。新しい ignore は付けていない。work は取りまとめが行う。Lean のビルド、check-formal、長い形式化の検査、gc-stress の追加実行は今回も行っていない。新しい試験に長い List や深い入れ子はなく、追加試験の単独の実行はいずれも1秒以内だった。

生の記録は一時の保存先から参照しない。主要な全件の記録の大きさと SHA-256 を次に残す。必要なコマンドと出力の行は本書と continuation-checks.log に保存した。

| 生の記録 | バイト数 | SHA-256 |
|---|---:|---|
| `refinement_domains-all.log` | 2995 | `ab9c4dbd4c72ef72dc3acfbc84cfd4fc08d263a78a733528cb7c21b0a3286302` |
| `desugar_export-all.log` | 4258 | `6ff47899bf03edfbd300bd4003e144abde2050a2f656b57a851194ccc083107a` |
| `property_library-all.log` | 1755 | `5c20e52354c04cb8910611ccccff12b52561f77387ae2459c95b5f7fdcbef3b8` |
| `golden-final-all.log` | 15336 | `28f1b66d491e462683c78ebb2e8eec52f11d3b4ecdf7c8cb5642438c7a6f4ce0` |
| `lib-all.log` | 196658 | `9ed86e7a07700457c51d23bd346cff6893990a43361c9d2b71e4e1932b2863a4` |

### 9.8 test-audit の四つの問い（続き1）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   標準の Checked 名が引数・別名・bind の注釈・型引数・record の欄で Lean の同じ篩型を指すこと、対象が標準の三型だけであること、射影の等号と成功値の篩を使った受理・拒否、格納要素と List.get の実行上の一致を守る。等値・鍵の順・失敗表示は既存の golden の期待を使う。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   別名の準備より後でしか record の篩を作らない、使用位置の一部だけ精密化する、利用者の opaque 型まで一般化する、標準に非自明な篩の opaque record が増えても表を更新しない、射影の欄番号・測度・比較の向きを変える、別の検査値の端点を同一視する、保存した要素と List の添字がずれる場合に失敗する。表示の退行は既存の opaque-wrapper-equality が修正前に失敗した。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   record の metadata の既存試験は、使用位置の精密化と別名の検査順を確認しない。公開の型検査の出力を一つの内部表の試験で照合する。受理・拒否は既存の run_rows、実行の両方式は run_refinement を使う。格納要素の固定値との一致だけでは List.get との関係を守れないため、その実行の境界に一つだけ試験を加えた。等値・鍵・表示は既存のゴールデンを主とし、同じ契約の新しい runtime の試験を重ねていない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。実際の標準の宣言を読み、公開の型検査の出力・pipeline の診断・VM の結果・CLI の出力で確認した。標準の写し、注入フラグ、試験専用の公開 API は追加していない。

### 9.9 共通の指示10の grep と最終の監査

実行したコマンドは第7節と同じ B_WORK に対するものである。

```sh
git diff 0940a0c818ed3b732360bb5ea8832f409e1edb43 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力:

```diff
+            .unwrap();
+        let binding = resolved.stdlib(&format!("Benitoite.Range.{name}")).unwrap();
+        let actual = out.decl_types.get(binding).unwrap();
+            out.record_refinements.get(record).unwrap().clone(),
+    let record = resolved.stdlib("Benitoite.Range.CheckedInteger").unwrap();
+        out.record_refinements.get(record).unwrap().clone(),
+    assert_eq!(out.decl_types.get(probe).unwrap().params[0], checked);
+        .unwrap();
+    let crate::syntax::ast::Stmt::Bind(read) = &function.body.as_ref().unwrap().stmts[2] else {
+    let index = resolved.stdlib("Benitoite.Range.CheckedIndex").unwrap();
+        out.record_refinements.get(index).unwrap().clone(),
+    let crate::syntax::ast::Stmt::Bind(bind) = &function.body.as_ref().unwrap().stmts[1] else {
+        out.type_args.get(call.callee.id()).unwrap().tys,
+        .unwrap();
+        out.record_field_types.get(holder).unwrap().types,
+        out.decl_types.get(probe).unwrap().params[2],
+        .map(|name| resolved.stdlib(name).unwrap())
+        .filter_map(|(id, b)| {
+                load.modules.get(b.module).unwrap().kind,
```

19行すべて試験モジュールの中である。unwrap は必須の宣言・型・述語がなければ失敗させる。filter_map は標準の opaque な record の集合を作る試験の絞り込みであり、型検査器の事実・義務を落とすものではない。試験モジュールの外の該当行は0である。Assert の ty.base() は表示のためだけに篩を見ず、型検査の義務を捨てて受理する処理ではない。

区間比較の continue は tests/ の許可された除外である。除外の理由が dependent function type だけであることと、30名・32名の固定一覧全体との一致を確認している。事実・義務を捨てて型検査を受理する処理ではなく、比較から外れた定義は9.5節に列挙した。R50 で比較へ戻す申し送りを残した。

`git diff --check` は終了0だった。本番の Rust は追加85・削除8、標準の宣言は追加9・削除9、Rust の試験は追加490・削除1、交換の検査入力は追加2・削除2、生成物は追加9・削除9（この単位の差分、最終 HEAD e4dd7db8 から作業木まで）である。B_WORK からの全差分には、これに加えて取りまとめの3ファイルの追加10・削除4も含まれる。試験の削除・期待の反転・新しい ignore はない。唯一の Rust の試験の削除行は、篩の無い owner の型の期待を Lean の篩付きの期待へ置き換えた一行である。

### 9.10 申し送り

- この作業木で担当する R40.12・R40.12a の実装と、移管した行を除く指定の検査は完了した。型検査器の変更は依頼で許可された三型の正規化と検査順に限る。
- **R40-L.13e で確かめる**: integerLocalBoundDef と integerLocalOtherCheckedDef。処理系の入力は refinement_domains の該当する受理・拒否の行をそのまま使う。取り込みの前に同じ入力の Lean の #guard を照合する。
- R40.13 へ移した5行・R40.15 へ移した5行は9.4節のとおりである。公開の篩の観測と getFrom を先行して実装していない。
- R40.36 の使用位置4か所の交換の照合と、公開の value / Lean の checked の引数名の確認は別の担当範囲である。三型の正規化後は、既存の Surface::ty が実際の篩付きの型を出す。
- R50 では、9.5節の区間の材料の30・32定義の比較を戻すことと、必要な線形の証明書を交換へ載せることを確認する。
- sandbox のHTTP 6件と network の10入力は外で再確認する。取りまとめが work を実行する。commit・checkout・branch・stash・reset・push など git の書き込み操作は行っていない。

## R40-L.13f の後

2026-11-20、RV-R40.B 軽-1 の処置として、この作業木の `formal/Benitoite/Release/Refinement/Surface/` の例を照合した。上記の古い記録にある「証明書の鍵を共有するために拒否する」という6形の状態は、R40-L.13f の取り込み後には次表へ変わった。呼び出しの結果の義務と実引数の義務が別の鍵を持つため、証明書付きで受理する。

| 形 | 現在の Lean の定義（Surface/ 以下） | 証明書なし | 核が検査した証明書付き |
|---|---|---|---|
| D: minimum | `RangeProjectionEntryExamples.rowDirectDef minimumRow` | 拒否 | 受理 |
| D: indexValue | `RangeProjectionEntryExamples.rowDirectDef indexValueRow` | 拒否 | 受理 |
| E: checkedLength | `RangeProjectionEntryExamples.rowEqDef checkedLengthRow false` | 拒否 | 受理 |
| E: indexValue | `RangeProjectionEntryExamples.rowEqDef indexValueRow false` | 拒否 | 受理 |
| E: lengthValues | `RangeProjectionEntryExamples.rowEqDef lengthValuesRow false` | 拒否 | 受理 |
| f2 | `CheckedRangeEntryExamples.integerLocalDirectDef` | 拒否 | 受理 |

処理系がこの6形を受理する判断と、証明書付きの Lean の判断は一致する。`refinement_domains::range_public_projection_annotations_follow_lean_entry` で外していた形 E の3名を表へ戻し、等号の受理と、それぞれの strict の拒否を検査する。形 D の2形と f2 は従来の探索で処理系の受理を確認した記録であり、この単位ではその3入力の試験を追加していない。

証明書なしの交換データを Lean が受理するとの主張はしていない。処理系の交換の書き出しは証明書を載せず、証明書の書き出しは plan.md・obligations.md の決定どおり R50 の範囲である。結果の記録と試験のコメントを更新し、受理・拒否の規則は変更していない。今回の試験の実行結果は [群の所見の処置](../r40-b-review/handling.md) に記す。
