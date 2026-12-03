# R40.14 の実装の結果

最新の結果は第11節「続き1」である。初回の停止は解消し、担当の完了条件の確認を終えた。lib の HTTP の6件は sandbox の既知の失敗として取りまとめへ渡す。第1〜10節は初回の記録である。

## 1. 初回の状態と基準

**未完了。既存の交換試験の失敗を取りまとめへ報告する。** 別名への移行、指定の受理・拒否、全標準本体、文書の例、golden、名前の消失、共変性の確認は済んだ。`batch3::export_batch4_checked_lists` が E0474 で止まるため、篩を保った header の書き出しという完了条件は満たしていない。受理の規則、既存の交換試験の入力と期待、標準本体の検査方式を変えて通す処置は行っていない。

基準 B_WORK は `6dbaf0cf99a373753a2f4ed19eee51d3224199a1` である。開始時の HEAD もこのコミットであり、差分は無かった。`git log -4 --oneline` で、R40.10（`6dbaf0cf9`）、R40.15a（`1fc652fc3`）、Lean の取り込み（`bc9892e7f`）を確認した。依頼文の「B_WORK の上に R40.15a と R40.10」を、両者を含んだ B_WORK と読んだ。units.md の当該節と依頼文の写しには食い違いが無い。補足の work の分担、了承済みの判断を優先した。`private/AGENTS.md` はこの worktree に無かった。

git の書き込み操作、他の worktree の操作、Lean のビルド、全形式化比較は行っていない。以下のコマンドは `<repo>` から実行した。シェルでは `rtk proxy` を用い、Cargo の生の出力を記録した。表では `rtk proxy` を省略する。

## 2. 変更したファイル

