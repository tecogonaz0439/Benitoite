# R40.01b の実装の結果

最新の追随の結果は第11節「続き4」、本体の完了の結果は第10節「続き3」である。取りまとめが改訂した完了範囲で実装と検査を終えた。第1〜9節の停止・未完・確認待ちは、それぞれの試行時点の記録として残す。

2026-11-20。作業木は `<repo>`、B_WORK と確認した HEAD はともに `bc9892e7f35b8fc3852b3dc958f1cc9c158a1c9b` である。git の書き込み操作は行っていない。

**R40.01b は未完である。** 依頼文で指定された停止条件を再現した。`List.length` の結果を精密にする一行だけで、局所束縛を挟む `lengthMapLocalJson` と同じ入力を処理系が受理する。Lean の期待は `#guard rejected lengthMapLocalJson` である。Range の実装へ進まず、一行の試行変更も元に戻した。引き渡す処理系の受理の範囲は B_WORK と同じである。

## 1. 変更したファイルと試行の範囲

| ファイル | 最終状態と理由 |
|---|---|
| `r40/r40.01b/results.md`（本書） | 新規。停止条件、同じ入力、復元の確認、局所検査を記録した |
| `crates/benitoite/src/prelude/stdlib/List.bnt` | 試行で `length` の宣言一行だけを変更した後、元に戻した。最終差分なし |
| `crates/benitoite/src/prelude/stdlib/Range.bnt`、Rust のソースと試験、生成物 | 変更なし。P1 の不一致を見つけた時点で実装を停止した |

単位の触るファイルの外の追随はない。新しいテスト、既存の期待の変更、標準の本体の注釈の追加もない。`gen_skill` は未実施であり、最終状態では標準のソースの差分もない。

`private/AGENTS.md` はこの作業木にはなかった。units.md の当該節と依頼文の写しに、今回の範囲に関わる食い違いは見つからなかった。了承前とする古い補足は、後続の補足に従って適用していない。detail.md 第7節の A1b に従い案 (i) を試行した。標準の表・検査器・公開 API の変更を独自に追加していない。

## 2. 停止条件の再現

試行した差分は次の一行だけである。Range の変更を加える前に、R40.08 からの申し送りを既存の試験で調べた。

```diff
 @builtin("List.length")
-public function length[T](xs: List[T]) -> Integer
+public function length[T](xs: List[T]) -> Integer{r | r = List.length(xs)}
```

入力は `crates/benitoite/tests/refinement_domains.rs` の `list_map_filter_precise_results` の末尾の行であり、既存の拒否の期待をそのまま使った。

```benitoite
function probe(xs: List[Integer], f: function(value: Integer) -> Integer) -> Integer{v | v = List.length(xs)}
  bind m: List[Integer]{v | List.length(v) = List.length(xs)} <- List.map(xs: xs, f: f)
  bind n: Integer{v | v = List.length(m)} <- List.length(xs: m)
  return n
end function
```

実行したコマンド（試行変更あり）:

```sh
cargo test -p benitoite --test refinement_domains -- --exact list_map_filter_precise_results
```

終了101。ビルド10.28秒、試験0.63秒。出力の該当行:

```text
running 1 test
test list_map_filter_precise_results ... FAILED
List map filter/P3 row18 length of a local map cannot relate to xs: expected E0474
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.63s
```

`run_rows_with` の拒否の分岐で、エラー診断の先頭を取り出せずに失敗した。処理系の不具合の診断を拒否の期待に含めることは、同じ補助の前段の検査が禁止している。この失敗は sandbox の既知の失敗ではない。

### Lean の同じ入力と期待

`formal/Benitoite/Exchange/UserRefinedEntryExamples.lean:32` の `lengthMapLocalJson` を JSON として読み、利用者の header と body を照合した。引数は `xs` と `f`、戻り値は `v = L(xs)`、第一の bind は `L(m) = L(xs)` を明示して `List.map(xs, f)` を受け、第二の bind は `n = L(m)` を明示して `List.length(m)` を受け、最後に `n` を返す。上の BNT 入力と同じ形である。

同ファイルの実入口の呼び出しと期待は次のとおりである。Lean は依頼どおり実行していない。ここでの Lean の判断は、この作業木の `#guard` の字面を根拠とする。

```lean
-- UserRefinedEntryExamples.lean:116–121
private def rejected (text : String) : Bool :=
  match prepared text with
  | .error _ => false
  | .ok p => ready p && match CheckAccept.checkProgramAccepted p.input p.accept p.materials.program with
    | .error (.typing e) => e.kind == .rejected
    | _ => false

-- UserRefinedEntryExamples.lean:224–225
#guard rejected lengthMapJson
#guard rejected lengthMapLocalJson
```

`rejected` は、復号・準備の失敗や unknown を成功扱いせず、実入口の型付けの拒否を要求する。核の型付けだけを根拠にした受理ではない。

| 同じ入力 | 処理系（試行変更あり） | Lean の `#guard` | 判定 |
|---|---|---|---|
| `lengthMapLocalJson` と同じ二つの注釈付き局所束縛 | エラー診断なし。既存の `Expect::Reject(E0474)` が失敗 | `rejected lengthMapLocalJson` | P1 不一致。停止 |
| 非値の `List.map` を直接 `List.length` に渡す直前の行 | 試験はこの行を通過した（E0474 の期待） | `rejected lengthMapJson` | 試行の一括実行内では一致。独立の完全名による実行ではない |

### 試行変更の復元と完全名の存在・成功の確認

試行の一行はパッチで元に戻した。git の reset 等は使用していない。

存在の確認:

```sh
cargo test -p benitoite --test refinement_domains -- --list
```

終了0。出力:

```text
list_map_filter_precise_results: test
48 tests, 0 benchmarks
```

成功の確認（復元後）:

```sh
cargo test -p benitoite --test refinement_domains -- --exact list_map_filter_precise_results
```

終了0。出力:

