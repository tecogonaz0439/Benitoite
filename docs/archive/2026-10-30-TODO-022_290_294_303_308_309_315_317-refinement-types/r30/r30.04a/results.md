# R30.04a 実装結果

2026-11-17。担当は Codex。基準 B_WORK と開始時の HEAD はともに `eaedc117b66968b65e5cb249ef1ffd0f29599302`（`git log -1 --format='%H %s'` で確認）で、開始時の `git status --short` の出力は空であった。git の書き込み操作は行っていない。コマンドの作業ディレクトリは `<repo>` である。Cargo は `rtk proxy` 経由で引数を変えずに実行し、各コマンドに20分の上限を設けた。上限に達したコマンドは無い。

## 実装した内容

`PathEnv.home` と `PathEnv::new` の home 引数を `Option<Path>` にし、`lookup(Home)` は未束縛なら `None` を返す。束縛された home の語の整形式性は、従来と同じく構築時に検査する。`TargetInput::resolve` は固定署名どおり `Option<Target>` を返し、絶対形と cwd 形は `Some`、未束縛の home 形は `None` とする。範囲の式の解決と所属の判定は既存の処理を使い、未束縛を別の起点・Top・空一覧で代用しない。

`run_input` は HOME を `var_os` で一度読み、本番でも使用する非公開の `run_input_with_home` へ値を渡す。HOME が未設定・非 UTF-8、canonicalize が失敗、解決後のパスを UTF-8 の範囲の語へ変換できない場合は home を `None` にする。root・cwd の解決と変換の失敗は `std::io::Error` のまま返す。公開の署名の変更は signatures.md 第1節で指定された3箇所だけであり、第5節の `run_input` の署名は変えていない。プロセスの環境変数は書き換えていない。

## 変更ファイルと PathEnv::new の棚卸し

Rust の59ファイルを変更した。このうち主な変更は `src/types/scope/expr.rs`、その `tests.rs`、`src/runtime/run.rs` の3ファイルである。残り56ファイルについて、基準の内容と現在の内容を比較し、既存の home 引数を `Some(...)` で包む変更だけであることを確認した。新規ファイルは本記録だけである。

開始時の `git grep -n 'PathEnv::new' -- crates` は89箇所・58ファイルであった。終了時は90箇所・58ファイルであり、増えた1箇所は `home_may_be_unbound` の未束縛環境の構築である。次の一覧はその全呼び出し元と行番号である。`expr.rs` は呼び出し元ではないが、変更ファイルの一覧を兼ねて載せた。

| ファイル | 開始時の行番号 | 終了時の行番号 | 変更 |
|---|---|---|---|

