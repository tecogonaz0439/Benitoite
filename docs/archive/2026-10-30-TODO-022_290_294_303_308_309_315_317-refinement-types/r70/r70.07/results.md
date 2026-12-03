# R70.07 の結果

2026-11-27。作業の基準 `B_WORK` は `a9e5f7384fd6c7c3e1ef212267d7ec8371f35fb7`、ブランチは `m014/r70.07`。開始時に `git rev-parse HEAD` と `git status --short --branch` で一致と差分がないことを確認した。Git の書き込み操作は行っていない。

## 変更と署名

`test` のファイル指定は単体として扱う。ディレクトリから集めたファイルには、実ファイルとは別に、指定したディレクトリを `requested` と `root` に、形を `Project` に設定する。明示と収集が同じ実ファイルを指す場合も指定順と重複を保つ。根の `package.bnt` はテストの入口ではないが、収集したファイルが一つもない場合も検査する。値が範囲外なら設定の値の位置に E0930、設定を読めなければ E0101 を報告し、終了 2 とする。設定だけの検査には空の仮入口を使うが、選択された入口や未実行ファイルには数えない。

`fmt` は設定の値や依存によって対象を選ばず、構文として整形する。下位パッケージも走査し、そこにある `package.bnt` も含める。値が範囲外でも構文が正しければ整形する。構文が誤っていれば、設定ファイルでも診断して元の内容を保つ。

パスは `crates/benitoite/` からの相対パスである。

| ファイル | 変更 |
|---|---|
| `src/cli/tools/args.rs`、`src/cli/tools/formatter/mod.rs` | 走査に `Test` と `Fmt` を明示し、`Test` のときだけ根に設定名があるかを返す。`Fmt` の走査は構成を調べず、設定ファイルも整形へ渡す |
| `src/cli/tools/test_runner/mod.rs` | 収集元の指定と形を保ち、設定だけのプロジェクトを通常の検査経路へ渡す。通常実行はほかの入口を従来どおり処理し、上限付きの実行は準備の失敗として実行を拒否する |
| `src/cli/tools/test_runner/check_report.rs` | 設定だけの診断を実際に読んだソースで描画し、テストの入口を作らず報告全体に置く |
| `src/cli/tools/test_runner/docs.rs`、`src/cli/tools/test_runner/report.rs` | doc 付きでも設定の拒否を反映する。実行の文章集計は終了状態から成否を決め、入口数を増やさずに `FAILED` と示す |
| `tests/test_command.rs`、`tests/fmt_command.rs` | 既存の選択と整形の対照に入力を追加。doc のディレクトリ収集を単独で実行できるよう、依存付きの明示指定の対照と分けた |

