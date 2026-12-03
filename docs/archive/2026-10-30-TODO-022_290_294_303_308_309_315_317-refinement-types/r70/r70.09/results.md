# R70.09 文書例の設定と元位置

基準 B_WORK は `a39461db046e1abd71476b5b7fd1c35b71100bba`、作業枝は `m014/r70.09`。git は読み取り操作だけを行った。

## 変更と署名の対応

| 変更したファイル | 内容と対応 |
|---|---|
| `src/modules/{settings,mod,load}.rs` | S35 の `ConfigSnapshot` と `LoadOutput.config_snapshot` を追加した。設定を読むパスを鍵にし、有効な設定の元バイト列または観測した不在を保持する。実パスと診断用の表示名を区別する。既定のローダでは写しを作らない。 |
| `src/pipeline.rs`、`src/pipeline/source_location.rs`、`src/cli/mod.rs` | S11 の検査入口の署名を保ち、S35 の `CheckRequest.capture_config` と `CheckDetails.config_snapshot` を接続した。doc の位置対応と設定の写しを同じ仮入口へ渡す。仮入口の検査は写しを作り直さない。S10 の公開 API に変更はない。 |
| `src/cli/tools/doc_examples/input.rs`、`src/cli/tools/test_runner/{mod,check_report,docs,docs/prepare}.rs` | doc の元入口を検査するときだけ設定の観測を要求する。S09 の形・根・元指定を引き継ぎ、仮パスの根からの深さを保つことで、入れ子の doc でも設定と依存の表示パスを変えない。元の設定の検証が失敗したときは例を準備しない。変換する診断位置は、仮入力のファイル ID に属する位置だけである。 |
| `src/diag/codes.rs`、`skill/references/diagnostics.md` | 観測しなかった設定を仮入口で要求したときの準備エラー E0933 を追加した。この拒否で例の静的なエラー期待を満たすことはできない。診断一覧は生成器で更新した。 |
| `tests/doc_examples/mod.rs`、`docs/reference/benitoite.md` | 共有実行器は、根の `package.bnt` または入口の依存宣言がある例だけディレクトリ指定にする。Textkit の例の起動方法を明記した。`reference_examples` と `skill_examples` は同じ実行器を使う。 |
| `src/modules/tests.rs`、`tests/test_command.rs` | 読み込みの境界で検査後の設定差し替えを照合し、CLI の境界で単体とプロジェクト、doc の元位置、依存側の位置、未観測の設定を照合した。 |

[S03〜S08・S20](../signatures.md) の既存の名前・型・公開範囲・構成子・欄は変更していない。設定ファイルの証明上限を所有者別に適用するのは .13、実行上限の適用は .20 である。写しの対象は設定読込みで観測したファイルであり、依存の通常モジュール、ディレクトリ全体、外部コンポーネントを固定するものではない。

## テストの作成時の関門

| 境界とテスト | 守る観測と退行 | 既存のテストで届かなかった点 |
|---|---|---|
| ローダ `doc_inherits_settings_observed_before_files_change` | 元の検査で不在だった根の設定を新規作成し、依存の設定を差し替え・削除しても、同じ設定の有無と CRLF を含む元バイト列で依存のハッシュを照合できる。通常の読み込みと再利用時は新しい写しを返さない。 | CLI だけでは元入口と仮入口の読込みの間に確実に変更を入れられない。既存のハッシュの試験は変更前の観測を再利用しない。 |
| CLI `doc_inherits_only_settings_observed_by_the_project` | 仮本文だけで宣言した依存の設定で E0933、元コメントの位置、終了 2 を返す。同じ符号を期待する error 例も成功させない。 | 既存の doc の依存は元入口の宣言から読み込んでおり、未観測の設定に届かなかった。 |
| CLI `doc_inherits_original_configuration_diagnostics_but_single_file_reads_no_settings` | 同じ根の不正な設定で、ディレクトリ指定は設定ファイル上の E0930 を返し、ファイル指定は診断や設定ソースを取り込まず例の E0318 を照合する。 | 通常の test の単体指定の試験は doc の仮入口を通らない。 |
| CLI `doc_inherits_explicit_entry_headers_without_recursing_into_imported_docs` と `doc_inherits_headers_and_directory_root_without_recursing_into_imported_docs` | 元入口にある依存宣言と根の設定にある依存宣言をそれぞれ保つ。取り込んだモジュールの doc を実行しない。入れ子では設定と依存の表示パス、CRLF と日本語を含むコメントの行・UTF-8 バイト位置、E0475 の `@proofSteps` の補助位置を照合する。依存の本体で出た同じ診断は依存ソースを指す。 | 元の対照は成功件数だけを見ており、根以外の doc で設定や依存の表示名が誤っても検出しなかった。 |