| `crates/benitoite/src/builtins/funcs/fixed_io.rs` | 131 | 131 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/builtins/funcs/mod.rs` | 257 | 257 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/builtins/funcs/process/external_tests.rs` | 15 | 15 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/builtins/funcs/process/tests.rs` | 97, 162, 199 | 97, 162, 199 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/builtins/funcs/runtime_test_support.rs` | 100 | 100 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/builtins/funcs/samples.rs` | 362, 428, 521, 570 | 362, 428, 521, 570 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/bytecode/codegen/tests.rs` | 214, 1508 | 214, 1508 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/external/tests.rs` | 2395 | 2395 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/ir/decision/block_tests.rs` | 54 | 54 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/ir/desugar/die_tests.rs` | 376, 439 | 376, 439 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/refinterp/convert.rs` | 804, 838, 880, 933, 975, 1167, 1286, 1322, 1440, 1562, 1605 | 804, 838, 880, 933, 975, 1167, 1286, 1322, 1440, 1562, 1605 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/refinterp/exit_report_tests.rs` | 142, 245, 323, 447 | 142, 245, 323, 447 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/refinterp/resources.rs` | 173 | 173 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/refinterp/tests.rs` | 27, 496 | 27, 496 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/runtime/assert/tests.rs` | 79 | 79 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/runtime/io/http/tests.rs` | 1042 | 1042 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/runtime/run.rs` | 195, 899 | 203, 938 | HOME の任意化、完了条件、旧期待の変更、構築元の追随 |
| `crates/benitoite/src/runtime/sched/parts/tests.rs` | 344 | 344 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/types/scope/expr.rs` |  |  | home の型・検査・lookup と対象の解決 |
| `crates/benitoite/src/types/scope/expr/tests.rs` | 25, 465, 492 | 25, 39, 546, 573 | 新しい完了条件と固定署名への追随 |
| `crates/benitoite/src/vm/builder_tests.rs` | 358 | 358 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/dispatch.rs` | 2065, 2141 | 2065, 2141 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/dispatch/cell/tests.rs` | 26 | 26 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/dispatch/collections.rs` | 86 | 86 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/dispatch/handlers/tests.rs` | 21 | 21 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/dispatch/lazy/tests.rs` | 13 | 13 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/dispatch/numeric.rs` | 132, 390 | 132, 390 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/dispatch/resource/tests.rs` | 61 | 61 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/dispatch/tasks/io/output_tests.rs` | 33 | 33 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/dispatch/tasks/tests.rs` | 34 | 34 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/dispatch/traits/tests.rs` | 30 | 30 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/exit_report_tests.rs` | 87 | 87 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/miri_tests.rs` | 31 | 31 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/state.rs` | 538 | 538 | 既存の home 引数を Some で包む |
| `crates/benitoite/src/vm/tests.rs` | 34, 894 | 34, 894 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/call_allocations.rs` | 101 | 101 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/coverage_export.rs` | 1210 | 1210 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/desugar_export/batch3.rs` | 151 | 151 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/io_modes.rs` | 276 | 276 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/l10_console_clock_process.rs` | 65 | 65 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/l13_external_commands.rs` | 85 | 85 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/l21_json.rs` | 39 | 39 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/l23_csv.rs` | 39 | 39 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/l24_time.rs` | 39 | 39 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/l30_http_server.rs` | 73 | 73 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/l31_http_serve_and_helpers.rs` | 82 | 82 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/l32_http_client.rs` | 65 | 65 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/named_arguments.rs` | 1167 | 1167 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/network_faults.rs` | 111, 298 | 111, 298 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/open_062.rs` | 71 | 71 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/open_062_http.rs` | 145 | 145 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/property_library.rs` | 46 | 46 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/random_programs.rs` | 62 | 62 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/runtime_builtins.rs` | 670 | 670 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/vm_handlers.rs` | 259, 364, 429 | 259, 364, 429 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/vm_handlers/blocks.rs` | 139 | 139 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/vm_handlers/local_builders.rs` | 57 | 57 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/vm_lazy.rs` | 93 | 93 | 既存の home 引数を Some で包む |
| `crates/benitoite/tests/vm_reference_cells.rs` | 58, 331 | 58, 331 | 既存の home 引数を Some で包む |

本番の Rust は追加38行・削除13行、試験の Rust は追加275行・削除95行である（主な2ソースは `#[cfg(test)]` の前後で分け、残る呼び出し元の変更は試験として数えた）。試験は3件追加した。試験の削除、ignore の追加、拒否の行の削除は無い。

## 完了条件の実行

以下の3件はそれぞれ完全名を指定して実行し、済みである。

`cargo test -p benitoite --lib -- --exact types::scope::expr::tests::home_may_be_unbound`（終了0）。

```text
test types::scope::expr::tests::home_may_be_unbound ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2005 filtered out; finished in 0.00s
```

`cargo test -p benitoite --lib -- --exact runtime::run::tests::missing_home_leaves_home_unbound`（終了0）。

```text
test runtime::run::tests::missing_home_leaves_home_unbound ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2005 filtered out; finished in 0.00s
```

`cargo test -p benitoite --lib -- --exact runtime::run::tests::program_without_home_runs_without_home`（終了0）。

```text
test runtime::run::tests::program_without_home_runs_without_home ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2005 filtered out; finished in 0.08s
```

`home_may_be_unbound` は `lookup(Home) == None` と root・cwd の束縛を確かめ、次の表を実行した。Lean の模型の home は必須であるため、未束縛の行は J-R30-9 の案 A による模型の外の実行である。各行のコメントに対応する `RangeExpr.resolve`・`resolveSnapshot`・`TargetInput.resolve`・`resolveTargetSnapshot` の腕を示した。

