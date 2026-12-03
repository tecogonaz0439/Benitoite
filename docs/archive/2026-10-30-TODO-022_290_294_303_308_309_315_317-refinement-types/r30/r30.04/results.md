# R30.04 実装結果

2026-11-17。実装担当は Codex。作業の基準（B_WORK）は `bf321f8789e576d08bd5b09a51a84034c4020519`、開始時の HEAD も同じであり、開始時の差分は無かった。git の書き込み操作は行っていない。以下のコマンドは `<repo>` を作業ディレクトリとして実行した。Cargo は `rtk proxy` を経由し、引数を変えずに実行した。

## 実装した内容

`RunInput` に必須の `PathEnv` を追加した。`run_input` は入口のファイルを canonicalize した親を root とし、引数の作業ディレクトリと HOME も実行前に一度 canonicalize して `PathEnv::new` へ渡す。従来の `RunInput.working_directory` の値は変えず、σ の cwd に解決済みの語を保存する。work・tmp・secrets は全て `None` とした。

HOME の未設定・非 UTF-8 は `InvalidInput`、存在しない対象・リンク先の解決失敗は元の `std::io::Error` として返す。解決後のパスが非 UTF-8、または範囲の正規の語へ変換できない場合も `InvalidInput` として返す。代用値は設けていない。新しい診断 R0302 は使用していない。

`IoServices.path_env` の署名は signatures.md 第5節どおりである。IoView・FixedIo・ReferenceIo は保持した RunInput の欄を返し、参照インタプリタの Io と試験の Environment は基になる実装へ委譲する。試験だけの2種類の TestIo にも固定の PathEnv を保持させた。σ の読み口では current_dir・HOME・リンクを読み直さない。既存の明示的な環境変数取得の振る舞いは変えていない。

## 変更ファイル

次の60ファイルを変更した。この表以外に本記録 `r30/r30.04/results.md` を新規作成した。明記した読み口の追加以外は、RunInput の欄の追加に伴う構築の追随であり、既存試験の入力と期待値を変更していない。試験の PathEnv は固定の絶対パス `/scripts`・`/work`・`/home` を `PathEnv::new` へ渡して作る。

