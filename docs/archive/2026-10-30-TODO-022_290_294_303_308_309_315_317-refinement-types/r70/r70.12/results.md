# R70.12 証明上限の CLI 文法と検査要求

基準 B_WORK は `ef628b8c1754626ad51669490ae696fb8077d9f6`、作業枝は `m014/r70.12`。着手時に追跡差分・未追跡ファイルはなかった。git は読み取りだけに使った。

## 変更と署名の対応

| ファイル（`crates/benitoite/` から） | 変更と対応 |
|---|---|
| `src/cli/mod.rs` | S14 の `Options.proof_steps: Option<NonZeroU64>` を追加した。`run` と `check` はパスの前だけで指定を読み、分離した引数を走査で消費してから使い方の誤りとする（S16）。共通の `parse_steps`（S04）で検証した値を、`prepare_script` で S11 の `CheckRequest.limits` に渡す。 |
| `src/cli/tools/args.rs` | S15 の `PathArgs.proof_steps: Option<NonZeroU64>` を追加した。公開の `parse_path_args` と実 CLI の `parse_test_invocation` は同じ分岐で検証する。`test` はパス以後も指定を読み、`fmt` はコマンドに適さないオプションとして拒否する（S16）。 |
| `src/cli/tools/test_runner/{mod,check_report,docs}.rs` | `test` の検査要求に検証済みの指定を渡す（S11）。通常の実行、非実行の文章・JSON、設定だけのプロジェクト、`--doc` 時の元の入口で同じ CLI 値を使い、各入口の設定の読み込みと上限の選択はパイプラインに任せる。文書例から作る仮の入口に同じ指定を渡すのは [R70.17](../units.md#群-c--証明の予算と検査報告) の担当である。 |
| `src/cli/tools/{args,formatter}/tests.rs`、`tests/{cli_process,test_command,fmt_command}.rs` | 既存の試験用の `PathArgs` を新しい欄に追随させた。CLI の引数順、拒否時の報告、文書例の検査モードでの受理、整形時の拒否を既存の試験に追加した。 |

S03〜S08・S20 の署名・公開範囲・構成子・欄は変えていない。S11 は既存の要求型と呼び出し口を使い、S14・S15 のうちこの単位が扱うのは証明上限の欄だけである。WASM と `check` の非対称、`test --check` の実行専用オプションの拒否と `--allow-effects` の例外、使用法の誤りの報告形式は維持した。設定の読み込み、診断コード表、診断期待、型検査と実行上限の適用は変更していない。

## テストの作成時の関門

| 持ち主の境界 | 守る観測と捕まえる退行 | 既存の試験で届かなかった理由 |
|---|---|---|
| `cli::tests::proof_steps_option_has_same_grammar_in_run_check_test` | 三コマンドの解析結果は未指定なら `None`、先頭ゼロ付きの 1 と `u64::MAX` は指定値のまま。分離形・重複・0・正符号・桁あふれを拒否する。run のパス以後の字面は順にスクリプト引数へ渡り、上限指定にはならない。CLI が別の値を入れる、分離値を受理する、スクリプト引数を奪う、といった退行で失敗する。 | 設定側の数値検証と既存オプションの解析では、このオプションの値、コマンド間の一致、パスの境界を観測しない。 |
| `cli_process::check_usage_reports_respect_option_scope_and_argument_order` の追加行 | 分離値がサブコマンド選択と report の走査に影響すること、check のパス以後の指定が余分な引数であること。終了 2 と二行、または既存の `checkReport` の JSON 全体を照合する。 | 旧行は別のオプションを使うため、証明上限を値のあるオプションとして走査しない退行では通る。 |
| `test_command::{check_report_usage_errors_scan_options_in_both_orders,doc_modes_share_discovery_and_version_two_reports}` の追加行 | 有効な report の指定を見つけ、最初の誤りを残す。report の字面が分離値なら二行で返す。`test --doc --check` はパス以後の有効値を受け付け、従来どおり版 2 の報告を返す。 | 公開の引数解析だけでは実 CLI が選ぶ出力先・報告の版に届かない。旧行は証明上限を指定しない。 |
| `fmt_command::usage_errors_have_two_lines_and_exit_two` の追加行 | fmt は有効な値でも対象外とし、終了 2 の二行を返し、入力を書き換えない。 | 旧行の拒否は、fmt に証明上限だけを誤って許しても変わらない。 |

本番に試験専用の分岐、公開範囲の拡大、差し込み口はない。テストを削除・無効化していない。本番の Rust は 86 行追加・52 行削除、テストの Rust は 137 行追加・10 行削除である。処理系の変更前に、新設の試験と統合の追加行が以下の理由で失敗することを確認した。

## 省略と不変条件

- 変更した本番の箇所に新しい `unwrap_or`、`=> true`、`continue`、`filter_map`、`unwrap`、`expect`、添字、数値の `as` はない。既存の走査にある `continue` と `filter_map` はサブコマンドの語を除くためのもので、設定や誤りを落とさない。fmt と test のパスへの分岐は既存のままである。
- CLI で分離した直後の一引数は走査にだけ使う。値として受理せず、`BAD_VALUE` で拒否する。指定の重複は検証前に拒否する。S04 の `Syntax` と `Range` は、設定側では区別を保ち、CLI ではどちらも元の値を含む `BAD_VALUE` とする。report の指定を後から見つけても最初の誤りを上書きしない。
- `proof_steps: None` は明示指定がない場合だけである。上限表の残りの欄の `default()` は、この入口が受け渡していない指定を `None` とするために使う。`proof_steps` は常に明示しており、数値を既定に補う用途には使わない。run/check の既存のスタック上限の欄も引き続き渡す。
- doc の元の入口では設定の記録を従来どおり取り、合成した例の要求はこの単位では変更しない。現在の証明の報告に、型検査で使っていない指定を適用済みとして出さない。

## 検査

Cargo・Rust は 1.98.1。既定の機能とローカルのキャッシュを使った（`CARGO_NET_OFFLINE=true`）。時間はコマンドの外側の実時間で、最大常駐量は未取得（計画上の非採取）。基準版での行は、処理系を変えずに試験だけを追加して実行した。

| コマンド | 終了・結果 | 実時間 |
|---|---|---:|
| `cargo test -p benitoite --lib proof_steps_option_has_same_grammar_in_run_check_test`（基準版） | 101。1 件失敗。run で `--proof-steps=0001` を未知のオプションとして拒否した。 | 98.80 秒 |
| `cargo test -p benitoite --test cli_process check_usage_reports_respect_option_scope_and_argument_order`（基準版） | 101。1 件失敗。check の前の分離値を消費せず、report の JSON でなく未知のオプションを示す二行を返した。 | 31.15 秒 |
| `cargo test -p benitoite --test test_command check_report_usage_errors_scan_options_in_both_orders`（基準版） | 101。1 件失敗。JSON の最初の誤りが不正値でなく未知のオプションだった。 | 2.14 秒 |
| `cargo test -p benitoite --test test_command doc_modes_share_discovery_and_version_two_reports`（基準版） | 101。1 件失敗。パス以後の有効値を未知のオプションとして拒否し、終了 2 になった。 | 0.11 秒 |
| `cargo test -p benitoite --test fmt_command usage_errors_have_two_lines_and_exit_two`（基準版） | 101。1 件失敗。終了は 2 のままだが、コマンドの対象外でなく未知のオプションと報告した。 | 1.68 秒 |
| `cargo fmt --all` | 0。変更した Rust を整形した。Clippy の指摘を直した後にも実行した。 | 初回 9.89 秒、修正後 4.18 秒 |
| `cargo test -p benitoite --lib proof_steps_option_has_same_grammar_in_run_check_test` | 0。初回と修正後ともに 1 件成功、失敗 0。 | 初回 60.97 秒、修正後 7.43 秒 |
| `cargo fmt --all -- --check` | 0。初回と修正後ともに整形差分なし。 | 初回 10.63 秒、修正後 4.27 秒 |
| `cargo run -p benitoite --example gen_skill`、続けて `git status --short --branch --untracked-files=all` | 0。68 ファイルを書き出し、診断の参照文書を含め生成物に差がないことを確認した。 | 再生成 29.61 秒、状態確認 1 秒未満 |
| `cargo build -p benitoite --all-targets` | 0。初回と修正後ともに全ターゲットのビルドが成功した。 | 初回 83.97 秒、修正後 18.08 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 初回 101。試験の `Command` の残りを一つのパターンにまとめた分岐が `wildcard_enum_match_arm` で拒否された。対象の構成子を列挙した後は終了 0。 | 初回 63.28 秒、修正後 21.91 秒 |
| ビルド済みの `benitoite` で `run`、`check --report=json`、`test --check --report=json` | 下記の入力で、無指定と `--proof-steps=7` の 6 コマンドがすべて終了 0、標準エラー出力なし。 | 計 1.77 秒 |
| `cargo test -p benitoite --lib cli::tools::args::tests` | 0。既存の引数解析 4 件成功。 | 0.21 秒 |
| `cargo test -p benitoite --lib cli::tools::formatter::tests` | 0。既存の整形 17 件成功。 | 0.71 秒 |
| `cargo test -p benitoite --lib wasm_options_accept_units_and_reject_invalid_ranges` | 0。既存の WASM の引数解析 1 件成功。 | 0.10 秒 |
| `cargo test -p benitoite --lib parse_commands_sizes_options_and_passthrough` | 0。check でのスタック上限の受理を含む既存の引数解析 1 件成功。 | 0.09 秒 |

実 CLI の対照では、次のファイルを置いた一時ディレクトリから、各コマンドの末尾に `main.bnt` を渡した。run は出力なし、二つの検査報告は `status: "ok"`、`executed: false`。両報告の対象の `proofSteps.limit` は指定あり・なしとも `{"value":100000,"source":"default"}` であり、指定した 7 を実際に使ったとは報告していない。

```bnt
function main() -> Unit
  ()
end function
@test
function sample() -> Unit
  ()
end function
```

統合試験の対象を `T` とする。起動依頼の 11 ターゲットに、[検査表](../checks.md)の .12 が指定する `fmt_command` を加えた。

```sh
T=(--test cli_process --test test_command --test fmt_command --test package_command
   --test reference_examples --test skill_examples --test declarations --test desugar_export
   --test coverage_export --test golden --test spec_examples --test skill_docs)
```

| コマンド | 終了・結果 | 実時間 |
|---|---|---:|
| `cargo test -p benitoite "${T[@]}" -- --list` | 0。12 ターゲットで登録済み 340 件。 | 8.23 秒 |
| `cargo test -p benitoite "${T[@]}" -- --list --ignored` | 0。既存の ignored は 6 件。通常の対象は 334 件。 | 0.25 秒 |
| `cargo test -p benitoite "${T[@]}" --no-fail-fast` | 101。通常の対象 334 件をすべて実行し、332 件成功。失敗 2 件は下記の通信制約による。 | 238.45 秒 |
| `git status --short --branch --untracked-files=all`、`git diff --check` | いずれも 0。表に挙げた Rust 10 ファイルと本記録だけ。空白の誤りはなく、本記録の相対リンクも照合した。 | 1.12 秒、0.45 秒 |

| ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 64 | 0 | 0 |
| `coverage_export` | 5 | 0 | 1 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 108 | 0 | 4 |
| `fmt_command` | 23 | 0 | 0 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 55 | 0 | 0 |
| 合計 | 332 | 2 | 6 |

`golden::golden_suite` は 940 ケース中、次の `testdata/network/` の 10 入力だけが不一致だった。Direct・Request とも `Operation not permitted (os error 1)` で、[R70.11](../r70.11/results.md#既存期待と入口の照合) の記録と一致する。参照インタプリタとの比較 296 件と check のコア IR 比較 83 件は一致し、整形の性質は 755 件を検査した。

- `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`
- `status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`
- `todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`

`skill_examples::code_examples_in_hand_written_documents_behave_as_written` は 63 例中 62 例が成功した。唯一の不一致は `skill/references/idioms.md:505` で、`Http.listen` が同じ通信制約で失敗した。[R70.09](../r70.09/results.md#検査) の記録と一致する。いずれも入力・期待・ignored を変えていない。既定 lib 全件は実行していないため、`runtime::io::http::tests` の通信 6 件は局所の対象外である。

統合実行の出力は 41,069 バイト、SHA-256 は `8069d3e15dba03611549b1e7658c22cc25e85d0d10f49ebcc6af4f27a540437f`。一覧は 21,537 バイト、`7afcf4b91c57d734a120ffda663b08ed2d811a254122967b3ee45191f10579e9`、ignored の一覧は 1,723 バイト、`50ca215b95ba3625f7f11f9a101c55b5875502461fc6e2e8058aff4240bacff3`。各コマンドの上限を 20 分とし、上限に達したものはない。対象外の失敗で残りのターゲットを止めないため `--no-fail-fast` を付けた。

## 義務と申し送り

O145 のうち、三コマンドの文法とパイプラインへの受け渡しはこの単位で確認した。型検査が同じ条件に対して指定した上限を使うこと、依存・関数の指定との優先順、報告に出る上限と出どころの照合は、適用と報告の単位および V10 に残る。実装範囲は計画どおりである。

| 残る工程 | 担当 | 見込み |
|---|---|---|
| この単位の取り込みと、既定 lib 全件、`cli_process`・`test_command`・`fmt_command`、lint・整形・生成物の作業末の work | 取りまとめ、別機 | work は 5〜18 分の参考値。取り込みは不明 |
| R70.13 で `check_stages_counted` が解決した `ProofLimits` を所有者別の予算に使い、同じ入力を異なる上限で照合 | 次の実装担当 | 計画の能動時間 50〜60 分 |
| R70.17 で `docs/prepare.rs` の仮の入口にも元の入口と同じ明示指定を渡し、Target ごとの値と版 2 の報告を照合 | 後続の実装担当 | 計画の能動時間 50〜65 分 |
| 群 C の独立レビュー・処置と比較測定 short | レビュー担当・取りまとめ | レビューと処置は不明。short は二版のビルド済みで 15 分以内の見込み |
| R70 段末の照合、V10 の実 CLI の確認と受け入れ | 取りまとめ・設計者 | 不明 |
