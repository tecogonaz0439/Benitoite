# R30.17c 実装結果

2026-11-18。実装担当: Codex。作業ディレクトリは `<repo>`、ブランチは `m014/r30.17c`、基準 B_WORK は `5dee0b5b64d31ff9184682cd13e6b7d8f169da2a` である。git の書き込み操作とネットワークへの接続は行っていない。依頼の写しと units.md の当該節の間に、実装を左右する食い違いはなかった。D09・O074 の従前の制限は、依頼と units.md にある設計者の決定（2026-11-18）の範囲で変更した。

## 変更と判断

| ファイル（リポジトリの根から） | 内容と理由 |
|---|---|
| `crates/benitoite/src/typeck/calls.rs` | 呼び出しを保留する記録の `RangeCallInfo` に、その式の根に対する結果の期待型を箱に入れて保存する。注釈・return の `expected_destinations` と、引数位置の `expected_value_type` を既存の根の番号で引く。引数から集めた候補を優先し、欠けた位置だけを結果から補う。未解決の入力が範囲を持ちうる間は解決を待つ。 |
| `crates/benitoite/src/typeck/scoped_calls.rs` | `expected_result_ranges` を追加する。宣言の結果型と期待型を対応させ、型の範囲添字だけを集める。起点付き・secrets・呼び出し元の範囲変数は同じ `RangeIndex` のまま保つ。篩の述語と潜在効果からは候補を作らない。 |
| `crates/benitoite/src/typeck/scoped_calls_tests.rs` | 完了条件の `range_parameter_from_expected_result_type` を追加する。型検査の入力・診断・具体化した範囲の列を16行で確かめる。 |
| `crates/benitoite/tests/scoped_calls/at_instantiation.rs` | 既存の共有入力の表へ `expected-result` の行を足す。`checkUnder` の witness を外し、二つの結果の注釈から `/a/**`・`/b/**` を選ぶ。同じ動的 pattern `/**` と対象 `/a/x` に対して `ok|static-index` を要求する。既存の5行は保つ。 |
| `crates/benitoite/tests/scoped_calls/at.rs` | 既存の `at_static_index_follows_caller_instantiation` で、元の caller 行に加えて新しい行を実行する。共通の実行器が VM の Direct・Request の両方を確かめる。 |
| 本ファイル | 完了条件と局所検査の証拠、試験の関門、申し送りを記録する。 |

触るファイルの追加はない。固定署名・標準の組み込みの署名・Lean・VM の呼び出しの規約は変えていない。新しい誤りの構成子、`#[cfg(test)]` で後の単位まで置く本番の項目、`#[allow(dead_code)]` はない。

範囲の選択は、既存の `collect_user_ranges` の解決の時点で行う。`ready` と実際の解決は同じ候補の収集を使い、具体化の前に `RangeSignature::admits_indices`、その後に `instantiate_indices_user` を通す。結果からの候補が競合した場合、添字の番号が宣言の外の場合、種類・被覆が許されない場合は、既存の範囲の診断 E0519 で断る。結果の期待もない範囲を Top で補う処理はない。明記された Top の期待だけは具体化の候補である。

三相の解き方は変えていない。期待型から読むのは範囲の添字だけであり、元の結果の篩の層や値の事実は複製しない。結果の `{p | false}` を E0474 で断る行で P3 を確かめる。引数と結果の期待が食い違う行は、入力から選んだ `/a/**` を記録したまま既存の E0401 で断る。単一対象の組み込みの `symbolic_ranges`・`Deferred`、効果・許容効果から範囲を選ばない規則は変えていない。

再帰する `calls::generate` の既存の宣言の取得を `#[inline(never)]` の `range_call_info` へ出し、期待型の複製もその中へ置いた。追加した型の走査は Vec の反復で行う。入力を待つ走査は、結果から補う必要がある場合だけ行い、引数から全て決まる従来の呼び出しでは実行しない。

Lean の対応は `Surface/Syntax.lean` の `funName`、`Surface/CheckArguments.lean` の `head` の `.funName`、`rangesFit`・`functionRangeTel`、`Surface/CheckInfer.lean` の `headInfo` と呼び出しの導出である。処理系で選んだ範囲は、Lean で明示の具体化として持たせる範囲に当たる。Lean の規則の変更は不要である。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 型検査の公開境界で、結果の期待から範囲を決める三つの位置、入力の優先、効果から決めない制限、元の篩の義務の保存を守る。既存の実行の表への追加は、選んだ具体化が At の静的添字に届き、実際の成功・拒否を変えることを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 期待型の保存漏れ、根の番号の取り違え、引数から選んだ範囲の上書き、未解決の引数を待たない選択、効果や篩の取り込み、起点や secrets の消失で失敗する。実行の行は、範囲を最初の具体化や Top に固定すると二番目の `static-index` が失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 従前は入力に witness が必要であり、結果の期待だけから選ぶ呼び出しを E0519 で断っていた。主となる16行は一つの型検査の試験にまとめた。実行では既存の共有入力・実行器に一行を足し、型検査だけでは届かない隠れた範囲引数から At までの接続を守る。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。通常の Benitoite のソースを型検査・脱糖・検証・コード生成・VM、既存の共有入力を参照インタプリタへ渡す。本番の API の公開範囲を広げていない。

