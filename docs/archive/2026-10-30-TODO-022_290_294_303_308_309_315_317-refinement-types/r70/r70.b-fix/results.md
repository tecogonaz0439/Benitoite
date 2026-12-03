# R70.B-fix の結果

作業枝は `m014/r70.b-fix`、基準 B_WORK は `ef628b8c1754626ad51669490ae696fb8077d9f6`。作業前に HEAD と差分のない状態を確認した。

## 入口変更で失敗した試験と処置

変更前の lib 全件で、単体の入口への切り替えが原因の失敗は次の 2 件だった。どちらも依存を読む前提で入力を用意していたが、単体の入口は設定を読まず、入口本文の依存宣言も受け付けない。該当する 2 件に絞った実行で、名前解決と型検査に進む前に読み込みで止まることを確認した。

| 試験 | 変更前の診断 | プロジェクトとして検査する入力と確認する診断 |
|---|---|---|
| `typeck::pattern_ext::tests::extensible_source_patterns_keep_package_and_nested_context` | 最初のパッケージ外の対照で、根の設定を読まず `Dep.Types` に E0318 が 1 件。期待は E0601 が 1 件。 | パッケージ外の対照だけを移した。各対照の診断の符号と件数を引き続き比較する。未網羅や失敗しうる束縛の診断では、反例、主位置のバイト範囲、依存側の型宣言を指す補助位置、案内も従来どおり照合する。 |
| `typeck::tests::diagnostics_batch4::same_named_types_use_one_qualification_table` | 最後の対照で、本文先頭の依存宣言 2 件に E0932、`Tk.Api` と `Words.Api` に E0318 が出て、期待の 1 件に対して 4 件。 | `Tk` と `Words` を使う最後の対照だけを移した。診断 1 件と `` expected `Words.Slug.Box`, found `Tk.Slug.Box` `` の比較を保ち、符号が E0401、主位置が `main.bnt` の `L.make()` 全体であることも照合する。 |

