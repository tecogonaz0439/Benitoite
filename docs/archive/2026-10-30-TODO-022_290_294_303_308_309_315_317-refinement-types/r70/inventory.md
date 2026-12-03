# R70 の入口・設定・読者の一覧

## 基準版の再集計

基準は [詳細案](detail.md) 第1節。検索結果の件数は実行結果ではない。R50.19 の行は削らず、R70 の実装で表の各行の期待と実際の出力を照合する。

| 集合 | 旧数 → 基準版 | 分類と移行の指定 |
|---|---:|---|
| `testdata/**/package.bnt` の追跡ファイル | 52 → **53** | `packages` 51、`external` 2。差 1 は `packages/mapped-host-dependency/deps/hostkit/package.bnt`。共有の .files と依存自身を含む。51/2 は全てディレクトリ入口の数という意味ではない |
| `testdata/**/main.bnt` の行頭 `dependency` | 33 ファイル → **34 ファイル、42 宣言** | `mapped-host-dependency/main.bnt` が増加。1 本に複数宣言がある。directory で読む入口の宣言は移さない。役割は R50.19 の入口表と当該ファイルの読者で照合 |
| 同じ集合の `language` | 4 → **4 ファイル、4 宣言** | `header-overlap`、`older-language`、`newer-language`、`header`。dependency と重複あり。単体での互換性検査を残す |
| R50.19 の比較候補 | 49 → **50（directory 49、fmt のファイル 1）** | 追加の `mapped-host-dependency` はディレクトリに隣接する `mapped-host-dependency.mode` が `check`。設定から Hostkit に到達する。別に named.rs の固定入力 1 |
| `EntrySpec {` | 旧 22（構築 19）→ **33（一致）、30（構築）、13 ファイル（構築）** | 型定義 1 と戻り型だけの行 2 を除く。R50.19 の 29 に `tests/desugar_export/at_entry.rs` の 1 が加わった |
| 旧調査で限定した CLI | 9 → **9 箇所** | `package_command` 6、`cli_process` 2、`test_command` 1。後述。全 CLI 呼出しやデータによる繰返し回数ではない |
| 同じ範囲のメモリ | 2 → **2 箇所** | `declarations`・`spec_examples` 各 1。例を選んで project 入口へ変更 |
| `tests/desugar_export/named.rs` | 入口の設定に依存するファイル指定 1 → **1** | `export_extensible_package` の仮 `main.bnt` を directory にする。`named.rs` 内は R50.19 と同じ 5 行。ディレクトリ全体では 8 行（`named.rs` 5、`proof_queries.rs` 2、`interval.rs` 1） |
| 共有文書例 | 共通 1 → **1 箇所、3 読者** | `tests/doc_examples/mod.rs::execute_now`。reference・skill・spec。入口の設定又は先頭の dependency を持つ例だけ project |
| σ の登録 | `run_input_with_home` は root/cwd/home、**登録 0、未供給 3** | work/tmp/secrets を足す。root の算出元を scriptDirectory と分離。実行の準備で欠けた起点を R0302 とする部分は既存 |

[設定ファイルの一覧](config-inventory.tsv)は全53件。R50.19 の既存行と追加設定を結び付けた静的な経路は51件。残り2件は `imported-header`（import 先の先頭を拒否）と `package-dependencies`（同じ設定に package と dependency があるため E0915）で、設定を読む前に止まる。従来の効果を維持するためにこれらへ到達させない。

下表は Rust の追跡ファイルを対象にした `\b名前\(` に一致した行の数である。一行に複数あっても一行と数える。関数定義、コメント、テスト内の文字列と共有位置を含むため、実行回数又は移行が必要な数にはしない。

| 範囲 | entry_spec | check_path | check_files | check_text |
|---|---:|---:|---:|---:|
| src | 7 | 6 | 554 | 30 |
| tests | 2 | 22 | 19 | 181 |
| examples | 1 | 6 | 0 | 2 |
| 計 | 10 | 34 | 573 | 213 |

### testdata の外の入口

