# R60.BC-fix の結果

2026-11-27。基準 B_WORK は `e33787264a5900c93ba8607637a927ddd5d777ed`、作業ブランチは `m014/r60.bc-fix` である。処置の範囲は [群 B の処置表](../../reviews/RV-R60.B-handling.md)と[群 C の処置表](../../reviews/RV-R60.C-handling.md)で定めた。作業木 `<repo>` の外へ公開せず、git の書き込み操作はしていない。

## 所見ごとの処置

パスの先頭の `src/`・`tests/`・`testdata/` は `crates/benitoite/` を起点とする。

| 所見 | 処置と変更箇所 | 証拠 |
|---|---|---|
| B 中-1 | `src/diag/codes.rs` の W0406 の `explicit` を pattern の修正に限った。対象の波括弧付きの名前は起点を選ばないと明記した。対象の解析、注記 `bases`・`outside` の選択、符号・位置は変えていない | `scoped_diagnostics::path_base_warning_remains_when_run_observes_the_same_base` で root と cwd が異なる実行を使い、pattern だけを `{cwd}/data/**` に変えると警告が消え、結果が cwd からの `data/in.txt` になることを確認した |
| B 中-2 | `src/diag/{data,render,scope_json}.rs` の `ScopeRange`・`append_json_ranges`・`range_value` と `src/typeck/{text,scoped_calls,solve,context}.rs` の診断の組み立てを改めた。検査報告も同じ範囲の構造を使う。`src/types/{builtin,mod}.rs` で範囲変数の宣言名の解決を型の表示と共用した。`scope_definition` は実装のメソッドの内部の鍵を `impl_method` の文に写す | `scoped_diagnostic_json_preserves_range_shapes`、`scoped_diagnostic_fields_and_effect_repairs_reach_cli`、`scope_data_matches_the_start_version_fields`。Top の要素は null、超過した `budget` は配列のままであり、変更前後の `--version=json` の `formats` は一致した |
| B 軽-1・軽-2 | `src/typeck/text.rs::scope_undetermined_diagnostic` の理由を `undeterminedRange` にした。E0519 の主文の型板から `({reason})` を外した。lib・`cli_process`・`desugar_export`・`scope_annotations`・`scoped_calls`・`vm_handlers` の読者を、機械向けの理由または新しい主文に合わせた | `types/range-undetermined` の三つの E0519 は `role: admission` のまま。主文の末尾の旧理由と `reason: unknownSource` が無く、`reason: undeterminedRange` がある |
| B 軽-3 | `mapped_only`・`mapped_host_only`・`mapped_host_elements` を `src/types/scope/warnings.rs`、W0405 の組み立てと重複除去を `src/diag/scope_warnings.rs` に移した。`src/resolve/scope.rs` と `src/typeck/checked_args.rs` からそれぞれの共通関数を呼ぶ | 既存の W0405 の判定と位置の lib・ゴールデン。名前解決の本番コードから型検査への参照はなくなった |
| B 軽-4・軽-5 | [signatures.md 第1.3節](../signatures.md#13-新しい警告)と [O098](../obligations.md#1-plan-の担当行22)に設計者の答えと `path_bases_differ`・`path_base_difference` を記録した。`warnings_mapped_tests.rs` の D69 は 03-09 の節で言い換えた | 起点が異なり全 σ で不所属の注記 `outside` は基準の実装を維持した |
| B 軽-6 | `src/diag/mod.rs` の lib の試験で W0405・W0406・E0519 の型板の鍵を照合する。組み立て後の `scope_note` は呼び出し箇所から字面の鍵を列挙し、分岐で選ぶ主文等は候補を列挙した | `scope_late_note_keys_are_in_the_table`、`scope_diagnostic_template_keys_are_in_the_tables` |
| C 中-1 | `src/pipeline.rs` の `CheckResult` にクレート内の `typecheck_started` を置いた。`src/cli/check_report.rs::checked_proof_steps_value` と `src/cli/tools/test_runner/check_report.rs` で型検査前の停止を null にし、型検査後の件数 0 と区別する | `proof_steps_reports_null_only_before_typechecking` と `test_check_reports_carry_contracts_and_limits_only_in_version_one`。構文エラーの基準版は両 CLI とも件数 0、新版は null |
| C 軽-1・軽-2 | `src/cli/check_report.rs` と `tests/cli_process/limit_reports.rs` で量の値と欄の対応、拒否の件数を照合する。`src/pipeline/proof_steps.rs` で葉の和・最大・使用数、全節での再試行と採用した経路、二種の打ち切りの上限を照合する | `proof_steps_names_each_measure_and_uses_its_total_and_maximum`、`proof_steps_report_function_limits_and_leaf_outcomes`、`proof_steps_keep_only_the_successful_retry`、`proof_steps_retain_only_the_selected_route_even_when_stopped` |
| C 軽-3 | `src/cli/inspection.rs::function_contract` は出どころと字句を組み立てず、`contract_atoms` は `src/cli/check_report.rs::contracts_value` だけが呼ぶ。`prepare_script` とテストの `prepare` は報告の値を段のスレッドで作り、深い AST は同じスレッドで破棄する。`run/test --allow-effects`、doc の通常の準備と例の準備に、報告専用の出どころまたはソース区間の内部エラーを持ち込まない | `based_and_secret_contracts_match_allowed_effects_by_name`、`declared_bounds_preserve_normal_forms_in_all_report_readers`、`test_command`、下の実 CLI の比較 |
| C 軽-5 | `src/cli/inspection.rs::written_scope` で `ScopeArg.span` を保持し、`src/cli/check_report.rs::written_value` で `SourceTable` の元の字句を読む。文字列は引用符と raw の接頭辞を除き、エスケープは解読せず残す | `entry_contracts_report_declared_atoms_with_origins_and_check_observations` のエスケープ・raw の行。`"\u{64}ata/x"` の `written` は基準の `data/x` から `\u{64}ata/x` になり、`scope.path` は `data/x` のまま |

群 C 軽-4 の `bounds` の重複除去は変えていない。群 B・C の処置に伴う報告と診断の記録を [signatures.md 第2・3・4節](../signatures.md)に反映した。生成 Skill は `gen_skill` で作り直し、差分は `skill/references/diagnostics.md` の E0519 と W0406 だけであった。

## test-audit の作成時の関門

| 追加・変更した検査 | 守る振る舞い | 捕まえる退行 | 既存の検査では捕まらない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| W0406 の実 CLI の既存試験 | 修正案が書き換える位置と、警告なしで得られる絶対パス | 対象に起点の名前を書かせる、または pattern の変更で root 側を指す | ゴールデンは診断を固定するが、異なる root と cwd で修正後の値を実行して見ない | 無し |
| 診断 JSON の範囲の表と既存の診断読者 | 範囲の種類と値、主文と理由の分離、利用者の定義名 | 範囲を表示文字列に戻す、起点や変数名を消す、実装の鍵を出す | 注記の字面や型検査の結果だけでは JSON の構造を照合できない | 無し |
| lib の型板の鍵 | 呼び出す鍵を備え、内部の鍵を文にしない | 表から鍵を消す、または後付け注記の呼び出しに未定義の鍵を書く | 入力による試験だけでは全分岐に届かない | 無し |
| main・test の検査報告 | 型検査に着手しない場合は null、着手済みの空の会計は件数 0 | 構文・名前解決の失敗を空の会計で報告する | 既存の test の未開始 Target は中断を扱う。構文・名前解決で止まった Target は通らない | 無し |
| 量の描画と集計、拒否の件数 | 5 欄それぞれの値、累計と最大、`refuted`・`unproved` と拒否時の `proved` | 値の参照先の取り違え、最大を累計で描く、反例と候補不足を同じ欄に数える | 旧試験は単位と大小関係、受理と打ち切りの件数までだった | 無し。lib の描画試験は値が異なる実データ型を使う |
| 葉の会計と打ち切り | 採用した試行・経路のみを数え、上限と計上器を一致させる | やり直し前の葉や別の経路の葉を残す、打ち切りだけ別の上限を記録する | 従来の lib の入力は最初の試行で受理され、打ち切りの両欄は CLI に出ない | 無し |
| `contracts.written` のエスケープと raw の行 | ソースで探せる字句と正規化した範囲を別々に出す | 解読値を `written` に出す、raw の接頭辞を見て終了 3 になる | 従来の行はエスケープを含まず、字句と解読値を区別できない | 無し |

変更前の CLI で、W0406 の修正案に pattern への限定がないこと、E0519 の範囲変数が文字列 `"[R]"` で主文に理由が付くこと、構文エラーの会計が件数 0 になること、`written` が解読値になることを再現した。変更後は同じ入力を新しい期待で照合した。

## 受理・診断の比較

基準から `cargo build -p benitoite --bin benitoite` で作った CLI と変更後の CLI を同じ作業木の入力で実行した。`crates/benitoite/{testdata,tests,examples}` と `docs/reference` 以下の `.bnt` 1,233 本を、`check --diagnostics=json` の既定と `--deny-warnings` の両方に渡した。比較した値は終了状態・標準出力・診断の順序付きの列（符号、重さ、主位置のファイルと開始・終了のバイト位置）であり、文言と `data` は除いた。

| 実行 | 終了 0 | 終了 2 | 差 |
|---|---:|---:|---:|
| `check --diagnostics=json` | 437 | 796 | 0 |
| 同 `--deny-warnings` | 401 | 832 | 0 |
| `check --report=json` | 437 | 796 | 0 |
| `test --check --report=json` | 633 | 600 | 0 |

後二者では同じ 1,233 本で、終了状態・報告と Target の状態・`complete`・効果の上限・診断の符号と主位置・標準エラーを比較した。終了 3 はどちらにも無い。期待を持つ実行系の比較には既存の `cli_process`・`test_command` とゴールデンも用いた。構文・解決・型検査の受理規則、`bounds`、対象の `{名前}` の扱いは変更していない。

## ゴールデンの再生成

`BENITOITE_BLESS=1 cargo test -p benitoite --test golden` は終了 0。差分を全件確認し、JSON は行ごとに解析して符号・件数・重さ・主位置・補助位置・注記が変わらないことも照合した。残したのは W0406 の help 6 行（文章形式の期待 2 ファイルにも同じ変更）と E0519 の主文・`data` 7 行である。新しい `.diag.json` は無い。

環境依存の `c12-deadlock`・`c12-group-released`・`f18` 系 3 件・`todo195-decision-tree-budget` と `network/` の 10 件に生じた変更は採らなかった。追跡済みの 22 ファイルを `git show HEAD:<path>` の内容に戻し、通信失敗で生成された未追跡の `.stderr` 10 ファイルを除いた。

パスは `crates/benitoite/testdata/` からの相対パスとする。

| ファイル | 旧バイト数 | 旧 SHA-256 | 新バイト数 | 新 SHA-256 |
|---|---:|---|---:|---|
| `types/range-undetermined.diag.json` | 2686 | `b0bf62f31f63c6ccb3378ef17e6bccace86c7a810565400348e683fc8b9b9633` | 2650 | `d1da6244da74eb587ce9689749c05f0cbd912b79ffcd50cd92a2f69f05e0e861` |
| `types/scope-effect-at-help.diag.json` | 2650 | `07371da1335fffdbe57d68a2ee2db3b43a82500c061b9bfe643dc752e44a558a` | 2709 | `71a8edaa0855788dbfeff93d19b02da589654c0a37440f35917fbdcc0307466e` |
| `types/scope-rule-undetermined.diag.json` | 1557 | `3d0e090655e3813ca8bcee446ce626d2d039152b793ac8dfd8adf9f33ac294c6` | 1559 | `db00b2f677c5b91287dfe51f6f56bc41dcb50d0d4a9e544a54c876cfb33ce18b` |
| `types/scope-widen-undetermined.diag.json` | 2312 | `7d1a6e8f434e1b14667d61180ef153b1dd5197efef543d16dd10f3e6ce351315` | 2336 | `316c98ca79fd04d8d38e1790d3dcaa0e266388d1d80fec8fd79957ef35d6b7d1` |
| `warnings/w0406-path-bases-denied.diag.json` | 2670 | `27a2d3a5f7b75dd456ec04f1c137b5deeec69a3f7d7700017ec47dbc911b823a` | 2961 | `edf559b5c68a9ec5b03946e31aad2357959fcf09950700a62b21ca52399fb3a0` |
| `warnings/w0406-path-bases.diag.json` | 2474 | `9259c5cf07c0274ecc486b7cccdfaf4c380d30e90d2c8b08cafc134bda2ebf5e` | 2765 | `fd7319a9257e6e3956b8e523582e75a50940b1a41ffff46a9c70fd45223e48ab` |

## 局所検査

Cargo は `CARGO_NET_OFFLINE=true` で実行した。秒数はコマンドの呼び出しから終了までであり、最大常駐量は採取していない。表の終了 101 は Cargo がテストの失敗を報告した値である。

| コマンド | 終了 | 秒 | 出力の行または件数 |
|---|---:|---:|---|
| `cargo build -p benitoite --bin benitoite`（基準版） | 0 | 13.68（Cargo 表示） | `Finished dev profile` |
| `BENITOITE_BLESS=1 cargo test -p benitoite --test golden` | 0 | 24.43（ビルド）＋65.67（試験） | `test result: ok. 2 passed; 0 failed`。採用した差分は上表のとおり |
| `cargo run -p benitoite --example gen_skill` | 0 | 6.84 | `Finished dev profile`、`wrote <repo>/crates/benitoite/skill/references/diagnostics.md` ほか |
| `cargo test -p benitoite --lib diag::` | 0 | 14.49（再確認） | `test result: ok. 42 passed; 0 failed` |
| `cargo test -p benitoite --lib typeck::scoped_calls_tests` | 0 | 35.60 | `test result: ok. 27 passed; 0 failed` |
| `cargo test -p benitoite --lib typeck::scope::warnings` | 0 | 1.05 | `test result: ok. 8 passed; 0 failed` |
| `cargo test -p benitoite --lib proof_steps` | 0 | 29.09（再確認） | `test result: ok. 8 passed; 0 failed` |
| `cargo test -p benitoite --test cli_process` | 0 | 23.23 | `test result: ok. 57 passed; 0 failed` |
| `cargo test -p benitoite --test test_command` | 0 | 5.82 | `test result: ok. 52 passed; 0 failed` |
| `cargo test -p benitoite --test scoped_calls` | 0 | 11.75（再確認） | `test result: ok. 69 passed; 0 failed` |
| `cargo test -p benitoite --test scope_annotations` | 0 | 4.62 | `test result: ok. 20 passed; 0 failed` |
| `cargo test -p benitoite --test desugar_export` | 0 | 66.15 | `test result: ok. 101 passed; 0 failed; 4 ignored` |
| `cargo test -p benitoite --test package_command` | 0 | 2.63 | `test result: ok. 16 passed; 0 failed` |
| `cargo test -p benitoite --test vm_handlers` | 0 | 20.65 | `test result: ok. 9 passed; 0 failed`。E0519 を読むため追加した |
| `cargo test -p benitoite --lib` | 101 | 114.34 | `test result: FAILED. 2167 passed; 6 failed; 34 ignored`。6 件は sandbox の既知の失敗 |
| `cargo test -p benitoite --test golden`（再生成なし） | 101 | 69.91 | `test result: FAILED. 1 passed; 1 failed`。差が出た入力 10 本はすべて `network/` にあり、sandbox の既知の失敗 |
| `cargo build -p benitoite --all-targets` | 0 | 25.77 | `Finished dev profile [unoptimized + debuginfo] target(s) in 25.67s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 17.05 | `Finished dev profile [unoptimized + debuginfo] target(s) in 16.92s` |
| `cargo fmt --all -- --check` | 0 | 4.30 | 指摘なし |

Clippy の最初の実行は終了 101。試験に `clippy::needless-borrow` が 5 件、`clippy::wildcard_enum_match_arm` が 1 件あった。余分な借用を除き、打ち切り以外の葉の種類を列挙した後、関連する試験・Clippy・書式を再確認した。再確認までの修正は試験だけであり、lib 全件とゴールデンの本番部分は同じである。

lib の失敗はすべて `runtime::io::http::tests` で、出力は `PermissionDenied`・`Operation not permitted` だった。該当する 6 件は次のとおりである。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

ゴールデンの sandbox の既知の失敗は、`network/` の `address-in-use`、`redirect`、`respond-twice`、`routes-and-post`、`status-above-range`、`status-below-range`、`status-informational`、`todo194-json-parse-server`、`todo198-cancelled-accept-reregisters`、`unanswered-exchange` である。直接方式と要求方式で `Operation not permitted (os error 1)` が出た。ほかの入力に差はなかった。

葉の会計の二つの試験は、一時コピーだけで判定結果を変えず、捨てた試行の葉と採らなかった経路の葉を加える変更を入れて確かめた。`cargo test -p benitoite --lib pipeline::proof_steps::tests::proof_steps_` はそのコピーで終了 101（`0 passed; 2 failed`）。再試行の試験は `Refuted` 2 件が採用した `Proved` 1 件に混入して失敗し、経路の試験は打ち切りの葉が期待 2 件に対して 4 件となり失敗した。作業木では同じ試験が通過した。最初の短い入力では前者の退行を捕まえなかったため、関係のない引数を加えて文脈を絞る経路を通した。

## 実装規約の照合

指定のコマンドと出力は次のとおりである。

```sh
git diff e33787264a5900c93ba8607637a927ddd5d777ed -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```diff
+            .unwrap();
+                    &types.refine_obligations[usize::try_from(record.obligation).unwrap()];
+                let owner = resolved.bindings.get(obligation.def).unwrap().name.as_str();
+                .unwrap(),
```

先頭の 3 行は `pipeline/proof_steps.rs` の lib の試験にあり、採用した葉の義務とその定義が存在することを検査する。最後の行は `typeck/scoped_calls_tests.rs` の lib の試験で、期待する固定の範囲を解析する。いずれも試験のビルドだけであり、本番の該当行は 0 件である。`git diff --check` は終了 0 であった。

## 計画との差と申し送り

- W0406 の修正案を当てた対照は新しいゴールデンにせず、異なる root と cwd を用いる既存の実 CLI の試験に加えた。同じ入力で警告の有無と絶対パスの両方を照合するためである。`outside` の注記は既存のゴールデンに残した。
- `ContractAtom.written` は列を保持し、`ScopeArg.span` から報告の生成時に字句を戻す。文字列については第2.2節で引用符と raw の接頭辞を除くことを定めた。書かれた字句を解読値に戻さない。公開の型名と関数名は改名していない。
- R60.11b は [signatures.md 第4節](../signatures.md#4-診断の-json-の機械向けの欄j-r60-3-の案-b) の構造を使う。対象の Python の台本、Lean の定義、F-LOCAL と全比較は未実施である。R60.21 は `undeterminedRange` を `noLeanCounterpart` として扱う。R60.23 は上の 6 ファイルの新しい SHA-256 で期待を再固定する。
- R60.22 へ、02-10 に E0519 の公開の値と W0406 の案内、06-01 に未着手の `proofSteps` と `contracts.written` の字句の扱いを反映する。`bounds` の重複除去に関する文は群 C 軽-4 の設計者の答えどおり R60.22 が受け持つ。型検査の受理を変える TODO-373・TODO-374 は扱っていない。
- 作業末の `scripts/check.sh --level work`（lib・関係する統合試験・静的検査・生成物の確認）、群 B・C の short と受け入れレビューは取りまとめの担当であり、この作業では未実施である。
