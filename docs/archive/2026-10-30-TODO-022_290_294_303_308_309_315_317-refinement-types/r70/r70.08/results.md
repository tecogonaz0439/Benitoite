# R70.08 の結果

2026-11-27。基準 `B_WORK` は `06967fd719b3b41431364ca4a1712cf299968745`、ブランチは `m014/r70.08`。着手前に HEAD と差分がないことを確認した。Git の書き込み操作は行っていない。

## 編集先と読み込みの入口

`package add` と `update` はディレクトリ、`main.bnt`、`package.bnt` を編集対象として受け付ける。同じ根では従来と同じ順に、依存の記述がある入口、依存の記述がある設定、設定、入口から書き込み先を選ぶ。他の既存ファイルを指定した場合は、そのファイルや隣の設定を読む前に E0927 で拒否する。明示した `package.bnt` がない場合は E0101 のままである。

編集後の依存の検証には、編集先とは別にプロジェクトの `EntrySpec` を組み立てる。元の指定と根を保持し、`main.bnt` がないときは読み込みにだけ空の仮入口を渡す。`move` は任意のファイルの先頭を移せるままとし、通常の読み込みの入口を作らない。移動後の設定の検査と書き込みに失敗した場合の復元も保つ。

| ファイル（`crates/benitoite/` からの相対パス） | 変更 |
|---|---|
| `src/cli/tools/package/mod.rs` | 編集対象には実文書だけを保持する。追加・更新の仮編集と、書き込み直前の検証でプロジェクトの読み込みを使う。更新対象がない場合は根を列挙せず、読んだ文書の上限だけを検査する。 |
| `src/diag/codes.rs`、`skill/references/diagnostics.md` | E0927 の `entry` の案内を S33 の文に変更し、診断一覧を再生成した。符号・主文は変更していない。 |
| `tests/package_command.rs` | 実 CLI で編集先・読み込み・書き込まなかったファイルを照合する。旧 `check main.bnt` の 6 呼び出しを `check .` に移した。 |

