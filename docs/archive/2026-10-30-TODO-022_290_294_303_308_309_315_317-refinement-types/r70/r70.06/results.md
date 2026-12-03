# R70.06 の結果

作業枝は `m014/r70.06`、基準 B_WORK は `2656c3362fc859ba7e0b97c26a189d1569bf000f`（R70.05）である。作業前に HEAD と差分のない状態を確認した。判断は [D44〜D50](../../decisions.md#ステップ数設定実行の形の判断) と [2026-11-27 の設計者の決定](../detail.md#5-設計者の判断)、範囲は [群 B の単位表](../units.md#群-b--単体project収集編集の入口) に従った。git の書き込みはしていない。

## 変更と署名の対応

| ファイル | 変更と対応 |
|---|---|
| `src/modules/load.rs` | S09 の `EntryForm` を使い、プロジェクトの入口だけで根の設定を読み、依存を探索する。入口の読取りと解析 → 根の設定 → 依存の設定 → import 解決の順は従来どおり。単体でも通常のローカル import と標準モジュールの探索を行う |
| `src/modules/package.rs` | 単体の `dependency` に S32 の E0932 を接続した。`keyword` から語だけの位置を得る。S31 の誤配置、単体の `language` の互換性、import 先の先頭規則、プロジェクトの E0911 の主位置と補助位置を保った |
| `src/modules/mod.rs` | 公開ローダーのコメントを形の違いに合わせた。署名と結果の欄はそのままである |
| `src/pipeline.rs` | S10 の `check_files_in_project` と `check_with_limits` を追加した。メモリの根は `/root` とし、明示プロジェクトだけ `requested` をその根にする。既存のメモリ入口は単体とし、外部のファイルシステムを読まない。S11 の共通経路に委譲し、`CheckOptions`、既存の公開入口の署名、読み込みに失敗したときの `CheckResult.limits = None` を保つ |
| `tests/cli_process.rs` | シェバン付きの入口を省略形・run・check で指定する対照と、ディレクトリ指定の設定の有無を追加した。既存の使用法の表に main のないディレクトリを run に渡す行を加えた |

ここでいう `src/` と `tests/` は `crates/benitoite/` からのパスである。S03〜S08・S20 の実装済みの型と署名は変更していない。また、S31/S32 の文言、ラベル、案内は基準版の診断表にそろっていたので、診断表には差分を加えなかった。

## テストの作成時の関門

| テスト | 守る観測と捕まえる退行 | 既存のテストで届かない理由と境界 |
|---|---|---|
| `entry_form_controls_config_and_dependency_loading` | 同じメモリ入力で、隣の不正な設定・有効な設定・依存の設定を単体では読まず、同じローカル import は読む。上限の出どころとソース名を順に比較する。設定なしのプロジェクトでは入口の依存とその本文に届く。単体で同じ依存を書けば語のバイト範囲を E0932 が指し、依存には届かない。重複では E0911 の両位置と、設定側の依存には届かず入口側を読むことを照合する | 既存のローダーの試験は、公開のメモリ API が選ぶ入口を比較しない。上限の値だけでは、設定や依存を余分に読み込んだことが分からない。公開 API と既存の `ModuleFs` を使い、本番の差し込み口は追加していない |
| `cli_keeps_file_and_directory_entry_forms` | 設定なしのプロジェクトでは不正な祖先設定を読まない。隣に不正な設定を置くとファイルの三経路は無警告で成功し、同じ入口をディレクトリ指定するとその設定の E0930 と終了 2 を返す | 埋込み API では、CLI の省略形や実ファイルのディレクトリ指定を通らない。既存の実 CLI 起動用の補助だけを使った |
| `check_usage_reports_respect_option_scope_and_argument_order` の追加行 | `run` でも main のないディレクトリは使用法の誤り・終了 2 であり、読み込みや実行の失敗ではない | 既存の同じ表に `check --report=json` の行があり、追加行は `run` の文表示を確認する。本番の差し込み口はない |

本体を変更する前に、追加した lib テストの最初の対照を実行した。不正な隣接設定の `"0"` に E0930 が出て単体の検査が成功せず、意図した理由で失敗した。基準版の実 CLI でも同じ準備で省略形・run・check がいずれも E0930 と終了 2 を返し、設定なしのディレクトリ指定は成功した。既存のテストは削除していない。

## 読み込みを省く場合と失敗の保持

- 単体では設定と依存の読み込み全体を行わない。この場合の設定の不在は、読取り・解析の失敗を捨てた結果ではない。入口の依存宣言は E0932、import だけが書かれていてローカルにも標準にもない場合は従来の探索診断となる。
- プロジェクトでは設定の項目がない場合にだけ、設定を読まないこと自体は誤りにしない。項目があって読めない場合は I/O の診断、構文・版・値が不正なら位置付きの診断を保持する。不正な設定を CLI の上限で隠さない。
- E0911 で依存が二か所にある場合は設定側を探索から除くが、設定を読んだ事実と重複の補助位置は保持する。language だけの重複では設定側の依存も読む。既存の `duplicate_dependency_locations_do_not_also_report_root_overlap` の二行で対照を確認した。
- 本番の追加行に `unwrap_or`、`=> true`、`continue`、`filter_map` はない。移した既存の `first().map_or(...)` は、メモリ入力が空のときだけ仮の入口名を `main.bnt` とする。ファイルの不在は読み込みの診断となり、成功へ置き換えない。`LimitOverrides::default()` は CLI を持たない公開入口から全鍵 None を渡す指定であり、解決済み値を補わない。

## 局所の検査

Cargo はオフラインで実行した。時間は外側の経過時間である。最大常駐量は未取得（計画上の非採取）。既定 lib 全件と作業末の work は取りまとめが別機で行う。

| コマンド | 終了と出力の要約 | 時間 |
|---|---|---:|
| `git rev-parse HEAD`、`git status --short --branch` | 0。基準 ID と枝が一致し、作業前の差分なし | 1 秒未満 |
| `cargo test -p benitoite --lib entry_form_controls_config_and_dependency_loading`（本体変更前） | 101。E0930 が `package.bnt` の値の位置に出て、単体が成功しない | 59.33 秒 |
| 同上（最終差分） | 0。1件成功 | 18.96 秒 |
| `cargo test -p benitoite --lib modules::tests` | 0。34件成功。language の互換性、S31、設定の I/O、read/parse 順、重複時の到達を含む | 15.21 秒 |
| `cargo test -p benitoite --lib resolved_limits_preserve_source_when_values_are_equal` | 0。1件成功 | 0.13 秒 |
| `cargo test -p benitoite --lib external::tests::module_roots_and_package_wasm_boundaries` | 101。依存例の移行待ち1件 | 0.29 秒 |
| `cargo test -p benitoite --test cli_process --test test_command --test golden --test spec_examples --test skill_docs --test declarations --test package_command --test desugar_export --test coverage_export --no-fail-fast` | 101。全9対象を実行。内訳は下表 | 247.74 秒 |
| `BENITOITE_GOLDEN_FILTER=packages/ cargo test -p benitoite --test golden golden_suite` | 0。パッケージを対象としたゴールデンの照合に成功 | 24.64 秒 |
| `cargo test -p benitoite --test reference_examples --test skill_examples --no-fail-fast` | 101。reference で移行待ち1例、Skill で通信制約1例 | 13.85 秒 |
| `cargo run -p benitoite --example gen_skill`、続けて `git status --short` | 0。診断一覧を含め再生成したが、生成物・同梱一覧に差分なし | 9.89 秒（生成） |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットがビルドできた | 51.95 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。警告なし | 49.80 秒 |
| `cargo fmt --all -- --check`、`git diff --check` | 0。書式と差分に問題なし | 4.53 秒（fmt） |
| 実 CLI の `check --diagnostics=json` と `run --diagnostics=json`（シェバン付きの単体に `dependency` と存在しない依存先） | 両方とも終了 2。追加の探索診断はなく、E0932 の主位置は入口のバイト範囲 `[25, 35)`、案内は `specify the project directory` | 0.04 秒 |

実装中の最初の lib のコンパイルでは、試験モジュールの `DiagCode` の二重 import と区間の在庫が使う `memory_entry` の引数の不一致を検出した。既存の import と単体用の補助の署名を保ち、上記の三つの lib フィルタを再実行した。テストを追加した行は210行、本体と公開コメントは63行追加・14行削除であり、既存テストの削除はない。

| 統合対象 | 成功 | 失敗 | 既存の ignore | 失敗の区分 |
|---|---:|---:|---:|---|
| `cli_process` | 61 | 3 | 0 | 依存付き報告の入口 |
| `coverage_export` | 5 | 0 | 1 | — |
| `declarations` | 36 | 1 | 1 | 設定を読んでいたメモリ入口 |
| `desugar_export` | 106 | 1 | 4 | 固定交換入力の入口 |
| `golden` | 1 | 1 | 0 | 通信制約のみ。940ケース中10入力で不一致 |
| `package_command` | 12 | 4 | 0 | 依存付きの check と編集後の検証 |
| `skill_docs` | 8 | 0 | 0 | — |
| `spec_examples` | 6 | 1 | 0 | 依存付き仕様例のメモリ入口 |
| `test_command` | 51 | 1 | 0 | 依存付き doc の入口 |
| `reference_examples`（追加） | 0 | 1 | 0 | 依存付きリファレンス例の入口。46例中1例 |
| `skill_examples`（追加） | 3 | 1 | 0 | 通信制約のみ。63例中1例 |

通信制約のゴールデン入力は、`testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` である。Direct・Request とも `Operation not permitted (os error 1)` で、[基準前の既知の失敗](../r70.04/results.md)と同じ入力だった。Skill の例は `code_examples_in_hand_written_documents_behave_as_written` の `skill/references/idioms.md:505` で、`Http.listen` の同じエラーを確認した。通信制約による失敗は、入口の移行待ちと分けた。

## この単位の後に残る入力

ここでは実行して観測した13件を挙げる。既存の試験と入力の期待は変更していない。

| 試験・入力 | 観測した失敗 | 処置する単位 |
|---|---|---|
| `package_command::add_and_update_record_hashes_effect_deltas_and_unchanged_state`、`move_preserves_check_results_and_rolls_back_when_entry_is_read_only`、`update_repairs_malformed_effects_and_reports_unknown_previous_contract` | 従来の `check main.bnt` が、本文先頭の依存を E0932 で拒否する。移動後にファイル指定で検査すると設定を読まず成功しうるため、失敗しなかった呼出しも依存の照合に使えない | .08。検査をディレクトリ指定に移し、移動前後の到達と E0929 および修正後の受理を確認する |
| `package_command::usage_errors_and_terminal_controls_do_not_change_other_files` の `odd\n.bnt` | 任意ファイルへの `package add` の仮の編集が E0932 で拒否される。既存試験は追加成功を期待している | .08。D51 の E0927 へ移し、使用法とエスケープの検査を維持する |
| `test_command::doc_inherits_headers_and_directory_root_without_recursing_into_imported_docs` | `Docs.bnt` のファイル指定と doc の仮入口で E0932。`Words.Word` にも E0318 が出る。最初の対照で停止するため後半のディレクトリ収集は未照合 | .07 でディレクトリ収集に形と根を渡し、.09 で依存のある対照をプロジェクトに移して doc の継承と元位置を確認する |
| `reference_examples::code_examples_in_the_language_reference_behave_as_written` の `docs/reference/benitoite.md:2120` | 共有実行器が Textkit の例を `main.bnt` の単体として起動し、依存宣言を E0932 で拒否する | .09。共有実行器で該当例だけプロジェクトにする |
| `cli_process::main_check_reports_sources_without_execution` の `dependency-package` | ファイル指定では設定を読まず `Tk.Helper` が E0318。通常と JSON の旧呼出しのうち、先に実行された報告の照合で停止した | .10。二つの呼出しをディレクトリ指定へ移し、依存と両方の設定をソース表で照合する |
| `cli_process::limit_reports::dependency_packages_report_their_conditions_and_function_limits` | 根の設定を読まないので `First.Helper` と `Second.Helper` が E0318 | .10。明示プロジェクトへ移し、両別名と関数・条件の照合を維持する |
| `cli_process::scoped_reports::dependency_based_contracts_report_from_the_entry_root` | 根の設定を読まないので、最初の check で `Tk.Helper` が E0318。後続の run も同じファイル指定 | .10。check と run をディレクトリ指定へ移し、起点表示と許可の対照を維持する |
| `declarations::file_uses_loading_merges_functions_and_rejects_config_declarations` の `package.bnt` | 単体のメモリ API が設定を読まないので、ファイルの `uses` に対する E0912 が出ない | .10。その行だけメモリプロジェクトにし、E0912 と位置を維持する |
| `spec_examples::spec_and_appendix_examples_are_readable` の `01-02-syntax.md:477` | メモリの補助が入口の設定を読まず、`Textkit.Slug` が E0318 | .10。依存付きの文書例だけメモリプロジェクトへ移す |
| `external::tests::module_roots_and_package_wasm_boundaries` の `wasm/impl/x.wasm` 対照 | 単体のメモリ API が依存を E0932 で拒否し、`Alias.Distance` が E0318。後続の配置違反 E1003 の行に届かない | .10。依存付きの行だけメモリプロジェクトにし、許可と E1003 の両方を確認する |
| `desugar_export::named::export_extensible_package` | 仮の `main.bnt` 指定では設定を読まず、`Dep.Inspect` が E0318 | .11。固定入力をディレクトリ指定へ移し、交換データに `Dep.Inspect` が出ることを確認する |

`check_report_and_execution_select_the_same_entries_and_functions` は既存の入力では通ったが、不正な設定の拒否はその入力からは分からない。.07 の追加対照は残る。ゴールデンで通信制約以外の期待の差は見つからなかった。固定比較の全入力と交換器の照合は .11 の割り当てであり、ここでは独立の全比較を行っていない。

## 義務と申し送り

O100・O106 はこの単位で E0911 の二位置と探索の優先順を照合した。O104・O108・O162 は実 CLI の run と check の範囲、O107 は公開のメモリ入口、O163 は入口の設定の読取りと値の選択まで確認した。収集・編集・doc・比較の移行、選んだ上限の実際の適用、D10 の案内と V10 の候補照合は残る。F1・F3・F7 の局所証拠はここに記録した Rust の入口と診断であり、K10 の全比較や候補の受け入れを済ませたものではない。

R70.06〜.11 は群 B の同一取り込み候補に積む。途中で到達しなくなった入力は担当単位で移し、期待は緩めない。証明予算の適用は .13、実行四上限の適用は .20 に残る。

実装範囲のずれはない。局所の統合テストに [検査表](../checks.md#作業末の既定-lib統合lint-と群の-short) が .06 に指定した4対象を加え、共有の文書例と外部の配置制限の移行対象を確認するために追加のフィルタも実行した。診断表が S31/S32 にそろっていたため、本単位で診断表・生成物・`.diag.json` は変更していない。設計書への反映と公開は群 B の途中では行わない。