| ファイル | 内容と理由 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/NonEmptyList.bnt` | opaque record を公開の篩付き List の別名へ移行。fromList は空を Error、残りの腕で束縛した列を Ok とする。toList は元の列、head は非空のパターンの先頭、tail は List.tail の結果、map は List.map の結果を返す。toList と tail の結果型を精密化。文書を List の等値・順・Show に合わせ、既存の文書例に Show と import を追加 |
| `crates/benitoite/tests/refinement_domains.rs` | O142 の既存表に Lean の実入口に対応する10行と P3 行11の関数の反変の拒否を追加。元の2行を維持 |
| `crates/benitoite/tests/declarations.rs` | Checked* の行は維持。NonEmptyList の旧 E0340 の6行を、別名は構成子・値・欄の名前空間でないという E0304 の6行へ置換。モジュール直下の first・rest が無い E0303 の2行も確認 |
| `crates/benitoite/src/typeck/tests/variance.rs` | `inferred_variances_verify` の opaque 表を CheckedLength・CheckedIndex の2件へ変更。同じ試験で List と NonEmptyList の別名を欄に使った二つの data の共変性を比較 |
| `crates/benitoite/testdata/test/opaque-wrapper-equality.stdout` | 対応表の等値の行に従い、失敗時の表示だけを `[1, 2]`・`[1, 3]` へ変更。真偽・終了状態・位置・他の失敗の表示は維持 |
| `crates/benitoite/skill/references/stdlib/NonEmptyList.md` | gen_skill の生成物 |
| `crates/benitoite/skill/references/stdlib/index.md` | gen_skill の生成物 |
| 本書 | 実行した検査、未達、申し送り |

指定範囲外のファイルの修正は無い。golden の二つの `.bnt`、鍵の `.stdout`、`tests/test_command.rs`、`tests/stdlib_doc_examples.rs` は変更不要だった。文書の fenced example は従来の1件のままで、件数の固定値を変えていない。`gen_skill` は `src/cli/tools/skill/bundle.rs` も書き出すが、そのファイルの差分は無い。

## 3. Lean の実入口と署名の対応

`formal/Benitoite/Release/Refinement/` を以下 L、同じ場所の `Surface/` を S とする。Lean の検査を今回実行したという意味ではなく、この作業木の定義と既存の #guard を読んだ結果である。既定 build と四条件の既存の証拠は [R40-L.02a](../r40-l.02a/results.md)、[R40-L.02b1](../r40-l.02b1/results.md)、[R40-L.02b2](../r40-l.02b2/results.md) にある。

- `S/CheckAccept.lean` の `checkProgramAccepted` は `checkProgram` と `acceptProgram` の両方を確認する。
- `L/PublicNames.lean` の `safeEntries` の NonEmptyList の5行と unified の2行、`publicKey`、`nonempty_public_keys`、`nonempty_lookup`、`nonempty_public_tels` を確認した。fromList・toList・head・tail は b029〜b032、map は `%NonEmptyList.map.refined`（b105）を引く。
- `L/StandardModelDeclarations.lean` の本体の参照先は `StandardSafe.publicFromListRow`・`publicToListRow`・`publicHeadRow`・`publicTailRow` と精密な map の定義である。旧 record の map（b033）や旧自動アクセサを公開名から引かない。
- `L/StandardSafeBodies.lean` の `fromListBody`・`toListBody`・`headBody`・`publicTailBody` と公開の依存列、`L/StandardHeadTailBodies.lean` の `nonemptyBody`・`nonemptyPublicTel` を読んで本体を写した。fromList の非空側は、ソースで照合の対象の内部変数を直接書けないため、空の腕を除いた後の変数パターン `case nonempty` で同じ列を束縛して返す。外側の `values` に非空の事実を移す処理は足していない。
- tail の `Option.None -> []` は Lean の `publicTailBody` と同じ腕であり、List.tail の None と入力の非空が矛盾する契約を持つ。head に空の場合の既定値は置いていない。組込みの長さ・値の構成の検査を外していない。
- map は signatures.md 第2.4節の選択肢のうち、公開の戻り型を `NonEmptyList[U]` のまま保つ形を選んだ。Lean の結果（非空かつ長さ保存）より主張を増やさない。toList・tail の型は同節の確定した型である。

O142 の追加行は `S/NonEmptyListEntryExamples.lean` の入力と同じ形であり、行のコメントに以下の #guard のラベルと入力の定義名を書いた。型の別名は展開後の `nonemptyInts` と対応する。

| 行 | Lean の入力 / #guard のラベル | Rust の期待と結果 |
|---|---|---|
| (a) | `fromListDef ints` / `(a) fromList の成功値の受理` | 受理、成功 |
| (a 対照) | `fromListDef nonemptyInts` / `(a 対照) tail の結果の非空の主張の拒否` | E0474、成功 |
| (b) | `appendBoundDef` / `(b) 精密な append の結果の受理` | 受理、成功 |
| (b 対照) | `appendRestDef` / `(b 対照) append の入力 rest の拒否` | E0474、成功 |
| (c) | `refinedParamDef` / `(c) 引数の篩で受けた値の受理` | 受理、成功 |
| (d) | `mapDef nonemptyInts` / `(d) map の結果の受理` | 受理、成功 |
| (d 対照) | `mapDef` の長さ+1の結果型 / `(d 対照) 長さを越える主張の拒否` | E0474、成功 |
| (e) | `plainListDef` / `(e) 空かもしれない List の拒否` | E0474、成功 |
| (f) | `outerMatchDef false` / `(f) 照合の腕の外側の xs の拒否` | E0474、成功 |
| (f 対照) | `outerMatchDef true` / `(f 対照) 同じ腕の h の受理` | 受理、成功 |
| P3 行11 | CheckInfer の関数の反変、公開名の head の篩付き引数 | `NonEmptyList.head` を `function(value: List[Integer]) -> Integer` に渡す形は E0474、成功 |

(b) は Lean の証明書付きの受理に対応する。今回、受理を広げる規則を足していない。証明書を書き出さない点は既存の R50 への申し送りに従う。

## 4. 保証の対応表の全行

完全名は変更前後で維持した。declarations の旧の6行は同じ試験名の中で置換し、variance の試験名も `typeck::tests::variance::inferred_variances_verify` のままである。

| detail.md 第3.7節の旧の保証 | 確認する試験の完全名（統合ターゲット） | 結果 |
|---|---|---|
| 外部の構築・更新・表現パターン・アクセサを拒否 | `checked_lists_hide_representation_and_bind_indices_to_their_list`（declarations）、`o142_nonempty_list_is_usable`（refinement_domains） | 名目の境界の撤廃を反映した E0304/E0303 と、非空の List の受理・空でありうる List の拒否を確認 |
| fromList の空なら Error、定数の空も Error | `checked_lists_preserve_inputs_and_error_boundaries`（runtime_builtins） | 成功 |
| head は T を返す | `o142_nonempty_list_is_usable`（refinement_domains） | (a)・(b)・(c)、成功 |
| tail は空でもよい List | `o142_nonempty_list_is_usable`（refinement_domains）、`checked_lists_preserve_inputs_and_error_boundaries`（runtime_builtins） | tail の非空の主張を拒否し、値も確認 |
| map の順・回数・効果・失敗の伝播・非空 | `checked_lists_share_elements_and_map_effects_in_order`（runtime_builtins）、`o142_nonempty_list_is_usable`（refinement_domains） | 成功 |
| 等値の真偽と失敗表示 | `golden_suite`（golden、filter=`test/opaque-wrapper`） | equality の入力を含む2入力成功、表示だけ変更 |
| 鍵の辞書式の順 | `golden_suite`（golden、同じ filter） | key の入力の期待は無変更、成功 |
| List の Trait.Show が使える | `standard_doc_examples_behave_as_written`（stdlib_doc_examples） | 同じ文書例に Show の観測を追加、成功 |
| Reference の共有 | `checked_lists_share_elements_and_map_effects_in_order`（runtime_builtins） | 成功 |
| 型引数の不変から共変への移行 | `typeck::tests::variance::inferred_variances_verify`（lib） | List と別名を通す data がともに共変、opaque は2件、成功 |
| 構成子・欄の名前の消失 | `checked_lists_hide_representation_and_bind_indices_to_their_list`（declarations） | 置換後の8行を含め成功 |

(g) の診断は実行前に `diag/codes.rs` の E0303・E0304 と `resolve/lookup.rs` の `Position::accepts`、非名前空間の途中の名前を E0304 とする分岐を読んで決めた。型の別名を値・構成子・名前空間として使う旧6行は E0304、モジュール直下の first・rest は E0303 である。実装の出力から期待を決めていない。

## 5. 完全名の存在と実行の証拠

存在の確認は次の二つのコマンドで行った。成功の確認とは分けて記す。

```text
cargo test -p benitoite --lib --test declarations --test desugar_export --test stdlib_doc_examples --test refinement_domains --test runtime_builtins -- --list
cargo test -p benitoite --test golden -- --list
```

確認した出力の行:

```text
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
resolve::tests::all_stdlib_sources_resolve: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
typeck::tests::variance::inferred_variances_verify: test
checked_lists_hide_representation_and_bind_indices_to_their_list: test
batch3::export_batch4_checked_lists: test
o142_nonempty_list_is_usable: test
checked_lists_preserve_inputs_and_error_boundaries: test
checked_lists_share_elements_and_map_effects_in_order: test
standard_doc_examples_behave_as_written: test
golden_suite: test
```

最終のソースに対する完全名の実行（時間は外側の秒数）:

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.36s
exit=0; elapsed=8.43s
```

