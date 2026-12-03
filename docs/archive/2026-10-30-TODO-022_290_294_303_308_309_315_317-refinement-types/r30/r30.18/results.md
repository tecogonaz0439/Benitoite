# R30.18 の実装結果

2026-11-18。基準 B_WORK は `21bdff9ff86e4ea2342b6759b197a9b4df4e21ef`。作業開始時の HEAD はこの基準と一致した。git の書き込み操作は行っていない。

## 変更したファイル

| ファイル（`<repo>` からの相対パス） | 変更と理由 |
|---|---|
| `crates/benitoite/tests/scoped_calls/file_io.rs` | 完了条件の3試験を追加した。型検査から脱糖・IR 検査・コード生成・バイトコード検証を経た実行で、At の保持対象を6本の File 操作へ渡す。実ファイルの準備と実行の補助を実行を伴う2試験で共有する |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.18/results.md` | 本記録を新規作成した |

本番のコードと署名は変更していない。`tests/io_modes.rs` の変更も不要だった。読者の追随の許可による範囲外のファイルの変更、誤りの構成子の追加、後の単位まで `#[cfg(test)]` にする項目はない。テストの差分は追加267行・削除0行、本番のコードは追加0行・削除0行である。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   `at_value_reads_and_writes_same_target` は、At が固定 σ で解いた絶対パスを6本の IO がそのまま対象とする契約を守る。root と cwd は異なり、相対対象 `a` は cwd から解く。`based_effect_covers_at_value` は、起点付きの範囲の被覆が同じ起点に限られる契約を守る。`legacy_file_relative_meaning_is_unchanged` は、旧 `File.readText("a")` が作業ディレクトリから読む契約を守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   At の元の相対入力を IO に渡す、root で対象を解き直す、読み書き・追記の対象を取り違える場合に、返却値か実ファイルの内容が食い違う。IO 側の作業ディレクトリを別の場所へ向ける行でも、固定 σ の cwd にあるファイルだけを操作する。root と cwd の範囲を解決後の一致で同一視して受理する場合には被覆の拒否行が落ちる。旧 API の相対対象を root から解くよう変更した場合には旧 API の試験が落ちる。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の At の統合試験はパスの射影までであり、実 IO との接続を検査しない。`tests/io_modes.rs` の `concurrent_file_in_operations_keep_targets_in_both_io_modes` は旧 `checkPathIn` の絶対パスを使うため、At の root と cwd の区別を検査しない。既存の File の署名の表も絶対形を扱う。今回の試験は本物の pipeline と `run_program` の入口を使い、At から IO への接続と起点付き効果の被覆をその境界で検査する。6操作は一つの表にまとめ、実ファイルの準備と実行は共通の補助へまとめた。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の `RunInput` と `RunEnv` を使う。プロセス全体の cwd と環境変数は変えない。追加した補助は統合テストの非公開項目だけである。

既存のテストは削除・変更していない。本番のコードの修正に伴う退行テストではなく、R30.18 が指定した接続の契約の確認である。新規3試験の個別実行はそれぞれ1秒未満であり、深い入れ子や長いリストを使わない。長い試験への指定と gc-stress 用の大きさの調整は不要である。

## 完了条件ごとの結果

以下のコマンドはリポジトリの根で `rtk proxy` を付けて実行した。`proxy` により cargo の生の出力を確認した。

### At の成功値と File の6本

```console
cargo test -p benitoite --test scoped_calls -- --exact file_io::at_value_reads_and_writes_same_target
test file_io::at_value_reads_and_writes_same_target ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.71s
```

済み。σ の root を一時ディレクトリ、cwd をその `data` ディレクトリとし、`pattern: "data/**"` と `path: "a"` から得た成功値を渡した。root の `a` と、別に設けた IO 用の作業ディレクトリの `a` には異なる内容を置いた。

| 表の行 | Lean の定義 | 観測する成功値 | cwd の `a` の操作後の内容 |
|---|---|---|---|
| `readTextIn` | `ScopedIOResponse.Operation.readText` / `Payload.text` | `cwd target` | `cwd target` |
| `readBytesIn` | `ScopedIOResponse.Operation.readBytes` / `Payload.bytes` | `Bytes.toHex` による `63776420746172676574` | `cwd target` |
| `writeTextIn` | `ScopedIOResponse.Operation.writeText` / `Payload.unit` | Unit の成功を `done` として観測 | `new` |
| `appendTextIn` | `ScopedIOResponse.Operation.appendText` / `Payload.unit` | 同上 | `cwd target+` |
| `writeBytesIn` | `ScopedIOResponse.Operation.writeBytes` / `Payload.unit` | 同上 | `new` |
| `appendBytesIn` | `ScopedIOResponse.Operation.appendBytes` / `Payload.unit` | 同上 | `cwd target+` |

各行を Direct・Request の2方式と、IO の作業ディレクトリが σ の cwd と同じ場合・別の場合の2通りで実行した（計24実行）。返却値、終了種別、終了コード、診断がないこと、cwd の内容、root と別の IO 用ディレクトリの内容が変わらないことを確かめた。IO 用の cwd を変える行でも σ を変更せず、保持した絶対パスで `working_directory().join(path)` が恒等となることを観測した。

