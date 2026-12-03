# R70-plan の下書きの結果

2026-11-27。基準 B_STAGE の起案時点と作業 HEAD は `ba8fc20f72f58e14f7876b64d41ab3541223a496`、ブランチ `m014/r70-plan`。着手時に追跡差分・未追跡ファイルなし。取りまとめが実際の起動の B_WORK と文書取り込み後の版を固定する。ここでは既存のソース・設計書・台本・形式化・plan・レビューを変えず、git の書き込みを行っていない。

## 試行と検査

| コマンド又は対象 | 終了状態 | 外側の時間と結果 |
|---|---:|---|
| `git rev-parse HEAD`・`git branch --show-current`・`git status --short` | 0 | 読み取りの一括実行は 1 秒未満。上記の基準と初期状態を確認 |
| `rg` による計画・決定・申し送り・Rust/Lean の入口の照合と、`git ls-files`・`git grep -n -F 'EntrySpec {' -- crates/benitoite`・入口の行頭の集計 | 0（対象を読む個々のコマンド） | 各確認は 1 秒未満。設定 53、直接構築 30（表記33）、dependency 34 ファイル42宣言、language 4 ファイル4宣言 |
| 入口の集計の初回 `python3 -B - <R50.19 の入口表>` | 1 | 0.09 秒。入力を最上位の配列と取り違えた。既に採った設定、構築、宣言の件数と入口表の抽出は別に扱った |
| `python3 -B - <R50.19 の入口表>` の再集計 | 0 | 0.70 秒。Rust の識別子別の出現数と、入口表の `inputs` が 50 行であることを確認。初回の分類条件 group は固定入力にも同じ値であり、次の集計では `key.input` が `testdata/` のものを選んだ |
| `python3 -B - <改造のディレクトリ>` で入口表と追跡パスを突合 | 0 | 0.03 秒。既存 golden 49 と追加 1、別に固定入力 1。全設定ファイル53件に対し静的に到達する読者51件、先行する拒否のため未到達2件。[一覧](config-inventory.tsv) |
| `rustc --edition=2024 --test <tmp>/r70-priority.rs -o <tmp>/r70-priority` | 0 | 0.56 秒。Rust 1.98.1 を使い、設定値の `NonZeroU64` と優先順の独立した試行をコンパイル |
| `<tmp>/r70-priority` | 0 | 0.27 秒。2 件。設定・CLI・既定値を同じ数にしても依存と入口の source が区別され、関数指定だけが上書きする。0・u64::MAX・乗算の境界も確認。処理系の読込み・型検査・JSON 接続は試していない |
| `cargo metadata --offline --locked --no-deps --format-version 1` | 0 | 0.09 秒。関連統合ターゲットの名前を照合。コンパイルやテスト実行ではない |
| `scripts/check.sh --level stage --base <上記完全ID> --only tests_related --test cli_process --test test_command --test fmt_command --test package_command --test spec_examples --test reference_examples --test skill_examples --test skill_docs --test stdlib_doc_examples --dry-run` | 0 | 0.37 秒。計画の S-C と同じ 9 ターゲットを選択。実行はしていない |
| `python3 -B - <改造のディレクトリ>` の下書きの機械照合 | 0 | 初回 0.03 秒。義務35を plan 全欄と照合、26単位と時間の和、署名・形35、F-CLOSE 影響9、判断11、設定53、相対ファイルリンクと禁止パスを照合。後続の `rg` で未作成だった本結果ファイルを指定したため、その検索だけは終了2。下書きの照合とは別 |
| 最終の `python3 -B - <改造のディレクトリ>` と offline の `cargo metadata` | 0 | 0.25 秒。最終 8 ファイル、追跡差分 0。37 相対リンク（見出しを含む）、work 26 行のターゲット、件数、末尾空白と禁止パスを照合 |
| `git diff --check` と `git status --short --untracked-files=all` | 0 | 1 秒未満。追跡ファイルの変更なし。未追跡の下書きの空白とリンクは最後の機械照合で別途確認 |