```text
test list_map_filter_precise_results ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.59s
```

この成功は基準版の拒否が戻ったことの確認であり、R40.01b の完了条件の成功ではない。

## 3. 完了条件の状況

| 完了条件 | 状況・実行したコマンドと出力 |
|---|---|
| 三つの record の篩、三つの検査関数の Lean の本体の写し | 未実施。List の宣言の試行だけで停止した |
| `typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` の完全名による確認 | 未実施。変更後の標準のソースは作成していない |
| `ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` の完全名による確認 | 未実施。同上 |
| `resolve::tests::all_stdlib_sources_resolve` の完全名による確認 | 未実施。同上 |
| `pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` の完全名による確認 | 未実施。同上 |
| `stdlib_doc_examples` の Range の文書の例 | 未実施 |
| `refinement_domains` の Range の受理・拒否の行、本体の写しの行、R40-L.01c・.13b・.13d の入力の写し | 未実施。行を足す前に停止した |
| 既存の Range の値・Show の維持 | 未実施 |
| `desugar_export` の全件と `export_interval_identity`・`export_interval_manifest`・`batch3::export_batch4_checked_lists` の完全名 | 未実施 |
| `declarations::checked_lists_hide_representation_and_bind_indices_to_their_list` の既存の `[E0340]` の維持 | 未実施。宣言も期待も変更していない |
| `inferred_variances_verify` の完全名 | 未実施。opaque を変更していない |
| checks.md 第10節の行17（Set の要素として length の結果を渡す） | 未実施 |
| 同行18（List.length の非値・局所の対照） | 第2節の既存の完全名で実行し、局所の形が P1 不一致。期待を変更せず停止した |
| `List.length` を `List.map` の関数の値として渡す形 | 未実施。停止後に受理の試行を追加していない |
| `gen_skill` の再生成 | 未実施。標準のソースの最終差分なし |
| `check.sh --level work` | 取りまとめが実施する指定。本担当では未実施 |

全ての完了条件が満たされたとは報告しない。下の lib 全件は復元後の基準版に対する一括検査であり、上の変更後のソースに対する `--exact` の確認を代用しない。

## 4. 局所の検査（復元後の基準版）

全てのコマンドに20分の上限を設けて順番に実行した。lib 全件はこの局所検査の最後に一度だけ実行した。上限を超えたコマンドはない。

| コマンド | 結果・出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0、19.39秒。下記の完了行 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0、9.93秒。下記の完了行 |
| `cargo fmt --all -- --check` | 終了0、3.74秒。出力なし。修正不要 |
| `cargo test -p benitoite --lib` | 終了101、112.75秒。2101成功・6失敗・33無視。失敗は全て sandbox の既知の HTTP の6件 |

build と clippy の出力（この順）:

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.26s
Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.77s
```

lib 全件の集計:

```text
test result: FAILED. 2101 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 111.30s
```

失敗の完全名は次の6件だけであった。いずれもソケットの操作が `Operation not permitted`（os error 1）で拒否される **sandbox の既知の失敗** である。第2節の P1 の不一致とは分けて扱う。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

共通の指示9の四件は、復元後の lib 全件の中では次の成功行があった。変更後の標準のソースでの完全名の確認は、上表のとおり未実施である。

```text
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
test ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names ... ok
test resolve::tests::all_stdlib_sources_resolve ... ok
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
```

## 5. test-audit の作成時の関門

新しいテストは追加していない。既存の表の行を、期待を変更せずに再利用した。四つの問いと今回の答えは次のとおりである。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 精密な List の結果から長さの事実を使う入力について、処理系が Lean の実入口より広く受理しないという P1 を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** `List.length` の結果を精密にしたとき、局所の変数を挟んだ形だけが処理系で受理となる変更で失敗する。今回、一行の試行変更でその失敗を確かめた。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の `list_map_filter_precise_results` が、実際の標準のソースを読む pipeline の境界で捕まえた。したがって重複する試験を追加していない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の入力と検査の入口だけで再現した。

本番のコードとテストの最終の行数の増減は、いずれも追加0・削除0である。試験の削除、ignore の追加、拒否の行の削減はしていない。

## 6. 共通の指示10の grep

復元後に、次を実行した（実行時は `rtk proxy` を付けて git の生の出力を渡した）。

```sh
git diff bc9892e7f35b8fc3852b3dc958f1cc9c158a1c9b -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

該当行0、grep の終了1。ソースの最終差分も0なので、事実・義務を落とす追加行はない。試行の一行にもこれらの記法はない。

## 7. 計画からのずれと取りまとめへの申し送り

- 計画した宣言・本体・新しい試験の実装には進めなかった。依頼文の「処理系が受理するなら、受理を広げた変更を足さずに止めて、入力と両方の判断を報告する」に該当したためである。型検査器や Lean の拒否の期待は変更していない。不一致の原因はこの単位では分析・修正していない。
- 再開前に、`lengthMapLocalJson` の処理系と Lean の実入口の不一致を取りまとめで扱う必要がある。入力と現在の双方の判断は第2節に固定した。`List.length` を通常の型のままにして、A1b の本体の義務を回避する実装はしていない。
- R40.07 の申し送りについて、`git grep -n -E 'tailAppendLocal|tail_append_local|tailAppendValue|tail_append_value' -- formal` は該当なしであった。関連名を広げた検索では `UserRefinedEntryExamples.lean` の `tailAppendJson` と `tailAppendBaseJson` があるが、いずれも `List.tail(List.append(xs, 1))` という非値の形であり、`bind a <- List.append(xs, 1)` の後の `List.tail(a)` ではない。**Lean に同じ入力なし**。この単位では直していない。
- R40.36 と一回で取り込む条件は未達である。本書だけを実装完了の成果として扱わず、R40.01b の再開時に停止条件と残りの完了条件を引き継ぐ。

## 8. 続き1（2026-11-20、交換の証明書が空のため停止）