既存の試験を削除・ignore・縮小していない。新しい深い入れ子・長いリストの試験はない。型検査の表は約1.3秒、追加行を含む caller は約0.3秒であり、10秒を超える長い試験には該当しない。

## 完了条件の行

`typeck::scoped_calls_tests::range_parameter_from_expected_result_type` の行は次のとおりである。各行のソースのコメントに Lean の対応する定義名を記した。

| 行 | 期待 |
|---|---|
| annotation | 結果の束縛の注釈から `/a/**` を選び受理 |
| return | return の期待型から `/a/**` を選び受理 |
| argument | 引数位置の期待型から `/a/**` を選び受理 |
| based | `{root}/a/**` を保持して受理 |
| secrets | `{secrets}` を保持して受理 |
| explicit top | 明記された Top で受理 |
| mixed input and result | 入力から R、結果から未決定の S を選び受理 |
| no expectation | E0519 |
| allowed effect only | E0519 |
| input agrees with expectation | 受理、記録した列は `/a/**` |
| input conflicts with expectation | E0401、記録した列は `/a/**` |
| deferred input wins | 内側の呼び出しの結果を待って受理、列は `/a/**` |
| deferred input conflict | 内側の結果を待って E0401、列は `/a/**` |
| declared effect only | E0519 |
| latent result effect | E0519 |
| result refinement remains an obligation | E0474 |

追加した `expected-result` の実行の行は、通常のソースから `/a/**` と `/b/**` を選び、VM の両方式と参照インタプリタで `ok|static-index` になることを要求する。

## 実装前の再現と途中の検査