```text
cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
test ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.39s
exit=0; elapsed=0.5s
```

```text
cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
test resolve::tests::all_stdlib_sources_resolve ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.06s
exit=0; elapsed=0.2s
```

```text
cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.11s
exit=0; elapsed=0.21s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::variance::inferred_variances_verify
test typeck::tests::variance::inferred_variances_verify ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.07s
exit=0; elapsed=0.2s
```

```text
cargo test -p benitoite --test declarations -- --exact checked_lists_hide_representation_and_bind_indices_to_their_list
test checked_lists_hide_representation_and_bind_indices_to_their_list ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.98s
exit=0; elapsed=5.76s
```

```text
cargo test -p benitoite --test refinement_domains -- --exact o142_nonempty_list_is_usable
test o142_nonempty_list_is_usable ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 48 filtered out; finished in 1.59s
exit=0; elapsed=3.01s
```

```text
cargo test -p benitoite --test runtime_builtins -- --exact checked_lists_preserve_inputs_and_error_boundaries
test checked_lists_preserve_inputs_and_error_boundaries ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 0.31s
exit=0; elapsed=1.8s
```

```text
cargo test -p benitoite --test runtime_builtins -- --exact checked_lists_share_elements_and_map_effects_in_order
test checked_lists_share_elements_and_map_effects_in_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 0.25s
exit=0; elapsed=0.39s
```

```text
cargo test -p benitoite --test stdlib_doc_examples -- --exact standard_doc_examples_behave_as_written
test standard_doc_examples_behave_as_written ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.48s
exit=0; elapsed=2.94s
```

```text
cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch4_checked_lists
test batch3::export_batch4_checked_lists ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.48s
exit=101; elapsed=2.47s
```

全標準本体の共通4件は全て成功した。既存の交換試験は失敗し、詳細は第7節に示す。

## 6. 途中の検査・生成・局所の検査

途中の検査:

```text
cargo test -p benitoite --test refinement_domains
test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.68s
exit=0
```

`cargo test -p benitoite --test stdlib_doc_examples` は最初の例で1件成功した。Show の確認を加えた後の実行では、追加した例の Trait の import の書き忘れにより E0332 で失敗した。例に import を足した後の完全名の実行は第5節のとおり成功した。fence の件数は変えていない。

指定の golden の絞り込みは Rust のテスト名に一致せず0件だった。実行器を読んで `BENITOITE_GOLDEN_FILTER` と完全名 `golden_suite` を用いた。0件を成功の証拠に数えず、二入力の実行の証拠を以下に示す。

```text
cargo test -p benitoite --test golden -- test/opaque-wrapper
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
exit=0; elapsed=1.55s
```