[S09〜S11](../signatures.md#入口型検査計上) の型・既存の公開入口は変更していない。S09 の既存の欄を使い、編集に限って明示したファイルもプロジェクトとして検証する。S31 の上限の配置診断は、入口と設定で編集対象の別名にかかわらず返す。S32 の単体読み込みは変更せず、他のファイルへの生成には E0932 でなく S33 の E0927 を使う。S03〜S08・S20 の既存の型・署名・欄・公開範囲は変更していない。S08 の所有者別参照と S20 の実行時の適用は、予定どおり .13 と .20 の担当である。

[診断の期待の照合](../checks.md#診断の期待の照合)では、基準で追跡している `*.diag.json` 573 件に対し A/M/D は 0 件だった。未追跡の該当ファイルも 0 件で、E0927 や旧案内を含む既存の期待はなかった。指紋を記録する行はない。

## テストの作成時の関門

| テスト | 守る観測と、失敗する退行 | 既存の試験で届かなかった範囲 |
|---|---|---|
| `add_update_project_targets_preserve_limits_and_reject_other_files` | 三つの指定で追加・更新し、設定の `limits` とコメントを保つ。入口がない場合は不正な上限を E0930 で拒否し、入口を作らない。他のファイルを指定したときは終了 2 と E0927 の案内を出し、どのファイルも変えない。任意ファイルの隣の設定を編集したり、仮入口を単体にしたりすると失敗する。 | 従来の設定指定の対照は上限と `update` を含まず、任意ファイルの隣に編集可能な設定がある場合を扱っていなかった。 |
| `usage_errors_and_terminal_controls_do_not_change_other_files` | 設定のない任意ファイルへの追加を E0927 で拒否する。単体の `language` とローカル import は検査でき、改行を含む名前のファイルから `move` できる。出力中のパスは改行を逃がし、コメントは設定へ移す。 | 従来は任意ファイルに追加して出力の行数を確かめていた。追加を拒否しても任意ファイルの移動と端末表示が保たれるかは観測していなかった。 |
| `rejected_commands_do_not_write_files_and_support_json_diagnostics` | `main.bnt` を明示した追加で二か所の `language` を E0911 とし、入口 1 行 1 列と設定 2 行 1 列を示す。編集対象だけを単体として検証したり、別名の範囲だけを見たりすると失敗する。 | ローダの重複テストは、仮編集を渡す `package` の検証と書き込みの有無を扱わない。 |
| ハッシュ・移動・コメント・不正 `effects` の既存 4 件 | 実際の依存を読む `check .` で、古いハッシュの E0919 と更新後の受理、移動の前後での import の到達、コメント保持、不正 `effects` の E0929 と更新後の受理を照合する。 | ファイル指定の検査では依存が E0932 になり、移動後に設定を読まなくても成功しうる。 |

いずれも実プロセスと実ファイルを使い、試験専用の公開関数・引数・差し替えを加えていない。設定先の旧テストは、三指定の対照と別名なしでは未記録の依存を更新しない対照に分けた。削除・無効化はない。既存の上限の診断の対照と、更新対象がない根を列挙しない対照も残した。差分は本番 Rust が 93 行追加・67 行削除、統合テストが 99 行追加・17 行削除である。

## 誤りと意図した省略

新しい `unwrap_or`、`=> true`、`continue`、`filter_map` はない。仮入口を使うのはディレクトリか設定の指定で実入口が見つからないときだけである。任意のファイルは E0927、読めない対象や `NotFound` 以外の I/O エラーは E0101 とする。仮入口名が既存の項目と重なれば次の名前を調べ、存在確認の失敗を空のソースには変えない。

既存の `validate` の `filter_map` は、編集する別名に対応する依存側の設定の表示名だけを集める。依存のパスが欠けるか解決に失敗したときは表示名を集められないが、読み込みが依存宣言の位置に出した診断は別名の範囲で報告する。位置がないかソース表に見つからない診断は既存の分岐で報告する。入口と設定の上限の診断と E0911 を別名とは独立に報告する規則も変えていない。`update` の既存の `continue` は、仮編集の検証を通りハッシュとエフェクトが同じ場合にだけ書き換えを省く。最後にも対象全体を検証する。

## 局所の検査

Cargo は既定の機能で、依存はオフラインのキャッシュから読んだ。各 Cargo コマンドの上限は 20 分とした。時間はコマンドの外側で測った。最大常駐量は計画上の非採取である。

| コマンドまたは操作 | 終了・結果 | 外側の時間 |
|---|---|---:|
| `cargo test -p benitoite --test package_command`（本番の変更前、追加した対照あり） | 101。任意ファイルへの追加は、隣に設定がある場合に終了 0、ない場合に E0932 となり、どちらも期待した E0927 に達しなかった。初回の E0911 の対照は JSON の `start` の参照が不足していたため、その参照を直して基準版での通過を確認した。再実行は 18 成功・2 失敗・0 ignored。 | 72.59 秒、2.84 秒 |
| `cargo fmt --all`、`cargo fmt --all -- --check` | すべて 0。最終差分に整形の残りなし。 | 整形 4.09 秒、検査 4.36 秒、最終検査 5.88 秒 |
| `cargo run -p benitoite --example gen_skill`、`git status --short` | 0。68 ファイルを書き出した。生成物の差は診断一覧の E0927 の案内 1 行だけで、同梱一覧に差分なし。 | 19.24 秒、状態の照合は 1 秒未満 |
| `cargo test -p benitoite --test package_command`（修正後の初回） | 101。19 成功・1 失敗・0 ignored。単体のローカル import の入力の型名を旧名 `Int` で書いていたため、`Integer` に直した。 | 6.42 秒 |
| 実 CLI の `package add Text --path=deps/words other.bnt --diagnostics=json` と `package update Text other.bnt --diagnostics=json` | 両方とも終了 2、E0927、主位置なし、標準出力なし。案内は `specify a project directory containing main.bnt, or create package.bnt`。同じ根に置いた `main.bnt`、`package.bnt`、`other.bnt` はすべて不変。 | 下の対照と計 0.10 秒 |
| 実 CLI の `check main.bnt` と `check --diagnostics=json .` | 同じ根の設定に `proof-steps "0"` を置いた。前者は 0・診断なし、後者は 2・E0930（`package.bnt` の 2 行 15 列）。 | 上に含む |
| `cargo test -p benitoite --lib cli::tools::package::tests` | 0。5 成功・0 失敗・0 ignored。先頭の編集・コメント・改行とエフェクトの集計。 | 49.34 秒 |
| `cargo build -p benitoite --all-targets` | いずれも 0。全ターゲットのビルドが成功。 | 36.51 秒、最終差分 0.15 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | いずれも 0。警告なし。 | 43.68 秒、最終差分 0.31 秒 |
| `scripts/check.sh --level work --base <B_WORK> --test package_command --test golden --test cli_process --test skill_docs --dry-run` | 0。整形・lint・既定 lib・指定の統合テスト・ソース規約・Skill 生成・仕様カバレッジの選択を確認した。実行はしていない。 | 0.66 秒 |
| 指定の統合テスト 6 対象に `--no-fail-fast -- --list` | 0。起動順に `cli_process` 64、`golden` 2、`package_command` 20、`skill_docs` 8、`spec_examples` 7、`test_command` 53 件。 | 4.24 秒 |
| `cargo test -p benitoite --test cli_process --test test_command --test package_command --test golden --test spec_examples --test skill_docs --no-fail-fast` | 101。6 対象とも実行した。下表に内訳を示す。 | 93.67 秒 |
| `cargo test -p benitoite --test package_command`（最終差分） | 0。20 成功・0 失敗・0 ignored。ローカル import の試験入力の値を `return 7` に直し、単体の検査と任意ファイルの移動も通った。 | 2.96 秒 |
| `BENITOITE_GOLDEN_FILTER=packages/ cargo test -p benitoite --test golden golden_suite` | 0。パッケージの 50 入力が一致。実行の差分比較 17、check のコア IR 比較 7、整形の性質の検査 49 を含む。 | 23.18 秒 |
| `git diff --check`、`git rev-parse HEAD`、`git status --short --branch` | 各 0。差分の空白、基準 ID と変更ファイルを照合した。 | 各 1 秒未満 |

統合テストの結果は起動順に示す。`package_command` を除く 5 対象の入力と処理系は再検査時も同じである。どの対象にも ignored はなかった。

| 対象 | 成功 / 失敗 | 失敗の内訳 |
|---|---:|---|
| `cli_process` | 61 / 3 | `limit_reports::dependency_packages_report_their_conditions_and_function_limits`、`main_check_reports_sources_without_execution`、`scoped_reports::dependency_based_contracts_report_from_the_entry_root`。ファイル指定のままで依存を読まないため E0318。処置は .10。 |
| `golden` | 1 / 1 | `testdata_components_match_their_text` は成功。`golden_suite` は 940 入力中 10 入力で通信制約による不一致。実行の差分比較 296、check のコア IR 比較 83 は一致。 |
| `package_command` | 19 / 1 → 20 / 0 | ローカル import の試験入力が値を返す文を欠き、E0416。入力を直して全件を再実行した。 |
| `skill_docs` | 8 / 0 | なし。 |
| `spec_examples` | 6 / 1 | `spec_and_appendix_examples_are_readable`。01-02 の 477 行の例で `Textkit.Slug` が見つからず E0318。処置は .10。 |
| `test_command` | 52 / 1 | `doc_inherits_explicit_entry_headers_without_recursing_into_imported_docs`。単体の依存と doc の仮入口に E0932、`Words.Word` に E0318。処置は .09。 |

通信制約で不一致になった `testdata/network/` の入力は `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` である。いずれも Direct と Request で `Operation not permitted (os error 1)` が出た。入力名は [R70.07 の記録](../r70.07/results.md#局所の検査)と一致した。期待値は変更していない。

## 計画との差と申し送り

D51 と O109 のこの単位の実装・局所検査を終えた。[R70.06 の移行待ち](../r70.06/results.md#この単位の後に残る入力)のうち、.08 が受け持つ `package_command` に残る失敗はない。公開の署名と設計判断に変更はない。先頭の整形は既存の経路でコメントと `limits` を保持できるため、`edit.rs` は変更していない。

対象外の失敗で後続のテストを止めないよう、統合の一括実行には `--no-fail-fast` を付けた。20 分で中止したコマンドはない。既定 lib 全件と作業末の `work` は依頼どおり取りまとめが別機で行う。残る入口の移行は .09 と .10、設計書と移行案内の反映は D10、公開候補の実 CLI との照合は V10 の割り当てを維持する。