### 8.1 取りまとめの判断と今回の結果

**前回の局所束縛の受理そのものを停止理由とする判断は、今回の指示によって解消した。一方、実際の交換の書き出しは `logicCertificates: []` であり、今回指定された新しい停止条件に当たる。R40.01b は引き続き未完である。**

読み取り専用の Lean の作業木を `<lean-repo>` とする。その HEAD は指示された `4ac109f13a02c0b07f3599de4da9c4fcb9790859` と一致した。`<lean-repo>` の `r40/r40-l.11e/results.md` と `formal/Benitoite/Exchange/UserRefinedEntryExamples.lean` を読んだ。ファイルの変更や Lean の実行はしていない。

同じ入力について、証明書なしの `#guard rejected lengthMapLocalJson`（240行）と、証明書付きの `#guard accepted lengthMapLocalCertJson`（242行）を確認した。後者の証明書は `path: [0,0,1,1,1,0]`・`index: 0`、`actions: []` である。前提を12回 consume し、否定した等号を cases で分け、各枝で三つの不等式を係数1で combine する。係数が全て0、上限が -1 となる結果を `closeLinear 7` で閉じ、`n = L(m)` と `L(m) = L(xs)` から return の `n = L(xs)` を示す。

処理系の `List.length` に第2節と同じ精密な結果の一行を再度入れた。その状態で、第2節の入力 A を実際の交換の書き出し口へ渡した。型検査のエラー件数は0で、検査済みの program が得られた。ところが、書き出した証明書の表は空である。取りまとめの「載らない場合は止めて報告する」に従い、Range の宣言・本体や既存の試験の期待を変える前に停止した。

### 8.2 実際に使った書き出しと保存した JSON

`tests/desugar_export.rs` の import の後に、一時的な `export_length_map_local_return_certificate` を追加した。断片を [export-probe.rs](export-probe.rs) に保存した。この断片は同ファイルの既存の import・補助・子モジュールを使うものであり、単独の Rust のクレートではない。

試行の手順は次のとおりである。

1. `pipeline::check_text` に入力 A を渡し、エラー件数0と program の存在を確認する。
2. `named::Export::new()`・`named::Export::push(...)` を呼ぶ。ここで実際の `pipeline::desugar_checked`、`exchange::named_program_parts`、組込みの表、標準の宣言、metadata の追加を通す。標準の写しや Lean の入力の写しを代用しない。
3. 書き出した `input`・`builtins`・`stdlib` と `exchange::operators()` を一つの文書にまとめ、既存の `exchange::to_vec(exchange::Document::Corpus, ...)` でシリアライズする。
4. そのバイト列を指定の JSON へ保存し、同じバイト列を JSON として読んで `input.logicCertificates` を調べる。証明書が空なら失敗とする。

保存した文書は [length-map-local-export.json](length-map-local-export.json) である。**Lean からの証明書の転記や、出力の書き換えはしていない。**

| 保存物 | 大きさ | SHA-256 |
|---|---:|---|
| `length-map-local-export.json` | 108,608バイト | `be4dde55295646ef49b163c57fcb54c13427ccd55e718726dab1fc3c18451c1d` |
| `export-probe.rs` | 1,834バイト | `739318d60f79f57fb4a7ca0d489d8e2071c29fbd895781f9ad619db9c2a3052d` |

JSON の確認結果:

```text
input.excluded = []
input.definitions の名前 = ["probe (fn:43)"]
input.logicCertificates = []
```

関数を対象外へ逃がして空の出力にしたのではなく、型検査を通った probe を定義として書き出した状態で、証明書の表だけが空である。Lean の鍵 `[0,0,1,1,1,0]` に対応する return の証明書を含め、どの位置の証明書も存在しない。

### 8.3 コマンドと出力

書き出しの実行（試行の精密な List.length と一時的な試験あり）:

```sh
BENITOITE_DESUGAR_DIFF_DIR=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40.01b \
  cargo test -p benitoite --test desugar_export -- --exact export_length_map_local_return_certificate --nocapture
```

終了101。ビルド7.19秒、試験0.41秒。出力の該当行（作業木のパスを `<repo>` に置換）:

```text
running 1 test
length-map-local export: <repo>/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40.01b/length-map-local-export.json
logicCertificates: []
return certificate is missing
test export_length_map_local_return_certificate ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 69 filtered out; finished in 0.41s
```

型検査の件数のアサーションと program の取り出し、脱糖、表の書き出し、JSON の保存は全て通過し、最後の証明書の非空の確認で失敗した。sandbox の既知の失敗ではない。

存在の確認は、試行の一時的な試験がある状態で別に実行した。

```sh
cargo test -p benitoite --test desugar_export -- --list
```

終了0。出力:

```text
export_length_map_local_return_certificate: test
70 tests, 0 benchmarks
```

一時的な試験と List.length の一行を元に戻した後、第2節と同じ既存の完全名を再確認した。

```sh
cargo test -p benitoite --test refinement_domains -- --exact list_map_filter_precise_results
```

終了0。出力:

```text
test list_map_filter_precise_results ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.65s
```

残りの完了条件、gen_skill、build・clippy・fmt・lib 全件は今回の続きでは未実施である。第4節の局所検査は、今回も同じソースへ復元した基準版の前回の実行であり、証明書の問題を修正した後の検査の代用にはしない。20分を超えたコマンドはない。

### 8.4 証明書が無い実装上の根拠

`tests/desugar_export/named.rs` の `Export::push`（540行から）は検査済みの型と AST・IR から交換の入力を組み立てるが、解き手の証明書を `logicCertificates` へ追加する処理はない。`tests/desugar_export/exchange.rs:92` からの `exchange_fields` は、Corpus の input に同欄が無い場合、`insert(name, json!([]))` で空配列を足す。実際の出力はこの読みと一致する。