初期の8行の表を本番の変更前に実行し、最初の annotation の行が E0519 で失敗することを確かめた。

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::range_parameter_from_expected_result_type
```

```text
        code: Some(
            E0519,
        ),
        message: "effect `checkUnder` is not covered by one surrounding atom (notCovered)",
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2084 filtered out; finished in 0.12s
```

本番の変更後、同じ8行の表は `test result: ok. 1 passed; 0 failed` で通った。最終の16行と個別試験の完全な出力行は後掲する。

開発中の入力優先の試験では、`Scope.PathIn["/a/**"]` を返す関数の呼び出しへ `Scope.PathIn` の束縛の注釈を付ける案も試した。この形は結果と呼び出しの変数を結ぶ既存の等しい型の制約により、E0401（expected `/a/**`, found Top）になった。範囲の選択を変えても結果の拡大を受ける規則にはならないため、本単位ではこの等しさの規則を変更していない。最終の入力優先の行は、同じ範囲の受理と、互いに覆わない範囲の拒否を組にし、受理・拒否の両方で記録した列が入力の `/a/**` であることを確かめる。既存の試験の期待を変更したものではない。

## 計画からのずれと申し送り

- 指定の触るファイルの範囲で実装した。結果型の候補の収集は `scoped_calls.rs`、既存の期待型の取得と保留・具体化は `calls.rs` が受け持つ。
- 作業末の `scripts/check.sh --level work` は依頼の補足どおり未実施であり、取りまとめの担当である。共通の第7.2節にある work の集合を、この記録の局所検査で実行済みとはしない。
- lib 全件の失敗0は sandbox の外での確認が残る。担当環境の HTTP の6件は、実際の失敗の名前と PermissionDenied の出力を後掲して「sandbox の既知の失敗」と分ける。
- 形式化・物理 GC・確保・根・障壁・epoch の扱いは変更していない。`lake build`・`check-formal.sh`・`check-heap.sh`・性能の測定は本単位では未実施である。
- D09・O074 の決定の本文や利用者向けの案内の更新は、この単位の触るファイルに含まれないため行っていない。結果の期待からの具体化と、残した「効果から逆算しない」制限を取りまとめで反映する必要がある。
- 一つのコマンドの20分超過、見込み上端の2倍の超過、固定署名を変える必要、三相や P3 を変える必要は生じなかった。

## 個別実行と局所の検査の出力

環境変数 `CARGO_NET_OFFLINE=true` を指定し、`rtk proxy` 経由で以下の Cargo のコマンドを実行した。各コマンドに20分の上限を設けた。時間は外側の壁時計の秒数である。コード変更後の最後の局所検査は、ビルド・clippy・fmt、完全名の試験、lib 全件、scoped_calls 全件の順で行った。最後に Lean の定義名を試験のコメントと照合して訂正し、fmt も再確認した。コメントの訂正による試験入力・期待・本番の振る舞いの変更はない。

### lib-intermediate

```sh
cargo test -p benitoite --lib
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: FAILED. 2046 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 99.58s
```

結果: **sandbox の既知の失敗**。終了状態 `101`、外側 99.72 秒。

### build

```sh
cargo build -p benitoite --all-targets
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 30.25s
```

結果: **済み**。終了状態 `0`、外側 30.33 秒。

### clippy

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.72s
```

結果: **済み**。終了状態 `0`、外側 8.84 秒。

### fmt

```sh
cargo fmt --all -- --check
```

出力は空である。

結果: **済み**。終了状態 `0`、外側 3.74 秒。

### expected-final

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::range_parameter_from_expected_result_type
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.15s
test typeck::scoped_calls_tests::range_parameter_from_expected_result_type ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2084 filtered out; finished in 1.35s
```

結果: **済み**。終了状態 `0`、外側 2.81 秒。

### caller-final

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_static_index_follows_caller_instantiation
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test at_static_index_follows_caller_instantiation ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 53 filtered out; finished in 0.27s
```

結果: **済み**。終了状態 `0`、外側 1.35 秒。

### parameters-final

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_static_index_follows_each_range_parameter
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test at_static_index_follows_each_range_parameter ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 53 filtered out; finished in 0.12s
```

結果: **済み**。終了状態 `0`、外側 0.25 秒。

### closures-final

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_static_index_in_reversed_closures
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test at_static_index_in_reversed_closures ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 53 filtered out; finished in 0.12s
```

結果: **済み**。終了状態 `0`、外側 0.25 秒。

### resume-final

```sh
cargo test -p benitoite --test vm_handlers -- --exact at_static_index_across_resume
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test at_static_index_across_resume ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.15s
```

結果: **済み**。終了状態 `0`、外側 1.2 秒。

### method-final

```sh
cargo test -p benitoite --test vm_handlers -- --exact at_static_index_in_method
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test at_static_index_in_method ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.12s
```

結果: **済み**。終了状態 `0`、外側 0.25 秒。

### reference-final

```sh
cargo test -p benitoite --lib -- --exact refinterp::tests::at_static_index_matches_vm
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test refinterp::tests::at_static_index_matches_vm ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2084 filtered out; finished in 1.27s
```

結果: **済み**。終了状態 `0`、外側 1.37 秒。

### lib-final

```sh
cargo test -p benitoite --lib
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: FAILED. 2046 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 99.13s
```

結果: **sandbox の既知の失敗**。終了状態 `101`、外側 99.28 秒。

### scoped-final

```sh
cargo test -p benitoite --test scoped_calls
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 54 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.15s
```

結果: **済み**。終了状態 `0`、外側 4.3 秒。

### fmt-final

```sh
cargo fmt --all -- --check
```

出力は空である。

結果: **済み**。終了状態 `0`、外側 3.64 秒。

## sandbox の既知の失敗とスタックの確認

途中・最後の lib 全件はいずれも成功2046件・失敗6件・既存の ignore 33件だった。失敗は次の6件だけであり、変更に起因する失敗はなかった。「lib の全件の失敗0」は担当環境で達成済みとはしない。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

失敗の出力にあるソケット操作の拒否は次の二種類である。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

取りまとめが sandbox の外で同じ lib 全件を実行し、失敗0を確かめる必要がある。

`pipeline::tests::stages_fit_the_measured_stack_*` の最後の出力は次のとおりである。実行対象5件は成功し、従前から長い試験である5件は既定の lib 全件では ignore である。本単位で ignore の属性を足したり、スタックを拡大したりしていない。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
```

## 共通の指示9の grep

```sh
git diff 5dee0b5b64d31ff9184682cd13e6b7d8f169da2a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```diff
+                        PathPattern::parse("/a/**").unwrap()
```

該当は1行である。`src/typeck/scoped_calls_tests.rs` の試験のモジュールの中で、独立の期待値のパターンを作る行だけである。本番のコードの該当は0行であり、本番の例外の理由は不要である。`git diff --check` も終了0で通った。

## 差分の量と試験の整理

本番の Rust は追加181行・削除29行（差し引き +152行）、試験の Rust は追加254行・削除1行（差し引き +253行）である。試験の削除1行は、共有の表の要素数を5から6へ変えた置き換えであり、行の削除ではない。既存の5行と期待を残し、新しい行を足した。削除した試験、削除の候補にした試験、試験専用の本番の差し込み口はない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。期待型は範囲の候補を読むためだけに使い（`expected_result_ranges` が篩の層を剥がして範囲の添字だけを写す）、出どころの篩の層には入れない。効果からは範囲を逆算しない。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base 5dee0b5b64d31ff9184682cd13e6b7d8f169da2a`）を走らせ、終了 0、外側 586 秒だった。群 B のレビューの処置の確認（`reviews/RV-R30.B.md` の末尾）は条件付き可で、新しい所見 N1（外側の呼び出し先の範囲変数を期待型から写しうる）と N2（パイプ・`try`・ラムダの内側の At の値の射影）は R30.17d で扱う。