Git 追跡下の `.bnt` を全域で検索した。以下では読み取り専用の `docs/archive/` と、既に数えた `crates/benitoite/testdata/` を除く。先頭項目の候補は行頭の `dependency [A-Z…]`・`language "`・`package [A-Z…]` で数えた。言語の版とパッケージの宣言、実設定ファイルはいずれも 0。拡張子で数えない埋込み入力とその読者は別欄とした。保存用の資料や文書の命令例を、動作中の起動経路の件数に足さない。

| 範囲 | 追跡 `.bnt` | dependency を持つファイル・宣言 | 読者と処置 |
|---|---:|---:|---|
| `tools/` | 56 | 6・6 | `bench/wasm/` の `hash-c-fast.bnt`・`hash-c-list.bnt`・`json-b.bnt`・`json-c.bnt`・`regex-c-once.bnt`・`regex-c-resource.bnt`。全て `import Runner`。 `wasm_bench.py` の通常（154 行）と `--probe` の json-c（399 行）のファイル指定が対象。.27 で両方を移す |
| `docs/`（archive を除く） | 2,298 | 0・0 | `.md` の行頭は現行の設計書 2、英語 reference 2、日本語 reference 2。D10/V10 の文書の移行と .09 の共有実行器で扱う。設計・レビュー・過去の測定の記録は実行入口に数えない |
| `crates/benitoite/examples/` | 0 | 0・0 | Rust の `check_path` の 6 行は上表の内数。固定の依存付きファイル指定は見つからなかった。任意のパスを受ける例は D47 の規則に従い、`derive_inventory` の合成 project は .10 で維持 |
| `crates/benitoite/skill/` | 0 | 0・0 | 現行の手本と生成文法を照合。行頭に依存を宣言する例は 0。D52 の起動形の案内は D10 |
| `fuzz/` | 0 | 0・0 | `check_text` を使うターゲットは `check_bytes`・`check_mutated`・`compile_ok`・`format` の 4（呼出し 5 箇所）。`check_modules` の `check_files` は 1。固定の `PATHS` は 6 パスで `package.bnt` なし。署名を保ち、設定に依存する既存ケースを失わない。任意バイトに現れる依存宣言の拒否は D47 どおり |
| その他（標準本体・形式化のテスト入力等） | 251 | 0・0 | R70 で移す追加の物理ファイルはなし |
| 計 | 2,605 | 6・6 | WASM の 6 本が移行対象。全て同じ種類の制限の影響であり、言語の例外を追加しない |

short の `tools/bench/compare/` は `wasm_bench.py` と上記 6 本を参照していない。現行のシナリオと起動台本の静的な確認であり、short の実行結果ではない。

### 直接構築 30 箇所の移行表

パスはクレートの根から。単体と project の双方に同じローカル import の境界を適用する。構築を一律に project としない。

| ファイルと位置の目印 | 件数 | 元の指定、変更後の形 |
|---|---:|---|
| `src/pipeline.rs` の `entry_spec`、`memory_entry` | 2 | 元パスを保持。ディレクトリだけ project、ファイルは単体。メモリは明示 API だけ project |
| `src/cli/tools/test_runner/mod.rs::select_test_entries` | 1 | 指定ディレクトリを requested/root として各ファイルへ project を継承 |
| `src/cli/tools/doc_examples/input.rs::VirtualInput::new` | 1 | 仮 path に差し替えても requested・form・root を元から継承 |
| `src/cli/tools/package/mod.rs::project` | 1 | 編集の元指定と選んだ根。directory/package/main を project、設定だけの場合の合成入口も project |
| `examples/derive_inventory/mod.rs` の入口合成 | 1 | 明示の `--root` とターゲットの source、既存の設定と依存を使う仮 project |
| `src/modules/memfs.rs` のロード補助 | 1 | 設定と先頭規則を検査する試験だけメモリ project、ほかは単体 |
| `src/external/tests.rs`（1546、1633、1719） | 3 | 依存の設定や宣言元の根が必要なら project、単体のパスの対照は残す |
| `src/modules/hash.rs`（430、480、521） | 3 | ハッシュを照合する依存と設定は project。新上限を使ってもファイル内容のハッシュ規則は変えない |
| `src/modules/tests.rs`（174、749、769、929、970） | 5 | 共通補助の設定の試験は project、実ファイルと表示名の対照を保つ |
| `src/runtime/run.rs`（691、728、825、877、897、923、1130、1155、1200） | 9 | 単体では旧の実ファイル親、project/収集では指定元 root を固定。実ファイル・リンクと表示名を混ぜない |
| `tests/declarations.rs`（114）、`tests/property_library.rs`（225） | 2 | 独立したソースは単体、設定付きの対照だけ project |
| `tests/desugar_export/at_entry.rs`（244） | 1 | 固定入力の元の読取り、範囲と受理を保つ。writer の root を元の指定の代用にしない |