既存の本物のローダと CLI を一時ディレクトリで動かした。試験専用の本番 API、フラグ、差し込み口は追加していない。テストの削除はない。初版では、本番の Rust は 248 行追加・50 行削除、テストは 268 行追加・8 行削除であった。

### 変更前と退行を戻した対照

| コマンドと条件 | 終了・観測 | 外側の時間 |
|---|---|---:|
| `cargo test -p benitoite --test test_command doc_inherits`（基準版） | 101。既存の単体指定では E0932 と E0318。プロジェクト指定へ移す対象を確認した。 | 未計測 |
| 同じコマンド（本番の変更前、プロジェクトへの移行と未観測の対照を追加） | 101、3 成功・1 失敗。未観測の依存がある check 例が、終了 2 の期待に対して終了 0 になった。 | 未計測 |
| `cargo test -p benitoite --lib doc_inherits`（設定を仮入力に渡さない形に一時変更） | 101、0 成功・1 失敗。検査後に差し替えた設定を実ファイルから読んで E0907 になった。 | 27.49 秒 |
| `cargo test -p benitoite --lib doc_inherits`（削除した設定の正規化を実ファイルに任せていた時点） | 101、0 成功・1 失敗。写しから一覧へ戻した設定を、ハッシュの計算で壊れたリンクと見なし、E0920 になった。 | 27.28 秒 |
| `cargo test -p benitoite --test test_command doc_inherits_headers_and_directory_root`（設定を仮入力に渡さず、仮入口のパスを基準版の形に一時復元） | 101、0 成功・1 失敗。依存の E0475 の主位置に、根ではなく `nested/` を含む依存パスが出た。 | 16.06 秒 |

一時変更はすべて戻した。最初の一時変更では未使用の `mut` が残ってビルドが止まったため、試験失敗の証拠には数えず、テスト本体が上表の理由で失敗する形で実行し直した。E0907 と E0920 は退行側で観測した診断であり、文書例で成立を期待する診断には用いていない。

## 省略と失敗の扱い

- `read_config` の未観測の分岐は E0933 を出してから戻る。不在の分岐は一覧または写しで確認した不在だけを扱い、依存の設定が不在なら元の診断を出す。不正な設定を空として返さず、元のソース表と診断を保って写しは再利用しない。
- `VirtualInput::list_dir` の `retain` は、写しの有無が確定している `package.bnt` の項目だけを差し替える。ほかの項目と一覧の誤りはそのまま返す。通常のモジュールやハッシュの対象であっても設定として観測しなかった別のファイルを固定しない。設定として読む場合はローダの E0933 の分岐を先に通る。
- `canonicalize` の `is_some_and` は、読み込み時に存在した設定が現在は見つからない場合だけ、正規化済みの親に設定名を足すために使う。実在するファイルのリンク照合、親の正規化の失敗、`NotFound` 以外の誤りを省かない。
- `take` は `LoadOutput` から検査の詳細へ、通常の入口の準備結果から例の準備へと写しの所有権を移す。取得を要求したのに写しも元のエラーもない場合は、不変条件の違反として扱う。
- 共有実行器は入口の形を選ぶために構文木の先頭項目を読む。字句・構文の診断は本文を再検査する CLI が出す。スレッドの `.ok()` は制限時間を過ぎて受け手が去った場合の送信の失敗だけを無視する既存の処理である。
- 変更箇所に `unwrap_or`、`=> true`、`continue`、`filter_map` の追加はない。合成ヘッダの既存の `continue` は元の入口が診断する設定専用項目だけを除く。不明な型や出どころを補う経路はない。

