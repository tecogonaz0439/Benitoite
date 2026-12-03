# R70.S-fix の実装結果

基準 B_WORK は `d28f0ebcf44b30d7d1853f35ddc2bf042dd1d7eb`（`m014/r70.s-fix`）。作業開始時に差分はなかった。[段末レビューの処置表](../../reviews/RV-R70-stage-chatgpt-handling.md)に従った。公開の署名・型、言語の受理条件、ゴールデンの期待値は変更していない。

## 所見ごとの処置

| 所見 | 処置と変更箇所 |
|---|---|
| 重 1 | [F4 の未完項目](../checks.md#k10-へ渡す比較への影響)と [K10 への申し送り](../r70.26/results.md#比較への影響と-c16)に、設定対照の 9,000・17,000・100,000 と、`productionLimit`・`comparisonLimit` を別に照合する受け入れ条件を記録した。交換と Lean の変更は行っていない。F4 に `Bounded.bnt` の 20,621・20,622 と `disequality-10` の非既定点の照合も加えた。 |
| 中 1 | `crates/benitoite/src/cli/mod.rs` に使用法の誤りへ引数を渡す際の共通処理を置いた。既存の `check` と `--version=json` の余分な引数、`cli/tools/package/mod.rs`・`cli/tools/skill/mod.rs` の未知のオプション表示で、`--secrets=値` は名前だけを出す。解析や終了状態は変えない。 |
| 中 2 | `crates/benitoite/src/cli/tools/test_runner/check_report.rs` で、診断と所属する対象を一つの列に蓄積する。設定だけの診断を末尾へ移さず `targetId: null` を保つ。列の順で `diagnosticIndex` を付け、文書例の診断の `docExampleId` も保つ。版 2（`--doc`）では、同じ対象の文書例の診断を通常の診断より先に出していたが、R70.S-fix で通常の出力と同じく、通常の診断を先に出す順に変わった。 |
| 中 3 | [D10 への反映一覧](../r70.25/design-updates.md)に、検査報告の版 1 は `limits` が未解決なら `null` と記す行を加えた。欄は公開済みの v0.0.13 にはなく、設計者の決定どおり版を上げず、互換の登録はしない。 |
| 中 4 | `crates/benitoite/src/pipeline.rs` の公開入口 `check_with_limits` で、読み込み前に `modules/settings.rs` の共通パーサを通す。3 つのサイズの字面が規則に合わないか、解析値と指定バイト数が一致しなければ、主位置のない E0930 を返し、上限もプログラムも返さない。有効な指定では字面・値・出どころを保つ。 |
| 軽 1 | [D10 への反映一覧](../r70.25/design-updates.md)に、設定文法（06-09・01-02）、診断（02-10）、`formats.runPreflight: [1]` の案（06-01）を加えた。U04 の 100,000 の据え置きの理由を、解き手の直しの前に R70.24 が最適化したビルドで測った結果に限定した。 |
| 軽 2 | [採取器](../r70.24/collect.py)と[説明](../r70.24/results.md#採取する値と失敗の扱い)を、打ち切りの後に成功した葉のある義務だけを数える名称に改めた。[自己検査](../r70.24/test_collect.py)を追加した。保存済みの本測定・事前測定・設定対照の三つの要約に該当する義務はなく、要約の内容は変えていない。 |
| 情報 1 | [最終版の再採取手順](../r70.e-fix2/formal-check-interval-final-replay.md)に、取りまとめが実行するコマンドと新しい要約に残す欄を記録した。Lean の `surfaceCheck` のビルドが 20 分に達したため停止し、最終版の要約は未作成である。絞り込み前の JSON は変更していない。 |

## 修正前後の試験

三つの退行試験は公開の CLI と埋め込み入口で行う。既存試験は、非対応コマンドごとの引数の表示、設定診断と対象診断が混在する順序、埋め込み側が公開欄から直接組み立てた値をそれぞれ確かめていなかった。試験専用の入口は加えていない。

| 所見・試験 | 処置前 | 処置後 |
|---|---|---|
| 中 1、`cli_process::unsupported_commands_hide_secret_option_values` | 終了 2 とオプション名を確認した後、`package`・`skill`・`--version=json` の全三経路が試験値を表示して失敗。 | 三経路とも終了 2、名前あり、値なし。 |
| 中 2、`cli_process::test_check_report_preserves_config_and_entry_diagnostic_order` | `--diagnostics=json` は E0930 → E0318、`--report=json` は逆順で失敗。 | 両形式の符号・重さ・主位置の列が E0930 → E0318 で一致し、所属は順に `null`・`t0`。 |
| 中 4、`pipeline::tests::check_with_limits_validates_public_size_overrides` | 有効な同値表記は通ったが、単位の欠落、WASM の範囲外、字面とバイト数の不一致を含む不正指定 6 件も通ったため失敗。 | 有効な同値表記 3 件を保持し、不正指定 6 件を E0930 で拒否。 |
| 軽 2、`test_collect.py` | 新しい欄がなく失敗。 | `stepsExceeded(10), proved(1), unproved(2)` も「成功した葉のある義務」に含める。成功が打ち切り前だけの義務は数えず、成功した葉が複数あっても一義務として数える。 |

Rust の本番コードは 181 行追加・66 行削除、Rust の試験は 145 行追加。既存の試験は削除していない。

## 局所の検査

| 検査 | 結果 |
|---|---|
| 全ターゲットのビルド（`cargo build -p benitoite --all-targets`） | 終了 0。 |
| 全ターゲットの lint（`cargo clippy -p benitoite --all-targets -- -D warnings`） | 終了 0。 |
| 既定構成の全 lib（`cargo test -p benitoite --lib`） | 2,192 件成功、34 件無視、既知の通信 6 件だけ失敗（Cargo の終了 101）。 |
| 整形と既定構成の lint（`scripts/check.sh --level work`） | `fmt` と `lint_default` は成功。work は通信制約による `lib_default` の失敗で終了 1。 |
| 実 CLI と統合試験（`cargo test -p benitoite --no-fail-fast --test cli_process --test test_command --test package_command --test golden`） | work が全 lib で止まったため別に実行した。`cli_process` 74 件、`test_command` 56 件、`package_command` 20 件は全件成功。`golden` の 940 入力では、既知の通信 10 入力だけ失敗（Cargo の終了 101）。 |
| Python の構文と採取器の自己検査 | `python3 -m py_compile` と `test_collect.py` 1 件が成功。 |
| `r70.26/verify_expectations.py` | 終了 0。自己検査 8 件、固定期待 443 行、証拠 841 ファイル。結果表 10 行の照合に漏れ・余分・指紋不一致・未承認差なし。今回の `.diag.json` と `.exit` の差分は 0 件。 |
| 実装規約 | work の後続の二検査を個別に実行し、仮置き用の許可と `unsafe_code` の許可位置に違反なし。 |
| 仕様カバレッジの集計 | 集計器の自己検査と本実行はともに終了 0。 |
| 同梱 Skill の文書の再生成（`cargo run -p benitoite --example gen_skill`） | 終了 0。再生成後の `git status` で生成物の差分は 0 件。 |
| 最終版の形式比較 | Rust の `formal-exchange` 付きビルドは終了 0。通常の `check --report=json` では `disequality-10` を既定 100,000 で受理し、1 問い合わせ・27,942 steps を確認した。Lean 4.34.1 の `lake build surfaceCheck` は 20 分で終了 124。実行ファイルができなかったため `formal-check` は未実行であり、通常の検査の結果を Lean の応答として扱わない。 |

### sandbox の通信制約

全 lib の `runtime::io::http::tests` の次の 6 件は、ソケット操作の `Operation not permitted` で失敗した。[前の作業の記録](../r70.e-fix2/results.md#sandbox-の既知の失敗)と同じ試験であり、対象・期待・無視の指定は変更していない。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

ゴールデンでは `testdata/network/` の次の 10 入力が、同じ理由で Direct・Request の両方式で失敗した。

- `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`
- `status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`
- `todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`

## 処置の確認の後の軽 1〜5

R70.S-fix2 の基準 B_WORK は `56a74e8df53582b1323a1926283c2831b1beb3b2`（`m014/r70.s-fix2`）。作業開始時に差分はなかった。[処置の確認](../../reviews/RV-R70-stage-confirm.md#新しい所見)の軽 1〜5 を扱った。

| 所見 | 処置 |
|---|---|
| 軽 1 | [F4 の未完項目](../checks.md#k10-へ渡す比較への影響)に、実装メソッドにも所有者の継承値を渡すこと、メソッドのヘッダに明示属性を置けないこと、必要なら交換の仕様の再審査に戻ることを加えた。 |
| 軽 2 | `--secrets` で始まる引数を別のオプションの分離形の値として受理しない。適用先は `run`・`test` の `--allow-effects`、`skill` の `--agent`、`package` の `--path`、機能 `formal-exchange` の `--lean-bin` である。ほかの分離形の値、等号が必要なオプションの走査、スクリプトに渡す引数の扱いは変更していない。 |
| 軽 3 | 上の中 2 の行に、版 2 の順の変化を記した。試験は同じ対象の通常の診断 E0401 と文書例の診断 E0301 を混ぜ、両形式の符号の順と、報告で `docExampleId` が文書例の診断だけに付くことを照合する。 |
| 軽 4 | E0930 の説明で、設定では主位置が文字列リテラル全体、埋め込みの指定では主位置なしと区別した。字面と指定のバイト数が異なる理由を診断表に移し、同梱 Skill を再生成した。[D10 の反映一覧](../r70.25/design-updates.md)の 02-10 の行にも記した。 |
| 軽 5 | [最終版の再採取手順](../r70.e-fix2/formal-check-interval-final-replay.md)から `timeout` を外し、未追跡の入力のパスと各ファイルの SHA-256 を残すコマンドを加えた。手順のシェル構文とハッシュ採取を確認した。最終版の形式比較は実行していない。 |

`missing_option_values_do_not_expose_secret_registrations` は、値を取る異なるオプション名 15 個を既定構成の 32 通りで調べ、`formal-exchange` では `--lean-bin` の 1 通りを加える。値が省ける `--version` は対象外で、`--version=json` の余分な引数は既存試験で確かめる。修正前は既定構成の 4 通り（`run` と `test` の `--allow-effects`、`skill install --agent`、`package add --path`）で終了 2 の報告に試験値が出た。`--lean-bin` では試験値が出て終了 1 だった。

`doc_check_report_preserves_entry_then_example_diagnostics` は、R70.S-fix 前と同じ順に一時的に戻した場合、版 2 の報告が E0301 → E0401 となって失敗した。比較の後は R70.S-fix の実装に戻した。既存の公開 API の試験 `check_with_limits_validates_public_size_overrides` には、E0930 に主位置がなく、食い違いの理由に両方のバイト数が出ることの確認を加えた。

Rust の本番コードは 31 行追加・15 行削除、試験は 132 行追加・12 行削除。試験自体は削除していない。

### R70.S-fix2 の局所の検査

最初は `--` で始まる分離形の値をすべて拒否した。既存の `cli_process_contracts` と `limited_test_options_reject_invalid_or_check_only_invocations` が、誤って値に指定した `--report=json` の診断の変化を検出したため、拒否する範囲を `--secrets` で始まる引数に絞った。機能 `formal-exchange` 付きの最初の再検査は、共通の判定関数が比較コマンドのモジュールから見えず、コンパイル時に終了 101（7.56 秒）となった。判定関数をクレート内で共有するように修正した。

Cargo はネットワークを使わず、増分コンパイルを無効にして実行した。統合試験に `--no-fail-fast` を付けたのは、ゴールデンで既知の失敗が起きても `test_command` を実行するためである。

| 検査 | 結果 |
|---|---|
| 同梱 Skill の再生成（`cargo run -p benitoite --example gen_skill`） | 終了 0、21.04 秒。生成物の差分は診断の参照文書の E0930 のみ。 |
| 全ターゲットのビルド（`cargo build -p benitoite --all-targets`） | 終了 0、53.89 秒。 |
| 全ターゲットの lint（`cargo clippy -p benitoite --all-targets -- -D warnings`） | 終了 0、35.18 秒。 |
| 整形（`cargo fmt --all -- --check`） | 終了 0、4.43 秒。 |
| 既定構成の全 lib（`cargo test -p benitoite --lib`） | 終了 101、148.51 秒。2,192 件成功、34 件無視、既知の通信試験 6 件が失敗。E0930 の公開 API の試験は成功。 |
| 実 CLI と統合試験（`cargo test -p benitoite --no-fail-fast --test cli_process --test test_command --test golden`） | 終了 101、153.44 秒。`cli_process` 75 件、`test_command` 57 件は追加試験を含めて全件成功。ゴールデンの 940 入力では、既知の通信試験 10 入力だけが Direct・Request の両方式で失敗。 |
| 比較機能付きの局所試験（`cargo test -p benitoite --features formal-exchange --test cli_process --test test_command --no-fail-fast -- missing_option_values_do_not_expose_secret_registrations doc_check_report_preserves_entry_then_example_diagnostics formal_check_reports_scope_host_and_reader_failures`） | 終了 0、31.66 秒。追加 2 件と既存の比較 CLI の 1 件が成功。 |

失敗した試験名と入力名は、[sandbox の通信制約](#sandbox-の通信制約)に列挙した 6 件と 10 入力に一致する。どれもソケット操作の `Operation not permitted` による。ゴールデンの期待値は変更していない。
