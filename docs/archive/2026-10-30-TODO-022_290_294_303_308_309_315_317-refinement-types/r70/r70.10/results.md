# R70.10 宣言の収集・derive・外部照合の入口

2026-11-27。基準 B_WORK は `0ac1c56ef22322247df43aeaf00c14ada1debcce`（R70.09）。ブランチは `m014/r70.10`。開始時の作業木に差分はなかった。

## 変更と署名の対応

| ファイル（`crates/benitoite/` からの相対パス） | 変更と [署名](../signatures.md#入口型検査計上)との対応 |
|---|---|
| `tests/declarations.rs` | `package.bnt` に `uses` を書いた行だけを S10 の `check_files_in_project` へ移した。E0912 の主位置は `package.bnt` の `uses Log` 全体と照合する。宣言の在庫の既存試験では、依存のカスタム関数 `Kit.Helpers.text` の解決名と型、入口と依存の設定および依存モジュールの SHA-256 を照合する。 |
| `tests/spec_examples.rs` | AST に依存宣言がある例だけ S10 のメモリプロジェクトで検査する。読み込んだソースの表示名を検査用の入力と比較する。`01-02-syntax.md:477` では `../packages/textkit/package.bnt` と `../packages/textkit/Slug.bnt` が必要である。E0932 は読み込みの失敗として扱う。 |
| `tests/cli_process.rs`、`tests/cli_process/{limit_reports,scoped_reports}.rs` | 依存が必要な三つの入力に限り、実 CLI の check・run にディレクトリを渡す。S09 の元の指定・実入口・根を区別して比較する。ソース表では入口と依存の両方の設定および依存モジュールとハッシュ、会計では同名パッケージの二つの別名・関数・条件、起点付き契約では依存のソースと入口の観測パスを確認する。 |
| `src/external/tests.rs`、`src/external/check.rs` | 依存付きの配置の対照を S10 のプロジェクトへ移した。依存を入口に書く場合と設定に書く場合の両方で、依存側の設定・モジュールを読み、`Alias.Distance.externalFn` を依存側の `wasm/impl/x.wasm` で照合する。`x.wasm` は E1003 とし、主位置のファイルと文字列リテラルの全バイト範囲を照合する。`check_all` の処理は変えず、依存の根を復元できる前提をコメントに記した。 |
| `src/pipeline/declarations.rs`、`examples/derive_inventory/mod.rs` | 収集は通常の検査と同じローダへ、依頼された S09 の形のまま渡す。derive は既存どおり、指定を `requested` に、正規化した `--root` を `root` に保ち、実ファイルではない入口をプロジェクトとして組み立てる。両者の契約をコメントに記した。 |

S03〜S08・S20 の既設の型と署名、S09〜S11 の入口、検査結果と共通経路の署名を変更していない。読み込みから次の段へ進む条件と診断の発行側も変更していない。依存の予算の本文への適用と四つの実行上限の適用は、この単位の範囲に含まない。

ローダは `dependency_location` を使って `entry.root` から依存の相対パスを正規化する。外部照合はローダから受け取った入口・設定の AST から、同じ関数で別名ごとの根を求める。単体の依存宣言は E0932、入口と設定の両方にある依存宣言は E0911 となり、どちらも外部照合には進まない。このため、外部照合が参照する依存宣言の出どころが読み込みと異なることはない。照合時の正規化が I/O に失敗する場合は、従来どおり外部の宣言のパスに E1001 を出す。

## テストの作成時の関門

| 持ち主の境界と試験 | 守る観測と失敗する退行 | 既存の試験で届かなかった範囲 |
|---|---|---|
| 公開のメモリ検査。 `file_uses_loading_merges_functions_and_rejects_config_declarations` | 設定の `uses` は E0912 だけを報告し、主位置が設定の元バイトを指す。設定を読み飛ばす、別ファイルや別位置を主位置にする変更で失敗する。 | 通常モジュールの `uses` の合併や一般の設定の拒否では、ファイル先頭の `uses` に対する診断を確かめられない。 |
| 宣言の在庫。 `inventory_json_preserves_resolved_types_order_spans_and_input_hashes` | 設定と依存の元バイトを記録し、依存のカスタム関数の署名を取得する。仮入口を単体にする、依存の設定を在庫から落とす、依存名をローカル名で代用する変更で失敗する。 | 従来の行はカスタム関数を同じ根に置いており、仮入口から依存を解決する必要がなかった。 |
| 仕様例の検査。 `spec_and_appendix_examples_are_readable` | `Textkit.Slug` を読み、仕様例の名前解決へ進む。依存の読み込みを止めるか、型の診断が出るだけで依存の未到達を成功として数える変更で失敗する。 | 通常の構文解析だけでは、作業用に用意したモジュールの読み込みと名前解決まで進んだかは分からない。 |
| 実 CLI。 `main_check_reports_sources_without_execution`、`dependency_packages_report_their_conditions_and_function_limits`、`dependency_based_contracts_report_from_the_entry_root` | 通常と JSON の check の終了状態、報告のソース名・ハッシュ・別名別の会計、起点付き契約、run の許可時の終了 0 と不許可時の E0512・終了 2 を保つ。依存を外す、二つの `Kit` を一つと数える、契約の起点を依存の根に変えると失敗する。 | ローダの試験は、読んだソースが CLI の出力と会計に現れるか、実行前の許可の照合と同じ根を使うかを扱わない。 |
| 外部照合を含む公開のメモリ検査。 `module_roots_and_package_wasm_boundaries` | 依存の読み込みとコンポーネントの照合を同じ依存の根で行い、配置違反は E1003 だけを外部宣言の元位置に報告する。入口の根を代用した場合や入口の設定を見ない場合は失敗する。単体側では隣に名前付きの設定があってもローカルの外部宣言を照合できる。 | 単体のコンポーネントのパスの試験は、依存の別名と設定の出どころを変えた場合の根の一致を確かめない。 |

既存の公開入口と実 CLI を使い、本番の公開範囲・フラグ・差し込み口は追加していない。テストの削除、無効化、期待ファイルの更新はない。

基準版では CLI の三つの対照と仕様例が、必要なそれぞれの依存名に対する E0318 で失敗した。宣言の対照では設定を読まず、期待する E0912 がなかった。外部の対照では `wasm/impl/x.wasm` が単体の E0932 と `Alias.Distance` の E0318 で止まった。derive は基準版で既にプロジェクトを明示していたため、既存試験を拡張した状態で仮入口だけを単体に替えて実行した。`Kit.Helpers` の E0318 で失敗することを確認してから、元のプロジェクト指定へ戻した。

## 省略と失敗の扱い

- 仕様例の既存の `filter_map` は依存宣言以外のヘッダを仮の依存ファイルの準備から外す。構文検査で必要な `path` がなければ失敗する。構文検査を通した AST に `path` がない場合も、単体として検査し直さず、テストの不変条件の違反として `expect` で止める。標準モジュールには空の代用ファイルを作らず、既存の `continue` を保つ。標準モジュールの読み込みは実際の標準ソースを使う。
- 仕様例の束縛検査は従来どおり本体の型の診断を数えない。読み込みの診断に E0932 を加え、読み込み段で拒否した例は束縛検査を済ませた例として数えない。見込んだ依存ソースが出力にない場合も失敗する。
- 宣言と外部の対照で、診断符号の比較に `None` も含める。符号がない内部診断を除いて成功とすることはない。宣言の対照が数えるのは誤りであり、警告の扱いは従来どおりである。外部の対照では配列の `None` は診断なしの期待、設定の `None` は入口に依存宣言を置いた対照を指す。実際の解析・I/O の失敗を空の設定に変えない。
- 変更箇所に新しい `unwrap_or`、`=> true`、`continue`、`filter_map` はない。収集と外部照合の既存の省略条件やエラー処理は変えていない。

## 局所の検査

所要は外側の時間であり、能動時間ではない。最大常駐量はこの単位の採取対象外である。

| コマンド | 終了と出力の要約 | 所要 |
|---|---|---:|
| `cargo test -p benitoite --no-fail-fast --test cli_process --test declarations --test spec_examples`（基準版） | 101。順に 61 成功・3 失敗、36 成功・1 失敗・1 ignored、6 成功・1 失敗。すべて上記の入口移行待ち。 | 124.56 秒 |
| `cargo test -p benitoite --lib external::tests::module_roots_and_package_wasm_boundaries -- --exact` | 基準版は 101、1 失敗。入口移行後は 0、1 成功。 | 58.74 秒、18.07 秒 |
| `cargo test -p benitoite --test declarations inventory_json_preserves_resolved_types_order_spans_and_input_hashes -- --exact`（仮入口を一時的に単体指定） | 101。1 失敗。`Kit.Helpers` に E0318。プロジェクト指定に戻した後の成功は下の統合テストに含む。 | 6.81 秒 |
| `cargo build -p benitoite --all-targets` | 0。処理系、テストターゲット、`derive_inventory` と `benitoite` を含む。 | 33.19 秒 |
| `cargo run -p benitoite --example gen_skill`、`git status --short` | 0。68 ファイルを書き出した。診断リファレンスと埋め込み表を含め、生成物の差は 0。既存の `.diag.json` に差はない。 | 0.52 秒（生成） |
| `cargo test -p benitoite --lib external::tests::` | 0。34 成功。配置の対照と読み込み後の正規化の失敗を E1001 とする対照を含む。 | 14.57 秒 |
| `cargo test -p benitoite --lib entry_form_controls_config_and_dependency_loading` | 0。1 成功。単体の E0932 と重複の E0911 の位置、および読み込んだソースを確認。 | 0.39 秒 |
| `cargo fmt --all -- --check`、`git diff --check` | 0。書式と差分に問題なし。 | 15.34 秒（fmt） |
| `python3 -B tools/derive/derive.py check --root tools/derive/examples --config tools/derive/examples/derive.json` | 0。生成した管理領域と既存の生成記録が一致し、`tools/derive/examples/` に差分なし。 | 2.07 秒 |
| `cargo test -p benitoite --no-fail-fast --test cli_process --test test_command --test package_command --test reference_examples --test skill_examples --test declarations --test golden --test spec_examples --test skill_docs` | 101。全 9 対象で 196 成功、通信制約による 2 失敗、既存の 1 ignored。入口移行に関する失敗は 0。 | 142.39 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。警告なし。 | 41.22 秒 |
| `python3 -B tools/derive/test_derive.py`（初回、統合テストと並行） | 1。66 成功・1 エラー。`JsonGeneration.test_custom_whole_generic_field_keeps_existing_json_scope` の apply が、現在の生成計画と manifest の不一致を報告した。 | 168.87 秒 |
| `python3 -B tools/derive/test_derive.py -v JsonGeneration.test_custom_whole_generic_field_keeps_existing_json_scope`（単独の対照） | 0。1 成功。 | 2.00 秒 |
| `python3 -B tools/derive/test_derive.py`（ビルドと統合テストの終了後） | 67 成功、`OK`。前後の `shasum -a 256` と `cmp` は終了 0。CLI と `derive_inventory` の SHA-256 は実行前後で一致した。 | 129.53 秒（自己検査） |

初回の derive の自己検査中に、統合テストが CLI を再ビルドした。生成の manifest はそのバイナリも入力として扱うため、再検査ではバイナリを更新するコマンドを並行させなかった。再検査の Python の出力は `OK` だったが、続けてシェルの読み取り専用変数へ終了状態を代入したため、補助コマンドは終了 1 になった。実行後の SHA-256 の算出と比較は別のコマンドで行った。再検査のためにテストや生成道具のコードは変更していない。

統合テストには `--no-fail-fast` を付け、通信制約のある対象の後もすべて実行した。

| ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 64 | 0 | 0 |
| `declarations` | 37 | 0 | 1 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 55 | 0 | 0 |

通信制約による 2 失敗は [R70.09 の記録](../r70.09/results.md#局所の検査)と同じである。どちらも `Operation not permitted (os error 1)` を観測した。

- `golden::golden_suite` の 940 ケース中 10 入力。Direct と Request の両方で `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` が不一致だった。
- `skill_examples::code_examples_in_hand_written_documents_behave_as_written` の 63 例中 1 例。`skill/references/idioms.md:505` の `Http.listen` で失敗した。

## 計画との差と申し送り

[R70.06 の移行待ち](../r70.06/results.md#この単位の後に残る入力)のうち、.10 が担当する 6 件を処置した。試験を追加・削除せず、既存の試験の対照を移した。試験は 211 行追加・73 行削除、試験以外の Rust はコメント 6 行の追加のみである。診断表と生成物を変更していない。20 分で中止したコマンドと git の書き込み操作はない。

固定の交換入力 `desugar_export::named::export_extensible_package` とその出力の照合は R70.11 の範囲であり、本単位では変更・実行していない。既定 lib 全件と作業末の work は依頼どおり取りまとめが別機で実行する。通信制約で失敗した 2 試験は、通信可能な環境で確認する。