## 局所の検査

Cargo は既定の機能を使い、依存をオフラインのキャッシュから読んだ。ビルドはインクリメンタルとデバッグ情報を無効にし、6 並列で行った。時間はコマンドの外側で測った。最大常駐量は計画上の非採取である。

| コマンドまたは操作 | 終了・結果 | 外側の時間 |
|---|---|---:|
| `cargo test -p benitoite --test test_command doc_inherits` | 初回 101。E0475 の補助位置は属性全体ではなく整数リテラルを指すため、試験の期待をそのバイト範囲に訂正した。再確認は 0、4 成功・0 失敗・0 ignored。 | 初回 15.84 秒、再確認 15.59 秒 |
| `cargo fmt --all` | 0。 | 最終整形 4.16 秒 |
| `cargo run -p benitoite --example gen_skill` と `git status --short --branch` | ともに 0。68 ファイルを書き出した。初版の生成物の差は診断一覧の準備エラーの追加だけで、同梱一覧・既存の `.diag.json` に差分はない。 | 13.97 秒、状態の照合 0.13 秒 |
| `cargo test -p benitoite --lib doc_inherits`（最終差分） | 0。1 成功・0 失敗・0 ignored。出現、差し替え、削除の対照と依存のハッシュが一致した。 | 28.17 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットをビルドした。 | 34.64 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。警告なし。 | 31.77 秒 |
| `cargo fmt --all -- --check` | 0。整形差なし。 | 4.33 秒 |
| `cargo test -p benitoite --no-fail-fast --test cli_process --test test_command --test package_command --test reference_examples --test skill_examples --test golden --test spec_examples --test skill_docs --test stdlib_doc_examples` | 101。9 対象すべてを実行した。156 成功・6 失敗・0 ignored。内訳は下表のとおり。 | 95.84 秒 |
| `scripts/check.sh --level work --base <B_WORK> --test test_command --test spec_examples --test reference_examples --test skill_examples --test skill_docs --test stdlib_doc_examples --dry-run` | 0。既定 lib 全件、指定の統合テスト、lint、整形、ソース規約、Skill 生成、仕様カバレッジの選択を確認した。検査自体はこの入口では実行していない。 | 0.40 秒 |
| `git diff --check`、`git rev-parse HEAD`、`git status --short --branch` | 各 0。差分の空白、基準 ID と変更ファイルを照合した。 | 各 1 秒未満 |

| 統合テスト | 成功 / 失敗 | 内訳 |
|---|---:|---|
| `cli_process` | 61 / 3 | `limit_reports::dependency_packages_report_their_conditions_and_function_limits`、`main_check_reports_sources_without_execution`、`scoped_reports::dependency_based_contracts_report_from_the_entry_root`。既存のファイル指定が依存を読まないため E0318。処置は .10。 |
| `golden` | 1 / 1 | `testdata_components_match_their_text` は成功。`golden_suite` は 940 入力中 10 入力で通信制約による不一致。実行の差分比較 296 と check のコア IR 比較 83 は一致。 |
| `package_command` | 20 / 0 | 失敗なし。 |
| `reference_examples` | 1 / 0 | Textkit の出力 `hello-packages` を含め、失敗なし。 |
| `skill_docs` | 8 / 0 | 失敗なし。 |
| `skill_examples` | 3 / 1 | `code_examples_in_hand_written_documents_behave_as_written` の `skill/references/idioms.md:505` だけ、`Http.listen` で通信制約による失敗。63 例中 62 例が成功。 |
| `spec_examples` | 6 / 1 | `spec_and_appendix_examples_are_readable` の `01-02-syntax.md:477` で `Textkit.Slug` に E0318。共有の Markdown 実行器とは別の入口であり、処置は .10。 |
| `stdlib_doc_examples` | 1 / 0 | 失敗なし。 |
| `test_command` | 55 / 0 | 修正・追加した `doc_inherits` 系 4 件を含め、全件成功。 |

通信制約で不一致になった golden は `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` である。Direct と Request の両方で `Operation not permitted (os error 1)` が出た。Skill の例の失敗も同じ理由であった。どちらも基準の既知の失敗と一致し、期待値は変更していない。