### 起点付きの効果の被覆

```console
cargo test -p benitoite --test scoped_calls -- --exact file_io::based_effect_covers_at_value
test file_io::based_effect_covers_at_value ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.29s
```

済み。`uses File.Read["data/**"]` の本体で At の成功値を `File.readTextIn` へ渡す。対象文字列は引数にし、実行時の所属の判定が必要な形でも、効果の被覆だけを独立に確かめる。

| 表の行（At の pattern） | 期待と実行結果 | Lean の定義 |
|---|---|---|
| `data/**` | 受理。脱糖後の IR 検査も成功 | `RangeExpr.Covers` の based/based の同じ起点の腕 |
| `{cwd}/data/**` | 拒否。誤りは `E0519` 1件で、メッセージの `File.Read`・`{cwd}/data/**`・`notCovered` も照合 | `RangeExpr.Covers` の based/based の異なる起点の腕 |

### 旧 File API の相対パス

```console
cargo test -p benitoite --test scoped_calls -- --exact file_io::legacy_file_relative_meaning_is_unchanged
test file_io::legacy_file_relative_meaning_is_unchanged ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.11s
```

済み。同じ root≠cwd の準備を使い、旧 `File.readText("a")` が root の `a` ではなく cwd の `a` の `cwd target` を返すことを Direct・Request の2方式で確認した。

## 局所の検査

```console
cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.74s

cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.56s

cargo fmt --all -- --check
```

いずれも終了0。fmt の初回は追加した行の整形差分で終了1だった。`cargo fmt --all` で整形し、上記の最終の確認は出力なし・終了0だった。

その後、lib 全件と単位の途中の検査を最終実行した。

```console
cargo test -p benitoite --lib
running 2085 tests
test result: FAILED. 2046 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 99.88s

cargo test -p benitoite --test scoped_calls
running 58 tests
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.41s

cargo test -p benitoite --test io_modes
running 13 tests
test result: FAILED. 12 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.64s
```

lib は終了101、scoped_calls は終了0、io_modes は終了101だった。lib の失敗は以下の6件だけで、いずれも依頼に記載された **sandbox の既知の失敗** である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

前の4件は `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、後の2件は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` である。

lib 全件に含まれる、既定で実行されるスタックの5試験も成功した。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
```

同じ接頭辞の長い5試験は元から ignored であり、上の33件に含まれる。今回 ignore を追加・変更していない。

io_modes の失敗は次の1件だけだった。

```text
test concurrent_send_in_operations_keep_each_endpoint_and_result ... FAILED
panicked at crates/benitoite/tests/io_modes.rs:460:70:
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

この1件は依頼の既知失敗の列挙には含まれていない。失敗箇所が既存の `std::net::TcpListener::bind(("127.0.0.1", 0))` であり、本単位では `io_modes.rs` を変更していないことを確認した。依頼の6件と同じソケット操作の制限による **sandbox の既知の失敗（今回追加で確認）** として分けて記録する。File の既存の `concurrent_file_in_operations_keep_targets_in_both_io_modes` を含む残り12件は成功した。sandbox の外でこの HTTP の1件を再実行する必要がある。

`git diff --check` も出力なし・終了0だった。いずれのコマンドも20分を超えていない。

## 共通指示9の grep

```sh
git diff 21bdff9ff86e4ea2342b6759b197a9b4df4e21ef -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力0行、grep の終了1（該当なし）。`crates/benitoite/src` に差分はないため、試験のモジュールの外で理由を付ける行もない。

## 計画からのずれと申し送り

- 共通指示と units.md の冒頭・R30.18 の写しに、実装へ影響する食い違いはなかった。`private/AGENTS.md` はこの worktree に存在しない。
- 6本の操作を両 IO 方式で確かめる試験を `tests/scoped_calls/file_io.rs` に置けたため、`tests/io_modes.rs` は変更しなかった。IO の時点で σ を読み直す処理は追加していない。
- 型検査の受理の規則、本番のコード、固定署名の変更、未対応形のための新たな停止処理はいずれも不要だった。
- io_modes 全件の既存 HTTP 試験1件について、依頼の列挙外の sandbox のソケット操作の失敗を確認した。取りまとめは sandbox の外で `cargo test -p benitoite --test io_modes -- --exact concurrent_send_in_operations_keep_each_endpoint_and_result` を再実行する必要がある。lib の既知6件も本環境での成功とはしていない。
- `scripts/check.sh --level work` は依頼の補足どおり取りまとめ担当とし、この単位では実行していない。取り込み前の再実行・grep の再集計・群のレビューと受け入れも取りまとめが行う。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。本番のコードは変わっていない。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base 21bdff9ff86e4ea2342b6759b197a9b4df4e21ef`）を走らせ、終了 0、外側 579 秒だった。担当の環境で落ちた `io_modes` の `concurrent_send_in_operations_keep_each_endpoint_and_result` もここで成功した。