また、既存の `tests/desugar_export.rs:1819` からの `export_refined_comparisons_match_lean_json` は、`expected = lean_user_refined_json("clampRefinedJson")` にある証明書を明示的に入力へ入れる試験である。同試験が通ることは、解き手の証明書が自動で書き出されることの証拠にはならない。今回の出力に、この試験と同じ転記を加えて通す修正はしていない。

### 8.5 test-audit の四つの問いと最終差分

一時的な書き出し試験の四つの問いへの答えを記す。問いの全文は第5節にある。

1. 守る契約は、受理した局所の長さの推移について、Lean の実入口の再検査に必要な return の証明書が実際の交換文書に載ることである。
2. 解き手が受理しても、交換時に証明書を移さない退行・未接続があれば失敗する。今回その失敗を実際の出力で確かめた。
3. 既存の比較の交換試験は手書きの証明書を入力へ追加するため、自動の書き出しの欠落を捕まえない。今回は既存の `named::Export` と serializer をそのまま使い、その境界で確認した。
4. 本番の API・フラグ・差し込み口の追加は要しない。一時的な試験を既存の統合試験に置くだけで再現した。

一時的な試験は本文の試験ソースから取り除き、再現用の断片として保存した。処理系の実装と既存の試験の期待の最終差分は0である。処理系が受理する形を増やした状態や、失敗する新しい試験を残していない。今回追加・更新したものは、次の三つだけである。

- 本書の「続き1」。
- `length-map-local-export.json`（実際の交換の出力）。
- `export-probe.rs`（一時的に追加して使った試験の断片）。

復元後の `git diff --exit-code -- crates/benitoite/src crates/benitoite/tests crates/benitoite/examples crates/benitoite/skill` は出力なし、終了0であった。共通の指示10のコマンドも同じ B_WORK で再実行し、該当行0、grep の終了1であった。最終の追加行に、事実・義務を捨てるものはない。

### 8.6 取りまとめへの申し送り

残る問題は、**この作業木の交換の書き出しに解き手の証明書を出力する処理がない**ことである。証明書の書き出しと位置の対応を接続する作業を、取りまとめで扱う必要がある。今回の指示は証明書が無ければ停止することを明示しているため、この単位で書き出し側の本体を変更していない。

Range の三つの宣言と本体、Range の行、行17、List.length を関数の値として渡す対照、指定された全ての完了条件は未完のままである。局所束縛の行の期待を受理へ変える許可は得たが、今回の証明書の確認を先に行って停止したため、まだ変更していない。

R40-L.11e の `tailAppendLocalCertJson` も読んだが、その入力 B と処理系の R40.07 の行は、注釈の有無と Some の腕の書き方が異なる。同じ入力を既に突き合わせたとは報告しない（R40-L.11e の記録のとおり）。Lean の作業木のファイルは引き続き読み取り専用で扱った。


## 9. 続き2（2026-11-20）

### 9.1 実装と今回の P1 の扱い

取りまとめの指示に従い、証明書の交換の書き出しは R50 に申し送り、この単位では変更していない。`List.length` の精密な結果を入れ直し、局所束縛の行の期待を受理に変更した。コメントは Lean の `lengthMapLocalCertJson`（証明書付きの受理）と `lengthMapLocalJson`（証明書なしの拒否）を名指しし、処理系の交換が証明書を載せないことを明記した。前回保存した JSON と export-probe.rs はそのまま残した。

三つの Checked* の宣言を signatures.md 第1.1節の形にした。欄の順、名前、opaque は変えていない。三つの検査関数は R40-L.01a2 の結果の第4節の本体をそのまま移した。各関数の定義を記録から抽出して比較し、三つともバイト単位で一致した。`Refinement.check` の Error の腕は、比較の範囲外の失敗と同じ構成子・同じ引数を返す。比較・List.get・Refinement.check のどの枝も削っていない。

Lean の接続は、`StandardModelDeclarations.lean` の b016・b020・b025 が `StandardSafe.Checks.Kind.row` の本体を参照し、公開名の `PublicNames` が Range.checkInteger・checkLength・checkIndex を同じ行へ対応させること、List.length の p262 の署名が `StandardListLengthResponse.signature`（r = L(xs)）を使うことを読んだ。核の型付けだけを実入口の受理の根拠にはしていない。

### 9.2 内部の return の証明書

既存の観測口はある。`TypeckOutput.refine_obligations`、既存の試験の補助 `outcome_with`、`refine_query::value_query` を使い、同じ probe の return の実際の義務を取り出した。`proof::decide` は `Decision::Proved` と空でない CertificateTree を返した。その証明書を、同じ前提・結論で `proof::kernel::check_certificate` に渡して成功を確認した。本番の差し込み口やフラグは追加していない。

試験名は `typeck::tests::refinement::list_length_signature_and_local_return_certificate` である。この一件で、実際の標準宣言の List.length の結果の述語も `StandardListLengthResponse.predicate (.var 0) (.var 1)` と構造で一致することを確かめた。