```text
env BENITOITE_GOLDEN_FILTER=test/opaque-wrapper cargo test -p benitoite --test golden -- --exact golden_suite --nocapture
running 1 test
BENITOITE_GOLDEN_FILTER="test/opaque-wrapper"
golden: 2 cases; differential (golden run and bench): 0 matched
test golden_suite ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.25s
exit=0; elapsed=0.38s
```

```text
cargo test -p benitoite --test desugar_export
running 69 tests
test batch3::export_batch4_checked_lists ... FAILED
test result: FAILED. 67 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.47s
exit=101; elapsed=15.59s
```

`cargo run -p benitoite --example gen_skill` は終了0で実行した。最終の生成の出力は `wrote <repo>/crates/benitoite/skill/references/stdlib/NonEmptyList.md` と `wrote <repo>/crates/benitoite/skill/references/stdlib/index.md` を含む。生成物を手で編集していない。

局所の検査は build・clippy・fmt の順に実行し、その最後に lib 全件を一度だけ実行した。結果は後記する。

```text
cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.81s
exit=0; elapsed=9.87s
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.23s
exit=0; elapsed=18.37s
```

```text
cargo fmt --all -- --check

exit=0; elapsed=4.09s
```

```text
cargo test -p benitoite --lib
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.34s
running 2145 tests
test result: FAILED. 2106 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 112.69s
exit=101; elapsed=113.09s
```

lib は全2145件（2106件成功・6件失敗・既存の33件除外）である。基準の R40.10 の記録と同じ件数で、試験の関数の数を減らしていない。失敗は次の6件だけであり、全てソケットの操作が `Operation not permitted (os error 1)` または `PermissionDenied` となる **sandbox の既知の失敗** である。交換試験の失敗とは分ける。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

局所の fmt の最初の実行は差分を検出して終了1だった。`cargo fmt --all` で整えた後、上記の最終の `--check` は終了0である。lib 全件を再実行して既知の6件を除く処置は行っていない。


## 7. 未達と停止した理由

`cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch4_checked_lists` は終了101で失敗した。全件も同じ試験で失敗した。これは sandbox の既知の失敗ではない。

```text
thread ... panicked at crates/benitoite/tests/desugar_export/batch3.rs:103:9:
assertion `left == right` failed: checked-lists: [Diagnostic { ... code: Some(E0474), message: "the refinement condition is not satisfied", ... start: BytePos(2223), end: BytePos(2238) ... }, Diagnostic { ... code: Some(E0474), message: "the refinement condition is not satisfied", ... start: BytePos(2338), end: BytePos(2353) ... }]
  left: 2
 right: 0
```

`tests/desugar_export/batch4/checked-lists.bnt` の入力は変更していない。該当の経路は次のとおりである。

```benitoite
bind checkedNonempty <- try nonempty([3, 4]) |> Result.mapError(r: _, f: lambda(error) return Trait.Show.show(error)) or return
```

失敗箇所は42行の `nonemptySummary(checkedNonempty)` と45行の `mapped(value: checkedNonempty, ...)` の、どちらも `checkedNonempty` の15バイトである。`nonempty` の返り型は `Result[NonEmptyList.NonEmptyList[Integer], NonEmptyList.EmptyListError]` である。直接 fromList の Ok の値を使う O142 (a) は受理されるが、この `Result.mapError`・`try` の経路の後では必要な非空の篩を確認できない。`Result.mapError[T, X, Y]` 自体の署名は `Result[T, X] -> Result[T, Y]` の形であり、変更していない。どの段で情報が失われるかを切り分ける修正は本単位に含めていない。

受理の規則・標準の公開 API の変更、既存の交換入力や期待の変更による回避は行っていない。この経路を受理させる推論の変更が要るなら、担当範囲外の受理の規則に関わるため、依頼の停止条件に従って取りまとめへ渡す。fixture を注釈付きの別の入力へ置き換える処置も実施していない。試験は表層の型検査で止まり、今回の変更後の header の書き出しには達していない。既存の target の出力を今回の成功の証拠に用いていない。

## 8. test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   公開の pipeline の入口で、非空の値を得る指定の形の受理と空でありうる列の拒否、型の別名に構成子と欄の名前が無いこと、変性の推論の公開の結果、CLI の等値・鍵の順・表示を守る。文書の既存の実行例で List の Show を確認する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   別名を名目の record に戻す、非空の義務を捨てる、map の結果の非空を失う、tail を非空と誤認する、照合の腕の外側の xs に事実を移す、関数の引数の反変を無視する、旧の構成子・アクセサを残す、別名を通した型引数を不変にする、等値・鍵の順を変える、のいずれも対応する行が失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   O142 の元の2行は利用者の別名と List の tail パターンだけであり、標準の公開関数からの受理を守らなかった。同じ表と準備処理に行を足した。旧 declarations・variance の期待は名目の境界を守っていたため、対応表に従って同じ試験内で置換した。等値・鍵・共有・callback の順と失敗の伝播は既存の境界の試験を再利用し、新規の試験を重ねていない。交換試験の失敗を隠す期待の変更はしていない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。既存の pipeline・変性の結果・CLI を使う。本番 Rust の API を増やしていない。