| 表 | 行 | 期待 |
|---|---|---|
| 範囲の解決 | `{home}` | `None` |
| 範囲の解決 | `{home}/notes/**` | `None` |
| 範囲の解決 | `~` | `None` |
| 範囲の解決 | `~/notes/**` | `None` |
| 範囲の解決 | `{root}/notes` | `/sandbox/notes` の exact |
| 範囲の解決 | `{cwd}/notes` | `/sandbox/project/notes` の exact |
| 対象の解決 | `~` | `None` |
| 対象の解決 | `~/notes` | `None` |
| 対象の解決 | `.` | `/sandbox/project` |
| 対象の解決 | `notes` | `/sandbox/project/notes` |
| 対象の解決 | `/notes` | `/notes` |

未束縛となる4つの範囲の各行では、`/notes/a` と `/sandbox/project/notes/a` の所属がともに偽であることも確認した。

`missing_home_leaves_home_unbound` は実際のファイルとシンボリックリンクを使い、HOME の値だけを非公開の補助へ渡した。次の全行を実行した。成功する各行で root・cwd の束縛も確かめた。

| 行 | HOME または入力 | 期待 |
|---|---|---|
| unset | `None` | 構築成功、home は未束縛 |
| missing-directory | 存在しないパス | 構築成功、home は未束縛 |
| dangling-link | 存在しない対象へのリンク | 構築成功、home は未束縛 |
| non-utf8 | 非 UTF-8 の OsString | 構築成功、home は未束縛 |
| valid | 存在するディレクトリ | 構築成功、home はその絶対パス |
| missing-root | 入口のファイルが存在しない、HOME は無し | `NotFound` |
| missing-cwd | 作業ディレクトリが存在しない、HOME は無し | `NotFound` |

`program_without_home_runs_without_home` は `function main() -> Unit` が `()` を返すソースを本物のパイプラインでコンパイルし、home が `None` の実行入力を `run_program` へ渡した。Direct・Request の両行で `EndKind::Returned`、終了状態0、報告0件を確かめた。実行入力の状態だけを確認する代替にはしていない。

## R30.04 の旧期待と新期待

`path_env_is_fixed_once_from_entry` の既存の5行は全て残した。HOME が有効な行の root・cwd・home の決定、リンクの付け替え後に IoView と FixedIo が固定した σ を返す確認も残している。次の4行の期待だけを J-R30-9 の決定どおり変更した。関連する22試験の実行で全行を確認した。

| 行 | 旧期待 | 新期待 |
|---|---|---|
| valid | 構築成功、home はリンクの解決先 | 同じ |
| unset | `InvalidInput` | 構築成功、`lookup(Home) == None` |
| missing-directory | `NotFound` | 構築成功、`lookup(Home) == None` |
| non-utf8 | `InvalidInput` | 構築成功、`lookup(Home) == None` |
| dangling-link | `NotFound` | 構築成功、`lookup(Home) == None` |

## 修正前の再現

HOME の読み取りを値に分ける補助を置いた段階では、従来の必須の HOME の処理を残して次の2件を実行した。いずれも未設定の HOME が `InvalidInput` になるため、実行入力の構築で失敗した（終了101）。同じ試験は修正後に上記のとおり成功した。

`cargo test -p benitoite --lib -- --exact runtime::run::tests::missing_home_leaves_home_unbound`

```text
test runtime::run::tests::missing_home_leaves_home_unbound ... FAILED
called `Result::unwrap()` on an `Err` value: Custom { kind: InvalidInput, error: "path base is not valid UTF-8" }
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2004 filtered out; finished in 0.00s
```

`cargo test -p benitoite --lib -- --exact runtime::run::tests::program_without_home_runs_without_home`

```text
test runtime::run::tests::program_without_home_runs_without_home ... FAILED
called `Result::unwrap()` on an `Err` value: Custom { kind: InvalidInput, error: "path base is not valid UTF-8" }
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2004 filtered out; finished in 0.00s
```