### 9.3 変更したファイル

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Range.bnt` | import、三つの欄の篩、三つの本体 |
| `crates/benitoite/src/prelude/stdlib/List.bnt` | length の結果の一行 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 宣言案だけでなく実際の標準の三つの record・欄の観測を Lean と照合。List.length の署名と return の証明書の検査 |
| `crates/benitoite/tests/refinement_domains.rs` | 許可された行18の期待とコメント、List.length の位置の表、Range の入力の検討と整数の値・Show の試験 |
| `crates/benitoite/tests/desugar_export/interval.rs` | length の精密化に伴う除外定義数の追随（21→26）。除外一覧の一行追加は確認待ち |
| `crates/benitoite/skill/references/stdlib/List.md`・`Range.md` | gen_skill による再生成。手で変更していない |
| 本書 | 続き2の記録 |

`tests/declarations.rs` と `tests/stdlib_doc_examples.rs` は変更していない。文書の例の数も変えていない。標準の本体の注釈を追加して篩を忘れる追随は不要だった。型検査器の本体・公開 API・skip_provenance は変更していない。

### 9.4 完全名の存在と成功の確認

存在は lib と各統合ターゲットの `-- --list`、成功は `-- --exact` の別の実行で確かめた。下表のコマンドは全て `cargo test -p benitoite` の後へ指定した引数である。出力欄は実際の `test result` の行である。

| コマンドの引数 | 出力・状況 |
|---|---|
| `--lib -- --exact typeck::tests::refinement::range_checked_records_match_lean_predicates` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2140 filtered out; finished in 0.70s`（終了0） |
| `--lib -- --exact typeck::tests::refinement::list_length_signature_and_local_return_certificate` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2140 filtered out; finished in 0.13s`（終了0） |
| `--lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2140 filtered out; finished in 0.34s`（終了0） |
| `--lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2140 filtered out; finished in 0.38s`（終了0） |
| `--lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2140 filtered out; finished in 0.06s`（終了0） |
| `--lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2140 filtered out; finished in 0.10s`（終了0） |
| `--lib -- --exact typeck::tests::variance::inferred_variances_verify` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2140 filtered out; finished in 0.07s`（終了0） |
| `--test refinement_domains -- --exact list_map_filter_precise_results` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 49 filtered out; finished in 0.65s`（終了0） |
| `--test refinement_domains -- --exact list_length_precise_result_positions` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 49 filtered out; finished in 0.25s`（終了0） |
| `--test declarations -- --exact checked_lists_hide_representation_and_bind_indices_to_their_list` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.89s`（終了0） |
| `--test stdlib_doc_examples -- --exact standard_doc_examples_behave_as_written` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.48s`（終了0） |
| `--test runtime_builtins -- --exact checked_lists_preserve_inputs_and_error_boundaries` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.28s`（終了0） |
| `--test runtime_builtins -- --exact checked_lists_share_elements_and_map_effects_in_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out; finished in 0.26s`（終了0） |
| `--test checked_args -- --exact range_checked_integer_hides_all_representation_operations` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 10 filtered out; finished in 0.27s`（終了0） |
| `--test desugar_export -- --exact export_interval_identity` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 6.05s`（終了0） |
| `--test desugar_export -- --exact export_interval_manifest` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 68 filtered out; finished in 10.91s`（終了101） |

上表の records の後、欄の観測の metadata の照合を追加し、同じ完全名を再実行して1件成功した。その他の最終の追加検査と、確認待ちの項目は下に追記する。

### 9.5 交換の manifest の増分の対照

精密な List.length で最初の全件は `67 passed; 1 failed; 1 ignored` となった。失敗は `export_interval_manifest` の除外定義数の固定値で、実際が26、期待が21であった。件数の追随が許可された範囲かを確かめるため、Range の変更はそのままに List.length だけを旧宣言へ一時的に戻し、同じ完全名を実行した。旧期待で `ok. 1 passed`（10.33秒）となり、その後は精密な宣言へ確実に戻した。git の書き込み操作は使っていない。

前後の manifest の集合差は次の五件だけである。減った除外はない。

| 入力 | 増えた定義 | 理由 |
|---|---|---|
| random-0.bnt | .formalPatternLists | outsideDependentFunction |
| random-0.bnt | .formalPatternNested | outsideDependentFunction |
| random-965.bnt | .formalPatternLists | outsideDependentFunction |
| random-965.bnt | .formalPatternNested | outsideDependentFunction |
| testdata/packages/json-wasm-same | .length | outsideDependentFunction |

件数を26へ追随させた後、全件を再実行した。残る失敗は、同じ試験が保持する json-wasm-same の除外一覧に `.length / outsideDependentFunction` が増えることだった。単に件数を増やして全て成功したとは報告しない。既存の一覧の期待を変える許可は別に質問し、回答待ちとしている。書き出し側の判定は変えていない。

### 9.6 欄の事実の完了範囲の確認待ち

実際の三つの標準の record の全体の述語と欄の観測は、record_refinements の表に Lean と同じ形で記録される。これを既存の range_checked_records_match_lean_predicates の表へ追加し、完全名の実行が成功した。

一方、同じモジュールの欄の自動取得関数を実際に呼び、取り出した値を欄の観測の篩へ渡す入力は E0474 となる。現行の decls.rs は accessor の宣言の戻り値を基の型に保ち、観測は別の表へ記録する。型検査でこの表を自動取得関数の呼び出しの結果へ足す接続がない。この事実は、公開の射影の精密化が R40.12 の範囲であることと、今回の「欄の取り出しの事実」の完了範囲を区別して扱う必要があるため、取りまとめへ確認した。

提案した試験の失敗を、受理の規則を追加して通すことも、承諾なく Narrow へ変えることもしていない。この入力の不一致は処理系が狭い方向であり、証明書があっても Lean が断る形を処理系だけが受理したものではない。

### 9.7 追加の確認と test-audit

次の実行は成功した。

```text
cargo test -p benitoite --lib -- typeck::tests::refinement
test result: ok. 130 passed; 0 failed; 0 ignored; 0 measured; 2011 filtered out; finished in 15.81s

cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch4_checked_lists
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 1.44s

cargo test -p benitoite --test refinement_domains -- --exact range_integer_boundaries_and_error_show_are_preserved
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 50 filtered out; finished in 0.33s

cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_checked_records_match_lean_predicates
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2140 filtered out; finished in 1.73s
```