試験の関数を消していない。旧の名目の境界の行だけを、新しい契約の行に置換した。既存の Checked* の行、拒否の行、gc-stress の構成を削っていない。大きな入れ子・長いリストの試験を追加していない。O142 の最終の完全名の試験時間は1.59秒であり、10秒を超える試験の追加は無い。実行時の既存試験は今回も完全名で通した。

行数（本書を除く）: 標準の本体・文書の `.bnt` は22行追加・23行削除。Rust の試験は174行追加・8行削除、golden の期待は1行追加・1行削除。生成物は11行追加・14行削除。本番の Rust の実装の変更は無い。

## 9. 共通の指示10の差分の照合

```sh
git diff 6dbaf0cf99a373753a2f4ed19eee51d3224199a1 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は0行（grep の終了状態1）である。該当する新しい行は試験内外ともに無い。`unwrap_or`・`filter_map`・`continue` 等によって事実や義務を落とす処理を足していない。標準の本体の `skip_provenance` を変更していない。`git diff --check B_WORK` は終了0であった。

## 10. 計画との差と申し送り

- 完了条件のうち既存の交換試験の1件が未達であり、本単位を完了・取り込み可として扱わない。指定 (a)〜(f) の規則や Lean の #guard と食い違って受理する変更は無い。
- golden の指定コマンドは0件だったため、既存の実行器の filter で二入力を選び、完全名で実行した。単位の途中の検査以外に、完了条件の確認のため既存の runtime_builtins の二試験を完全名で実行した。
- map の公開の結果は別名のままという signatures.md の許可された選択肢を用いた。長さ保存を呼び出し側に増やす変更は行っていない。
- 取りまとめは `Result.mapError`・`try` を経た非空の値の扱いを切り分け、必要な受理の規則の担当と Lean の同じ入力の受理を確認する必要がある。処理系の交換の証明書の書き出しは既存の R50 の課題のままである。
- `scripts/check.sh --level work` は補足に従って未実施である。長い検査、Lean のビルド、性能測定は実施していない。20分を超えたコマンドは無い。
- 取りまとめの work の記録の正は [r40/results.md](../results.md) の群の締めの R40.14 の行である（今回の実行ではない）。

## 11. 続き1（2026-11-20）

### 11.1 判断と実装

設計者の2026-11-20の決定に従い、パイプの右辺でその場で一度だけ適用する穴の部分適用に限って、穴の引数を負の位置の既定化の根拠から外した。基準 B_WORK と HEAD は初回と同じ `6dbaf0cf99a373753a2f4ed19eee51d3224199a1` である。初回の未コミットの変更を保って続けた。

読むだけの Lean の作業木のコミット `80c45f53550d8297af1e186869ca16f785749d21` にある `r40/r40-l.14p/results.md` と `formal/Benitoite/Release/Refinement/Surface/NonEmptyPipeEntryExamples.lean` を確認した。この作業木の formal/ は変更していない。Lean の定義・規則・ビルドも変更・実行していない。

今回の追加の変更は次の4ファイルである。初回の標準のソース・生成物・golden の表示の変更もそのまま維持した。

| ファイル | 変更と理由 |
|---|---|
| `src/typeck/generate.rs` | パイプ右辺の直接の穴の呼び出しのノードと穴の位置を、層の状態へ記録する。名前に束縛した関数や、パイプの左辺の部分適用は対象にしない |
| `src/typeck/solve/layers.rs` | 記録した呼び出しを二つ目の負の位置の源（`partial.project`）から外す。先に穴の型を作る経路について、穴の仮引数と元の引数が同じ層になった Flow の自己参照の辺を、その場で適用する穴に限って作らない |
| `src/typeck/solve.rs` | 印だけを先に記録できるため、L6 の debug_assert に印を持つ状態を加える追随。`has_seed` の判定と、材料が無い場合の状態の破棄・第二相の省略は変更しない。これは追加の追随のファイルであり、受理・診断・公開 API の規則を変えるものではない |
| `src/typeck/tests/refinement.rs` | 既存の (d) の表に受理2行・拒否2行を追加。既存の名前に束縛する部分適用の行は入力・期待とも維持。新しい拒否の行でも、具体化した型引数を確認するよう表の実行部を拡張 |

`src/` は `crates/benitoite/src/` を表す。新しいノードと穴の集合は、既に Solver が Box で持つ LayerState に置いた。再帰する式の振り分けの枠へ大きな局所・集合を追加していない。`generate::pipe` は既存の `#[inline(never)]` の補助であり、追加したのは呼び出しの参照と印の記録だけである。層を辿る処理の局所の積み重ねや `collect_non_positive_arguments` 自体は変更していない。