追加の準備として非 UTF-8 名の実ディレクトリと、それへ向く UTF-8 名のリンクも作ろうとしたが、ディレクトリの作成自体が sandbox の `PermissionDenied`（`Operation not permitted`）になった。この準備失敗は退行の再現には数えていない。最終の試験では、既存試験と同じく非 UTF-8 の HOME の値を渡す。解決後のパスが非 UTF-8 である実ファイルの試行は sandbox 内では未実施であり、コードでは `scope_path(&path).ok()` により home を未束縛にする。

## 関連試験と局所の検査

済み。`cargo test -p benitoite --lib types::scope`（終了0）。

```text
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 1976 filtered out; finished in 0.00s
```

済み。`cargo test -p benitoite --lib runtime::run`（終了0）。

```text
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 1984 filtered out; finished in 0.61s
```

済み。`cargo build -p benitoite --all-targets`（終了0）。

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 23.74s
```

済み。`cargo clippy -p benitoite --all-targets -- -D warnings`（終了0）。

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.26s
```

済み。`cargo fmt --all -- --check`（終了0）。

```text
出力なし。
```

sandbox の既知の失敗。`cargo test -p benitoite --lib`（終了101）。

```text
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.15s
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
test result: FAILED. 1967 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 91.63s
```

sandbox の既知の失敗。`cargo test -p benitoite --test io_modes`（終了101）。

```text
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test concurrent_send_in_operations_keep_each_endpoint_and_result ... FAILED
test result: FAILED. 12 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.47s
```

`cargo fmt --all` で整形してから `--check` を実行した。最後の局所の検査は build → clippy → fmt の確認 → lib 全件 → io_modes の順に実行し、lib 全件と io_modes はそれぞれ一度だけ実行した。既存の ignore の指定は変更していない。lib の6件と io_modes の1件はソケットの操作に対する sandbox の既知の失敗であり、それ以外の失敗は無い。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

```text
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

lib 全件の完了条件の「失敗0」は sandbox 外では未確認である。依頼文の補足に従い、上の既知の失敗を区別して取りまとめへ引き継ぐ。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

回答: J-R30-9 の案 A の契約を守る。範囲の層では、home の未束縛が lookup・範囲の解決・対象の解決・所属へ保持され、root・cwd と絶対形を巻き込まないことを確認する。実行入口では、HOME の未設定・解決失敗・非 UTF-8 が home の未束縛になり、root・cwd の失敗は返すことを確認する。実行の境界では、home を使わないプログラムが両方の IO 方式で正常終了することを確認する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

回答: HOME を再び必須にする、cwd・root・空の語を home に代用する、home の未束縛を範囲の解決で Top や空一覧に変える、home の対象だけを暗黙に解決する、HOME とともに root・cwd の失敗まで握りつぶす、実行の準備で home を無条件に要求する、といった退行を捕まえる。実行入口の2件は修正前の必須処理で `InvalidInput` により失敗したことを確認した。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

回答: 既存の PathEnv の試験は home を常に束縛し、未束縛を扱う行が無い。既存の run_input の試験は4種類の無効な HOME をエラーと期待していたため、その期待を変更した。指定された新しい入口の試験では、環境変数を書き換えずに同じ条件を値で与え、root・cwd の失敗も残ることを確かめる。範囲の試験では OS の HOME の読み取りを検査できず、入力の構築だけでは VM の実行準備による失敗を検査できないため、3件はそれぞれその境界に固有の危険を守る。実ファイルの準備には既存の PathEnvDirectory、コンパイルと実行の準備には既存の compiled・environment を共用した。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

回答: 公開の差し込み口、フラグ、大域の状態は追加していない。取りまとめの補足に従って HOME の値を受ける非公開の run_input_with_home に構築処理を分け、公開の run_input もこの本体を呼ぶ。環境変数という外部の読み取りだけを値に分離し、ファイルの解決・PathEnv の構築・コンパイル・VM は本物を使う。

追加した試験の実行時間は最大0.08秒で、10秒を超える試験は無い。深い入れ子・長いリストの試験は追加していないため、長い試験への指定と gc-stress 用の大きさの調整は不要である。削除した試験は無い。重複の候補として既存の HOME 失敗の4行も確認したが、公開の run_input が環境を読む経路を守るため残した。

## 共通の指示9の grep

次のコマンドの出力は66行であり、全行を以下に写す。全て試験のモジュール内の行であり、本番のコードに該当する行は0行である。既存の試験の home 引数を Some で包んだ行と、新しい実行入口の試験の行からなる。`as` による数値の変換や本番の unwrap・expect は追加していない。

`git diff eaedc117b66968b65e5cb249ef1ffd0f29599302 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'`