今回の test-audit の四つの問いと答えは次のとおりである。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** Checked* の実宣言と欄の観測が Lean の契約と一致し、List.length の宣言の関係を実際の解き手が内部の証明書で示すことを守る。表層の行は、List.length の結果を引数・Set の要素に渡す受理と、契約を越える主張の拒否を守る。整数 Range の実行試験は、比較の順と Refinement.check を足した後も成功の両端・InvalidBounds の優先・OutOfRange の値と Show を保つことを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 宣言の篩の向きや連言の入れ子の誤り、生成した事実と実際の宣言のずれ、局所束縛で長さの関係を失う変更、証明書を作れないのに受理する変更、InvalidBounds の優先や比較の端点を変える本体の変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 宣言案の既存の試験へ、実際の標準の宣言との照合を追加した。既存の局所の行は期待だけを許可に従って変更し、重ねて同じ受理試験を作っていない。証明書の試験は、この受理が証明書付きであることを既存の観測口で確認する。実行は既存の run_refinement を共有し、LengthError・IndexError は既存の runtime_builtins の境界の試験をそのまま使った。欄の事実を利用する試験の範囲は9.6節のとおり確認待ちであり、通過したとは扱わない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。型検査の既存の出力、解き手と内部の検査器の既存の入口、pipeline・VM の実行をそのまま使った。

新しい深い入れ子・長いリストの入力はない。整数 Range の実行試験は、既存の補助の stress=true と VM の Direct・Request の両方式で0.33秒だった。10秒を超える新しい一件の試験はない。

### 9.8 途中の失敗を修正した範囲

実際の標準の record を調べる試験の最初の実行は、利用者の入力に Range の import が無く、標準の束縛が見つからずに失敗した。import を足し、実際の表を照合する対象が読み込まれるように直した。述語の期待や本番の実装は変えていない。

List.map(xs: xss, f: List.length) の新しい拒否の行では、最初は E0474 を書いたが、map の callback の引数名 value と List.length の xs の不一致が先に診断されるため E0454 に訂正した。これは新しい試験の入力の読みを直したもので、既存の試験の期待を変えたものではない。Lean の TelLe.param も名前の一致を要求する。この同形の #guard は、この作業木の R40-L.01c には見つからなかったため、実入口の guard と照合済みとは報告しない。処理系だけが受理する形ではない。

9.6節の欄の利用の試験は、新たに提案した入力の最初の拒否を、全体の篩の導入から欄の観測の等号へ絞っても E0474 だった。既存の試験の期待を書き換えて通したのではない。最後の入力とその出力は [field-facts-probe.rs](field-facts-probe.rs) と [field-facts-probe.log](field-facts-probe.log) に保存した。これを受理させる型検査器の変更は行っていない。


### 9.9 最後の局所の検査と lib 全件

局所の検査は下の順に行い、lib 全件は続き2の局所検査の最後に一度だけ実行した。build・clippy・fmt の途中の成功の後に試験を追加したため、最終のソースに対して下記を確認し直した。全てのコマンドに20分の上限を設け、超えたコマンドはない。

| コマンド | 終了・秒 | 出力の完了行 |
|---|---|---|
| `cargo build -p benitoite --all-targets` | 0・0.15秒 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0・0.38秒 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.27s`` |
| `cargo fmt --all -- --check` | 0・3.62秒 | 出力なし |
| `cargo test -p benitoite --lib` | 101・113.38秒 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.11s`` / ``test result: FAILED. 2102 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 113.18s`` |

lib 全件の失敗は第4節と同じ六つの `runtime::io::http::tests` であり、全て `Operation not permitted` の **sandbox の既知の失敗** である。新しい ignore は追加していない。

統合試験の最終の実行は次のとおりである。二つの失敗は sandbox ではなく、9.5・9.6節で確認を求めた項目である。

```text
cargo test -p benitoite --test refinement_domains
test result: FAILED. 50 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.96s
失敗: range_checked_results_retain_field_facts

cargo test -p benitoite --test desugar_export
test result: FAILED. 67 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.80s
失敗: export_interval_manifest（除外一覧の .length の一行）
```

### 9.10 完了条件の現在の判定

| 完了条件 | 現在の判定と根拠 |
|---|---|
| 三つの record の宣言と三本の本体 | 実装した。署名の欄と全体の述語は records の完全名で照合し、本体は Lean の第4節と三本とも一致 |
| 標準を All で検査する四件 | 9.4節の四つの完全名で各1件成功 |
| Range の文書の例 | standard_doc_examples_behave_as_written の完全名で1件成功。例の数は変更なし |
| Range の値と Show の維持 | checked_lists_preserve_inputs_and_error_boundaries と share_elements の既存試験、整数の両端・InvalidBounds・OutOfRange の追加試験が各1件成功 |
| Checked* の非公開の操作の E0340 | declarations と checked_args の既存の完全名が各1件成功。期待を変更していない |
| opaque の不変性 | inferred_variances_verify が1件成功 |
| checks.md 第10節の行17 | list_length_precise_result_positions と既存の inferred_type_arguments_follow_result_variance の行で成功 |
| 同行18 | list_map_filter_precise_results の完全名で1件成功。局所の形は lengthMapLocalCertJson に対応し、内部の証明書の再検査も成功。非値の形の拒否は維持 |
| List.length を map の関数値へ渡す形 | 同じ BNT の行を E0454 で拒否。名前の不一致が先に起きる。同形の Lean の #guard は発見できず、字面の照合は未完 |
| 指定の交換の三件と全件 | identity と batch4_checked_lists は各1件成功。manifest と全件は9.5節の一覧の期待の追随の確認待ち |
| Range の成功値の欄の事実を利用する行 | 9.6節の未接続を再現。表の構造の照合は成功。利用する行はE0474で失敗し、完了範囲の確認待ち |
| gen_skill | cargo run -p benitoite --example gen_skill、終了0。List.md と Range.md を生成した |
| work・Lean・長い形式化の検査 | 指定に従い未実施。取りまとめの担当 |

**全ての完了条件が満たされたとは報告しない。** 確認待ちの二点を独自に承認したり、失敗の行を消したりしていない。新たに提案した欄の試験は、未接続を示す失敗のまま作業木に残してある。

### 9.11 共通の指示10の grep と差分

続き2の最後にも、同じ B_WORK で指定の grep を実行した。該当行は次のとおりである。