R40-L.14p の指摘の二つ目の源を外すだけでは、今回の受理行と交換試験は通らなかった。先に穴の型を作れた経路では、非正の型引数の候補集合が空でも、`CallArg { index: 0 }` の穴の位置に `Result[T, X] -> Result[T, X]` の Flow が残る。この同じ層への辺を循環として扱い、T の非空の篩を採れなくなっていた。新しい制限は、即時適用の穴の位置・同じ層のセル・この Flow の三つが揃う場合だけにかけた。元の Flow は pairs に残し、`ctx.refine_obligations` も削除せず、引数・結果の検査を維持している。失敗を真として返す変更ではない。

元の関数の戻り値で型引数が負・不変の位置に現れる場合を集める一つ目の源は維持した。名前に束縛した部分適用、Reference に保存する部分適用も、従来どおり基の型を選ぶ。標準本体の `skip_provenance`、型の別名、標準の公開署名、交換試験の入力と期待は今回変えていない。

### 11.2 追加した行と Lean の対応

完全名は `typeck::tests::refinement::inferred_type_arguments_follow_result_variance` である。テスト関数を増やさず、既存の表に4行を足した。受理行は Lean の同じ型付き入力の #guard をコメントに書き、拒否行は対応する Lean の規則をコメントに書いた。

| 表の行 | Lean の根拠 | 期待 |
|---|---|---|
| `pipe partial preserves a nonempty result before try` | `NonEmptyPipeEntryExamples.pipeBoundDef ne` の `(3) 穴とパイプ T=NonEmptyList の受理` と `(3) 証明書なしの受理` | 受理。mapError の T は頂上の篩を持つ |
| `pipe partial preserves a nonempty result through try` | `NonEmptyPipeEntryExamples.pipeTryDef ne` の `(4) 一行の形 T=NonEmptyList の受理` と `(4) 証明書なしの受理` | 受理。mapError の T は頂上の篩を持つ |
| 既存の `partial call creates a negative position` | `E_Partial`・`TelLe.param` | 従来の入力を受理。choose の T は基の型。入力・ArgumentShape::Base の期待は無変更 |
| `pipe partial still defaults a negative result argument` | `Le.lean` の `TelLe.param`（関数の引数の反変）・`Ty.LeQ.forget` | E0474。constant の T は List の基の型。生成する戻り値の関数を、`n: Integer{v | v < limit}` を受ける位置へ渡しても、元の `n: Integer{v | 0 < v}` の要求は消えない。limit は前の値のスロットであり、`v < limit` だけから `0 < v` は導けない |
| `partial stored in reference still defaults its argument` | `Le.lean` の `TypeArgsLe.invariant_cons`・`TelLe.param` と `E_Partial` | E0474。choose の T は List の基の型。部分適用を `Reference.new` へパイプで保存し、読み出した関数へ [] を渡した結果を head に渡すことはできない |

Lean の源は `source(xs: nonemptyType Integer) -> Result[nonemptyType Integer, String]`、mapError は標準と同じ型の利用者関数、非空の受け手は needs である。Rust の受理行も同じ source の型と本体を使い、標準の Result.mapError と NonEmptyList.head で対応する呼び出しを行う。Lean の証明書なしの #guard が受理する入力であり、新しく受理させる別の形を行として足していない。

逆変の行を作る途中、期待する関数の結果型へ非空を明示すると、既存の固定した層から型引数を決める例外が働き、T が篩付きになることを確認した。その形を基の型の既定の探りには使わず、最終の逆変の行では戻り値の T は基の型のまま、別の引数 n の篩の含意を検査する形にした。受理の行へ期待を変える処置は行っていない。

### 11.3 修正前後の確認