## 計画との差と申し送り

D47〜D50 と O107・O112 のうち、この単位の doc 仮入口と共有実行器の範囲を終えた。[R70.06 の移行待ち](../r70.06/results.md#この単位の後に残る入力)のうち、依存付き doc の対照と英語リファレンスの Textkit の例に残る失敗はない。未観測の設定を失敗とする際の診断を E0933 にした。既存の診断期待の変更はない。

対象外の失敗で止まらないよう統合テストに `--no-fail-fast` を付け、[検査表](../checks.md)の `stdlib_doc_examples` も同じ実行に含めた。20 分で停止したコマンドはない。既定 lib 全件と作業末の work は依頼どおり取りまとめが別機で行う。R70.10 に割り当てた三つの実 CLI 試験と仕様例の入口移行、.11 の比較読者の照合は残る。統合の枝からの公開、独立レビュー、設計者の受け入れは担当していない。

## 診断符号の移動（2026-11-27）

設計者の決定に従い、未観測の設定を要求した文書例の準備エラーを、パッケージと依存の群の E0933 へ移した。主文・ラベル・案内、主位置、終了状態、例の静的なエラー期待を満たさない扱いは変更していない。[署名](../signatures.md#診断)の S32 の直後に補足 S32a を加え、署名の項目数は変えていない。

編集前に `git grep` と `rg` で E0933 が未使用であることを確認した。`diag/codes.rs` の定義を E0932 の後へ移し、`modules/load.rs` の発行側、`test_runner/docs/prepare.rs` の判定側、`tests/test_command.rs` の期待を同じ符号にそろえた。既存の CLI 試験を使い、試験や差し込み口は追加していない。

| 再実行したコマンドまたは操作 | 終了・結果 | 外側の時間 |
|---|---|---:|
| `cargo test -p benitoite --test test_command doc_inherits_only_settings_observed_by_the_project`（発行側を変える前、観測する符号の期待だけ変更） | 101。仮本文だけで宣言した依存は拒否されたが、実際の符号が旧符号のままで、新符号の照合に失敗した。 | 2.79 秒 |
| `cargo fmt --all` | 0。 | 4.17 秒 |
| `cargo run -p benitoite --example gen_skill`、`git status --short --branch`、旧符号の `git grep -n` | 生成と状態の確認は 0。68 ファイルを書き出し、診断一覧の E0932 の直後に E0933 があることを確認した。旧符号の検索は終了 1、該当 0 件。未追跡の結果記録を含む `rg` でも 0 件。 | 15.07 秒、状態の照合 0.13 秒、検索は各 1 秒未満 |
| `cargo test -p benitoite --lib doc_inherits` | 0。1 成功・0 失敗・0 ignored。設定の観測とハッシュの照合。 | 30.78 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットのビルドが成功。 | 35.27 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。警告なし。 | 18.67 秒 |
| `cargo fmt --all -- --check` | 0。整形差なし。 | 4.35 秒 |
| `cargo test -p benitoite --no-fail-fast --test cli_process --test test_command --test package_command --test reference_examples --test skill_examples --test golden --test spec_examples --test skill_docs --test stdlib_doc_examples` | 101。9 対象で 156 成功・6 失敗・0 ignored。`test_command` は E0933 の照合を含む全 55 件が成功。失敗した試験名と通信制約の入力は初版の検査と一致した。 | 97.51 秒 |
| 同じ基準・対象を指定した `scripts/check.sh --level work --dry-run` | 0。既定 lib 全件、関係する統合テスト、lint、整形、ソース規約、Skill 生成、仕様カバレッジの選択を再確認した。 | 0.20 秒 |
| `git diff --check` と生成物・診断期待の差分の照合 | 0。生成物の変更は診断一覧だけで、既存の `.diag.json` に差分はない。 | 1 秒未満 |

入口移行 4 件は .10 に引き継ぐ。通信制約による残り 2 試験の入力名は「局所の検査」に記したとおりである。既定 lib 全件と作業末の work は引き続き取りまとめが別機で実施する。20 分で中止したコマンドと git の書き込み操作はない。