```diff
+                let standard = resolved.stdlib(&format!("Benitoite.Range.{name}")).unwrap();
+                    .unwrap();
+    let binding = resolved.stdlib("Benitoite.List.length").unwrap();
+    let signature = out.decl_types.get(binding).unwrap();
+        .unwrap()
+        .unwrap();
+    let proof = crate::proof::decide::decide(&query, limit).unwrap();
+    .unwrap();
```

該当は8行で、全て試験のモジュール内である。実際の標準の束縛・表・義務・証明書が無ければ試験を失敗させる unwrap であり、事実も義務も落としていない。試験の外に該当行はない。本番の Rust の再帰の関数へ局所や欄を足していない。

確認の根拠は、最初の依頼の「単位の節の外で受理の規則を変える必要が出たら、止めて報告する」と「既存の試験の期待を変える必要が出たら止めて報告する」である。件数の固定値の追随の許可は適用したが、欄の利用の検査の完了範囲と、除外一覧への一行追加までを自動で許可されたとは扱っていない。git の書き込み操作は行っていない。

## 10. 続き3（2026-11-20）

### 10.1 取りまとめの判断と最終の変更

取りまとめは、三つの record の全体の述語と欄の観測が record_refinements の表で Lean と一致するところまでを、この単位の完了範囲と定めた。利用者が検査関数の成功値から欄を取り出し、その結果の篩の事実を使う接続は R40.12 に申し送る。これに従い、新しい range_checked_results_retain_field_facts を refinement_domains から外した。入力と診断は削除せず、下の「R40.12 への申し送り」と、保存した試験断片・ログに残した。型検査器を変えて通したものではない。

同時に、List.length の精密化による outsideDependentFunction の固定件数21→26と、export_interval_manifest の期待一覧の `.length / outsideDependentFunction` の追加は、取りまとめから明示的な許可を得た。続き3では後者の一行と、対象が五つから六つになることを説明するコメントを追加した。交換の除外の判定処理は変更していない。

続き2で実装した Range の三つの宣言・本体、List.length、内部の証明書の確認、生成物はそのままである。前回保存した length-map-local-export.json・export-probe.rs もそのまま残した。

### 10.2 R40.12 への申し送り

**成功値の欄を取り出した呼び出しの結果へ、欄の観測の篩の事実を付ける接続が要る。** 宣言と欄の観測の metadata は存在し、Lean の述語との構造の照合も成功するが、現行の自動取得関数の宣言の戻り値は基の型であり、利用者がその関係を使う下の入力は E0474 になる。今回の範囲では型検査器を変更しない。

次は、実際の Range.bnt を利用者のモジュールとして読み、同じモジュールの末尾へ追加して確かめた入力である。opaque の自動取得関数へ別のモジュールからアクセスした際の E0340 と、篩の事実が使えない E0474 を混同しないため、同じモジュールで試した。明示の known の注釈は、欄の受け手の型を篩の構文の検査時点で確定させるために置いた。

```benitoite
function probe(v: Integer) -> Unit
  match checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) ->
      bind known: CheckedInteger <- c
      bind valid: Integer{q | q = CheckedInteger.value(known)} <- CheckedInteger.value(known)
      ()
    case Result.Error(_) -> ()
  end match
end function
```

実際の診断の要点:

```text
code: E0474
message: "the refinement condition is not satisfied"
primary: CheckedInteger.value(known)（bind valid の右辺）
```

この入力を含む、外した表の全入力は [field-facts-probe.rs](field-facts-probe.rs)、今回の最後の試行の診断は [field-facts-probe.log](field-facts-probe.log) に保存済みである。Length・Index の表の行も同じ断片に残してあるが、実行は先頭の Integer の受理行で止まったので、後続の全行で E0474 を実測したとは報告しない。R40.12 では、公開射影の精密な署名とこの接続の実装に合わせ、利用者の成功値から事実を使う受理・拒否を確認する必要がある。

### 10.3 R50 への申し送り

証明書の交換の書き出しは、続き1・続き2の記録のとおり R50 に残す。今回の P1 は、同じ入力に解き手の示す含意の証明書を載せれば Lean の実入口が受理する形で確かめた。局所束縛の形の根拠は lengthMapLocalCertJson であり、処理系内部ではその return の義務の証明書の生成と検査を確認済みである。logicCertificates が空の既存の出力を、証明書付きの出力へ書き換えてはいない。

List.length の精密化によって増えた除外は次の五件である。旧宣言へ一時的に戻した対照との集合差はこの五件だけで、減った除外はない。

| 入力の名前 | 定義の名前 | 既存の除外の理由 |
|---|---|---|
| `random-0.bnt` | `.formalPatternLists` | `outsideDependentFunction` |
| `random-0.bnt` | `.formalPatternNested` | `outsideDependentFunction` |
| `random-965.bnt` | `.formalPatternLists` | `outsideDependentFunction` |
| `random-965.bnt` | `.formalPatternNested` | `outsideDependentFunction` |
| `testdata/packages/json-wasm-same` | `.length` | `outsideDependentFunction` |

固定件数は26となる。json-wasm-same の期待一覧へ追加したのは最後の `.length` の一行だけである。依存する関数型を含む材料を交換の対象へ広げる処理は、この単位では追加していない。

### 10.4 続き3の全件検査と局所検査

指定の六つのコマンドを下の順で、それぞれ一度実行した。lib 全件は局所検査の最後に一度だけ実行した。いずれも20分を超えていない。時刻の計測はコマンド全体の所要であり、出力の test result の時間は試験本体だけの所要である。

