# R50.19 の結果

基準 B_WORK と HEAD は `1a3622656c225127beddd9af36214acb37271208`、作業ブランチは `m014/r50.19` である。O107・O112 の入口と設定を静的に照合した。編集したファイルは本記録と [入口表](entry-inventory.json) である。入口表は C15 の形で、設定に関係する golden 49 入力と `named.rs` の固定入力 1 件を収めた。読み取りの欄はソースと既存の固定期待から求めた値である。

## O107・O112 の再集計

| 対象 | 旧値 | 現在 | 数えた範囲 |
|---|---:|---:|---|
| `EntrySpec` の直接構築 | 19 | 29 | `crates/benitoite` の Rust ソース 12 ファイル。型定義 1 件と戻り型だけの記述 2 件を除いた。B0 に対する増分は `runtime/run.rs` の試験 9 件と `tests/property_library.rs` の 1 件 |
| `testdata` の実設定ファイル | 52 | 52 | `packages` 50、`external` 2。共有の `.files` と依存先を含む。B0 と同じパス集合 |
| 旧調査が対象とした CLI ファイル指定 | 9 | 9 | `package_command` 6、`cli_process` 2、`test_command` 1。いずれも呼出し箇所数 |
| 同じ範囲のメモリ入力 | 2 | 2 | `declarations` と `spec_examples` の各共通位置 1 |
| `named.rs` のパッケージ付きファイル指定 | 1 | 1 | `export_extensible_package`。同ファイルの `pipeline::check_path` は全 5 箇所 |

直接構築 29 件の内訳と root の出どころを次に示す。行番号は B_WORK を指す。

