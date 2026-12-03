# R70.26 の結果

2026-11-28 に [R70 の義務](../obligations.md)の **36 行すべて**を実装・試験・記録と照合した。診断期待は **6 ファイル、結果表 10 行**で一致した。R70 の担当分を単位の証拠で確認できたものと、段末または後段で確認するものを以下に分ける。この記録は段の受け入れや K10 の全比較の結果ではない。

着手時の HEAD は B_WORK `6dae3a7c7c64d24c64558e6329381ec59d6c7649`、枝は `m014/r70.26`、作業木に差分はなかった。段の比較の開始版 B_STAGE は `6bb207274fdf4302982bb3c5d21e5b4db018cc83`。Git の書き込み操作はしていない。この単位の処理系の差分は、文書例の main の内部エラーの説明を `doc main target missing` にした 1 行だけである。確認を出さない経路でも同じ不変条件を表す。終了状態 3 の内部エラーの説明なので診断の表には加えず、符号・分岐・診断期待も変えていない。[群 D の処置確認 N2](../../reviews/RV-R70.D.md)

## 義務の段別判定

「閉じた」は R70 の技術上の担当分を指す。後段欄を併記した行では、D10 の文書反映、V10 の候補版での照合、K10 の全比較を含まない。群 A〜D の独立レビューは Claude、処置確認日は [群 A](../../reviews/RV-R70.A-handling.md) が 11-27、[群 B](../../reviews/RV-R70.B-handling.md)・[群 C](../../reviews/RV-R70.C-handling.md)・[群 D](../../reviews/RV-R70.D-handling.md) が 11-28 である。群 E と段末の独立レビューは未実施である。