```text
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                    Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+                        Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                    Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                        Some(crate::types::scope::Path::parse("/home").unwrap()),
+                        Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+                    Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                    result.unwrap().path_env.lookup(PathBase::Home),
+        std::fs::write(&entry.path, "").unwrap();
+        std::fs::create_dir(base.join("home")).unwrap();
+        symlink(base.join("absent"), base.join("dangling")).unwrap();
+                    crate::types::scope::Path::parse(base.join("home").to_str().unwrap()).unwrap(),
+            let input = run_input_with_home(&entry, Vec::new(), base.clone(), home).unwrap();
+            let expected_base = crate::types::scope::Path::parse(base.to_str().unwrap()).unwrap();
+        std::fs::write(&entry.path, source).unwrap();
+        let input = run_input_with_home(&entry, Vec::new(), fixture.0.clone(), None).unwrap();
+                    Some(crate::types::scope::Path::parse("/home").unwrap()),
+                    Some(crate::types::scope::Path::parse("/home").unwrap()),
+                    Some(crate::types::scope::Path::parse("/home").unwrap()),
+                    Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+                    Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+                            Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
+            Some(crate::types::scope::Path::parse("/home").unwrap()),
+                Some(crate::types::scope::Path::parse("/home").unwrap()),
```

## 計画との差、文書の不整合、申し送り

実装は R30.04a の指定範囲・固定署名に収まる。指定外のファイル、標準の組み込みの署名、依存、Lean は変更していない。HOME の読み取りは取りまとめの補足どおり非公開の値引数の補助へ分けた。HOME を必要としないプログラムの確認は、代替として許された σ の確認より先の、本物の VM の実行まで行った。非 UTF-8 名の実ディレクトリを使う追加の試行だけは上述の sandbox の制約がある。

依頼の写しと units.md の R30.04a の節の間に、作業範囲・署名・完了条件の違いは無かった。detail.md 第1.1節の J-R30-9「未回答」、同節と units.md 冒頭の R30.04「実装中」、signatures.md 冒頭の第1節〜第3節が実装済みの形だとする記述は現状より古い。detail.md 第9.0節の回答済みの行、R30.04 の取りまとめの記録、および今回の依頼の補足を優先した。指定外の文書なのでこれらは直していない。

Lean の PathEnv.home は必須の語である。処理系で home が未束縛になる実行は、detail.md 第3.3節・第9.1節 J-R30-9 が認めた模型の外にあり、その差をここに記録した。HOME がある σ の lookup・解決の結果は従来と同じである。At の `Unbound(Home)` は .14、静的な契約が home を必要とするときの実行前の拒否 `R0302` は .17 の担当であり、この単位ではその実装を前倒ししていない。これらが未実装の経路で home を代用する処理は足していない。

check-heap.sh は未実施・対象外である。実行時の値の表現、ヒープの内部の層、根、書き込みの障壁、epoch、物理 GC は変えていない。heap-verify・gc-stress・測定・Lean のビルドは本単位の指定に無く、未実施である。

作業末の work、独立レビュー、受け入れ、コミットと取り込みは取りまとめの担当であり、本担当は未実施である。取りまとめには sandbox 外で lib の HTTP 6件と io_modes の1件を再確認し、必要なら解決後が非 UTF-8 となる HOME の実ファイルの試行も確認してほしい。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。HOME の値は非公開の `run_input_with_home` が受け、試験はプロセスの環境を書き換えない。HOME が無い・解決できない・UTF-8 でないときは home を未束縛にし、cwd などで代用しない。既存の試験の期待を変えた 4 行は J-R30-9 の案 A に合わせたものである。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base eaedc117b66968b65e5cb249ef1ffd0f29599302`）を走らせ、終了 0、外側 542 秒だった。担当の環境で落ちた 7 件（lib の HTTP 6 件、`io_modes` の 1 件）もここで成功した。