| コマンド | 終了・所要 | 出力の行 |
|---|---|---|
| `cargo test -p benitoite --test refinement_domains` | 0・8.95秒 | `test result: ok. 50 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.29s` |
| `cargo test -p benitoite --test desugar_export` | 0・18.05秒 | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.75s` |
| `cargo build -p benitoite --all-targets` | 0・0.15秒 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0・0.79秒 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.68s`` |
| `cargo fmt --all -- --check` | 0・3.80秒 | 出力なし。修正不要 |
| `cargo test -p benitoite --lib` | 101・107.90秒 | `test result: FAILED. 2102 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 107.71s` |

desugar_export の無視1件と lib の無視33件は既存の指定であり、この単位で ignore を追加していない。lib の失敗は、次の **sandbox の既知の失敗6件だけ** であった。全てソケットの操作が Operation not permitted となるもので、続き2までの統合試験の失敗とは分ける。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

失敗していた既存の交換試験については、完全名でも別に確認した。

```text
cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest
test export_interval_manifest ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 23.41s
```

完全名の存在を確かめる一覧は、9.4節の lib・各統合ターゲットの出力を使った。最終の refinement_domains は改めて一覧を取り、list_length_precise_result_positions と range_integer_boundaries_and_error_show_are_preserved の存在、および `50 tests, 0 benchmarks` を確認した。外した試験はこの50件へ含めていない。

### 10.5 改訂後の完了条件の照合

| 完了条件 | 最終の根拠 |
|---|---|
| Checked* の全体の述語と欄の観測 | range_checked_records_match_lean_predicates の実際の標準の三行で、述語・連言の入れ子・等号の向きを照合。9.7節の完全名で1件成功。最終の lib 全件でも成功 |
| 三本の検査関数の本体 | R40-L.01a2 第4節の写しと三本とも一致。比較の順と全ての失敗の腕を保持 |
| All で標準の本体を検査する四件 | 9.4節の四つの完全名でそれぞれ `test result: ok. 1 passed`。最終の lib 全件でも四件とも成功 |
| Range の文書の例 | standard_doc_examples_behave_as_written の完全名で1件成功。例の数・既存の期待を変更していない |
| RangeError・LengthError・IndexError の値と Show | 既存の checked_lists_preserve_inputs_and_error_boundaries・checked_lists_share_elements_and_map_effects_in_order と、整数の境界・誤りの優先・Show の追加試験が成功。追加試験は最終の refinement_domains 全件でも成功 |
| Checked* の非公開の操作の診断 | checked_lists_hide_representation_and_bind_indices_to_their_list と range_checked_integer_hides_all_representation_operations が完全名で成功。既存の `[E0340]` の期待を変更していない |
| opaque の不変性 | inferred_variances_verify の完全名で1件成功。最終の lib 全件でも成功 |
| 行17 | list_length_precise_result_positions の Set の要素の行、および inferred_type_arguments_follow_result_variance の既存の行が成功 |
| 行18 | 非値の引数の形の拒否を維持し、局所束縛の形は許可された受理へ変更。list_map_filter_precise_results の完全名と最終の全件が成功。内部の return の証明書の生成・検査も成功 |
| List.length を関数の値へ渡す形 | 同じ BNT の行を、callback の引数名の不一致（E0454）で拒否。最終の表の全件で成功。同形の Lean の #guard が見つからなかった点は9.8節に記録し、guard の実測と偽っていない |
| 指定の交換の三件と全件 | identity・batch4_checked_lists は9.4・9.7節で完全名が成功。manifest は10.4節の完全名で成功。続き3の全件は68成功・既存の1無視 |
| gen_skill | 続き2で終了0。以後、標準のソースを変えていない。List.md・Range.md の生成物を含めた |

取りまとめの続き3の指示に従い、R40.01b の担当範囲は完了とする。欄の事実を実際の呼び出しの結果へ付ける接続は R40.12、証明書の交換と上記の版の外の材料は R50 へ残す。これらをこの単位の未解決の受け入れ条件として残さない。R40.36 と一回で取り込む条件、work の実行と取り込みは取りまとめの担当のままである。

### 10.6 最終差分と監査

続き3で外した試験は、取りまとめの明示的な指示による範囲の変更である。既存の拒否の行や既存の試験を削ったものではなく、入力と現在の診断を10.2節に残した。既存の期待の変更は、許可された行18、固定件数、除外一覧の一行だけである。

共通の指示10の grep を同じ B_WORK で再実行し、9.11節と同じ8行だった。全て src/typeck/tests/refinement.rs の試験の中の unwrap であり、試験の外の該当行は0である。義務も事実も捨てていない。`git diff --check` も終了0であった。

最終のコードの行数は、標準の本体・宣言が追加52・削除16、Rust の試験が追加162・削除9、生成文書が追加4・削除4である。本番の Rust の処理は変更していない。gen_skill の生成物を手で変更していない。

保存した length-map-local-export.json と export-probe.rs は、続き1に記録した大きさ・SHA-256 とそれぞれ一致することを確認した。改造の文書へ手元の絶対パスを足していない。git の書き込み操作、Lean のビルド、長い形式化の検査、取りまとめが担当する work は実行していない。

## 11. 続き4（2026-11-20）

- `crates/benitoite/testdata/names/prelude_only_hidden.diag.json`：開始時の `git status` で R40.12 の差分との非重複を確認し、`BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=testdata/names/prelude_only_hidden.bnt cargo test -p benitoite --test golden -- --exact golden_suite` で一件だけ再生成（1 passed）。secondary の offset 2642→2667・2649→2674 以外の変更なし。`cargo test -p benitoite --test golden` は845入力、終了101、`test result: FAILED. 1 passed; 1 failed; 0 ignored`（95.96秒）；失敗は Operation not permitted による sandbox の既知の network/ 10入力だけで、他の期待の不一致なし。
- `crates/benitoite/tests/property_library.rs`：同じく R40.12 の差分との非重複を確認し、ordinary length observation を Accept に変更、Lean R40-L.03a の StandardListLengthResponse.signature（r = L(xs)）をコメントへ明記。`cargo test -p benitoite --test property_library` は終了0、`test result: ok. 16 passed; 0 failed; 2 ignored`（32.76秒）。記録以外の新しい差分はこの二ファイルだけで、R40.12 の既存8ファイルのハッシュは開始時と全て一致、git の書き込み操作なし。