### 直接構築以外の移行表

| 読者 | 基準版の経路と変更後に照合するもの |
|---|---|
| `cli/mod.rs::execute_script/prepare_script`、`cli/check_report.rs::prepare_value` | `pipeline::entry_spec`、`check_reachable_with_details`。requestedTargets は元の引数、entry は補った表示、root は選択元。省略 run とシェバンも単体へ。check が報告に使う値を別途選び直さない |
| `pipeline::check/check_path/check_files/check_text/check_text_on_current_thread`・`pipeline::declarations::collect_declarations` | 単体を既定とし、明示のメモリ project を足す。declarations は元の capability と読取り順を保つ。実ファイルの設定へフォールバックしない。スタック測定の呼出しは単体 |
| `tests/package_command.rs` の `check main.bnt`（旧 145・195・221・468・479・484 付近） | 編集は同じ対象、検査は directory。E0929 と更新後の受理、到達先、E0911 の二位置を保持 |
| `tests/cli_process.rs::check_main_reports` の二形（JSON と通常） | dependency-package は仮ルートに `main.bnt` を置いて directory、他の単体入力には変更を伝播させない。必要な sourceSet は `Tk.Helper` と両方の設定 |
| `tests/test_command.rs` の doc の依存対照 | 元のファイル指定一箇所を project の選択へ置く。サブディレクトリの doc、select の同じファイルの二形、指定の順・重複・収集重複除去の現行規則と位置を維持 |
| `tests/declarations.rs` の設定の `uses` と `tests/spec_examples.rs` の例 | 設定の `uses` は project で E0912。メモリの依存例を project にして到達を確かめる。残りは単体 |
| `cli/tools/test_runner/docs/prepare.rs`・`docs/execute.rs` | 元 entry を保存し、仮入口では本文・header の元位置を変換。実行の起点は実ファイルで求める。例に渡す上限は元入口で決めた値と一致 |
| `tests/doc_examples/mod.rs`・`reference_examples`・`skill_examples`・`spec_examples` | 先頭 dependency の判定にはヘッダの解析を使い、コメント/本文の語を見て project にしない。§21 Textkit と root settings の二経路を保つ |
| `formatter/mod.rs::run_fmt_with`・`tools/args.rs::bnt_files` | ファイルだけ又はディレクトリの対象を整形。設定の構文は整形、設定を評価しない。下位 package の境界と main 不要を維持 |
| `package/mod.rs::project/validate`・`package/edit.rs` | 編集先優先とコメント保持、`Overlay` の作業後の検証。依存を使う入力を単体として検査する事故を防ぐ。設定があるが main がない場合は合成入口 |
| `external/check.rs::check_all`・`modules/package.rs::dependency_roots` | 読込みで選んだ依存だけを使う。配置 root は宣言の所有者、契約の `{root}` は入口。外部の配置制限やハッシュを緩めない |
| `golden.rs::command/run_case`、`desugar_export::discover`、`coverage_export`、`pipeline/interval_inventory.rs`、`formal_check.rs` | 元 path・モードと索引を保ち、必要な入力だけ project へ。Rust の拒否と終了状態、Lean の受理、独立期待、区間・網羅性の索引を K10 へ渡す |
| `examples/derive_inventory`、他の `check_text` 読者 | 設定を暗黙に読んでいる例と本当に単体で使う例を分ける。公開型と別関数の移行例を D10 へ |

