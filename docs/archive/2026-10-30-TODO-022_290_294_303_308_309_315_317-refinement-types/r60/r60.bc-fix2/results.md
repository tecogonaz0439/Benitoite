# R60.BC-fix2 の結果

2026-11-27。基準 B_WORK は `790c846bf153b833915d4e7d5bf117348d4d0202`、ブランチは `m014/r60.bc-fix2` である。処置の根拠は `e601b4063` の `reviews/RV-R60.BC-confirm.md` の中-1・軽-1 と `reviews/RV-R60.B-handling.md` の「設計者の答え」「処置の確認の後」である。レビューの追記は基準に含まれていないため、読み取り専用でそのコミットの内容を確認した。git の書き込み操作はしていない。

## 公開の診断 JSON の処置

- 中-1。`src/typeck/text.rs::diagnostic_scope_range` は Top を含む閉じた範囲を `ScopeRange::Fixed` として返す。`src/diag/data.rs::ScopeData` では範囲の配列に要素ごとの `Option` を持たせず、`src/diag/render.rs::append_json_ranges` は全ての閉じた範囲を、検査報告でも使う `diag::scope_json::range_value` で書く。これにより、`required` と `known` の Top が `{"kind":"all"}` になる。
- 変更前に配列の要素が null になるのは、`RangeIndex::range` が返す `RangeExpr::TOP` を `diagnostic_scope_range` が取り除く場合だけであった。由来の未知・予算超過によって `ScopeRequired::index` が Top を返す場合も、規則が既に選んだ上限は Top である。その理由を表す `reason`、`source`、`budget` は変えていない。範囲が決まらないため許容を断る場合や、`explain_rejection` が規則の範囲の列を取得できない場合には、配列そのものがない。この場合の null は維持した。個別の添字が未確定で採られない場合の扱いも変えていない。
- 軽-1（定義）。`src/typeck/text.rs::scope_definition` は `ScopeDefinition` と人向けの文を別に作る。`render::append_json_data` は `definition` に利用者の名前を書き、実装のメソッドの場合だけ `definitionKind: "implementMethod"` を添える。既存の `definition` の文字列または null という形を保つため、種類を隣の欄に置いた。実装を識別する内部の鍵は出さず、既存のモジュール名の有無は保つ。人向けには変更前と同じ `impl_method` の型板を使う。
- 軽-1（範囲変数）。`src/types/{builtin,mod}.rs` の `RangeIndex::range_variable_name` と `RangeVariableName` で、宣言名と同名の変数を区別する操作名を分ける。`src/typeck/context.rs::diagnostic_scope_variable` と `src/typeck/scoped_calls.rs::{remember_range_names,explain_rejection}` はこの形を使う。JSON は従来と同じ `kind: "variable"` と `name` を持ち、同名の節の変数にだけ `operation` を添える。型と注記の表示では従来の `R of fetch` を使う。
- [signatures.md 第4節](../signatures.md#4-診断の-json-の機械向けの欄j-r60-3-の案-b)と R60.11b の読者の表を、配列の null と Top の区別、`definitionKind`、`operation` に合わせた。`schemaVersion` と `formats` の定めは変えていない。

上の `src/` と以下の `tests/` は `crates/benitoite/` を起点とする。

## test-audit の作成時の関門

| 試験 | 守る振る舞い | 捕まえる退行 | 既存の検査では捕まらない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `scoped_diagnostic_json_distinguishes_all_from_missing_ranges` | 拡大の `required` と `known` の Top は `all`、範囲を決められない許容の拒否では両欄は null | 一方だけ Top を null に戻す、または欠けを Top で埋める | 旧 JSON の試験は `known` の Top を `[null]` としており、`required` にも Top がある例との対照がなかった | なし |
| `scoped_diagnostic_json_names_the_implement_method` | 公開 JSON の `definition` は `project`、`definitionKind` は `implementMethod` | 名前に注記の文か内部の鍵を戻す、種類を出さない | 既存の `scoped_calls` は型検査が選んだ定義と注記を確認するが、JSON の種類の欄は通らない | なし |
| `scoped_diagnostic_json_separates_clause_variable_and_operation_names` | 外側と同名の節の変数の宣言名と操作名は別の欄にあり、注記には従来の表示が残る | `R of fetch` を `name` に戻す、または `operation` を落とす | 既存の型表示の試験は人向けの表示、既存の JSON の試験は同名でない変数を確かめる | なし |
| 既存の `scoped_diagnostic_json_preserves_range_shapes` | 単独の範囲変数の名前と、その呼び出しで選んだ Top の JSON | 通常の変数に操作名を足す、Top の要素を null に戻す | この試験は閉じた範囲と変数の JSON を一緒に検査する。旧期待の `[null]` を `all` に更新した | なし |

上の 4 件は `tests/cli_process/scoped_diagnostics.rs` の実 CLI の検査である。修正前は、拡大の行が `required` の Top、既存の行が `known` の Top、メソッドの行が `definition`、節の行が範囲変数の `name` の不一致で失敗した。修正後は 4 件とも通った。既存の `src/typeck/scoped_calls_tests.rs`、`tests/scoped_calls.rs`、`tests/scope_annotations.rs` は型の変更に合わせ、従来の理由・場所・範囲・注記の照合を残した。削除した試験はない。ゴールデンを除く差分は、本番が追加 108 行・削除 59 行、試験が追加 127 行・削除 34 行である。

## ゴールデンの再生成

`BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=testdata/types/scope- cargo test -p benitoite --test golden` で該当するケースの期待を作り直した。差分は下の 2 ファイルだけである。全行を読み、旧 JSON の `known` の要素 null を `{"kind":"all"}` に置き換えた値と新 JSON が一致することも確認した。診断の件数・符号・主位置・補助位置・主文・注記・修正案は変わっていない。戻すべき変更や未追跡の生成物はなかった。

パスは `crates/benitoite/testdata/` を起点とする。

| ファイル | 旧バイト数 | 旧 SHA-256 | 新バイト数 | 新 SHA-256 |
|---|---:|---|---:|---|
| `types/scope-rule-undetermined.diag.json` | 1559 | `db00b2f677c5b91287dfe51f6f56bc41dcb50d0d4a9e544a54c876cfb33ce18b` | 1569 | `b33b066ebcf7447e77e76c58c1050d0c0beb8d759c75b01aebffdc64fba43428` |
| `types/scope-widen-undetermined.diag.json` | 2336 | `316c98ca79fd04d8d38e1790d3dcaa0e266388d1d80fec8fd79957ef35d6b7d1` | 2346 | `9785fa3f586fb56cbaffc4bddfb9e9a9eeffc7bacfc3f2444c49f53bcb9c9970` |

## 実装規約の照合

指定のコマンドと出力は次のとおりである。

```sh
git diff 790c846bf153b833915d4e7d5bf117348d4d0202 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```diff
+                let definition = match data.definition.as_ref().unwrap() {
```

この行は `src/typeck/scoped_calls_tests.rs::scope_data_matches_the_start_version_fields` の試験で、従来の `unwrap` と同じく、定義名が存在することを確かめる。本番の該当行は 0 件である。

## 公開 CLI の比較

B_WORK のソースを読み取り専用で取り出し、`BENITOITE_BUILD_COMMIT` に B_WORK を指定して `cargo build -p benitoite --bin benitoite` で基準の CLI を作った。作業開始時にあったバイナリは前のコミットを埋め込んでいたため、比較には採らなかった。基準版と作業版の `--version=json` はコミットの取得元（`environment` と `git`）を除いて一致し、`formats` と `schemaVersion` は同じであった。

`check --diagnostics=json` と `check --report=json` をそれぞれ同じ 11 本に実行した。入力は上の退行テストから取った拡大・許容拒否・実装のメソッド・同名の節の 4 本、`testdata/types/scope-*.bnt` の 5 本、同じディレクトリの `alias-range-group-single.bnt` と、`uses File.Read` だけを宣言する空の `main` である。各コマンドで基準版と作業版はいずれも終了 0 が 2 本、終了 2 が 9 本であった。診断の配列の順序・件数・符号・位置・主文・注記・修正案は一致した。JSON 全体は上記の `data.scope` の変更と取得元を除いて一致した。範囲引数なしの `File.Read` の `contracts.atoms[].scope` が `{"kind":"all"}` のままであることも照合した。

## 局所検査

Cargo は `CARGO_NET_OFFLINE=true` で実行した。秒数はコマンドの呼び出しから終了までである。各コマンドの実行は 20 分以内であり、打ち切りはなかった。

| コマンド | 終了 | 秒 | 出力の行または件数 |
|---|---:|---:|---|
| `cargo test -p benitoite --test cli_process scoped_diagnostic_json_`（処置前） | 101 | 7.20 | `test result: FAILED. 0 passed; 4 failed; 0 ignored` |
| 同（処置後） | 0 | 25.48 | `test result: ok. 4 passed; 0 failed; 0 ignored` |
| `BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=testdata/types/scope- cargo test -p benitoite --test golden` | 0 | 2.13 | `test result: ok. 2 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --lib diag::` | 0 | 51.02 | `test result: ok. 42 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --lib typeck::scoped_calls_tests` | 0 | 36.39 | `test result: ok. 27 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --lib range_variables_show_declared_names_and_distinguish_clauses` | 0 | 0.19 | `test result: ok. 1 passed; 0 failed; 0 ignored` |
| `cargo run -p benitoite --example gen_skill` | 0 | 1.04 | `wrote <repo>/crates/benitoite/skill/references/diagnostics.md` ほか。生成物の差分なし |
| `cargo test -p benitoite --test cli_process` | 0 | 47.78 | `test result: ok. 60 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --test scoped_calls` | 0 | 11.24 | `test result: ok. 69 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --test scope_annotations` | 0 | 6.64 | `test result: ok. 20 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --test desugar_export` | 0 | 61.05 | `test result: ok. 102 passed; 0 failed; 4 ignored` |
| `cargo test -p benitoite --test golden`（再生成・絞り込みなし） | 101 | 127.20 | `golden: 938 cases`、`test result: FAILED. 1 passed; 1 failed; 0 ignored`。差は下記の 10 ケースに限る |
| `cargo test -p benitoite --lib`（全件） | 101 | 111.25 | `test result: FAILED. 2167 passed; 6 failed; 34 ignored`。失敗は下記の 6 件に限る |
| `cargo build -p benitoite --all-targets` | 0 | 28.44 | `Finished dev profile [unoptimized + debuginfo] target(s) in 28.37s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 19.15 | 指摘なし |
| `cargo fmt --all -- --check` | 0 | 4.30 | 指摘なし |
| `BENITOITE_BUILD_COMMIT=<B_WORK> cargo build -p benitoite --bin benitoite`（基準版） | 0 | 111.98 | `Finished dev profile [unoptimized + debuginfo] target(s) in 1m 51s` |
| 基準版と作業版の `--version=json`・`check --diagnostics=json`・`check --report=json` | 0 | 0.92（比較全体） | `formats and schemaVersion equal`、`11 inputs each, exit 0: 2, exit 2: 9, unexpected differences: 0` |

ゴールデンで差が出たのは、sandbox の既知の `network/` の 10 ケースだけである。直接方式と要求方式で `Operation not permitted (os error 1)` となった。入力名は `address-in-use`、`redirect`、`respond-twice`、`routes-and-post`、`status-above-range`、`status-below-range`、`status-informational`、`todo194-json-parse-server`、`todo198-cancelled-accept-reregisters`、`unanswered-exchange` である。

lib の失敗は全て sandbox の既知の `runtime::io::http::tests` で、出力は `Operation not permitted` または `PermissionDenied` であった。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

`git diff --check` は終了 0 であった。

## 計画との差と申し送り

- ゴールデンの再生成は `testdata/types/scope-` に絞り、通常モードの検査は全体で一度実行した。局所検査から外した指定はない。
- 作業末の `scripts/check.sh --level work --base <B_WORK>`（対象の統合試験、lib 全件、静的検査、生成物の照合）は取りまとめが別機で行う。この作業では実行していない。
- R60.11b は [signatures.md 第4節](../signatures.md#4-診断の-json-の機械向けの欄j-r60-3-の案-b)の表に従い、Top と配列自体の null を区別し、定義名・定義の種類・操作名をそれぞれの欄から読む。Python の読者、Lean の定義、F-LOCAL と全比較は変更・実行していない。
- R60.22 で 02-10 の診断 JSON に第4節の形を反映する。R60.23 では上の 2 件の新しい SHA-256 を使う。