| ファイル | 変更の理由 |
|---|---|
| `crates/benitoite/src/builtins/funcs/fixed_io.rs` | 受け取った RunInput.path_env を返す。既存試験の RunInput を追随。 |
| `crates/benitoite/src/builtins/funcs/mod.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/builtins/funcs/process/external_tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/builtins/funcs/process/tests.rs` | Environment の読み口の委譲と既存 RunInput の追随。 |
| `crates/benitoite/src/builtins/funcs/runtime_test_support.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/builtins/funcs/samples.rs` | 試験の TestIo に固定 PathEnv を保持し、その参照を返す。 |
| `crates/benitoite/src/builtins/iface.rs` | 固定署名どおり IoServices.path_env を追加。 |
| `crates/benitoite/src/bytecode/codegen/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/external/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/ir/decision/block_tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/ir/desugar/die_tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/refinterp/convert.rs` | 試験の TestIo に固定 PathEnv を保持し、その参照を返す。 |
| `crates/benitoite/src/refinterp/exit_report_tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/refinterp/resources.rs` | 基になる IoServices.path_env をそのまま返す。既存試験の RunInput を追随。 |
| `crates/benitoite/src/refinterp/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/runtime/assert/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/runtime/io/http/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/runtime/io/services.rs` | RunInput.path_env の追加と IoView の読み口。 |
| `crates/benitoite/src/runtime/run.rs` | root・cwd・home の一度の解決と PathEnv 構築、失敗の伝達、完了条件の2試験、既存 RunInput の追随。 |
| `crates/benitoite/src/runtime/sched/parts/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/builder_tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/dispatch.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/dispatch/cell/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/dispatch/collections.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/dispatch/handlers/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/dispatch/lazy/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/dispatch/numeric.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/dispatch/resource/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/dispatch/tasks/io/output_tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/dispatch/tasks/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/dispatch/traits/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/exit_report_tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/miri_tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/state.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/src/vm/tests.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/call_allocations.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/coverage_export.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/desugar_export/batch3.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/golden/differential.rs` | ReferenceIo が受け取った RunInput.path_env を返す。 |
| `crates/benitoite/tests/io_modes.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/l10_console_clock_process.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/l13_external_commands.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/l21_json.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/l23_csv.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/l24_time.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/l30_http_server.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/l31_http_serve_and_helpers.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/l32_http_client.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/named_arguments.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/network_faults.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/open_062.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/open_062_http.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/property_library.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/random_programs.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/runtime_builtins.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/vm_handlers.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/vm_handlers/blocks.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/vm_handlers/local_builders.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/vm_lazy.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |
| `crates/benitoite/tests/vm_reference_cells.rs` | 既存の RunInput の生成式に固定の path_env を明記。意味の変更はない。 |

本番の Rust は追加52行・削除1行、試験の Rust は追加959行・削除0行である。本番の変更は run_input とその非公開の補助、RunInput の欄、IoServices の署名と本番の3実装である。試験数は2件増やした。既存試験の削除、ignore の追加、期待値の緩和は行っていない。

## 完了条件

### 指定された完全名の実行

済み。`cargo test -p benitoite --lib -- --exact runtime::run::tests::path_env_is_fixed_once_from_entry`（終了0、外側 6.28 秒）。

```text
test runtime::run::tests::path_env_is_fixed_once_from_entry ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2002 filtered out; finished in 0.04s
```

済み。`cargo test -p benitoite --lib -- --exact runtime::run::tests::path_env_leaves_work_tmp_secrets_unbound`（終了0、外側 0.15 秒）。

```text
test runtime::run::tests::path_env_leaves_work_tmp_secrets_unbound ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2002 filtered out; finished in 0.00s
```

`path_env_is_fixed_once_from_entry` は同じ公開境界の試験で、次の行を実行する。Lean の判定を写した表ではなく、D53・D54・D58 の実行入力の契約を検査する表である。

| 行 | 入力と確かめる結果 |
|---|---|
| valid | 通常の入口とシンボリックリンクの入口を比較。root は解決後の入口の親、cwd は渡したリンクの解決先、home は HOME のリンクの解決先。EntrySpec.root は別の親に設定し、祖先の package.bnt に不正な内容を置いても root の決定に使わない。解決後に3つのリンクを付け替え、FixedIo と IoView の σ が変わらないことも確認。 |
| unset | 子プロセスの HOME を除き、InvalidInput を返す。 |
| missing-directory | HOME に存在しない対象を渡し、NotFound を返す。 |
| non-utf8 | HOME に不正な UTF-8 を渡し、InvalidInput を返す。 |
| dangling-link | HOME を存在しない対象へのリンクとし、NotFound を返す。 |

`path_env_leaves_work_tmp_secrets_unbound` は本物の `run_input` が返す σ で work・tmp・secrets が全て `None` であることを確かめる。

### RunInput の全生成箇所

済み。次の grep の全行を読み、構造体の宣言と戻り型を除いた全生成式に `path_env` があることを確認した。全ターゲットのビルドも終了0である。

```sh
git grep -n 'RunInput {' -- crates/benitoite/src
git grep -n 'RunInput {' -- crates/benitoite
```

| 対象 | grep の行数 | 構造体の宣言を除いた行数 | 戻り型の宣言も除いた生成式 | path_env を書いていない生成式 |
|---|---:|---:|---:|---:|
| src | 46 | 45 | 43 | 0 |
| クレート全体 | 75 | 74 | 71 | 0 |

数え方の補足: units.md の「クレート全体74箇所」は、実際には生成式71箇所と `fn input() -> RunInput {` の3行を含む。戻り型の行に新しい欄を書く必要はない。`git grep -n 'impl.*IoServices for' -- crates/benitoite` は7件であり、src の6件に統合試験 `tests/golden/differential.rs` の1件を含む。7件全てに読み口を実装した。

### 祖先探索・root の上書きの追加なし

済み。指定の src はクレートの src を指すため、リポジトリの根から次を実行した。

```sh
git grep -n 'ancestor\|--root' -- crates/benitoite/src/runtime crates/benitoite/src/cli
```

出力0行、終了1（該当なし）。同じ対象の基準コミットからの差分の追加行も照合し、`ancestor`・`--root` の新しい行は0行であった。

## 局所の検査

途中の `cargo test -p benitoite --lib runtime::run` は、修正後に次の結果となった（終了0）。

```text
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 1983 filtered out; finished in 0.64s
```

最後の局所の検査は次の順で実行した。lib 全件と io_modes はそれぞれ一度だけ実行した。

| コマンド | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | 15.81 秒 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.68s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 18.95 秒 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.78s` |
| `cargo fmt --all -- --check` | 0 | 3.67 秒 | `検査の出力なし（rtk の案内を除く）` |
| `cargo test -p benitoite --lib` | 101 | 92.48 秒 | `Finished `test` profile [unoptimized + debuginfo] target(s) in 0.16s / test result: FAILED. 1964 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 92.21s` |
| `cargo test -p benitoite --test io_modes` | 101 | 2.5 秒 | `Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s / test result: FAILED. 12 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.49s` |

### sandbox の既知の失敗: lib の6件

lib 全件で失敗したのは、依頼文で指定された次の6件だけである。全てソケットの操作が `Operation not permitted (os error 1)` で拒否されている。これら以外に失敗は無い。33件の ignore は既存の指定によるものである。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

### sandbox で今回確認した失敗: io_modes の1件

`io_modes::concurrent_send_in_operations_keep_each_endpoint_and_result` は、`tests/io_modes.rs:460` の `TcpListener::bind(("127.0.0.1", 0))` で失敗した。処理系の実行と RunInput の構築より前に生じている。この行は変更していない。依頼文に列挙された lib の既知6件とは別の失敗として記録する。

```text
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
test result: FAILED. 12 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.49s
```

sandbox 外でのこの1件の実行は未実施であり、取りまとめへ申し送る。試験の削除・除外・ignore の追加は行っていない。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

回答: 公開の run_input が返す実行入力について、入口の親・作業ディレクトリ・HOME から基準を一度だけ解決し、不正な HOME を拒否する契約と、未供給の work・tmp・secrets を None に保つ契約を守る。IoView と FixedIo が保存した σ を返すことも、リンクの付け替え後の値で確かめる。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

回答: EntrySpec.root や祖先の package.bnt を root に使う、リンク解決前の語を保持する、cwd と root を取り違える、読み口で HOME を再解決する、HOME の失敗を代用値で通す、work・tmp・secrets に暗黙の値を入れる、といった退行で失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

回答: 従来の runtime::run の試験は出力・終了状態・panic・テスト入口を対象とし、実行入力に σ が無かった。PathEnv 自体の試験は OS の入口・リンク・HOME からの構築に届かない。新しい契約の持ち主である公開の run_input に2件を置き、正例と拒否例は1件の表へまとめた。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

回答: 要しない。公開範囲、実行用フラグ、注入用の本番引数は追加していない。子プロセスの環境だけを変更し、親の大域の環境は変更しない。既存の TestIo と本物の IoView を使用した。

新しい試験は完全名での実行時にそれぞれ0.04秒・0.00秒で終わり、10秒を超えない。深い入れ子や長いリストは追加していないため、長い試験への分類と gc-stress の縮小は不要である。既存試験の監査・削除は行っていない。

## 作業末の grep（共通の指示9）

次の指定コマンドを実行し、該当した253行を順序と重複を保って全て写す。全行が試験モジュールまたは試験専用ファイルの中であり、本番の行は0行である。固定したパスの構築に加えた unwrap は、構築の失敗を試験の失敗にするために使う。新しい数値の as 変換と expect は無い。

```sh
git diff bf321f8789e576d08bd5b09a51a84034c4020519 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```diff
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                    crate::types::scope::Path::parse("/scripts").unwrap(),
+                    crate::types::scope::Path::parse("/work").unwrap(),
+                    crate::types::scope::Path::parse("/home").unwrap(),
+                .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+                        crate::types::scope::Path::parse("/scripts").unwrap(),
+                        crate::types::scope::Path::parse("/work").unwrap(),
+                        crate::types::scope::Path::parse("/home").unwrap(),
+                    .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                    crate::types::scope::Path::parse("/scripts").unwrap(),
+                    crate::types::scope::Path::parse("/work").unwrap(),
+                    crate::types::scope::Path::parse("/home").unwrap(),
+                .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                        crate::types::scope::Path::parse("/scripts").unwrap(),
+                        crate::types::scope::Path::parse("/work").unwrap(),
+                        crate::types::scope::Path::parse("/home").unwrap(),
+                    .unwrap(),
+                        crate::types::scope::Path::parse("/scripts").unwrap(),
+                        crate::types::scope::Path::parse("/work").unwrap(),
+                        crate::types::scope::Path::parse("/home").unwrap(),
+                    .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+                    crate::types::scope::Path::parse("/scripts").unwrap(),
+                    crate::types::scope::Path::parse("/work").unwrap(),
+                    crate::types::scope::Path::parse("/home").unwrap(),
+                .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+            let input = result.unwrap();
+                .unwrap()
+                .unwrap()
+                crate::types::scope::Path::parse(base.join(name).to_str().unwrap()).unwrap()
+            let direct = run_input(&direct_entry, Vec::new(), base.join("cwd")).unwrap();
+                std::fs::remove_file(base.join(link)).unwrap();
+                symlink(base.join("other"), base.join(link)).unwrap();
+            std::fs::remove_file("entry.bnt").unwrap();
+            symlink(base.join("other/main.bnt"), "entry.bnt").unwrap();
+                std::fs::canonicalize("entry.bnt").unwrap(),
+                std::fs::canonicalize(std::env::var_os("HOME").unwrap()).unwrap(),
+                std::fs::create_dir(base.join(name)).unwrap();
+            std::fs::write(base.join("scripts/main.bnt"), "").unwrap();
+            std::fs::write(base.join("other/main.bnt"), "").unwrap();
+            std::fs::write(base.join("package.bnt"), "invalid package contents").unwrap();
+            symlink(base.join("scripts/main.bnt"), base.join("cwd/entry.bnt")).unwrap();
+            symlink(base.join("cwd"), base.join("cwd-link")).unwrap();
+            symlink(base.join("home"), base.join("home-link")).unwrap();
+            let mut command = std::process::Command::new(std::env::current_exe().unwrap());
+                    std::fs::remove_file(base.join("home-link")).unwrap();
+                    symlink(base.join("absent"), base.join("home-link")).unwrap();
+            let output = command.output().unwrap();
+        std::fs::write(&path, "").unwrap();
+        let input = run_input(&entry, Vec::new(), fixture.0.clone()).unwrap();
+                    Ok(()) => return Self(std::fs::canonicalize(path).unwrap()),
+                    crate::types::scope::Path::parse("/scripts").unwrap(),
+                    crate::types::scope::Path::parse("/work").unwrap(),
+                    crate::types::scope::Path::parse("/home").unwrap(),
+                .unwrap(),
+                    crate::types::scope::Path::parse("/scripts").unwrap(),
+                    crate::types::scope::Path::parse("/work").unwrap(),
+                    crate::types::scope::Path::parse("/home").unwrap(),
+                .unwrap(),
+                    crate::types::scope::Path::parse("/scripts").unwrap(),
+                    crate::types::scope::Path::parse("/work").unwrap(),
+                    crate::types::scope::Path::parse("/home").unwrap(),
+                .unwrap(),
+                    crate::types::scope::Path::parse("/scripts").unwrap(),
+                    crate::types::scope::Path::parse("/work").unwrap(),
+                    crate::types::scope::Path::parse("/home").unwrap(),
+                .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+                    crate::types::scope::Path::parse("/scripts").unwrap(),
+                    crate::types::scope::Path::parse("/work").unwrap(),
+                    crate::types::scope::Path::parse("/home").unwrap(),
+                .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+                            crate::types::scope::Path::parse("/scripts").unwrap(),
+                            crate::types::scope::Path::parse("/work").unwrap(),
+                            crate::types::scope::Path::parse("/home").unwrap(),
+                        .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
+            crate::types::scope::Path::parse("/scripts").unwrap(),
+            crate::types::scope::Path::parse("/work").unwrap(),
+            crate::types::scope::Path::parse("/home").unwrap(),
+        .unwrap(),
+                crate::types::scope::Path::parse("/scripts").unwrap(),
+                crate::types::scope::Path::parse("/work").unwrap(),
+                crate::types::scope::Path::parse("/home").unwrap(),
+            .unwrap(),
```

## 途中で生じた失敗と処置

- 最初のビルドでは、InvalidScope が std::error::Error を実装していないため、std::io::Error::new の引数として渡せず E0277 となった。固定署名と InvalidScope を変更せず、失敗専用の非公開の補助で InvalidInput と文言へ変換した。最終のビルドと clippy は通過した。
- 最初の追加試験では、非 UTF-8 の HOME とその解決先を別々に確かめるために非 UTF-8 名のディレクトリを作ろうとし、sandbox に PermissionDenied で拒否された。HOME 自体の非 UTF-8 はファイル作成不要の環境変数で検査し、解決の失敗は存在しない対象へのリンクで検査する準備へ直した。解決後の実在する非 UTF-8 パスの実地検査は未実施である。本番では to_str の失敗を InvalidInput として返す。
- 最初の clippy では、refinterp/resources.rs の試験の固定値の構築に加えた unwrap が4箇所報告された。AGENTS.md が許す試験内に限り、理由のコメントと clippy::unwrap_used の許可を追加した。
- fmt の整形を適用し、最終の fmt --check と git diff --check を通した。

## 計画からのずれと申し送り

実装の範囲・固定署名・受理の規則に変更は無い。RunInput の生成式71箇所、試験専用の TestIo の構築15箇所、IoServices の実装7件を更新した。RunInput の欄の追随以外の理由で、単位の対象外のファイルを変更していない。依頼文に写された共通の指示と units.md の対象節に、実装方針を変える食い違いは見つからなかった。上記の74行の内訳と、統合試験を含む実装数は計数上の補足である。

Lean の定義の変更・不一致は無く、当該単位が名指しする Lean ファイルも無い。この単位では範囲の解決・所属判定を実行へ追加していないため、途中の未実装形に対する新しい停止経路は必要にならなかった。

作業末の check.sh --level work、独立レビュー、取り込みの受け入れは取りまとめの担当であり、本担当は未実施である。取りまとめは sandbox 外で io_modes の上記1件も確認する必要がある。lib の HTTP 6件は依頼文どおり sandbox の既知の失敗として引き継ぐ。いずれのコマンドも20分を超えていない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base bf321f8789e576d08bd5b09a51a84034c4020519`）を走らせ、終了 0、外側 544 秒だった。担当の環境で落ちた `io_modes` の `concurrent_send_in_operations_keep_each_endpoint_and_result` と、lib の `runtime::io::http::tests` の 6 件も、ここで成功した。

申し送り: `run_input` は HOME を必須として読むので、HOME の無い環境では `~`・`{home}` を使わないプログラムも実行できない。DET-R11 は「必要な基準」の未束縛だけを拒否とする。扱いは、詳細の処置（RV-R30-plan の処置）で判断として立て、必要なら後の単位で直す。