### 部品の扱い（重複しない 15 項目）

| 扱い | 部品 |
|---|---|
| そのまま 5 | (1) `modules/package.rs::check_overlap` の二位置と入口優先、(2) `proof/query.rs::StepLimit::for_function` と証明書の検査、(3) `cli/effect_limit.rs` の名前 ID 照合、(4) `PathEnv::new/RequiredBases::ready` と R0302、(5) `external::Limits` と VM による強制 |
| 広げる 8 | (1) ヘッダ構文・fmt、(2) EntrySpec と公開入力 API、(3) `modules/load.rs::read_config` と依存所有者、(4) 型検査の予算伝達、(5) run/check/test の引数と opt-in 確認、(6) test/doc/収集と package 編集の入口、(7) `run_input` の起点供給、(8) 既存の check JSON と計上 |
| 作り直す 2 | (1) `EffectiveLimits::for_check/for_test_check` → 読込みで検証しパイプラインで解決した共通値、(2) テスト・共有文書例での無条件のファイル指定 → 元の形・必要な入口設定を保持 |

置換前に次の保証を一対一で移す。既定値は既存定数、CLI の字面・バイト数・overrides は元指定の情報、非実行のオプション拒否は引数解析、各 Target の値はその入口の解決結果が所有する。失敗時には推定値で埋めず null、型検査だけが失敗した場合は既に決まった値を保持する。共有文書例は元の作業ディレクトリ・元バイト・実行/非実行・期待の符号を維持し、変えるのは選ぶ path の形だけ。既存の report v1/v2・wasm-stats の既定の出力は保つ。失う機能として数えるのは旧の暗黙設定読取りと任意ファイルへの依存編集であり、置換の都合ではなく D47・D51 の承認事項である。

## 鍵と優先順

上限の鍵は **5**、これに設定禁止の `allow-effects` を加えて **6** を個別に照合する。基準版の package の既存鍵は別に 4（`license`、依存の `path/hash/effects`）、予約され未提供の依存鍵は 3（`source/version/commit`、E0903）。`language` は欄ではなくヘッダ、起点の三つと `wasm-stats` は CLI だけであって新しい設定鍵ではない。

| 鍵 | 配置・有効な形・優先順 | 報告の source | 拒否と D46/U09 との対応 |
|---|---|---|---|
| proof-steps | 単体は関数 > CLI > 既定。project の入口の所有モジュールは関数 > CLI > 入口の設定 > 既定。依存のモジュールは関数 > 自身の設定 > CLI > 既定。入口の証明が依存名を参照しても入口の値 | `function/commandLine/entryPackage/dependencyPackage/default` | 0・桁あふれ E0930。入口の値を依存へ継がないので U09 A |
| max-call-stack | project の入口の設定のみ、run/test の VM。単体は CLI > 既定、project は CLI > 入口の設定 > 既定。関数指定なし | `commandLine/entryPackage/default` | 単位・0・積のあふれ E0930、依存は E0931。D46/U09 E |
| wasm-memory | max-call-stack と同じ配置と順、Store 全体。既定 64 MiB | 同上 | 1 MiB 未満・4 GiB 超 E0930、依存 E0931 |
| wasm-fuel | 同じ配置と順、呼び出しごと。既定 10,000,000,000 | 同上 | 0・u64 超 E0930、依存 E0931 |
| wasm-transfer | 同じ配置と順、引数・戻り値それぞれ。既定 256 MiB | 同上 | 1 MiB 未満・4 GiB 超 E0930、依存 E0931。補助の u32 表現上限は独立 |
| allow-effects | run/test の CLI だけ、単体と project 共通。未指定は照合を追加しない。関数や設定で上書きしない | 確認の `allowEffects` が null 又は source `commandLine`。依存の `effects` とは別 | 設定側は E0901。実行前の上限の不足は既存 E0512。D46 に一致 |