追加した受理行の最初の実行（本番の修正前）:

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::inferred_type_arguments_follow_result_variance
pipe partial preserves a nonempty result before try: [Diagnostic { ... code: Some(E0474), message: "the refinement condition is not satisfied", ... }]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 2.38s
```

二つ目の源から印のある呼び出しを除くだけの版も、同じ受理行が E0474 となった。上記の Flow の自己参照の辺まで直した後は、受理2行と名前への束縛の既存行が通ることを確認した。最終の表は拒否2行の診断と基の型まで含めて成功した（以下の完全名の実行）。調査用の出力は全て削除した。

完全名の存在は、次のコマンドの --list で、成功の実行とは分けて確認した。

```text
cargo test -p benitoite --lib --test declarations --test desugar_export --test stdlib_doc_examples --test refinement_domains --test runtime_builtins -- --list
typeck::tests::refinement::inferred_type_arguments_follow_result_variance: test
batch3::export_batch4_checked_lists: test
o142_nonempty_list_is_usable: test
```

この一覧には、初回の完了条件の全標準本体の4件・variance・declarations・runtime_builtins の2件・文書の例の完全名も存在した。

### 11.4 交換の header の確認

`batch3::export_batch4_checked_lists` が書き出した `target/formal-batch3/g3/corpus.json` を読み、3定義が全て inScope で、次の4位置の型が `refined`、基が List、述語が `0 < listLength(var 0)` であることを Python の assert で照合した。古い出力を成功の証拠にせず、今回の完全名と全件の成功後に読み直した。

```text
nonempty: surface.header.ret.data.args.0 = List refined by 0 < listLength(var 0)
mapped: surface.header.params.0 = List refined by 0 < listLength(var 0)
mapped: surface.header.ret = List refined by 0 < listLength(var 0)
nonemptySummary: surface.header.params.0 = List refined by 0 < listLength(var 0)
header checks: 4/4 passed; definitions: 3/3 inScope
```

`git show B_WORK:crates/benitoite/tests/desugar_export/batch4/checked-lists.bnt` と手元の入力をバイトで比較し、一致した。入力の SHA-256 は `d737f12a883cbbcc86e0b394cb9254d9baac63c0fc5b3c96cdd57165d6ef6ef8` である。既存の部分適用の名前への束縛の行も、B_WORK の入力と ArgumentShape::Base の期待がそのまま含まれていることを比較した。

### 11.5 最終の検査のコマンドと出力

初回の完了条件も再確認した。以下は各コマンドを実際に実行した出力の行である。秒数はコマンドの外側の時間である。build・clippy・fmt の後、最後に lib 全件を一度実行した。

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.35s
exit=0; elapsed=7.29s
```

```text
cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.38s
exit=0; elapsed=0.5s
```

```text
cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.06s
exit=0; elapsed=0.2s
```

```text
cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.10s
exit=0; elapsed=0.21s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::variance::inferred_variances_verify
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 0.07s
exit=0; elapsed=0.2s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::inferred_type_arguments_follow_result_variance
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2144 filtered out; finished in 2.88s
exit=0; elapsed=3.02s
```

```text
cargo test -p benitoite --test declarations -- --exact checked_lists_hide_representation_and_bind_indices_to_their_list
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.92s
exit=0; elapsed=1.07s
```

```text
cargo test -p benitoite --test refinement_domains -- --exact o142_nonempty_list_is_usable
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 48 filtered out; finished in 1.49s
exit=0; elapsed=1.64s
```

```text
cargo test -p benitoite --test runtime_builtins -- --exact checked_lists_preserve_inputs_and_error_boundaries
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 0.29s
exit=0; elapsed=0.44s
```

```text
cargo test -p benitoite --test runtime_builtins -- --exact checked_lists_share_elements_and_map_effects_in_order
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 0.23s
exit=0; elapsed=0.37s
```

```text
cargo test -p benitoite --test stdlib_doc_examples -- --exact standard_doc_examples_behave_as_written
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.38s
exit=0; elapsed=1.49s
```

```text
cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch4_checked_lists
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.96s
exit=0; elapsed=1.11s
```

```text
env BENITOITE_GOLDEN_FILTER=test/opaque-wrapper cargo test -p benitoite --test golden -- --exact golden_suite --nocapture
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.68s
BENITOITE_GOLDEN_FILTER="test/opaque-wrapper"
golden: 2 cases; differential (golden run and bench): 0 matched
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.29s
exit=0; elapsed=1.95s
```

```text
cargo test -p benitoite --test refinement_domains
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.90s
exit=0; elapsed=8.03s
```

```text
cargo test -p benitoite --test desugar_export
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 27.97s
exit=0; elapsed=28.12s
```

```text
cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 34.19s
exit=0; elapsed=34.35s
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.66s
exit=0; elapsed=15.82s
```

```text
cargo fmt --all -- --check

exit=0; elapsed=8.33s
```

```text
cargo test -p benitoite --lib
Finished `test` profile [unoptimized + debuginfo] target(s) in 6.44s
test result: FAILED. 2106 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 114.01s
exit=101; elapsed=121.76s
```