[R70.10 のメモリ検査の移行](../r70.10/results.md#変更と署名の対応)と同じく、依存が必要な入力だけにプロジェクトを明示した。型検査の試験では診断が出た場合も名前解決の結果と照合できるよう、試験用の `load_project_files` を呼ぶ `check_files_in_project` を試験用モジュールに置いた。読み込みでは公開のメモリ入口と同じ `EntryForm::Project` で仮の根 `/root` を指定する。単体とプロジェクトはそれぞれの読み込み結果を同じ補助関数に渡し、前段に誤りがある場合は次の段へ進まない。パッケージ内やローカルモジュールだけを使う対照は単体のままである。

依存側で将来追加される形を入れ子のパターンの網羅性検査で見落とす退行や、別々の依存パッケージにある同名型を診断で区別できなくなる退行は、ローカルの対照だけでは検出できない。既存の 2 試験で引き続き確認し、期待値の緩和、入力の変更、試験の追加・削除は行っていない。Rust の差分はテストと補助の 47 行追加・15 行削除で、本番コードに差分はない。

## 局所の検査

Cargo はオフラインで実行した。所要は外側の経過時間である。

| コマンド | 終了と結果 | 所要 |
|---|---|---:|
| `cargo test -p benitoite --lib`（基準版） | 101。2,175 成功、8 失敗、既存の ignored 34 件、絞り込み 0 件。失敗は入口変更の 2 件と通信制約の 6 件。 | 251.06 秒 |
| `cargo test -p benitoite --lib -- <上表の試験名 2 件> --exact`（基準版と移行直後） | 基準版は 101 で 2 失敗。移行直後は 0 で 2 成功。 | 0.84 秒、31.47 秒 |
| `cargo test -p benitoite --lib`（最終差分） | 101。2,177 成功、6 失敗、既存の ignored 34 件、絞り込み 0 件。入口変更による失敗は 0 件。 | 138.99 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings`（最終差分） | 0。全ターゲットで警告なし。 | 76.79 秒 |
| `cargo fmt --all -- --check`（最終差分） | 0。初回に指摘されたアサーションの改行を直した。 | 4.56 秒 |

基準版と最終差分で失敗した次の 6 件は、いずれも通信を要する `runtime::io::http::tests` の試験である。ソケットの準備が `Operation not permitted`（OS エラー 1）で失敗した。[群 B より前の既知の失敗](../r70.03/results.md#検査)と同じで、今回は除外せずに実行した。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

## 計画からのずれ

[検査の割り当て](../checks.md#作業末の既定-lib統合lint-と群の-short)では、群 B の各単位の担当が局所の対象を絞って検査し、既定 lib の全件は取りまとめが別機の作業末検査で実行する。担当の局所検査に lib 全件が入っていなかったため、この 2 件は [R70.06 の移行待ちの表](../r70.06/results.md#この単位の後に残る入力)に載らなかった。群 B の取り込み候補に未処置の入力を残さないという[群 B の完了条件](../units.md#群-b--単体project収集編集の入口)に対し、取り込み後の作業末検査で 2 件を検出し、この作業で処置した。

## 群 B のレビューの処置

追作業の基準は `a5f8f0038a3b85a50dc6399903b7e9623f675674`。開始時の作業木に差分はなかった。レビュー原本は別の作業木の統合枝（`cd5be43431355f7e02f15d33dd0356ec95f228a7`）から読み、[所見別の処置](../../reviews/RV-R70.B-handling.md)を記録した。git の書き込みはしていない。

| 所見 | 処置と根拠 |
|---|---|
| M1 | 英語リファレンスの 3 箇所を修正した。根の設定を読むのはディレクトリ指定であり、Textkit の例をファイル指定すると E0932・終了 2 となる。`add/update` のファイル指定は `main.bnt` と既存の `package.bnt` に限る。 |
| L1 | E0933 の文を案内欄へ移し、設定を再現する読み込みで `help` を付けた。文書例の JSON に案内が 1 件出ることを既存の 2 対照で照合し、同梱 Skill を再生成した。 |
| L2 | `cli_keeps_file_and_directory_entry_forms` で、隣の `package.bnt` がディレクトリでもファイル指定の check と run が成功し、検査報告の上限の出どころが無指定ではすべて `default`、上書き時は指定した上限だけ `commandLine` となることを照合した。同じ根のプロジェクト指定は E0101・終了 2。 |
| L3 | `package_command` の既存の表に `main.bnt` がある根の `package.bnt` 明示と絶対パスの `--path` の組を戻した。`add`・`update` で設定を編集し、`main.bnt` は変えないことを確かめる。 |
| L4 | JSON の集計は変更せず、設定だけで拒否した場合の集計の表し方を [R70.25](../units.md#群-e--既定値の判断と引き渡し) へ申し送った。 |
| L5 | `entry_form_controls_config_and_dependency_loading` で単体の診断を E0932（依存宣言）と E0318（`Kit.Tool` の探索）の 2 件に固定し、両方の主位置を照合した。 |
| I1 | doc の仮入口の正規化は変更しない。 |
| I2 | `fmt/header.bnt` の比較用の合成の入口は変更しない。 |
| I3 | [K10 へ渡す差](../r70.11/results.md#k10-へ渡す差)に E0933 と E0927 の案内が比較に現れないことと、`try_actions_inventory` の `direct` が単体として検査することを追記した。 |
| I4 | 設計書は変更せず、D10 で照合する箇所を [R70.25](../units.md#群-e--既定値の判断と引き渡し) へ申し送った。英語リファレンスの既知の差は M1 の処置に含む。 |

### レビュー処置後の局所の検査

Cargo はオフラインで実行した。所要は外側の経過時間である。

| コマンド | 終了と結果 | 所要 |
|---|---|---:|
| `cargo test -p benitoite --test test_command doc_inherits_only_settings_observed_by_the_project -- --exact`（案内の実装前） | 101。1 失敗。新しい照合で E0933 の `helps` が空であることを再現した。 | 29.96 秒 |
| `cargo run -p benitoite --example gen_skill` | 0。68 ファイルを生成し、差分は診断リファレンスの E0933 だけ。 | 8.61 秒 |
| `cargo test -p benitoite --lib pipeline::tests::entry_form_controls_config_and_dependency_loading -- --exact` | 0。1 成功。単体の診断 2 件と位置が一致した。 | 19.29 秒 |
| `cargo test -p benitoite --test reference_examples` | 0。1 成功。Textkit の例を含む。 | 6.46 秒 |
| `cargo test -p benitoite --no-fail-fast --test cli_process --test package_command --test test_command --test skill_docs` | 0。`cli_process` 64、`package_command` 20、`test_command` 55、`skill_docs` 8 件成功。単体の上限の出どころと設定名のディレクトリ、編集対象の組、E0933 の案内、生成物を照合した。 | 27.07 秒 |
| `cargo test -p benitoite --lib` | 101。2,177 成功、既存の ignored 34 件、通信制約による 6 件だけ失敗。[前回の局所の検査](#局所の検査)に列挙した試験と同じで、いずれも OS エラー 1。絞り込み 0 件。 | 126.89 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットで警告なし。 | 8.30 秒 |
| `cargo fmt --all -- --check` | 0。書式差なし。 | 4.47 秒 |

英語リファレンスの Textkit の例を一時ディレクトリに展開し、実 CLI でも照合した。`benitoite run --diagnostics=json main.bnt` は E0932 と E0318 を返して終了 2、`benitoite run --diagnostics=json .` は `hello-packages` を出力して終了 0 だった。