[S09](../signatures.md#入口型検査計上) の型・構成子・欄は既存のままとした。収集したソースと設定だけの仮入口には同じプロジェクトの形を使う。S10 の公開入口と S11 の内部入口・`CheckRequest`・`CheckResult` は変更せず、設定だけの場合も既存の `check_reachable_with_details` に `require_main: false` を渡す。S03〜S08 と S20 の署名・設定解析・上限選択・適用には手を加えていない。S08 の所有者別予算の照合は .13、S20 の適用は .20 の担当である。診断の表と共有の `*.diag.json` は変更していない。

O108 と O162 のうち、この単位では D48・DET-R24/25 の test/fmt の収集、明示指定での設定不読取、設定の有無と拒否の区別を照合した。D10 の案内と V10 の候補の実 CLI 照合はこの単位では行わない。

## テストの作成時の関門

| テスト | 守る観測と失敗する退行 | 既存の試験が届かなかった範囲 |
|---|---|---|
| `check_report_and_execution_select_the_same_entries_and_functions` | 同じ実ファイルを明示・収集・再指定したときの指定番号、根、関数の順、設定の出どころを照合する。下位パッケージと設定自身を対象から除く。`main.bnt` がなくても受理し、設定の値の誤りや読めない設定は収集が空でも元の診断で拒否する。空の対象を成功として報告する、不正設定を未指定にする、実行と報告で選択を分ける変更で失敗する | 従来の表には有効な設定しかなく、収集が空でも設定を読むか、同じファイルを明示した場合に設定を読まないかを判別できなかった |
| `a_directory_is_expanded_in_path_order_with_itself_as_the_root` | 公開の `test_entries` が各入口の `requested` と `form` を区別して返す。収集したファイルのパスで元指定を置き換えると失敗する | 既存の検査は `path`、`root`、表示名だけを照合していた |
| `doc_inherits_headers_and_directory_root_without_recursing_into_imported_docs` | 下位のファイルの doc が指定した根の依存を使い、取り込んだファイルの失敗する doc を実行しない。親を根に変えるか、単体として検査すると必要な依存が見つからず失敗する | .06 の時点では先に明示指定の対照が失敗し、ディレクトリ収集の対照に到達しなかった |
| `directory_walk_formats_package_settings` | 下位パッケージの設定と範囲外の値も整形し、構文の誤りは設定の行に報告して内容を変えない。テストと同じ対象除外を使う、または上限を評価して拒否する変更で失敗する | 既存の対照は根にある有効な設定だけだった。通常のソースにある構文の誤りだけでは設定の除外を捕まえない |

既存の CLI と公開の `test_entries` を使い、試験専用の公開 API、フラグ、差し替えは加えていない。試験を削除・無効化していない。変更前の対照では `config-only` の非実行の検査報告が `ok`、対象と診断が空、終了 0 となり、期待する終了 2 との比較で失敗した。doc のディレクトリ収集と fmt の有効・範囲外の値を整形する挙動は、基準版でも既に通った。

## 省略と失敗の扱い

| 箇所 | 確認 |
|---|---|
| `collect_bnt_files` の `continue` | 下位のパッケージを枝ごと除く既存の分類である。根に見つけた設定名は、読めるファイルかの判定前に保存する。走査中の I/O エラーは `?` で返し、既存の E0101 で報告する |
| 選択結果から `test_entries` と `bnt_files` がパスの一覧を返す箇所 | `test_entries` はソースの選択だけを返す公開入口であり、通常・非実行・上限付き・doc 付きの各コマンドが設定だけの入力も検査する。`bnt_files` の `Fmt` では設定名の判定自体を行わず、整形時の読み込みと構文の診断は保持する |
| 設定だけの仮入口と検査結果 | 実ファイルと衝突しない空の入口だけを仮想化する。設定と依存は実ファイルから読み、読めない場合や解析が誤った場合に既定値は補わない。仮入口をテストの件数・報告の対象・上限の出どころに使わない。報告では元の位置を描画してからソース表を破棄する |
| その他 | 変更行に `unwrap_or`、`=> true`、`filter_map` の追加はない。収集したファイルの表示名は走査が返した元のパスから作り、`strip_prefix(...).unwrap_or(...)` を取り除いた。仮の上限文字列や `unknown` は加えていない |

## 局所の検査

Cargo は既定機能とローカルのキャッシュを用いた（`CARGO_NET_OFFLINE=true`）。時間はコマンドの外側で測った。最大常駐量は未取得（計画上の非採取）。

| コマンド | 終了・結果 | 外側の時間 |
|---|---|---:|
| `cargo build -p benitoite --bin benitoite`（基準版） | 0。実 CLI の変更前の確認に使用 | 78.98 秒 |
| `cargo test -p benitoite --test test_command check_report_and_execution_select_the_same_entries_and_functions -- --exact`（本体変更前、初回修正後） | 変更前は 101。`config-only` で終了 0 となり失敗。修正後は 0、1 件成功 | 61.29 秒、24.16 秒 |
| `cargo test -p benitoite --test test_command doc_inherits_headers_and_directory_root_without_recursing_into_imported_docs -- --exact`（本体変更前） | 0。分けたディレクトリ収集の対照が基準版でも通った | 0.29 秒 |
| `cargo test -p benitoite --test fmt_command directory_walk_formats_package_settings -- --exact`（本体変更前） | 0。有効と範囲外の値の整形が基準版でも通った | 1.93 秒 |
| `cargo test -p benitoite --no-fail-fast --test cli_process --test test_command --test golden --test spec_examples --test skill_docs --test fmt_command` | 101。順に成功/失敗は 61/3、52/1、1/1、6/1、8/0、23/0。追加対照はすべて成功。失敗の内訳は下記 | 134.12 秒 |
| `cargo test -p benitoite --lib bnt_files_` | 0。辞書順とリンクの除外、読めないディレクトリの報告の 2 件成功 | 52.51 秒 |
| `cargo test -p benitoite --lib summary_is_ok_only_when_the_exit_status_is_zero` | 0。文章の集計の 1 件成功 | 0.13 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットをビルド | 40.39 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットで警告なし | 40.75 秒 |
| `cargo fmt --all -- --check` | 0。整形の差分なし | 4.59 秒 |
| `cargo run -p benitoite --example gen_skill` と `git status --short` | 0。68 ファイルを書き出し、同梱 Skill と生成 Rust に差分がないことを確認 | 0.67 秒、照合 1 秒未満 |
| 実 CLI の `test --check --report=json .`、`fmt .`、`fmt --check .`、`test --check --diagnostics=json package.bnt` | 同じ設定だけのディレクトリで順に終了 2、0、0、2。初回の E0930 は設定の 2 行 21 列、入口は 0。直接指定の診断は E0913 | 計 1.36 秒 |
| `cargo test -p benitoite --test test_command`（最終差分） | 101。52 件成功、依存付き doc の移行待ち 1 件のみ失敗。設定だけの検査を通常の test と同じ到達範囲にそろえた後に再確認 | 9.69 秒 |
| `git diff --check`、`git status --short --branch`、`git rev-parse HEAD` | 0。差分の空白・ファイルの範囲・基準の不変を確認 | 各 1 秒未満 |

実 CLI の対照は `main.bnt` のない同じディレクトリで行った。初期の `package.bnt` は `limits`、空白 5 個・`proof-steps`・空白 4 個・`"0"`、`end limits` の 3 行とした。fmt の後は値を変えず、字下げ 2 個と鍵の後の空白 1 個になった。

統合テストの失敗は次のとおりである。入口移行待ちの診断と通信制約を区別し、期待値は変更していない。

| 対象 | 失敗した試験と理由 |
|---|---|
| `test_command` | `doc_inherits_explicit_entry_headers_without_recursing_into_imported_docs`。単体の依存宣言と doc 仮入口に E0932、`Words.Word` に E0318。旧テストの前半を分けたもので、.09 の担当 |
| `cli_process` | `main_check_reports_sources_without_execution`、`limit_reports::dependency_packages_report_their_conditions_and_function_limits`、`scoped_reports::dependency_based_contracts_report_from_the_entry_root`。単体の入口で設定を読まないため依存の import に E0318。.10 の担当 |
| `spec_examples` | `spec_and_appendix_examples_are_readable`。01-02 の 477 行の例で `Textkit.Slug` に E0318。.10 の担当 |
| `golden` | `golden_suite` の 940 入力中、下記 10 入力だけが不一致。Direct・Request ともネットワークの操作に `Operation not permitted (os error 1)` が出た |

通信制約に該当したファイルは `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` である。[R70.06 の記録](../r70.06/results.md)と同じ入力だった。

## 計画との差と申し送り

変更は本番の Rust で 210 行追加・55 行削除、テストで 155 行追加・19 行削除。予定した署名の変更はない。作業ファイルには、設定だけの拒否を各モードと文章集計に伝えるため、検査報告・doc 実行・結果の報告も含めた。局所の統合テストは `--no-fail-fast` を付け、入口移行待ちの失敗でほかの検査が止まらないようにした。20 分で中止したコマンドはない。

.09 は分けた `doc_inherits_explicit_entry_headers_without_recursing_into_imported_docs` の入力をプロジェクト指定へ移す。ディレクトリ収集の対照は先に通してあり、.09 で見るのは仮入口の設定・依存の継承と元の位置である。.10 の三つの実 CLI テストと仕様例は既定の割り当てを維持する。.13 と .20 への上限適用の引き継ぎも変更しない。既定 lib の全件と作業末の `work` は指示どおり取りまとめが別機で行う。