最終の lib は全2145件、2106件成功・6件失敗・既存の除外33件で、初回と基準の R40.10 の件数を維持した。6件は全て **sandbox の既知の失敗** である。原因の出力は `Operation not permitted (os error 1)` または `PermissionDenied` であり、今回の交換試験の失敗は解消した。6件を除いて再実行する処置は行っていない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

最終の lib 全件でも次の行が成功し、追加の拒否の行の型引数を確認する表の実行部まで含めて通った。

```text
test typeck::tests::refinement::inferred_type_arguments_follow_result_variance ... ok
```

### 11.6 test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   公開の型検査の入口で、パイプで直ちに適用する部分適用の結果の非空を保つこと、名前や Reference を通す関数では基の型を選ぶこと、生成する戻り値の負の位置の既定と、引数の篩の含意の検査を保つことを守る。型引数の選択は既存の型検査の出力で確認する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   即時適用の印を失う、早く型が分かる穴の自己参照の辺を循環に戻す、印をパイプの左辺や名前に束縛した部分適用にまで付ける、戻り値の負の位置を既定の根拠から外す、引数の篩の検査を落とす、といった退行で失敗する。受理行は本番の変更前に E0474 で失敗した。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の (d) の表の部分適用の行は、名前に束縛して後で使う場合だけだった。パイプで直ちに適用する場合と、生成する戻り値の関数・Reference へ保存した関数の区別を同じ表に加えた。新しいテスト関数・準備の処理は足していない。既存の交換試験は、型検査・書き出し・実際の標準のソース・差分実行までをつなぐ別の契約であり、入力と期待を変更せずに再利用した。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。印は実際のパイプの型推論に必要な内部の情報であり、テストから設定するものではない。既存の型検査の入口と出力を使い、公開 API・試験専用のフラグを加えていない。

既存の行を消さず、期待を変更せず、ignore を追加していない。今回の表の最終の局所実行は約3秒であり、大きな入れ子・長いリスト・10秒を超える新しい試験を足していない。gc-stress の構成ごとに大きさを変える必要のある入力も増やしていない。

### 11.7 差分の照合と完了条件

共通の指示10のコマンドを B_WORK からの全差分で再実行した。

```sh
git diff 6dbaf0cf99a373753a2f4ed19eee51d3224199a1 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了状態1である。`git diff --check B_WORK` は終了0であった。調査用の eprintln!・出力の行は残していない。穴の自己参照から省くのは同じ層の型引数を決めるための候補の辺だけであり、Flow・含意の義務・部分適用の写しの検査は残した。評価の失敗・含意の失敗を成功へ置き換えていない。

今回の差分の行数: 本番 Rust の3ファイルは72行追加・28行削除、試験の表は73行追加・0行削除である。初回からの合計では、本番 Rust は同じ72行追加・28行削除、標準の本体・文書は22行追加・23行削除、Rust の試験は247行追加・8行削除、golden の期待は1行追加・1行削除、生成物は11行追加・14行削除である（本書を除く）。

| 完了条件 | 続き1での結果 |
|---|---|
| 全標準本体の共通4件 | 各完全名で1件成功 |
| 文書の例と Show | 完全名で1件成功 |
| 等値の真偽・鍵の順・表示 | golden の2入力成功。初回の表示だけの変更を維持 |
| O142 の (a)〜(f) と拒否の対照・P3 | 完全名と refinement_domains の全件で成功 |
| 構成子・欄の名前の消失 | declarations の完全名で成功。Checked* の入力・期待を維持 |
| 別名の型引数の共変性 | variance の完全名で成功。opaque の2件も維持 |
| 空の Error、共有、map の順・回数・効果・失敗 | 既存の runtime_builtins の2完全名で成功 |
| 未変更の交換入力と篩を保つ header | `batch3::export_batch4_checked_lists` の完全名で成功。全件も68件成功・既存の1件除外。3定義の4位置の篩を確認 |
| 続き1の受理2行・既存の名前への束縛・逆変と Reference の拒否 | (d) の表の完全名と最終の lib 全件で成功。受理の2行は Refined、既存行と拒否の2行は Base を確認 |
| build・clippy・fmt、最後の lib 全件 | 前3件は終了0。lib は2106件成功・6件の sandbox の既知の失敗・既存の33件除外 |

初回の第7節・第10節の停止は解消した。初回の記録は経緯として残す。追加で必要になった solve.rs の変更は印だけの状態を許す内部の debug_assert の追随であり、検査の義務を省く変更ではない。標準のソースと生成物は初回から変えていないため、gen_skill は初回の生成の結果を用いた。

work は引き続き取りまとめが実施する。sandbox の外での HTTP の6件を含む work と取り込みは取りまとめへ渡す。Lean のビルド・長い検査・性能測定・git の書き込み操作は行っていない。20分を超えたコマンドは無い。