非文字列・値の欠落は構文段で E0201。全鍵の未知 E0901、重複 E0902、置き場所違い E0931、値 E0930、単体 dependency E0932（設定/入口の符号 5 に、構文の E0201 を加え **6**）。新たに割り当てるのは E0930〜E0932 の **3**。これは全診断数ではない。既存の境界（E0101、E0907/08/09/11/12/13/16/17/29、E0474/75/81、E0512、W0406、R0302 等）は分類を保つ。E0912・E0927 は文言のみを更新する。不正な引数は既存の符号なし使用法エラー・終了 2 とする。全鍵で、不正な設定は CLI の優先値があっても誤りを出す。設定から任意のキーを取り除いて成功にしない。

| コマンド（6 系統） | 利用する鍵と出どころ |
|---|---|
| run（省略とシェバン含む） | 全五上限。CLI の allow-effects、起点登録、既存の wasm-stats と別の実行前確認。通常は従来の出力 |
| check | proof-steps の四段の選択を実際に行う。max-call-stack は現行どおり CLI を受理、wasm CLI は拒否。四つの実行上限は値と出どころを報告し、強制しない。σ は観測、登録の三つは未登録 |
| test | run と同じ鍵、project の収集した各入口で解決、VM 上限は各テスト。非実行 `--check` は proof-steps の CLI を受理、従来の実行専用引数を拒否、四上限を各 Target の設定として示す |
| doc | 独立 CLI ではなく `test --doc`（`--check` と併用可）。元 entry の選択値と root。実行時の σ は元スクリプト、診断は元の doc バイト位置。報告 v2 の既存の省略を維持 |
| fmt | 値を適用せず出どころを出さない。新ブロックを整形するが値の意味・依存の検査をしない |
| package | 設定を編集・検証する。証明/VM の実行上限を適用しないため出どころも出さない。位置付きの不正設定は書く前に返す |

上限の出どころは **5 値**。σ の確認用 source は別に **6 値**（`entryParent/projectRoot/workingDirectory/homeEnvironment/commandLine/notRegistered`）、状態は観測と固定を区別し `unknown` を値の出どころにしない。無効な明示値は未登録とは異なる。[署名と形](signatures.md)に JSON を示す。

## 公開文書と設計書の追随先

| D10 への渡し先 | ずれと直す対象 |
|---|---|
| 06-01「ディレクトリの指定（初回リリース版）」「`run` を省いた実行とシェバン（初回リリース版）」「オプション」「main の非実行の検査報告」「テストの非実行の検査報告」「開発用の設定」 | ファイル指定が設定を読む従来の説明、proof-steps と各 source の不足、test の設定由来の値、確認表示、最適化ビルドでも読む `BENITOITE_DEV_PROOF_ATTEMPTS` を反映する |
| 06-03、06-04、06-09、01-03/01-02 | 整形は構文検査だけ、test 収集と doc の継承、package 編集の例、設定の位置/文法・language と dependency の二位置を揃える |
| 02-01、02-04、02-05「判定の上限と steps の計上」、02-10「診断コード」、02-11 | 段の入口とスタック。問い合わせ毎の別予算と再試行の総量、位置付きの設定エラー、root と scriptDirectory の分離 |
| 01-07、03-07、07-01、06-06 | 相対パターンと動的対象の起点の区別、check と run の同一性の非保証、静的上限と許可の区別、IFC 未実装の説明を保つ |
| 05-01「互換性の方針」 | 05-platform は配布・互換。設定とパッケージを定義する章は 06-09 と 01-03。既存の登録と V10 の版に合わせる |
| 英語 reference の CLI と §21 | 現状はファイル指定も隣の設定、依存を読むと説明。設定の鍵は package の license と依存のメタデータだけ。Textkit は directory 起動、シェバンは単体、max-call-stack/wasm の設定・CLI の差、package add/update の対象を示す。訳・同梱版は V10 の役割を保つ |