| 構築位置 | 件数 | 元指定と root |
|---|---:|---|
| [pipeline.rs](../../../../../crates/benitoite/src/pipeline.rs#L103) 120、221 | 2 | 実パスの指定は `entry_spec` に来る。ディレクトリ指定は `main.bnt` を補い、ファイル指定はそのまま使う。root は補った後の入口の親で、親が空なら `.`。メモリ入力は先頭の名前（空なら `main.bnt`）、固定の仮想 root `/root` |
| [test_runner/mod.rs](../../../../../crates/benitoite/src/cli/tools/test_runner/mod.rs#L248) 270 | 1 | 元はディレクトリ引数と引数の順番。収集したファイルを入口にし、指定したディレクトリを全入口の root にする |
| [doc_examples/input.rs](../../../../../crates/benitoite/src/cli/tools/doc_examples/input.rs#L21) 29 | 1 | 元の `EntrySpec` と元バイトを保持する。仮想入口は元の root の下に置く。表示は元ソースの例の位置から作る |
| [package/mod.rs](../../../../../crates/benitoite/src/cli/tools/package/mod.rs#L399) 450 | 1 | 元は明示のファイル・ディレクトリ・`package.bnt` 又は既定の作業ディレクトリ。root は選択したディレクトリ又は対象の親を正規化したもの。入口は対象ファイル・`main.bnt`・合成入口のいずれか |
| [derive_inventory/mod.rs](../../../../../crates/benitoite/examples/derive_inventory/mod.rs#L394) 466 | 1 | 元指定は `--root`、`--config` と設定中の `targets[].source`。正規化した `--root` の下に宣言収集専用の入口を合成する |
| [modules/memfs.rs](../../../../../crates/benitoite/src/modules/memfs.rs#L192) 192 | 1 | モジュール読み込みの試験補助。ソース群を渡し、root はこの補助の仮想 `/root` |
| [external/tests.rs](../../../../../crates/benitoite/src/external/tests.rs#L1546) 1546、1633、1719 | 3 | 外部静的照合の試験がソース・表示・root を明示する |
| [modules/hash.rs](../../../../../crates/benitoite/src/modules/hash.rs#L430) 430、480、521 | 3 | パッケージ内容のハッシュの試験がメモリ又は一時の実ファイルの root を明示する |
| [modules/tests.rs](../../../../../crates/benitoite/src/modules/tests.rs#L173) 174、749、769、929、970 | 5 | メモリ・実ファイルの読み込みの試験が明示する。実ファイルと表示名が異なる対照を含む |
| [runtime/run.rs](../../../../../crates/benitoite/src/runtime/run.rs#L691) 691、728、825、877、897、923、1130、1155、1200 | 9 | 実行入力と起点の試験がパスと root を明示する。リンクや指定した作業ディレクトリはそれぞれ別に保持する |
| [declarations.rs](../../../../../crates/benitoite/tests/declarations.rs#L113) 114 | 1 | 宣言収集の実ファイル試験が一時の根の `main.bnt` を使う |
| [property_library.rs](../../../../../crates/benitoite/tests/property_library.rs#L226) 226 | 1 | Property の実行試験が一時の根の `main.bnt` を使う |

### 直接構築以外の入口

| 入口と読者 | 元指定・表示・設定への接続 |
|---|---|
| 公開の `check_path`、`entry_spec`、`check` | `check_path` → `entry_spec` → `check(RealFs)`。公開の `check` を直接呼ぶ側は `EntrySpec` と `ModuleFs` を渡す。成功時の `CheckedProgram` が保持するモジュール表と元ソース表から設定と依存を辿れる。ディレクトリ指定と同じ `main.bnt` の直接指定は、現行の `EntrySpec` では同じ三欄になり得る。 [pipeline.rs](../../../../../crates/benitoite/src/pipeline.rs#L103) |
| 公開の `check_files`、`check_text`、`check_text_on_current_thread` | 先頭の名前と全ファイルを `MemoryFs` へ渡す。`check_text` は 1 ファイル、同一スレッドの入口は `stack_probe` の測定用。メモリに `package.bnt` があれば通常の設定探索で読む。 [pipeline.rs](../../../../../crates/benitoite/src/pipeline.rs#L200) |
| CLI の通常 `check`・`run`（省略起動とシェバンを含む）と `check --report=json` | 元の CLI パスを `entry_spec` に渡し、到達する標準本体だけを検査する。報告の `requestedTargets[].path` は元の指定、`targets[].entry/root` はその結果である。実行時の `{root}` と `Process.scriptDirectory` は解決したスクリプトの親、`{cwd}` は別に指定した作業ディレクトリの正規化から得る。読み込み用の `EntrySpec.root` と実行用の起点は、リンクや収集時に別の値になり得る。 [CLI](../../../../../crates/benitoite/src/cli/mod.rs#L844) [検査報告](../../../../../crates/benitoite/src/cli/check_report.rs#L195) [実行入力](../../../../../crates/benitoite/src/runtime/run.rs#L184) |
| CLI の `test`、`test --check`、`test --doc` と区間の採取 | `select_test_entries` はファイルなら `entry_spec`、ディレクトリなら共通 root で収集する。収集は設定そのものと下位パッケージを除く。区間の採取も `check` には `entry_spec`、`test` には `test_entries` を使う。doc は元の入口の header を仮想ソースの先頭へ置き、元の root と実 FS を継承し、診断を元ソースへ戻す。 [選択](../../../../../crates/benitoite/src/cli/tools/test_runner/mod.rs#L248) [区間の採取](../../../../../crates/benitoite/src/pipeline/interval_inventory.rs#L126) [doc の準備](../../../../../crates/benitoite/src/cli/tools/test_runner/docs/prepare.rs#L53) |
| CLI の `fmt` と `package` | `fmt` は個別ファイル又はディレクトリからの収集結果を整形する。設定ファイルを整形対象にでき、設定として評価する入口は持たない。`package` は作業ディレクトリから対象を解決し、独立に設定を読み、編集中の版を `Overlay` と `load_program` で確認する。 [fmt](../../../../../crates/benitoite/src/cli/tools/formatter/mod.rs#L121) [package](../../../../../crates/benitoite/src/cli/tools/package/mod.rs#L399) |
| ゴールデン・全件書き出し・区間・網羅性 | `golden::command` は `.mode` と元の `case.path` を CLI に渡す。run の参照実行と成功した check のコア検査も元の `case.path` を使う。`desugar_export::discover` は `.files` と `.formatted` を外して原ディレクトリ又はファイルを `check_path` へ渡し、生成入力は `check_text`。区間の固定入力と網羅性の実ソース入口もそれぞれ `check_path` を使い、資料の `name` は元の識別子から取る。 [golden](../../../../../crates/benitoite/tests/golden.rs#L454) [全件の Rust 入口](../../../../../crates/benitoite/tests/desugar_export.rs#L1100) [区間](../../../../../crates/benitoite/tests/desugar_export/interval.rs#L12) [網羅性](../../../../../crates/benitoite/tests/coverage_export.rs#L852) |
| `named.rs` の 5 箇所 | `generated-record-property` は `tools/derive/examples/People.bnt`、二つのループは `testdata/eval/{stem}.bnt` 7 件と 2 件、`export_extensible_source` は、設定付きのディレクトリ `testdata/packages/d6c-extensible-external`、`export_extensible_package` は `<tmp>/extensible-package-source/main.bnt` を指定する。最後の入力は隣の `package.bnt` から `Dep` の `dep/package.bnt` を読み、`Dep.Inspect` に到達する。 [named.rs](../../../../../crates/benitoite/tests/desugar_export/named.rs#L891) |
| 外部宣言と埋め込みの読者 | `check_stages_counted` から外部の静的照合へ同じ `entry`、モジュールと AST を渡す。`check_all` は入口および依存の root を正規化し、宣言を所有する root と `package` block からコンポーネントのパスの制限を決める。埋め込みでは `check` に渡す `ModuleFs` で同じ区別を保つ。 [pipeline.rs](../../../../../crates/benitoite/src/pipeline.rs#L364) [外部照合](../../../../../crates/benitoite/src/external/check.rs#L152) |

### 旧調査の限定入力

| 読者と呼出し箇所 | 元指定、設定と依存 |
|---|---|
| [package_command.rs](../../../../../crates/benitoite/tests/package_command.rs#L145) 145・195・221・468・479・484 | 一時の根を cwd として `check main.bnt`。編集前後の `main.bnt` 又は `package.bnt` から依存を辿る。479 は古い効果の申告を E0929 で確かめ、484 は更新の後の成功 |
| [cli_process.rs](../../../../../crates/benitoite/tests/cli_process.rs#L917) 943・960 | 共通の `check_main_reports` が報告付きと通常の check に同じ `<tmp>/dependency-package.bnt` を渡す。root の `package.bnt` から `Tk`、`deps/kit/package.bnt`、`Tk.Helper` へ進む。他のケースも通る共通位置なので、R70 ではケースごとの指定を保持する |
| [test_command.rs](../../../../../crates/benitoite/tests/test_command.rs#L2883) 2904 | `test --doc <tmp>/Docs.bnt`。元の header が `Words` を指定し、`deps/words/package.bnt` と `Words.Word` を読む。同テストのディレクトリ側は `<tmp>` と `nested/Docs.bnt` を別に持ち、`<tmp>/package.bnt` を使う。選択の対照は同じ `suite/Lib/Text.bnt` の直接指定と収集指定で root が異なり、直接指定の重複を保つ。 [選択の対照](../../../../../crates/benitoite/tests/test_command.rs#L1439) |
| [fmt_command.rs](../../../../../crates/benitoite/tests/fmt_command.rs#L525) | root の設定を整形するケースは `fmt .`。限定したファイル指定は 0 |
| [declarations.rs](../../../../../crates/benitoite/tests/declarations.rs#L1844) 1873 | 先頭 `main.bnt`、root `/root`。共有の `check_files` に `package.bnt` を含める対照だけ設定の `uses` を E0912 で拒否する |
| [spec_examples.rs](../../../../../crates/benitoite/tests/spec_examples.rs#L435) 502 | 先頭 `example.bnt`、root `/root`。仕様の例の header から依存を拾い、`<path>/package.bnt` と import 先をメモリへ用意する。他に同ファイルの数値の例が共有の文書例実行器を使う |
| [tests/doc_examples/mod.rs](../../../../../crates/benitoite/tests/doc_examples/mod.rs#L104) 104–113、132–156 | 一時の根に `main.bnt` と `files` の束を置き、個別の `main.bnt` を CLI に渡す共通位置 1。読者は `reference_examples`、`skill_examples`、`spec_examples`。言語リファレンス §21 の `Textkit` の例は入口の依存で `packages/textkit/package.bnt` を読み、設定の例は隣の `package.bnt` を読む。 [英語の例](../../../../reference/benitoite.md#21-experimental-packages-and-external-functions) |

### 設定ファイルと上限の出どころ

通常の読み込みは入口を登録してから `read_config` で `entry.root/package.bnt` を探す。設定と入口で同じ種類の header が重なる場合は E0911。依存が両方にある場合は入口側の宣言を辿る。依存の相対指定は `entry.root` に連結し、正規化した根で重なりを判定する。表示用の根には書かれたパスの綴りを使う。正規化の後で元の指定や表示名を書き戻さない。依存の設定にはその依存自身の `package.bnt` を使う。 [load.rs](../../../../../crates/benitoite/src/modules/load.rs#L175) [dependency_location](../../../../../crates/benitoite/src/modules/package.rs#L115)

候補 49 入力はディレクトリ 48 とファイル 1（`fmt/header.bnt`）である。物理ファイル 52 件のうち 50 件は設定の読み取りに至る静的な経路がある。同じ物理ファイルの共有は重複のまま入口表へ残した。たとえば `libraries.files/pure-json/package.bnt` は 4 入力、`hash-match/deps/hashkit/package.bnt` は 2 入力から辿る。表の `dependencies` は設定の読み取りまで到達した宣言を指す。診断を出す設定（`dependency-no-block` など）も含む。元の CLI の `fmt/header.bnt` は整形、比較の書き出しは同じファイルを `check_path` に渡すので入口表は前者の設定評価を示さない。`todo-handler` は CLI の test の収集と比較の `check_path` の双方で `main.bnt` が対象である。

| 入口 | 設定・依存の境界 |
|---|---|
| `packages/imported-header` | `Helper.bnt` の header を E0909 等で拒否し、`imported-header/deps/textkit/package.bnt` には到達しない |
| `packages/package-dependencies` | root の設定を読み、`package` block と依存の併記を E0915 で拒否する。 `package-dependencies/deps/textkit/package.bnt` には到達しない |
| `packages/header-overlap` | `main.bnt` の `Textkit` を辿る。設定側の `Other` も同じ根を指すが読み取りを起こす宣言は前者である |
| `packages/dependency-root-overlap` | root 自身の設定は読む。`Me` の `.` と `Parent` の `..` はどちらも E0922 で依存の設定を読む前に止まる |
| `packages/dependency-missing`・`dependency-no-config`・`dependency-settings` | 前二者はそれぞれ依存の根の不在、設定の不在。最後は `Old`・`Nested`・`Future` の各設定を読み、`Nested` からの再帰的な依存を E0915 で拒否する |
| `external/self-package`・`self-package-outside` | 両方とも root の設定で package を宣言する。後者は外部コンポーネントが `wasm/` の外にあり、静的照合に E1003 がある |

Rust 本番の証明上限は `StepLimit::default_limit()` の 100,000 と `LimitSource::Default` が継承値である。関数に `@proofSteps` があれば `function_limit` がその値と元の span を使う。現行の CLI とパッケージ設定には証明上限を渡す経路がない。入口表は型検査まで進む入力の継承値を示し、早期に拒否する入力には null を記した。呼出しスタック 1 GiB は `Options::default`・`VmConfig`、外部実行の既定は線形メモリ 64 MiB、呼出しごとの燃料 10,000,000,000、各方向の受け渡し 256 MiB である。コマンドに応じた明示の CLI 指定がこれらを上書きする。比較の `--proof-steps` と `--proof-multiplier` は台本と Lean の入口の引数で、通常の CLI の設定とは別の出どころを持つ。 [本番の証明上限](../../../../../crates/benitoite/src/proof/query.rs#L202) [関数の上限](../../../../../crates/benitoite/src/typeck/refine_query.rs#L74) [CLI の上限](../../../../../crates/benitoite/src/cli/mod.rs#L38) [Wasm の上限](../../../../../crates/benitoite/src/external/runtime.rs#L25)

## 元の JSON と意味ハッシュの読者

| 契約 | 現在の書き手と読者 | 引き渡す識別情報 |
|---|---|---|
| 公開診断、`checkReport` 1、`testCheckReport` 1・doc 2 | `check_report::diagnostic_value` は通常の診断 renderer を使う。`cli_process` と `test_command` が報告全体を JSON として読み、通常診断・元ソース・選択番号・対象と照合する。`golden` は JSON Lines を読む。同梱の Skill を使うハーネスは既知の版・種別と完全な報告を確認してから効果を読む。CLI の `--version=json` はこれらの提供版を列挙する | 元の `requestedTargets` と `targets`、`sourceSets`、`diagnosticTargets`。 `contentHash` はソースの元バイトの SHA-256（BOM・CRLF を含む）。元診断の符号、一次位置、理由は版の変更前の JSON と照合する。 [check_report](../../../../../crates/benitoite/src/cli/check_report.rs#L63) [testCheckReport](../../../../../crates/benitoite/src/cli/tools/test_runner/check_report.rs#L430) [報告の読者](../../../../../crates/benitoite/tests/cli_process.rs#L917) [範囲付き報告の読者](../../../../../crates/benitoite/tests/cli_process/scoped_reports.rs) [Skill の報告契約](../../../../../crates/benitoite/skill/references/inspection.md) |
| 宣言 inventory 5 | Rust example の `inventory` は `--root` を正規化し、`--config` の source/type/機能から仮想の import 入口を作る。 `collect_declarations` は通常の設定と依存を集め、関数本体は型検査しない。Python の `collect` と `validate_inventory` が元 JSON、設定の元バイトのハッシュ、宣言の形と位置を検証し、`TypeGraph` や生成器が使う | 仮想入口の前の `--root` と `targets[].source`、`configSha256`、入力バイトと位置、読まれた設定と依存。設定ファイルは Benitoite の `package.bnt` と derive の JSON 設定の二つがある。 [宣言の入口](../../../../../crates/benitoite/src/pipeline/declarations.rs#L91) [Rust の書き手](../../../../../crates/benitoite/examples/derive_inventory/mod.rs#L394) [Python の読者](../../../../../tools/derive/derive.py#L130) |
| derive の意味ハッシュ 5、plan と生成記録 3 | `semantic_type/signature/effects` と `structure` は篩・宣言・依存を含む意味上の入力を作り、`digest` が整列した JSON の UTF-8 をハッシュする。同じ道具の plan・check・apply、`test_derive.py` が版と出力を照合する。apply は承認済み manifest の元バイトと入力のハッシュも照合する | 意味ハッシュの版、生成規則 `3.2.0-refinement`、独立した生バイトの SHA-256。古い記録を同版として扱うと、出力が同じ場合にも承認の比較条件が変わる。 [意味の入力](../../../../../tools/derive/derive.py#L63) [生成記録と適用](../../../../../tools/derive/derive.py#L1743) [読者の契約](../../../../../tools/derive/README.md) |
| 比較用の corpus 19、builtins/stdlib 10、C2/C3 各 1、C14〜C16 各 1 | `formal_plan` が元の交換三文書を入力ごとに渡し、Lean の照会を `answer_proof_queries` が読む。Lean が応答と索引を再読し、`merge/verify` が部分結果を再読する | `basis` の元バイトのハッシュ、各 C2/C3 のハッシュと `querySha256`、C16 の個別の判断と元の報告。公開診断と derive の版数をここから導かない。 [C2・C3](../signatures.md#1-証明書) [C14〜C16](../signatures.md#4-全比較の台本と後段への形) |

## C15・C16 の証拠の読み方

| 段 | 実入口と記録 | 採否・位置・理由の確認先 |
|---|---|---|
| 照会 | `_surface_part` が入力の鍵で元の三文書を選び、`surfaceCheck` と `surfaceCheckAll` を同じ材料で呼ぶ。 `_proof_cycle` が `--write-queries` を渡し、索引と C2 の `basis/round/queryRows` を照合する | `commandExits[].proofExchange.phase=queries` と `proofRuns[].rounds[].issued/queries`。鍵は入力・入口（未変換、定義、実装と変換の区分）・`path/index/candidate`、照会内容は前提列・ゴール・sort・上限。`path` は Lean の規則の位置で、Rust の元ソースのバイト位置は別欄で保持する。 [台本](../../../../../scripts/check/formal_plan.py#L1361) [鍵の索引](../certificate-keys.md) |
| 応答 | `answer_proof_queries CORPUS BUILTINS STDLIB QUERIES RESPONSES`。 `_validate_response` は元の照会・応答の `basis`、回、順序付きの同一性、使用数を検査する | `phase=answer` と `rounds[].responses`、照会ごとの結果・理由・証明書と操作列。上限の数値と由来、本番上限超過と比較用上限超過を保つ。 [Rust の入口](../../../../../crates/benitoite/examples/answer_proof_queries.rs#L8) [応答の読者](../../../../../scripts/check/formal_plan.py#L1539) |
| 再検査 | `--read-answers` と `--write-certificates` を渡す。未変換の最終受理は実入口の判定、バッチは定義・実装ごとの `check`。前提が変わるバッチ入力では追加照会を発行する。照会が 0 件でも入力の実判定を保存する | `phase=recheck`、`rounds[].certificates/recheck`、`final/assessment` と C16 の `lean`・`batch.check`・`proof`。採った応答と候補を `proofExchange.responses/observations` から引く。応答は最大 2 回。収束しない場合は理由を残す。 [未変換の入口](../../../../../formal/SurfaceCheck/Main.lean#L196) [バッチの入口](../../../../../formal/SurfaceCheck/Batch.lean#L890) |
| 合成・再読 | 部分 `part.json` と `surface-report.json` を `_part`、`_read_surface_part`、`_verify_proof_run` が照合する。`_surface_rows` が行を作り、合成の読み戻しで段・部分・全鍵と承認済みの差を突き合わせる | C15 の `planSha256`、`commandExits` の argv/終了・打切り・外側時間、`artifacts` のバイト数と SHA-256、失敗から再試行への `attempts`。C16 の `reason/witnesses` と `batch.check` の下の実際の段・符号・位置を引く。 [部分結果の読者](../../../../../scripts/check/formal_plan.py#L489) [C16 の行](../../../../../scripts/check/formal_plan.py#L1997) [再読](../../../../../scripts/check/formal_plan.py#L2133) |

群 C の `handwritten` は終了 0、`used=1`、`unused=5`。鍵だけを変えた負例では照会の `path=[0,0,1,0,0], index=0` で `missing or duplicate response`、実入口では `path=[0,0,1]` で `type or certificate check failed`、終了 1 である。群 E の F-LOCAL の `connection-proof.bnt` は回 1 に照会 6・証明付き応答 6・使用 1・未使用 5、未変換の実入口は `ok=true`。同じ回の照会 4,670 バイト、応答 289,616 バイト、証明書表 57,707 バイト、再検査 14,886 バイトの SHA-256 を保存している。 [群 C の正負](../r50-l.07b/results.md#完了条件の対照) [群 E の交換の測定値](../r50-e.flocal/proof-evidence.json)

`json-wasm-same` の F-LOCAL の例では、未変換の回 1 の照会 85 件のうち比較用上限超過 4 件を保持した。代表は `path=[0,54,1,0,0,1,1,0,0,1,1,1,1,1,0,0,2]`、番号 11、優先度 0、1,000,000 手、`comparisonStepsExhausted`。これは採らなかった `branchFact` で、別の候補を再検査して受理した。必須の照会の停止、不正な証明書、未変換の実入口の拒否とは処置が異なる。 [F-LOCAL の照会・応答・再検査](../r50-e.flocal/results.md#照会応答再検査) [C17](../signatures.md#c17-lean-のバッチ入口)

## 未一致・未確認の引き渡し

| 項目 | 現在の根拠と残る確認 | 受け手 |
|---|---|---|
| 元指定と解決後の入口 | `entry_spec` は元のディレクトリ指定を解決済みの入口と別に持たない。CLI 報告の `requestedTargets`、`test` の指定番号、doc の元ソース、derive の元引数に、入口の種類と root の由来を結び付ける。入口表は元指定を追える呼出し側の情報を採った | R70。O107・O112 の後段では設定の読取有無・依存到達・上限の値と由来を実行で照合する |
| 通常の全件 corpus の Rust 拒否 | `export` が `excluded` に符号の列だけを書き、`_surface_rows` の当該分岐では `rust.detail` に列を置く。C16 の `rust.code/location` が null のまま、`comparison=excluded` となる。 `NoMainFile` はディレクトリ付きの別の理由である。群 E の固定元ソースの診断位置 66 件は別の対照で、全件の位置の証拠を兼ねない。 [書き出し](../../../../../crates/benitoite/tests/desugar_export.rs#L702) [C16 の分岐](../../../../../scripts/check/formal_plan.py#L2039) [固定対照](../r50-e.fix/results.md) | R50.20・K10。C16 の全件の拒否は元ソースの符号と一次位置を伴う別の証拠に結び付け、`expectedRejection` と照合する。R60 では元診断 JSON と付き合わせる |
| 既知差・比較不能 | `request-widen-rejected` の Rust 拒否／Lean 受理は承認済み。対象外はカタログが名指しした操作を入力ごとに記録する。所定の `budget-whole-inner` の旧実行は Rust E0519 `whole operations limit`、Lean 600.011 秒打切り。候補版での同じ結果と J50-10 に従う個別の承認が必要である。 [決定](../../README.md#設計者の決定) [比較不能の条件](../detail.md#5-設計者の判断) [旧実行](../../r30/r30.33/results.md) | R50.20・K10。これらは一致件数と区別し、符号・位置・理由・証拠を保持する |
| 群 C・D から群 E までに解いた P1 | 群 C の標準の束は 550/550、外部は一巡で受理した固定対照あり。群 D は表層版の差と固定 P1 の 3 差を処置した。群 E は引き渡し 31 入力と旧バッチ 81 入力の和集合 109 入力を再確認し、比較 67、Rust 拒否 42、不一致・打切り 0。全件の受理を示す件数はまだ得ていない。 [群 C・D・E の記録](../results.md#群-c-完成表と実入口照会応答再検査の一巡束) [109 入力の内訳](../r50-e.fix/results.md) | R50.20・K10。段末レビューと処置の確認後に F-CONN を行い、退行・依存一時許可・外部理由の未処置を確認する |
| 群 E の残り | 型の注釈による新規拒否 0 と `check_programs` の全件、段ごとの時間上限とビルド構成は R50.20 の割り当て。外部照会が 0 件となった `k4`・`g3`・`opaque-wrapper-key` 等の原因の切り分けと、上限だけが異なる応答を拒む実入口の対照は R50-L.12 の割り当て。群 E の記録を後続の同一状態の証拠と混同しない。 [群 E の処置確認](../../reviews/RV-R50.E-check.md) [受け手](../units.md) | R50.20・R50-L.12。R50.21 の機能付き CLI は現在の基準の集計から独立して合流時に追認する |

R60 には診断の元 JSON・ソースと C16 の位置と理由を渡す。R70 には元指定と形、実際に読む設定、依存の到達、継承値を渡す。K10 は両者と C15 の子の終了・生報告を同じ関係状態で確認し、後の差分が影響する段と未実施の段を実行する。

計画との差は、C16 の通常の全件書き出しが Rust 拒否の一次位置を渡していない点である。R50.19 は現行の読者と不足箇所を記録し、候補全件の照合は R50.20 の確認表へ渡す。

## 実行した検査

Cargo は `CARGO_TARGET_DIR=<共有のビルドの領域>`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` で実行した。外側時間は Cargo の起動からの秒数。正式 RSS は未取得（計画上の非採取）である。

| 完了条件 | コマンド | 終了・出力 |
|---|---|---|
| O107 直接構築・実入口 | 下記の `git grep` と入口の参照確認 | B0 `direct=19 files=10`、B_WORK `direct=29 files=12`。公開入口と直接構築の場所を表に記録 |
| O112 設定・旧調査の限定位置 | 下記の `find`、`git ls-files`、`rg` と入口表の生成 | `external=2 packages=50 total=52`、限定 CLI 6+2+1、メモリ 1+1。入口表の生成と再生成の一致は終了 0。`golden=49 directory=48 file=1 configs=52 read=50 unread=2 named=1`。入口表は 32,527 バイト、SHA-256 `fc2bc6b04bd5fa4ccc7c98cef7d9ce272ac00911a3ff54f902cb5ea3aef99a4a` |
| C15・C16 と読者 | 下記の `rg` と群 E の交換記録の読み取り | `proof-evidence.json` は 33,215 バイト、SHA-256 `73523039c3a315daa0b5cb0c0edc478edd8d74c55874210b4b55e1e6a2d14430`。照会・応答・再検査と個別の理由を上の表で参照 |
| 全 Rust ターゲットのビルド | `cargo build -p benitoite --all-targets` | 終了 0、55.24 秒。 `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 55.12s` |
| 全 Rust ターゲットの lint | `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0、17.99 秒。 `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 17.89s` |
| Rust の書式 | `cargo fmt --all -- --check` | 終了 0、4.05 秒。出力なし |
| 指定の Rust 差分検査 | 下記の `git diff … \| grep -E …` | `git diff` の出力なし、`grep` 終了 1（該当 0 行） |
| lib 全件・生成器・Lean・作業末の work・全件の書き出しと F-CONN・別機 | 未実施 | Rust と表層の推論・検査の元を変更していない。work と F-CONN は取りまとめの割り当て |

試験の追加・変更はなく、test-audit の作成時の関門は該当しない。入口表の並びはファイルのパス順とし、比較の実行順や期待の台帳には使わない。

### 集計コマンド

次のコマンドは `<repo>` から実行した。検索は行を絞るために使い、CLI の限定箇所と `EntrySpec` の直接構築は行の中身を読んで数えた。

```sh
for rev in 80e8127a4f7edff946529153b2002666cc35edc1 HEAD; do
  git grep -n -F 'EntrySpec {' "$rev" -- 'crates/benitoite/**/*.rs' |
    awk -F: '!/struct EntrySpec|-> EntrySpec/ { print; n++; files[$2]=1 }
      END { print "direct=" n, "files=" length(files) }'
done
git ls-files 'crates/benitoite/testdata/**/package.bnt' |
  awk -F/ '{n[$4]++; t++} END {for (d in n) print d "=" n[d]; print "total=" t}'
find crates/benitoite/testdata -type f -name package.bnt | wc -l
git diff --name-status 80e8127a4f7edff946529153b2002666cc35edc1 HEAD -- 'crates/benitoite/testdata/**/package.bnt'
git grep -l -F 'package.bnt' -- 'crates/benitoite/tests/*.rs' | awk -F/ 'NF == 4'
rg -n -F '["check", "main.bnt"]' crates/benitoite/tests/package_command.rs
rg -n 'dependency-package|arg\(&script\)|doc_inherits|check_files\(|pipeline::check_path\(' \
  crates/benitoite/tests/{cli_process,test_command,declarations,spec_examples,desugar_export/named}.rs
rg -n 'proofRuns|proofExchange|witnesses|querySha256|commandExits' scripts/check/formal_plan.py
rg -n 'checkReport|testCheckReport|contentHash|HASH_VERSION|INVENTORY_VERSION' crates/benitoite tools/derive
git diff 1a3622656c225127beddd9af36214acb37271208 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

入口表は次の Python を `python3 -I -` で実行して標準出力に得た。JSON の 49 行は、クレートの実パスを起点に発見する比較用の書き出しの argv に対応する。ゴールデンの CLI はクレートのディレクトリを cwd にして、同じ 49 入力の相対名 `testdata/…` を渡す。JSON の `<tmp>` は、`export_extensible_package` が使う一時の書き出し先である。

パス探索は元のファイル名と `.mode` に基づく。既存のゴールデン診断は、読み込みと名前解決で終わる入力を型検査まで進む入力から区別するために使う。設定の有無と依存の経路はソースから求める。再生成の確認には次のコマンドを使った。`$record` は本記録、`$inventory` は同じディレクトリの `entry-inventory.json` である。

```sh
set -o pipefail
awk '/^```python$/ {code=1; next} /^```$/ {code=0} code' "$record" |
  python3 -I - | cmp - "$inventory"
```

<details>
<summary>入口表の集計</summary>

```python
from collections import Counter
import json
from pathlib import Path
import re
import sys

repo = Path.cwd()
crate = Path("crates/benitoite")
data = crate / "testdata"
configs = {path.resolve(): path for path in data.rglob("package.bnt") if path.is_file()}
header = re.compile(rb"^(?:dependency|package)(?=[ \t])", re.M)
dependency = re.compile(rb"^dependency ([A-Za-z0-9_]+)[ \t]*\r?\n(.*?)^end dependency",
                        re.M | re.S)
path_field = re.compile(rb'^[ \t]*path[ \t]+"([^"]+)"', re.M)
read_configs = set()
shapes = Counter()
inputs = []


def discover(directory):
    for path in sorted(directory.iterdir()):
        if path.is_dir() and not path.is_symlink():
            if path.name.endswith((".files", ".formatted")):
                continue
            if Path(f"{path}.mode").is_file():
                yield path, "directory"
            else:
                yield from discover(path)
        elif path.is_file() and not path.is_symlink() and path.suffix == ".bnt":
            yield path, "file"


def source_bytes(path):
    return path.read_bytes().removeprefix(b"\xef\xbb\xbf") if path.is_file() else b""


def row(name, origin, kind, source, root, read, reached, steps):
    return {"key": {"group": "golden", "input": name},
            "entry": {"original": origin, "kind": kind, "displayName": source,
                      "source": source, "root": root},
            "config": {"read": [str(path) for path in read], "proofSteps": steps,
                       "limitSource": "default" if steps is not None else None},
            "dependencies": reached}


for original, shape in sorted(discover(data)):
    root = original if shape == "directory" else original.parent
    source = original / "main.bnt" if shape == "directory" else original
    config = root / "package.bnt"
    entry_bytes = source_bytes(source)
    config_bytes = source_bytes(config)
    has_config = config.is_file() or (shape == "directory" and
                 any(path.is_file() for path in original.rglob("package.bnt")))
    if not has_config and not header.search(entry_bytes):
        continue
    assert source.is_file(), source
    shapes[shape] += 1
    read = [config] if config.is_file() else []
    reached = []
    entry_dependencies = list(dependency.findall(entry_bytes))
    headers = [entry_bytes] if entry_dependencies else [entry_bytes, config_bytes]
    for fields in headers:
        if re.search(rb"^package[ \t]", fields, re.M):
            # The package-dependencies and fmt/header fixtures contain both headers.
            continue
        for alias, block in dependency.findall(fields):
            literal = path_field.search(block)
            assert literal is not None, (original, alias)
            dep_root = (root / literal[1].decode()).resolve()
            if root.resolve().is_relative_to(dep_root):
                # Both overlapping declarations are rejected before read_config.
                assert original == data / "packages/dependency-root-overlap", original
                continue
            dep_config = dep_root / "package.bnt"
            if dep_config in configs:
                read.append(configs[dep_config])
                reached.append({"name": alias.decode(), "path": str(dep_root.relative_to(repo))})
            else:
                assert original in {data / "packages/dependency-no-config",
                                    data / "packages/dependency-missing"}, original
    read_configs.update(read)
    stem = original if shape == "directory" else original.with_suffix("")
    diag = Path(f"{stem}.diag.json")
    codes = [] if not diag.is_file() else [
        event["code"] for event in map(json.loads, diag.read_text().splitlines())
        if event["severity"] == "error"
    ]
    early = any(code.startswith(("E03", "E09")) for code in codes)
    steps = None if early or original == data / "fmt/header.bnt" else 100_000
    inputs.append(row(str(original.relative_to(crate)), f"<repo>/{original}", shape,
                      f"<repo>/{source}", f"<repo>/{root}", read, reached, steps))

unread = set(configs.values()) - read_configs
assert shapes == {"directory": 48, "file": 1}, shapes
assert Counter(path.relative_to(data).parts[0] for path in configs.values()) == {
    "packages": 50, "external": 2,
}
assert len(read_configs) == 50 and unread == {
    data / "packages/imported-header/deps/textkit/package.bnt",
    data / "packages/package-dependencies/deps/textkit/package.bnt",
}, unread
manifest = json.loads((crate / "tests/desugar_export/routing-manifest.json").read_bytes())
keys = {(source["group"], source["name"]) for source in manifest}
assert all((row["key"]["group"], row["key"]["input"]) in keys for row in inputs)
directory = "extensible-package-source"
source = f"<tmp>/{directory}/main.bnt"
inputs.append(row("extensible-package", source, "file", source, f"<tmp>/{directory}",
                  [f"{directory}/package.bnt", f"{directory}/dep/package.bnt"],
                  [{"name": "Dep", "path": f"{directory}/dep"}], 100_000))
assert len({tuple(item["key"].values()) for item in inputs}) == len(inputs) == 50
print(f"golden={sum(shapes.values())} directory={shapes['directory']} file={shapes['file']} "
      f"configs={len(configs)} read={len(read_configs)} unread={len(unread)} named=1",
      file=sys.stderr)
print('{"version":1,"inputs":[')
print(",\n".join("  " + json.dumps(item, separators=(",", ":")) for item in inputs))
print("]}")
```

</details>

## 作業末の work（取りまとめ）

基準は `1a3622656c225127beddd9af36214acb37271208`（群 E の受け入れ）。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 1a3622656c225127beddd9af36214acb37271208` は文書だけの変更として検査を選ばず（`nothing to check: only documents changed`）、終了 0。ログ 258 バイト、SHA-256 `97208a0c472f24c8c3bc9d0c5b1b0d0fd55088ec22ce50e4d1b574241a036530`。C16 の `rust.code`・`rust.location` の全件での照合は R50.20 へ渡す。