| 義務 | 入力・試験・結果の記録 | 段別判定 |
|---|---|---|
| O020 | [.24 の試行と本測定](../r70.24/results.md#非最適化ビルドでの試行)、[全点の要約](../r70.24/measurement/full-summary.json)の `disequality-0` と `disequality-10`。修正前は 100k で 0 個が受理・1 照会・13,750 steps、10 個が E0475・2 照会・計 200,000 steps で、後者は 400k でも E0475 だった。[開始版との比較](../r70.e-fix/results.md#o020-の再現)で、R70 より前から同じ振る舞いだったことを確認した。 | [R70.E-fix2](../r70.e-fix2/results.md#o020-の使用数) で修正。既定の上限で 0 個の結果は不変、10 個は 1 照会・27,942 steps で受理。[Lean の実入口で再検査済み](../r70.e-fix2/results.md#lean-の実入口での再検査)。他の新規受理の照合は K10 へ |
| O027 | [.24 の manifest と要約](../r70.24/measurement/)に m4macmini での採取、本体の終了・採取器の終了・RSS の byte を別に保存。 | U04 分は閉じた。最終 work の RSS は段末へ |
| O028 | [.24 本測定](../r70.24/results.md#取りまとめの本測定2026-11-28)の 24 本×5 点と設定対照、[.25 の決定](../r70.25/results.md#u04-の決定)。受理増減・採取失敗 0。実用途 7 本中 2 本だけに問い合わせがあり最大 20,621 steps。 | R70 の決定を閉じた。V10 は据え置きの根拠を引用可能 |
| O082 | [.19](../r70.19/results.md)の `registered_run_input_preserves_entry_root_and_script_directory_snapshot` と [.23](../r70.23/results.md) の `implicit_run_and_shebang_remain_single_file`。別 cwd から `../scripts/main.bnt` と `../scripts` を指定。従来の相対 File の対象と At の解決を [.21](../r70.21/results.md) の出力で区別。 | 閉じた。D10 へ |
| O083 | [.21](../r70.21/results.md) の `run_preflight_matches_checked_limits_and_fixed_bases` と書込み失敗の対照、[.23](../r70.23/results.md) の実 CLI の観測と実行。check の観測と run の固定、確認の stderr と続行後の stdout を区別した。 | 閉じた。D10 へ |
| O085 | [.19](../r70.19/results.md) のリンク、HOME と cwd、物理スクリプトの親の対照と [.22](../r70.22/results.md) の `test_preflight_distinguishes_request_root_and_doc_location`。収集根と直接指定を混ぜて固定値と実行先を確認。 | 閉じた。D10 へ |
| O092 | [.18](../r70.18/results.md) の `registrations_distinguish_unset_empty_and_patterns`、[.19](../r70.19/results.md) の未束縛 R0302 と登録済み At の対照、[.22](../r70.22/results.md) の報告の出どころ・件数、[D 処置](../r70.d-fix/results.md)の登録誤り・適用済み上限。混在両順、接尾辞、E0512 の先行照合を含む。 | 閉じた。O168 の後段で引用 |
| O093 | [.18](../r70.18/results.md) の構文表、[.19](../r70.19/results.md) の起点と At、[.23](../r70.23/results.md) の旧 File 相対入力。[R30 の DET 台帳](../../r30/r30.28/denials.md)で `.`・`./` と途中 dot・`..`・空要素・余分な末尾を区別。登録自体には裸の相対を認めない。 | 閉じた |
| O095 | [.10](../r70.10/results.md) の `dependency_based_contracts_report_from_the_entry_root` と `module_roots_and_package_wasm_boundaries`、[.19](../r70.19/results.md)・[.21](../r70.21/results.md) の固定。宣言の契約の root と依存の配置根、名前としての effects を区別。 | 閉じた。D10 へ |
| O100 | B_STAGE と B_WORK の `testdata/**/main.bnt` の行頭を再集計し、両方とも dependency 34 ファイル・42 宣言、language 4 ファイル・4 宣言。[.06](../r70.06/results.md) の `entry_form_controls_config_and_dependency_loading`、[.11](../r70.11/results.md) の 49＋1 の観測。E0911 の二位置と単体の E0932 を区別。 | 閉じた。D10 へ |
| O101 | [.09](../r70.09/results.md) の共有実行器と Textkit、[.10](../r70.10/results.md) の `spec_and_appendix_examples_are_readable` と `Textkit.Slug`。reference・skill・spec の各読者と設定が必要な場合の分岐を照合した。 | R70 の接続を確認。通信を使う Skill 例の通過は S-C、文書と候補版は D10/V10 |
| O103 | [.07](../r70.07/results.md) の `a_directory_is_expanded_in_path_order_with_itself_as_the_root`、[.19](../r70.19/results.md) の固定、[.22](../r70.22/results.md) の個別入口の確認。共通 root と物理スクリプトの親を別々に記録。 | 閉じた。D10 へ |
| O104 | [.23](../r70.23/results.md) の `implicit_run_and_shebang_remain_single_file`、`cli_process_contracts` と Unix の OS 起動。隣の設定を読まない単体、設定を読むディレクトリ、CLI の上書き指定の案内。 | 閉じた。D10/V10 へ |
| O106 | [.03](../r70.03/results.md)・[.06](../r70.06/results.md) の `duplicate_dependency_locations_do_not_also_report_root_overlap` の二行。dependency の重複は入口側に到達、language だけの重複は設定側に到達。[.08](../r70.08/results.md) は編集でも二位置を保つ。 | 閉じた。D10 へ |
| O107 | [.04](../r70.04/results.md) の直接構築 30、[.06](../r70.06/results.md) の公開入口、[.09](../r70.09/results.md) の元の doc 位置、[.10](../r70.10/results.md) の derive の元指定と依存、[.11](../r70.11/results.md) の交換、[.16](../r70.16/results.md)・[.17](../r70.17/results.md#基準版との実-cli-の比較) の S21/S22。下の入口表を参照。 | R70 の入口を照合。K10 へ |
| O108 | [.06](../r70.06/results.md) の main がない run/check の終了 2、[.07](../r70.07/results.md) の test/fmt の収集・設定だけの根、[B 処置](../r70.b-fix/results.md)の設定だけで拒否する test の集計。fmt は値を評価しない。 | R70 単独分を閉じた |
| O109 | [.08](../r70.08/results.md) の directory/`main.bnt`/`package.bnt`、任意ファイル E0927、main なしの設定と move の対照。[A 処置](../r70.a-fix/results.md)の仮設定で E0930/E0902、書き込まないこと、更新なしは従来の成功を維持。 | R70 単独分を閉じた |
| O110 | [.21](../r70.21/results.md)・[.23](../r70.23/results.md) の `path_base_warning_remains_when_run_observes_the_same_base` と通常/deny の黄金入力。D 処置の HOME の案内を含め符号・三位置・終了 0/2 は不変。 | 閉じた。D10 へ |
| O112 | [設定 53 の一覧](../config-inventory.tsv)、[限定入口の棚卸し](../inventory.md)、[.11 の比較観測 50 行](../r70.11/entry-observations.jsonl)、[.27](../r70.27/results.md) の WASM 6 本と通常・probe。下の入口表を参照。 | 入口の集合と代表の適用値を照合。全入力の上限値・出どころ付き結合表は未確認、K10 へ |
| O115 | [.16](../r70.16/results.md)・[.17](../r70.17/results.md) の既存版 1/2、通常と集約、[.21](../r70.21/results.md)・[.22](../r70.22/results.md) の run/test/doc。固定 σ・宣言効果・許可名の集合、stderr の確認と実行結果を別々に照合。 | 閉じた。V10 へ |
| O122 | [段の記録](../results.md)の群 A〜D の short と対象版。A/B は処置後の work との差分が記録だけ。C/D は後述のとおり別の関係状態を区別。 | 段末の short と処置後の引用判断を待つ。K10/D10/V10 の全体義務は別 |
| O145 | [.12](../r70.12/results.md) の `proof_steps_option_has_same_grammar_in_run_check_test`、[.16](../r70.16/results.md) の E0475 と [.17](../r70.17/results.md) の test/doc 版 1/2。三コマンドの未指定・正値・不正値、fmt 拒否。 | 閉じた。V10 へ |
| O146 | [.13](../r70.13/results.md)・[.16](../r70.16/results.md) の `proof_steps_report_function_limits_and_leaf_outcomes` と [.24](../r70.24/results.md) の `steps-function`。属性を持つ本体と隣の本体の値・位置・出どころを分離。 | 閉じた。V10 へ。前処理の受理差は K10 |
| O147 | [.03](../r70.03/results.md) の `dependency_configs_precede_prelude_and_imported_modules` と [.13](../r70.13/results.md)・[.16](../r70.16/results.md) の同名依存の別名と上限。宣言順を入れ替えた対照も今回再実行。 | 閉じた。V10 へ |
| O148 | [.03](../r70.03/results.md) の入口五鍵と依存の四鍵の E0931・鍵の位置、[.05](../r70.05/results.md) の `command_line_limit_does_not_mask_invalid_project_settings`、[.20](../r70.20/results.md) の実強制。 | 閉じた。V10 へ |
| O149 | [.02](../r70.02/results.md)・[.03](../r70.03/results.md) の両設定の `allow-effects` が E0901、[.21](../r70.21/results.md) の CLI の正規名と E0512。固定 σ を許可の追加とみなさない。 | 閉じた。V10 へ |
| O150 | [.01](../r70.01/results.md)・[.05](../r70.05/results.md) の `limits_report_command_line_values_and_defaults`、[.13](../r70.13/results.md)・[.16](../r70.16/results.md)・[.20](../r70.20/results.md) の所有者別選択と実行。同じ値でも出どころを保持。 | 閉じた。V10 へ |
| O151 | [.03](../r70.03/results.md)・[.05](../r70.05/results.md) の設定 ID と空設定、[.13](../r70.13/results.md)・[.16](../r70.16/results.md) の本体別値。依存自身 > CLI > 既定、入口設定だけでは依存は既定、他の四鍵は依存で拒否。 | 閉じた。V10 へ |
| O152 | [.15](../r70.15/results.md) の `condition_work_adds_full_retry_without_changing_selected_route`、[.16](../r70.16/results.md) の位置・値・出どころ・計上、E0475/E0481/E0474、[.21](../r70.21/results.md) の実行前の確認と同じ選択値。 | 閉じた。V10 へ |
| O153 | [.05](../r70.05/results.md)・[.17](../r70.17/results.md) の選択値と test 非実行、[.20](../r70.20/results.md) の `limits_and_bases_reach_run_test_and_doc`・`wasm_limits_and_stats_reach_run_and_test`、[.21](../r70.21/results.md) の確認、[D 処置](../r70.d-fix/results.md)の R0302 対象除外。 | 閉じた。V10 へ |
| O154 | [.25](../r70.25/results.md) の 100,000 据え置き、候補値で受理差なし、標準本体の新値検査と移行登録を追加しない根拠。属性に関する前処理の変更はこの判定の範囲外。 | 閉じた。D10/V10 は据え置きとして照合 |
| O158 | [.14](../r70.14/results.md) と [C 処置](../r70.c-fix/results.md)の固定前処理、[.15](../r70.15/results.md) の独立した葉の停止と採否、[.24](../r70.24/results.md) の深い枝・表現外。終了 3（証明書拒否）、E0475、E0481、他の解析予算を分離。 | R70 の技術分を閉じた。V10、受理差と終了 3 の扱いは K10 |
| O162 | [.06](../r70.06/results.md)・[.07](../r70.07/results.md)・[.09](../r70.09/results.md) の同じ入力の run/check/test/fmt と [.23](../r70.23/results.md) の暗黙・シェバン。隣の不正設定を読まず、ローカル import を許し、先頭 dependency は E0932、警告は出さない。 | 閉じた。D10/V10 へ |
| O163 | [.13](../r70.13/results.md)・[.16](../r70.16/results.md) の証明上限、[.20](../r70.20/results.md) の四上限の強制、[.23](../r70.23/results.md#d10v10-への申し送り) の同じ main の単体/project の五上限と出力。値が変わる境界を D47 の差と分類。 | 閉じた。D10/V10 へ |
| O164 | [.06](../r70.06/results.md) の `cli_keeps_file_and_directory_entry_forms`、[.19](../r70.19/results.md) の起点、[.23](../r70.23/results.md) の `--root`・`--project-root`（符号なし使用法・終了 2）。 | 閉じた。D10/V10 へ |
| O168 | 下の DET-R 対照表。R70 の新規の境界と、先行段の既存の負例を引用する境界を分けた。 | R70 の担当分を照合。D10 の反映と V10 の全 DET-R の実 CLI／位置表は未実施 |

### 入口と root の証拠

件数の母集団を区別する。設定 53 はファイル数、比較観測 50 は入口数である。設定の静的な読者がある 51 と、先行の拒否で読まない 2（`imported-header`、`package-dependencies`）を別に数える。B_STAGE と B_WORK の設定ファイルの件数はいずれも 53 だった。

| 対象 | 元指定・形・root の由来と対照 |
|---|---|
| S21/S22、同じ物理ファイルを明示または収集 | 例は `low` と `low/nested/Copy.bnt`。前者は `project/projectRoot`、後者は `singleFile/entryParent`。`requestedTargets[].path` と Target の `requestIndex` で原指定に戻り、`entry` は読んだソース、`root` は形に応じた根。project の proof 1・fuel 7 は `entryPackage`、単体では読まず既定。構文/I/O の失敗で解決していなければ null。[.16](../r70.16/results.md)、[.17](../r70.17/results.md#基準版との実-cli-の比較) |
| 限定 CLI 9・メモリ 2・共有実行器 1 | CLI は package 6・cli_process 2・test 1。元の入口と編集先は別にし、doc は元のソース位置と実際に観測した設定を使う。メモリの declarations/spec の各 1 では仮の根で必要な設定・依存に到達。共有実行器は設定または依存が必要な例だけ project。[棚卸し](../inventory.md)、[.08](../r70.08/results.md)、[.09](../r70.09/results.md)、[.10](../r70.10/results.md) |
| derive・外部 | derive の元の `--root` を requested、正規化した値を root とし、読み込む仮入口と分ける。依存 `Kit.Helpers` を単体で失う対照とプロジェクトの成功がある。外部の相対配置根は宣言の所有者であり、契約の root は入口。[.10](../r70.10/results.md) |
| 比較 49＋1・named 固定 1 | [50 行の元指定・形・root・ソースの観測](../r70.11/entry-observations.jsonl)。`fmt/header.bnt` の補助検査だけ形を変え、指定・root・位置は同じ。named の固定入力は元の main の親のディレクトリを明示し、`Dep.Inspect.inspect` と `package:Dep`、パッケージハッシュを保持。[.11](../r70.11/results.md#49-件と追加-1-件の読み込み) |
| WASM ベンチマーク 6 | 元の .bnt の名前、準備後の `project/projectRoot`、共通 Runner、依存の設定とモジュールを区別。6 本とも終了 0、`json-c.bnt` の直接指定を E0932・終了 2 とする負例。通常・probe で同じ準備を使い D の処置で実 `command`・元 `source`・解決済み `dependency` を保存。[.27](../r70.27/results.md)、[D 処置 L2](../../reviews/RV-R70.D-handling.md) |

### DET-R の対照

複数行を同じ試験で確認した場合は重複実行として数えない。字句の拒否と CLI による登録の拒否は異なる。特に `$HOME/a` は従来のパターンで展開しない文字どおりの名前になりうるが、裸の相対 CLI 登録としては拒否する。字句の負例の符号・位置は [R30 の台帳](../../r30/r30.28/denials.md)、外部境界の負例は同台帳・R50 の証拠を引用した。

| DET-R | 対照と判定 | R70 の証拠 |
|---|---|---|
| 01 | 祖先の設定は読まず、相対範囲は入口 root。 | [.06](../r70.06/results.md)、[.23](../r70.23/results.md) |
| 02・03・04 | `..`、途中 dot、空要素、余分な末尾、一般 glob を不受理。`.`、先頭 `./`、許す末尾 `/**` と区別。 | [R30 の字句の対照](../../r30/r30.28/denials.md)、[.18 の登録表](../r70.18/results.md) |
| 05・06・07 | `~user`、任意の環境変数の展開、独自の起点指定は受けない。NUL・逆斜線、OS の非 UTF-8 の登録も拒否。 | [R30](../../r30/r30.28/denials.md)、[.18](../r70.18/results.md)、[.19](../r70.19/results.md) |
| 08・09 | 同一実体でも起点横断の静的な被覆なし。分割被覆で一原子を覆わない。 | [R30](../../r30/r30.28/denials.md)、[.21](../r70.21/results.md)・[.23](../r70.23/results.md) の W0406 の非退行 |
| 10・11 | secrets の自動選択・不正接尾辞は不可。未束縛は実行前 R0302 または At の明示 Error。仮の cwd や tmp で補わない。 | [.18](../r70.18/results.md)、[.19](../r70.19/results.md)、[.22](../r70.22/results.md) |
| 12・13・14・15 | PathBases の偽造不可、旧純粋入口は絶対形のみ、固定値を型/効果へ挿入せず、外部で内部構築・表現・JSON の偽造不可。 | [R30 の負例と外部の参照先](../../r30/r30.28/denials.md)、[.11](../r70.11/results.md) の At と外部の読者、[.19](../r70.19/results.md) の旧 API |
| 16 | W0405 は mapped-host の通常受理、deny でのみ昇格。起点差の W0406 と別。 | [R30 の負例と R60 への参照](../../r30/r30.28/denials.md)、[.11](../r70.11/results.md) の mapped-host の到達、[.23](../r70.23/results.md) の W0406 の対照 |
| 17・18 | 別 cwd の相対対象は実行の cwd、root 上書きは符号なし使用法・終了 2。 | [.19](../r70.19/results.md)、[.23](../r70.23/results.md#d10v10-への申し送り) |
| 19・20 | 明示空と非空は両順とも混在拒否。適合する対象の射影は解決済み絶対パス。 | [.18](../r70.18/results.md) の登録表、[.19](../r70.19/results.md) の実 IO |
| 21・22・23 | CLI 登録は絶対形か `~`、裸の相対・自己参照は拒否。At の構成子は保ち、動的対象の `..`・途中 dot・空要素・余分な末尾は拒否。 | [.18](../r70.18/results.md)、[.19](../r70.19/results.md)、[R30 の構成子と字句](../../r30/r30.28/denials.md) |
| 24・25・26 | 単体は隣の設定を読まず無警告、dependency の語で E0932。project は入口先頭を許し、二か所にあれば E0911 の主・補助位置。 | [.06](../r70.06/results.md)、[.08](../r70.08/results.md)、[.09](../r70.09/results.md)、[.23](../r70.23/results.md) |

### 証拠の不足と記録の食い違い

証拠を一件も引けない義務は **0 行**。完了条件の一部が未確認の行と、試験の版を区別する必要がある行を次に示す。

| 行 | 不足と扱い |
|---|---|
| O027 | U04 の RSS は採取済み。最後の関係 work の本体・計測器の終了、機械、原単位を伴う正式な RSS は未取得。局所ビルドの時間や U04 の RSS で代用しない。 |
| O101 | 共有実行器と三読者の接続の証拠はあるが、.09/.11 の Skill の一例（`Http.listen`）は sandbox の通信制約で失敗した。別機の S-C の結果に含める。 |
| O112 | 設定・元指定・依存の全体目録と、S21/S22 及び WASM の代表の報告はある。53 ファイル等の全母集団を Target ごとの上限値と出どころまで結合した出力はない。設定ファイルを Target の数に読み替えず、K10 で必要な入力を確定して照合する。 |
| O122 | 群 A の short `593296c16` と処置後の work `07897d502` の差は結果文書だけ。群 B の short `d8877f1d2` と work `5bb136f60` の差もレビュー文書だけ。群 C は `df80cb105` で測定し、処置後を既定値同値として引用した記録はあるが、属性付き入力も同一とする根拠にはならない。群 D は `620127a0c` で測定し、D-fix 後の work `88876839c` には処理系・試験・台本の差がある。D の処置後の再測定または 07-03 の同一性の記録を確認できない。群 E と段末の short は未実施。[段の記録](../results.md) |
| O168 | R70 の対象と既存の負例を列挙したが、後段が作る全 DET-R の実 CLI の結果・主位置付き一覧を作成済みとはしない。たとえば既存の W0405 と新しい CLI 登録の使用法エラーは V10 で別に固定する。 |

義務表の試験・記録の間に判定を反転させる不一致は見つからなかった。O122 の work と short は、上表のとおり対象版と差分を区別した。R70.19 当初の work/tmp の未作成の扱いは D の H1 で否定され、同単位末尾の訂正と D-fix の検査を現行の証拠とした。

## 診断期待の照合

[台本](verify_expectations.py)は [R60.23 の照合規則](../../r60/r60.23/verify_expectations.py)のうち、実ファイルと表を別に集め、旧値から新値までの連鎖を照合し、承認済みの判定と証拠を分ける規則を用いる。B_STAGE と作業木（未追跡の期待も含む）を照合し、結果表の 9 欄を読む。不存在は `null` であり、0 バイトと区別する。B_WORK は承認済みの各版を含む基準として固定した。表と指紋を書き換えても承認にはならないため、次の処置に対応する版の親・子のバイト列を別に読み、各段階の比較キー・承認元・指紋を照合する。登録されていない A/D や判定の変更は承認扱いにしない。

| 結果表 | 行数 | 対照した処置 |
|---|---:|---|
| [.02](../r70.02/results.md#e0912-の期待の照合) | 2 | S33 と設計者の決定による E0912 の主文 |
| [.23](../r70.23/results.md#診断の期待の照合) | 4 | D53/DET-R18 と S33 に従った W0406 の案内（root と cwd） |
| [D-fix](../r70.d-fix/results.md#診断の期待の照合) | 4 | RV-R70.D I2 の W0406 の案内（HOME） |

| 対象 | A | M | D |
|---|---:|---:|---:|
| `.diag.json` | 0 | 4 | 0 |
| `.exit` | 0 | 0 | 0 |
| `.text.stderr` | 0 | 2 | 0 |

本実行は **終了 0**。一覧漏れ・余分・指紋不一致・未承認差は 0 件。[R60.23 の固定期待](../../r60/r60.23/expected.json) 443 行の証拠 841 ファイルを拡張子で絞らずに照合した。W0406 の 4 ファイルは R60 の固定期待に含まれず、.23 と D-fix の承認に結び付けた。台本は期待や比較入力を生成しない。

通常起動でも `ast.parse` と自己検査 8 本を実行する。`--self-test` は実データを読まずに自己検査だけを行う。負例では一覧漏れ・余分・旧値または最終の指紋の不一致・作業木と表を一緒に書き換えた未承認の指紋・空または別の承認元・承認を名乗る A/D を、それぞれ該当する理由で拒否する。二段階の表を前後どちらの順で読んでも同じ結果になり、未承認行をどちらへ置いても失敗する。結果表を一時コピーし、欠け・余分・SHA-256 の不一致・承認元の偽装を別々に入れた CLI の試行も、意図した理由で各 **終了 1** だった。群 E の処置では、承認された文面以外の欄と終了状態の変化、R60 の符号・主位置と再固定後の判定欄の不一致、`.mode` の指紋の不一致を拒否する負例を加えた。処理系のゴールデンの内容は試験用に変更していない。

### E0912 の証拠の再固定

J-R60-11 の案 A と [R60.F2 の処置](../../r60/r60.f2/results.md#診断の証拠の再固定)に従い、群 E の処置で、K10 に渡す前に R60.23 の証拠 2 件のバイト数と SHA-256 だけを再固定した。443 行の判定欄・承認・証拠のパス・行の順は変えていない。診断の差は E0912 の主文だけで、符号、主位置、終了状態は同じである。取りまとめが再固定を独立に確認し、設計者に報告する。

| 証拠（`crates/benitoite/testdata/` からの相対パス） | 旧バイト数 | 旧 SHA-256 | 新バイト数 | 新 SHA-256 |
|---|---:|---|---:|---|
| `packages/config-declaration.diag.json` | 363 | `b51bd2a8aca20f83263349e91108030058ea1de16ae0800b012a2d902b8fd663` | 373 | `996caa7b857c2e255ec0ee904e1328429beb1d7e3fd9ef38360c2004962f4f78` |
| `packages/dependency-config-declaration.diag.json` | 387 | `ed4566af91b3e6ad1b268a797058aeaf42aef7f7525e50ed7dd2c1220d19b716` | 397 | `434f5e2100b172e1eb31c97800b690dc94788e577c0378a23b8a00c22192108c` |

[R60.23 の照合台本](../../r60/r60.23/verify_expectations.py)は上の表を読み、独立資料から起草した 442 行に加えて別承認 1 行を照合した。R60.23 と R70.26 の両台本は再固定後に終了 0 だった。[群 E の処置の検査記録](../r70.e-fix/results.md#局所の検査)

`scripts/check.sh --level work --base 6dae3a7c7c64d24c64558e6329381ec59d6c7649 --dry-run` は終了 0。分類停止はなく、選択されたのは Rust 変更による fmt・既定 lint/lib・関連統合・ソース規則・Skill 生成・仕様の集計の 7 単位。Python の構文検査は選ばれなかった。`scripts/check.sh` の `docs/*` は文書扱いで、`scripts/check/test_policy.py` の `test_python_syntax_excludes_historical_tools` でも文書内の壊れた Python は対象外、現役の `tools/source-migrate` は対象となる。分類の対照表でも文書下の道具は選択なし、`tools/skill-eval` などは `python_syntax` を選ぶ。本台本は自動分類の成功で構文検査を代用せず、次節の専用コマンドで確かめた。分類方針と対照は変更していない。

## 比較への影響と C16

[検査表の F1〜F9](../checks.md#k10-へ渡す比較への影響)を、各単位の結果と群 A〜D のレビューの処置に照合した。F1〜F3 には [.11 の K10 への申し送り](../r70.11/results.md#k10-へ渡す差)の元指定、固定 package、At・区間・独立網羅性の具体的な入力を追記した。F3 には群 C の I1 を反映し、設定付きの区間入力は設定表を使う `check_*` の経路を通す。F4 には群 C の N1 の両方向の差と、増えた受理を P1 として Lean の最終応答に照合する条件を追記した。回復中の義務番号と終了 3 の扱いを、受理判定から分けた。[群 C の処置](../../reviews/RV-R70.C-handling.md)

F6/F7 には、今回確定した期待ファイルの差、群 B の I3（E0933 と E0927 の案内は比較外）、群 D の W0406 の処置を反映した。F8 には群 D の R0302 と適用済み上限、登録誤りの順を追記した。群 A/B/D から D10 に渡す報告形と文書の記載順は [.25 の反映一覧](../r70.25/design-updates.md)の対象であり、比較用の期待には混ぜない。E の U04 の据え置きによる F4 の既定値の差はない。F5 の既存報告の読者と F9 の最終バイナリの再固定はそのまま残した。予定外の比較入力の除外は行っていない。[群 B の処置](../../reviews/RV-R70.B-handling.md)、[群 D の処置](../../reviews/RV-R70.D-handling.md)

R70.E-fix2 による F4 の差として、前提の線形の選言を捨てた後、一つの鍵の上下端が矛盾する問い合わせが新たに受理されうる。局所で確認した `disequality-10` は [Lean の実入口でも受理](../r70.e-fix2/results.md#lean-の実入口での再検査)された。K10 は surface-all・named-final 等を含む全比較入力で、実効上限と到達条件をそろえて新旧の Rust の判定を比較し、受理が増えた全件を P1 の目録に入れて Lean の最終応答と照合する。局所の 1 件に確認範囲を限らない。[F4 の補足](../checks.md#k10-へ渡す比較への影響)

[保存済み C16 の R60 末の台帳](../../r60/r60.21/c16-end.jsonl)を [R60 の固定期待](../../r60/r60.23/expected.json)の拒否 419 行と四項の鍵で照合した。鍵、比較区分、理由、Rust の符号・主位置の差は 0。C16 の主位置が null の 14 件はそのままである。たとえば `budget-whole-inner` は C16 で位置なしだが、元の E0519 は `[1429447, 1429464)` にある。新しい C16 の実行結果ではない。

| キー（いずれも golden/program） | 固定の主位置と R70 の確認 |
|---|---|
| `testdata/packages/config-declaration` | E0912、`package.bnt` の `[18, 41)`、終了 2。指紋を照合し、現行の黄金入力を再実行。 |
| `testdata/packages/dependency-config-declaration` | E0912、`deps/textkit/package.bnt` の `[46, 59)`、終了 2。同上。 |
| `testdata/fmt/header.bnt` | E0908、同ファイルの `[58, 65)`。後続 E0910 を保持。現行の `export_fmt_header_preserves_rejection` が通過。補助検査で誤って単体にした場合の E0932 は数えない。 |

D47 の単体の依存拒否や、群 C の属性付き入力で生じうる受理増減は、固定期待を書き換えて打ち消さない。実際の差の列挙、必要な承認、最終の C16 と Lean の応答は K10 に残す。R70 では全比較を実行していない。

段末レビューの重 1 は、[F4](../checks.md#k10-へ渡す比較への影響) の未完項目として K10 に渡す。F4 を閉じる前に、Rust の本体別の上限を Lean の比較に渡せるようにする。受け入れ試験では [settings-entry](../r70.24/sources/settings-entry/) の入口 `fixed`・入口 `inherits`・依存 `Dep.inherits` の 9,000・17,000・100,000 を各問い合わせの `productionLimit` と照合する。倍率 10 の `comparisonLimit` は別に照合し、製品上限を超えた応答の有無、終端の `result.ok`、証明書の拒否件数を残す。交換形式と Lean 側を変えるため、07-04「01-12 との対応」に従って Lean を先に改める。R70 では実装していない。[段末レビューの処置](../../reviews/RV-R70-stage-chatgpt-handling.md)

## 報告とコードの矛盾

「変えていない」とされた対象を単位の親版からの差分で調べ、その後 B_STAGE から B_WORK と今回の差分まで追った。単位内の不変と、後続単位による追加・変更を区別した。**署名・公開の型・診断の符号について、対象と単位をそろえた記録とコードの矛盾は 0 件**。

| 確認対象 | 実差分と報告 |
|---|---|
| 署名と公開の型 | S03〜S08・S20 を保護対象とした単位の宣言・公開欄と、`CheckOptions`、既存の公開チェック入口、公開の `typecheck` 系、`PathEnv::new` を照合。S08 の新しい所有者検索は .13 の明示した追加。S09 の `EntrySpec` の二欄は .04、明示 project の公開入口は .06、会計の公開欄は .15/.16 の報告どおり。S19 の戻り値の `Box<RunEnd>` は .19 の取りまとめの承認後の追記に一致する。 |
| 開始版から消えた公開宣言 | `pipeline::proof_steps::summarize` は [.16](../r70.16/results.md#取りまとめの確認)に廃止と記録があり、群の締めで取りまとめが受け入れた。公開宣言だが公開済みの製品版にはなかった。 `LoadOutput.package` の `ModuleId` は同じ型の短い表記への変更。 `Body.refine_owner` は親型が `pub(super)` のため公開 API の削除ではない。 |
| 診断の符号 | `diag::codes` の定義は 344 → 348。既存符号の削除・分類変更は 0。追加は .02 の E0930〜E0932 と .09 の承認を受けた E0933 のみ。E0933 への移行は [.09 の追記](../r70.09/results.md#診断符号の移動2026-11-27)に明記。E0912・E0927・W0406、E0474/E0475 の既存符号は維持され、主文・案内・解説の差と区別した。 |
| 比較の契約 | B_STAGE から `formal/`、`scripts/check/`、routing manifest は差分なし。Rust 側の入口・元ソースの選び方は .11、所有者別予算は .13 の記録どおり変わる。全入力の判定が同じという根拠にはしない。 |

## 実行した局所検査

| コマンドまたは対象 | 終了と結果 |
|---|---|
| `python3 -m py_compile`、`verify_expectations.py --self-test`、台本の本実行 | 各 0。構文、自己検査 6 本、R60 固定期待と R70 の実差分を照合。各 1 秒程度。 |
| `scripts/check.sh --level work --base 6dae3a7c7c64d24c64558e6329381ec59d6c7649 --dry-run` | 0。自動分類で停止なし。実際の work の各単位は未実行。 |
| `cargo build -p benitoite --all-targets` | 0、109.51 秒。全ターゲットをビルド。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、39.21 秒。警告なし。 |
| `cargo fmt --all -- --check` | 0、4.40 秒。差分なし。 |
| `cargo test -p benitoite --test test_command doc_` | 0、2.16 秒。14 成功、失敗・ignored 0。確認なしの doc main の実行と、確認ありの文書例を含む。 |
| lib の `test_preflight_distinguishes_request_root_and_doc_location`、`cli_process::preflight_write_failure_does_not_execute_target` | 各 0（各 1 成功）。元の doc 位置と実行対象の確認、確認を書けない場合に実行しないことを照合。 |
| `test_command::check_report_usage_errors_scan_options_in_both_orders` と `cli_process::check_usage_reports_respect_option_scope_and_argument_order` | 各 0（各 1 成功）。引数を入れ替え、終了 2、先の誤り、使用法の符号なし、JSON/テキストを確認。 |
| lib の `registrations_distinguish_unset_empty_and_patterns`、`cli_process::limit_reports::dependency_packages_report_their_conditions_and_function_limits` | 各 0（各 1 成功）。空/非空の混在を両順で拒否し、同名依存の別名と上限を宣言の両順で保持。 |
| `desugar_export::export_fmt_header_preserves_rejection` | 0、1.10 秒。補助検査の既存の拒否理由と主位置。 |
| `golden::golden_suite` を `BENITOITE_GOLDEN_FILTER=config-declaration` と `warnings/w0406-path-bases` で別々に実行 | 各 0。それぞれ実ケース 2 件。E0912 の主文と W0406 の通常/deny の期待を確認。 |

20 分で止めたコマンドはない。既定 lib 全件・S-C・最終 work の RSS・段末 short・Lean の全比較はこの単位では実行していない。

## 取りまとめが実行する検査

リポジトリの根から実行する。最初の 4 コマンドを候補の作業木で再実行し、終了状態と承認元を別に照合する。キャッシュは `target/` に置く。

```sh
change=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types
unit="$change/r70/r70.26"
B_WORK=6dae3a7c7c64d24c64558e6329381ec59d6c7649
B_STAGE=6bb207274fdf4302982bb3c5d21e5b4db018cc83

PYTHONPYCACHEPREFIX=target/r70.26-pycache python3 -m py_compile "$unit/verify_expectations.py"
python3 -B "$unit/verify_expectations.py" --self-test
python3 -B "$unit/verify_expectations.py"
scripts/check.sh --level work --base "$B_WORK" --dry-run
```

以下は mpgz690edgew の GNU time を使う最終 work と、段の唯一の予定の S-C である。work では既定 lib 全件と文書例の実行・報告に関係する統合を実行し、S-C では通信の例を含む 9 ターゲットの接続を確認する。検査前に実際の候補の完全 ID と構成を固定する。S-C の同じ関係状態の成功を引用する場合は [検査の割り当て](../checks.md#群の性能確認と段の接続)の条件に従う。

```sh
mkdir -p target
/usr/bin/time -v -o target/r70.26-work.time sh -c '
  scripts/check.sh --level work --base "$1" \
    --test cli_process --test test_command --test stdlib_doc_examples
  work_status=$?
  printf "%s\n" "$work_status" > target/r70.26-work.exit
  exit "$work_status"
' sh "$B_WORK"
printf 'time exit %s\n' "$?"

scripts/check.sh --level stage --base "$B_STAGE" --only tests_related \
  --test cli_process --test test_command --test fmt_command --test package_command \
  --test spec_examples --test reference_examples --test skill_examples --test skill_docs \
  --test stdlib_doc_examples
```

統合した候補の short は次のとおり。同じ開始版と機械で行い、終了と完全 ID を記録する。段末の前に追加の製品変更があれば、その関係状態を含める。

```sh
candidate=$(git rev-parse HEAD)
python3 tools/bench/compare/run.py --tier short \
  --state "before=$B_STAGE" --state "after=$candidate" --name r70-group-e-vs-start
```

| 残る手順 | 見込みと担当 |
|---|---|
| 台本の別実行と承認元の照合 | 台本の実行は数秒、承認の確認は所要不明。取りまとめ。 |
| 最終 work と RSS | 過去の関係 work を目安に 13〜15 分、キャッシュと通信試験の時間で変わる。取りまとめ。本体・計測器の終了と最大常駐量の原単位を保存。 |
| S-C の 9 ターゲット | 所要不明。取りまとめ。全件 lib/lint を重ねない。 |
| 段末 short | 既存ビルドがあれば 15 分以内の計画。初回ビルドは別。取りまとめが O122 の C/D の処置後の扱いと併せて記録する。 |
| 群 E・段末の独立レビューと処置確認、受け入れ | 担当・依頼順は J-R70-9 と検査表に従う。所要不明。処置で古くなった検査は更新。 |
| K10 の F-CLOSE と D10/V10 の照合 | R70 では実行しない。K10 は最終候補の C16 を `python3 -B "$change/r60/r60.21/verify_rejections.py" --c16 <部分JSONまたは行JSONL…>` で元診断と照合し、影響した段を実行する。長い全比較の見込みは K10 で更新。 |