RSS は未取得（R70 の実装の作業末ではない）。試行は新しい Rust の型が既存の処理系と結合したことを示さない。work・S-C の本番、short、U04、Lean build、全比較は未実行。全比較の引渡しは[影響の一覧](checks.md#k10-へ渡す比較への影響)を参照する。

## 起動前に残ること

- Claude の計画レビューと処置、設計者の分岐の回答、完全 ID と担当の固定。
- 方式の確認は、同じ値の出どころの型の試行まで。構文・設定・依存・共通報告が実際の出力に接続することは群 A から確かめる。
- [義務の対応](obligations.md)の 36 行はいずれも実装と検査の予定である。P1 の最終の照合は、承認した受理差と R60 の処置を含め K10 の F-CLOSE で行う。

## 独立レビューの処置で行った確認

基準は `f03586d4f6352cf62183abc26602a18050a6b887`。上の下書き当時の件数は履歴として残す。処置後は義務 36、起動単位 27（5 群）、問い 14、全比較への影響 9、署名・形式 35。[所見ごとの処置](../reviews/RV-R70-plan-handling.md)に根拠と変更先をまとめた。

| コマンド又は確認 | 終了 | 結果 |
|---|---:|---|
| `git rev-parse HEAD`、`git status --short` | 0 | 指定の基準、着手時に差分なし |
| `rg -n 'O12[23]'` 等で plan・R60 の義務・R50.19 の申し送りを照合 | 0 | R70 明記 35 行と範囲指定 O122。O123 は共通条件。報告の元指定・入口形・root の由来を追加 |
| `git ls-files -z` と `python3 -B -` で追跡 `.bnt` を集計。行頭の宣言は `git grep -n -E` でも照合 | 0 | testdata/archive 外は 2,605 本。依存があるのは `tools/bench/wasm/` の 6 本（6 宣言）。言語版と package 宣言の検索は一致なし（`git grep` は 1 が正常）。実設定ファイル 0。現行の設計書・英語 reference・日本語 reference の行頭の例は各 2 |
| `rg -n` で `PROGRAMS`・`import Runner`・`check_text`・`check_files`・`PATHS` の利用元を確認 | 0 | 通常と probe の二箇所、Runner を使う 6 本、fuzz の読者 5 ターゲット。short から移行対象または専用台本を参照する一致はなし（`rg` は 1）。測定・fuzz の実行は未実施 |
| `rg -n '\bcheck_path\('` と `python3 -B -` の一致行の集計 | 0 | `named.rs` 5 行、`tests/desugar_export/` に 8 行。索引は src/tests/examples の 12 セルすべて一致 |
| `rg` と `sed` で `header.rs::string/field`、`diag/codes.rs`、`read_development_environment`、標準本体の四試験を確認。R60.23 の期待を `python3 -B -` で実ファイルと照合 | 0 | 非文字列の既存の E0201、E0912/E0927 の文言、最適化時の環境変数の分岐、前処理二箇所を確認。E0912 の証拠 2 件は 363/387 バイトで既存 SHA-256 と一致。E0927 の既存の診断証拠は 0 件 |
| `scripts/check.sh --level work --base <上記完全ID> --dry-run` | 0 | 文書だけの変更として検査の自動選択なし |
| `scripts/check.sh --level stage --base <上記完全ID> --only tests_related` に S-C の 9 個の `--test` と `--dry-run` | 0 | 関連統合 9 を名指し。実行はしていない |
| `python3 -B -` で `check.sh` の `classify` を読み取り、`bash -c` に渡して 2 パスの分類を確認 | 各 0 | 予定の `r70/r70.26/verify_expectations.py` は文書として選択なし、既存の `tools/bench/wasm_bench.py` は python。実ファイルの仮追加は行わず、分類停止なしを確認 |
| `git diff --check` と `python3 -B -` の下書き照合（件数・時間・見出し・リンク・作業範囲） | 0 | 起動単位 27、群 5、義務 36、問い 14、影響 9、署名 35、所見 20。変更は R70 の文書と処置記録のみ |

処理系のテスト、性能測定、Lean build、全比較は実行していない。設計者の判断を待つ案は採用済みとしない。

## 群 A の締め（2026-11-27）

群 A（R70.01〜.05）を統合の枝へ取り込み、群のレビュー [RV-R70.A](../reviews/RV-R70.A.md)（重 0・中 3・軽 5・情報 6）を R70.A-fix で処置した（[処置](../reviews/RV-R70.A-handling.md)）。処置の確認で出た `package move` の同じ原因の退行（N1）と N2・N3 も同じ単位で直した。軽 L1〜L3・L5 は units.md の受け持つ単位の行へ申し送った。

| 単位 | 取り込み | 作業末の work（mpgz690edgew） |
|---|---|---|
| R70.01 | `c5b1fffb0` | 0、2,883 件、1,003 秒 |
| R70.02 | `322d838f0` | 0、2,886 件、891 秒 |
| R70.03 | `b174b1630` | 0、2,890 件、877 秒 |
| R70.04 | `2951815c3` | 0、2,891 件、866 秒 |
| R70.05 | `1823b9ad6` | 0、2,892 件、882 秒 |
| R70.A-fix | `593296c16` | 0、2,895 件、819 秒（N1〜N3 を含む `07897d502`） |

群 A の後の short（手元の m4macmini、`python3 tools/bench/compare/run.py --tier short --state before=6bb207274fdf4302982bb3c5d21e5b4db018cc83 --state after=593296c165f4541329748dfa03932f2c2f77617c --name r70-group-a-vs-start`、[記録](../../../../tools/bench/results/2026-11-27-593296c1-r70-group-a-vs-start/alerts.json)）: 終了 0、223 秒。94 点のすべてが判定不能で、退行の疑いは 0 件。見落とさない 4 点の平均の差は −0.1%（higher-0-300）・+0.7%（classes-300）・−1.9%（interval-range-256）・+1.0%（runtime-list-short）。

## 群 B の締め（2026-11-28）

群 B（R70.06〜.11）は R70 の統合の枝に一度に取り込んだ（`ef628b8c1`）。その版の作業末の work で、依存を使う入力を単体のメモリの入口で検査していた lib の試験 2 件が落ちた（2,182 件成功・2 件失敗、222 秒）。群 B の担当の局所の検査が lib の全件を含まなかったためである。R70.B-fix でその 2 件をプロジェクトの入口へ移し、同じ単位で群のレビュー [RV-R70.B](../reviews/RV-R70.B.md)（重 0・中 1・軽 5・情報 4）を処置した（[処置](../reviews/RV-R70.B-handling.md)、`5bb136f60`）。処置の確認で新しい誤りは無く、情報 1 件（リファレンスの Textkit の例の後の文が単体の指定の結果を E0932 だけで説明し、実際には E0318 も出る）は D10 で一言足すかを検討する。L4・I4 は R70.25、I3 は R70.11 の K10 へ渡す差の表へ申し送った。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 群 B の取り込みの work（mpgz690edgew、`ef628b8c1`） | `bash scripts/check.sh --level work --base 10bf0a424d0281be4f995f5403bfe9af05b44b63` | 1（lib_default で 2 件失敗。上記） | 222 秒 |
| 処置の後の work（mpgz690edgew、`5bb136f60`） | 同上 | 0（7 単位。試験は計 2,903 件成功、失敗 0） | 829 秒 |
| 群 B の後の short（手元の m4macmini） | `python3 tools/bench/compare/run.py --tier short --state before=6bb207274fdf4302982bb3c5d21e5b4db018cc83 --state after=d8877f1d2 の完全 ID --name r70-group-b-vs-start`（[記録](../../../../tools/bench/results/2026-11-28-d8877f1d-r70-group-b-vs-start/alerts.json)） | 0。93 点のすべてが判定不能で、退行の疑いは 0 件 | 127 秒 |

見落とさない 4 点の平均の差は +5.8%（higher-0-300）・+0.7%（classes-300）・−4.2%（interval-range-256）・+0.5%（runtime-list-short）。higher-0-300 は判定不能（閾値 3.07 ms に対して差 1.79 ms）だが、群 A の後の −0.1% から上がったので、群 C の後の short で続けて見る。

## 群 C の締め（2026-11-28）

群 C（R70.12〜.17）は、R70.12〜.14 の後に群 B を閉じた統合の枝を群 C の枝へ取り込んで途中の work を走らせ、R70.17 まで積んでから統合の枝へ一度に取り込んだ（`df80cb105`）。群のレビュー [RV-R70.C](../reviews/RV-R70.C.md)（重 0・中 1・軽 4・情報 4）を R70.C-fix で、処置の確認の N2・N3 を R70.C-fix2 で処置した（[処置](../reviews/RV-R70.C-handling.md)）。設計者の決定（2026-11-28）: M1 は値・スロット・リストの合流・枝の事実を作る前処理を固定の内部予算に移す（上限を下げたときに E0475 になるべきものが E0474 になっていた。750 steps の実 CLI の対照で確かめた）。L3 は採らなかった試行の証明書の拒否を内部の誤り（終了 3）のままにする。処置の確認の N1（関数の `@proofSteps` が事実の構築に効かなくなり、属性を書いた入力の受理が両方向に変わりうる）は、K10 の F4 で受理が増えた入力を P1 の新しい受理として Lean の応答と照合する項目に申し送った。R70.16 が消した `pipeline::proof_steps::summarize` は R60.15 で足した未公開の関数なので、取りまとめが受け入れた。

| 検査 | 対象 | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 途中の work（R70.12〜.14、群 B の締めを取り込んだもの） | `c43dbc2de`、base `dcef9d14e545967858de8ed623498f02bd7708cf` | 0、2,908 件 | 861 秒 |
| R70.15 の work | `2339426a1`、base `c43dbc2de185e93f6e0b8be0fe4a0fe672c17f34` | 0、2,909 件 | 862 秒 |
| R70.16 の work | `b9cf874ef`、base `2339426a11e6bfaa22dc335320732f43aa8f69d4` | 0、2,910 件 | 865 秒 |
| 群 C 全体の work | `df80cb105`、base `dcef9d14e` | 0、2,912 件 | 798 秒 |
| C-fix の後の work | `231633bb2`、base `dcef9d14e` | 0、2,914 件 | 798 秒 |
| C-fix2 の後の work | `2abe3eb88`、base `dcef9d14e` | 0、2,914 件 | 787 秒 |

work はどれも mpgz690edgew の `bash scripts/check.sh --level work --base <base>` で、7 単位（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally）が通り、失敗は 0 件だった。

群 C の後の short（手元の m4macmini、`python3 tools/bench/compare/run.py --tier short --state before=6bb207274fdf4302982bb3c5d21e5b4db018cc83 --state after=df80cb1054ea6ee138c913ec3a04cf6f0359cb1e --name r70-group-c-vs-start`、[記録](../../../../tools/bench/results/2026-11-28-df80cb10-r70-group-c-vs-start/alerts.json)）: 終了 0、127 秒。94 点のすべてが判定不能で、退行の疑いは 0 件。見落とさない 4 点の差は +0.3%（higher-0-300）・−0.3%（classes-300）・+0.6%（interval-range-256）・+0.5%（runtime-list-short）。群 B の後の higher-0-300 の +5.8% は続かず、ぶれだった。C-fix・C-fix2 は既定の設定で同じ値の予算を使うので、short を走らせ直していない。

## 群 D の締め（2026-11-28）

群 D（R70.18〜.23・.27）は、R70.19 と R70.20 の後に統合の枝（群 C の処置と締め）を群 D の枝へ取り込み、途中で単位ごとの work を走らせて R70.27 まで積んでから統合の枝へ一度に取り込んだ（`620127a0c`）。群のレビュー [RV-R70.D](../reviews/RV-R70.D.md)（重 1・中 2・軽 2・情報 3）を R70.D-fix で処置した（[処置](../reviews/RV-R70.D-handling.md)）。重の H1 は、J-R70-5 の問いの文が未作成のディレクトリの登録を work・tmp にも当てはまるように書いていた取りまとめの説明の誤りによる。設計者の決定（2026-11-28）で、署名 S17・D54 のとおり `--work`・`--tmp` は既存のディレクトリだけとし、未作成の幹は `--secrets` の範囲にだけ許す。R70.19 で S19 の誤りの型を `Result<(), Box<RunEnd>>` にした（`clippy::result_large_err` のため、取りまとめの承認）。処置の確認の情報 N1（run の cwd・HOME の読み取りも検査の前になった）は D10 の 06-01 の順の記述へ、N2（doc の main の例の内部の誤りの文 `doc main preflight target missing` が確認を使わない経路で意味が合わない）は R70.26 か段の締めの単位で直す。

| 検査 | 対象 | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 途中の work（R70.18〜.20 に群 C の締めを取り込んだもの） | `384aca783`、base `7964c14415db3fe6783c41bb8db4808e351c56ab` | 0、2,919 件 | 870 秒 |
| R70.21 の work | `2b3614b22`、base `384aca783961e29b1c8e21ff1cf7eff01a99635b` | 0、2,922 件 | 861 秒 |
| R70.22 の work | `35b8818ef`、base `2b3614b2216b4140457ba7acf73427a160a71d26` | 0、2,923 件 | 836 秒 |
| R70.23 の work | `200e1cc11`、base `35b8818effbfe34478a6f5c7a04f183f404c57c6` | 0、2,924 件 | 798 秒 |
| 群 D 全体の work | `620127a0c`、base `7964c1441` | 0、2,924 件 | 800 秒 |
| D-fix の後の work | `88876839c`、base `7964c1441` | 0、2,924 件（python_syntax・migrate_selftests を含む） | 818 秒 |

work はどれも mpgz690edgew の `bash scripts/check.sh --level work --base <base>` で、失敗は 0 件だった。

群 D の後の short（手元の m4macmini、`python3 tools/bench/compare/run.py --tier short --state before=6bb207274fdf4302982bb3c5d21e5b4db018cc83 --state after=620127a0c91e34c79b0c8d179ec1f33bbc48a8f5 --name r70-group-d-vs-start`、[記録](../../../../tools/bench/results/2026-11-28-620127a0-r70-group-d-vs-start/alerts.json)）: 終了 0、126 秒。92 点のすべてが判定不能で、退行の疑いは 0 件。見落とさない 4 点の差は +0.2%（higher-0-300）・+2.8%（classes-300）・+6.1%（interval-range-256。変更後の標準偏差が 23 ms と大きい）・−0.3%（runtime-list-short）。interval-range-256 は群 E の後の short で続けて見る。

## 群 E の締め（2026-11-28）

群 E（R70.24〜.26）を統合の枝へ順に取り込み、群のレビュー [RV-R70.E](../reviews/RV-R70.E.md)（重 0・中 2・軽 6・情報 6）を R70.E-fix と R70.E-fix2 で処置した（[処置](../reviews/RV-R70.E-handling.md)）。U04 は設計者の決定（2026-11-28）で 100,000 を保った（[測定](r70.24/results.md)）。中1 は、E0912 の文の変更で R60.23 の固定期待の証拠 2 件の大きさと SHA-256 が変わったので、J-R60-11 の案 A に従って取りまとめの確認で再固定した（判定の欄は変わらない。設計者へはこの記録と段末の報告で知らせる）。中2（無関係な `<>` を 10 個含む篩の自明な含意が、どの上限でも E0475 になる。R70 の開始版から同じ）は、設計者の決定（2026-11-28）で R70 の中で直した。最初の直し（選言を捨てる試行で線形算術を試す）は、目録の外の追試 `character-transitive`（上限 250,000）で受理を狭めたので採らず、前提から作った線形の選言に限って上下端の矛盾を調べる形にした。作業末の work で `refinement-e0481-coefficient-representation` の注記の使用数が 6,202 から 6,542 steps に増えたことが分かり、試す場面をさらに前提の選言に絞って 6,202 に戻した（期待は書き換えていない）。直した後は、1,205 対と `character-transitive` の 6 点で、判定と診断が変わったのは `disequality-10` の受理だけ、手数だけが増えたのは 3 対だった。`disequality-10` は Rust の独立検査と `formal-check`（Lean の実入口、6 問い合わせとも `proved`）の両方で受理された。受理が広がる形（前提の線形の選言を捨てた後に上下端が矛盾する問い合わせ全般）は、K10 の F4 で P1 の新しい受理として Lean の応答と照合する項目に申し送った。

| 検査 | 対象 | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 期待の照合の台本（取りまとめの別実行） | `da2e1c264`、`r70/r70.26/verify_expectations.py` の構文・自己検査・本実行 | 0（6 ファイル、結果表 10 行、漏れ・余分・不一致・未承認差 0） | 数秒 |
| 最後の work（`/usr/bin/time -v`） | `da2e1c264`、base `6dae3a7c7c64d24c64558e6329381ec59d6c7649`、`--test cli_process --test test_command --test stdlib_doc_examples` | 0、2,325 件。最大常駐量 3,647,276 KB | 194 秒 |
| S-C（段で唯一の予定の実行） | `da2e1c264`、`--level stage --base 6bb207274fdf4302982bb3c5d21e5b4db018cc83 --only tests_related` と 9 ターゲット | 0、191 件（網を使う例を含む） | 61 秒 |
| 解き手の直しの取り込みの work | `d4cbe43f6`、base `bffd6c7ccc6483b2fb55ab00419d892304c22d62` | 1（golden_suite の E0481 の注記の使用数。上記） | 469 秒 |
| 絞った直しの後の work | `47278a2b9`、base `bffd6c7cc` | 0、2,926 件（全統合ターゲット。S-C の 9 ターゲットを含む） | 802 秒 |

解き手の直しの後の work は全統合ターゲットを走らせたので、S-C の 9 ターゲットも同じ関係状態で通った。

群 E の後の short（`da2e1c264`、[記録](../../../../tools/bench/results/2026-11-28-da2e1c26-r70-group-e-vs-start/alerts.json)）と、解き手の直しの後の段の最後の short（`47278a2b9`、`python3 tools/bench/compare/run.py --tier short --state before=6bb207274fdf4302982bb3c5d21e5b4db018cc83 --state after=47278a2b916b1cebbfdfbcfb3a03ee4fcdd1c274 --name r70-stage-vs-start`、[記録](../../../../tools/bench/results/2026-11-28-47278a2b-r70-stage-vs-start/alerts.json)）は、どちらも終了 0（125 秒・126 秒）で、全点が判定不能、退行の疑いは 0 件だった。段の最後の short の見落とさない 4 点の差は −0.1%（higher-0-300）・+2.7%（classes-300）・+2.0%（interval-range-256）・+0.4%（runtime-list-short）。

## 段の実装の締め（2026-11-28）

R70 の 27 単位と、群 A〜E の処置の単位（A-fix・B-fix・C-fix・C-fix2・D-fix・E-fix・E-fix2）を統合の枝 `m014/r70-int` に取り込んだ。群のレビューは 5 群とも処置と処置の確認を終え、作業末の work・S-C・short は上の各節のとおり通った。段末のレビュー（J-R70-9: ChatGPT Pro、処置の再レビューは Claude）と、段の受け入れを残す。

## 段末のレビューと処置（2026-11-28）

段末のレビューは ChatGPT Pro が担当し、レビューの枝 `review/r70-stage` の `a3cfbef40` を対象にした。判定は条件付きで可、指摘は重 1・中 4・軽 2・情報 1 だった（[レビュー](../reviews/RV-R70-stage-chatgpt.md)、[処置](../reviews/RV-R70-stage-chatgpt-handling.md)）。設計者の指示で指摘に従って対策し、処置の再レビューは Claude が行った（[処置の確認](../reviews/RV-R70-stage-confirm.md)）。重 1（Rust が選んだ本体別の証明の上限を、formal-check の交換が Lean の比較に渡さない）は、レビューの条件 2 に従い K10 の F4 の未完の項目として登録した（[検査](checks.md#k10-へ渡す比較への影響)）。中 3 は設計者の決定（2026-11-28）で版 1 のまま。中 1・中 2・中 4 と軽・情報は R70.S-fix で、処置の確認の軽 1〜5 は R70.S-fix2 で処置した。

| 検査 | 対象 | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| S-fix の後の work（mpgz690edgew） | `570854afa`、base `d28f0ebcf44b30d7d1853f35ddc2bf042dd1d7eb` | 1。`interrupt_process::second_sigint_terminates_without_waiting_for_blocked_stdout` が、同じ機で Lean のビルドを並行させた負荷の下で時間切れ。単独で 3 回とも 11 件成功 | 802 秒 |
| 最終版の formal-check（mpgz690edgew） | `53d7fb933`、`disequality-10` | 0。Rust・Lean とも `accepted`、`result.ok: true`、証明書の拒否 0（[要約](r70.e-fix2/formal-check-interval-final-summary.json)） | 3 秒（ビルドは別） |
| S-fix2 の後の work（mpgz690edgew、Lean のビルドの後） | `53d7fb933`、base `56a74e8df53582b1323a1926283c2831b1beb3b2` | 0、2,931 件（全統合ターゲット） | 813 秒 |

## 段の受け入れ（2026-11-28）

設計者が R70 を受け入れた。統合の枝 `m014/r70-int`（`8e95f135d34675fc2f65b772490fd50829ff43ff`）を `san_benito` へ取り込む。段末のレビューの重 1（本体ごとの証明の上限が Lean の比較に渡らない）と、受理が広がった入力を Lean の応答と照合する項目は K10 の F4 へ、設計書と利用者向けの文書への反映は D10 へ申し送った（[一覧](r70.25/design-updates.md)）。
