# R70.11 比較入力の指定を保持する

基準 B_WORK は `e1cc07795706e56f5a63d2c135263ec28bad51ff`、ブランチは `m014/r70.11`。着手時に追跡差分・未追跡ファイルはなかった。git の書き込み操作は行っていない。正式 RSS は未取得（計画上の非採取）。

## 変更と署名の対応

| ファイル（`crates/benitoite/` から） | 変更と対応 |
|---|---|
| `tests/golden.rs` | CLI が解析した元のパスを補助検査に渡す。run の型検査と参照実行で同じ `EntrySpec` を使い、入口を選び直さない。補助検査だけが実行可能なプログラムを失ったときも失敗にする。S09・S10。 |
| `tests/desugar_export.rs` | 発見した元パスをそのまま検査し、`fmt/header.bnt` の書き出しに限って `EntrySpec.form` を `Project` とする。指定、読み込み先、表示名、root、比較キーは同じ。S09〜S11、J-R70-11。 |
| `tests/desugar_export/named.rs` | 固定の一入力を `main.bnt` からディレクトリ指定へ移した。実際に保存する定義に `Dep.Inspect.inspect` があり、所有者が `package:Dep` であることを確かめる。S09・S10。 |
| `tests/desugar_export/at_entry.rs` | At の受理と予算の観測で同じ単体名と仮想 root を使う。予算の観測にだけあった合成 `main.bnt` と名への拡張子の追加を除いた。受理の元バイト・対照・出力順は不変。S09・S10。 |
| `tests/coverage_export.rs` | ソース由来の独立網羅性入力は従来どおりディレクトリを渡す。利用側のモジュールを束縛の名前 `main` でなく、検査した入口の種別で特定する。S09・S10。 |
| `src/pipeline/interval_inventory.rs` | `check` は元の指定から一入口、`test` は CLI と同じ収集で入口を得る。未知・欠落の command は失敗とする。観測の出力欄は不変。S09・S11。 |
| `src/cli/formal_check.rs`、`tests/cli_process/formal_check.rs` | 通常の check と同じ元指定から到達範囲を決める。入口の変数名を明示し、同じ `main.bnt` のディレクトリ指定と単体指定を実 CLI で対照した。S09・S11。 |

`EntrySpec`、`CheckOptions`、公開・クレート内の入口の署名、S03〜S08・S20 に変更はない。`tests/desugar_export/interval.rs` と `tests/verify.rs` は既に元のファイル又はディレクトリを渡しており、変更していない。交換の欄・並び・版、比較台本、Lean、ゴールデンのソース・期待・診断表は変更していない。

## 既存期待と入口の照合

修正前に `golden` を既存の期待と比較した。940 ケースにはベンチの小入力も含む。run の参照比較 296 件、check のコア IR 83 件、整形の性質 755 件。差は `testdata/network/` の次の 10 入力だけで、Direct と Request の両方でループバックを開けず `Operation not permitted (os error 1)` となった。期待値の書き直しは行っていない。

| 差のある入力（`testdata/network/` から） | ずれた観測 |
|---|---|
| `address-in-use.bnt`、`redirect.bnt`、`routes-and-post.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` | 終了 0 → 1、標準出力が空、標準エラーに通信制約の文。 |
| `respond-twice.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt` | 標準エラーに通信制約の文。本来の実行時診断の位置まで実行できず、診断 JSON は空。 |

ゴールデンの期待の差を確認した後、書き出し側の入力を分けて照合した。`fmt/header.bnt` の整形の終了は 0、整形後のバイト列は既存の期待と一致する。補助検査は旧 `excluded=[Some(E0908), Some(E0910)]` を保つ。比較キーは `golden / testdata/fmt/header.bnt / program / null`、先頭の診断は E0908、主位置は同じファイルの `[58,65)`。単体の形をそのまま補助検査に使う退行では、E0932 が `[66,76)` に加わった。コーパスから除かず、既存の[拒否理由の表](../../../../../crates/benitoite/tests/desugar_export/routing-manifest.json)と[主位置の表](../../../../../scripts/check/fixtures/formal-fragment-rejections.json)を保持した。

[診断の期待の照合](../checks.md#診断の期待の照合)の対象は 0 件（A/M/D すべて 0）。比較キー・パス・新旧の bytes・SHA-256・判定等を列挙する変更行はない。`git diff --name-only HEAD -- '*.diag.json'` の出力は空。

## テストの作成時の関門

| 観測する契約 | 意図した退行・変更前の対照 | 既存の境界で足りなかった理由 |
|---|---|---|
| `export_fmt_header_preserves_rejection` は書き出したキー、理由の列、先頭符号と主位置を確認する。 | 従来の `check_path` と同じ入口のままでは E0932 が増え、理由の列の照合が失敗した。 | 整形のゴールデンは型検査を行わない。既存の書き出しの拒否テストはファイル・ディレクトリの通常の check であり、この補助検査の入口を通らない。 |
| `named::export_extensible_package` は交換対象の定義名とパッケージの所有者を確認する。 | 修正前の指定では `Dep.Inspect` が E0318。この失敗は基準版で観測した。 | モジュール読取りの試験で依存を読めても、この固定入力が読み込まれ、保存する定義に出ることは分からない。既存試験のアサーションを具体化した。 |
| `formal_check_reports_scope_host_and_reader_failures` の追加対照は、同じソースへの二つの指定で、Rust の判定、終了、主位置、Lean 起動の有無を確認する。 | root を補ったファイルから選び直すとディレクトリの受理が失敗する。逆に両方をプロジェクトにすると単体の E0932 がなくなる。 | `check` の入口試験は `formal-check` の引数処理と、Rust 拒否後に子を起動しない分岐を通らない。 |
| `interval_inventory_matches_pipeline` の実パスの対照は、check と test のそれぞれで単体・収集の違いを保つ。 | 未知の `tes` を test とみなすと対象が書き出される。変更後は完了せず、明示のエラーになる。 | 既存の三つのメモリ入力は command の指定を通らない。既存の環境変数による入力を使った。 |

本番の差し込み口、テスト用の公開 API、テストの削除・無効化はない。At の観測と網羅性のコーパスは基準版の出力とバイト単位で照合した。

## 省略と失敗の扱い

- 追加・変更箇所に `unwrap_or`、`=> true`、`continue`、`filter_map` による失敗の省略はない。補助の Rust 検査は `EntryError` を伝える。区間の command は二方式を明示し、それ以外を拒否する。
- ゴールデンの補助実行から省くのは、CLI の期待と実測を先に比べた後の、終了 2 の入口指定の誤り、又は終了 2 に対応する非内部の静的診断で実行すべきプログラムがない入力である。実行可能な入力からプログラムを失うと失敗になる。既存の参照インタプリタの対象外分類は変更せず、分類した入力ではコア IR の検査を残す。
- 新たなテスト側の `unwrap` と添字は、固定試験入力・書き出しの不変条件が破れたら失敗させるために使う。値や署名、出どころを補うために使わない。

## 49 件と追加 1 件の読み込み

[R50.19 の入口表](../../r50/r50.19/entry-inventory.json)の既存 49 件に `testdata/packages/mapped-host-dependency` を足した。[観測台本](entry_probe.rs)を入口の動作を変える前の R70.05（`2656c3362fc859ba7e0b97c26a189d1569bf000f`）と現行の読み込みに対して実行した。両版とも同じ作業木の入力バイトを使用した。この範囲のテストデータは新旧で差分がない。現行の観測では書き出しと同じく `fmt/header.bnt` にだけ `Project` を明示した。設定と依存の欄は読み込みがモジュール表に登録したソースであり、見つからなかったファイルの探索回数ではない。

[入力別の観測](entry-observations.jsonl)は 50 行。旧と新で異なる欄は `fmt/header.bnt` の `form` のみで、旧値は `oldForm` に記録した。旧ローダーはこの欄が `SingleFile` でも設定と依存を検査していた。新旧ともモードは check 32、run 16、fmt 1、test 1。入口側の設定を登録したものは 15 件、依存の設定は 37 件、依存のモジュールは 27 件。補助の Rust 検査は受理 25、拒否 25。追加の入力は `check` のディレクトリ指定で、`Hostkit.package.bnt` と `Hostkit.Hosts` に到達し、受理した。ここでの判定は比較用の Rust の型検査であり、各モードの実行結果や Lean の判定ではない。

再実行では、台本を隔離した作業木の `crates/benitoite/examples/r711_entry_probe.rs` に写す。第 1 引数は照合するテストデータがあるクレートのディレクトリ、第 2 引数は入口名だけを一行ずつ記したファイルである。入口名は観測の `input` 欄から取り、現行版でだけ第 3 引数 `header-as-project` を付ける。出力は起動時の説明などを除いた JSON 行を `input` で照合する。新旧を別のビルド先に置き、古い作業木の日時で現行のバイナリを再利用しない。

固定の `extensible-package` は別に一件を照合した。R70.05 のファイル指定と今回のディレクトリ指定で、元の四ソースファイルおよび次の四出力はバイト単位で一致した。固定入力の依存の複製を `package add Dep --path=dep` でそれぞれ読み、記録したパッケージハッシュと書き込んだヘッダも一致した。ハッシュは `sha256:31c930f4dbd2537526f6fc59565d64d5f046e5aedb5580b93290fcc2a6857224`。

| 書き出し（`extensible-package-` に続く名前） | bytes | SHA-256（新旧共通） |
|---|---:|---|
| `builtins.json` | 1558 | `6d8dec54f92326bea07fe3723dd04076037a9c1b621316ed1efc68f13ce448b8` |
| `corpus.json` | 5702 | `1b2c849419366211833f4c1963ef096c13bea8e5e974f75672a8e6207eb4ba2b` |
| `coverage.json` | 565 | `1a1c0225680bbef8b117bd36378e5cdb2597a5ae8ca37e57eb75e55af0ef859f` |
| `stdlib.json` | 21001 | `b93180e9d2833865f9f56ccc82d8e1ffff059ea91681c1b8a26e4f682eeb786b` |

区間の在庫では同じソースに対する二つの指定を [この入力](interval-inputs.json)で照合した。下表の表示先はどちらの形でも元ソースの `main.bnt`。ディレクトリの test は依存パッケージを収集せず、当該 `main.bnt` 一件だけを観測する。診断は通常の検査で確認し、在庫の出力は段・誤りの件数・計上を保持する。R70.05 と比べ、ディレクトリの二件は全欄で一致した。単体の二件は旧版では受理され、同じソースを project として検査したときと同じ計上だった。新版は D47 に従って読み込み段で拒否する。どちらも表示先は新旧で不変。現行の全出力は 106064 bytes、SHA-256 は `128e7bbe603e8e5659e34687761068c691778757bf928cbd64c063076cb2e3f5`。

| 指定 | 段と判定 | 計上（operations／本体の観測レコード） |
|---|---|---:|
| `mapped-host-dependency` のディレクトリを check | typecheck、受理 | 147／6 |
| 同じ `main.bnt` を check | load、拒否（2 診断） | 0／0 |
| `todo-handler` のディレクトリを test | typecheck、受理 | 1421／11 |
| 同じ `main.bnt` を test | load、拒否（2 診断） | 0／0 |

At の出力ディレクトリは基準版との再帰比較で差なし。うち `rust-observed.json` は 65914 bytes、SHA-256 は `561f3e9c507bf6247bb135ada497f397bf8a4d233692932236e543c35e740206`。独立網羅性の `named-corpus.json` は新旧で一致し、54170 bytes、SHA-256 は `47c9f907825d28fff8729c64df652a841a20e6aa4d292d2c2fe2a77bd35ee491`。

## 群 B の移行待ち

[R70.06 で実行して特定した 13 件](../r70.06/results.md#この単位の後に残る入力)を分けた。R70.07 の収集と整形の確認、および .09 以降に得た同じ範囲の結果も含め、入口の移行待ちは **0 件**。通信を使う試験は下の検査結果のとおり別に残る。

| 単位 | 確認範囲 | 今回までに処置した当初の移行待ち | 残り |
|---|---|---:|---:|
| [.06](../r70.06/results.md) | 単体とプロジェクトの読み込み、S09〜S11 の切り替え。後続に割り当てた 13 件は下の行で数える。 | — | 0 |
| [.07](../r70.07/results.md) | 収集の元指定・下位パッケージ・設定失敗と整形。依存付き doc は .09 で数える。 | — | 0 |
| [.08](../r70.08/results.md) | パッケージ編集 4 試験と、変更前後の設定・依存の照合。 | 4 | 0 |
| [.09](../r70.09/results.md) | `test_command` の依存付き doc と英語リファレンスの Textkit の例。 | 2 | 0 |
| [.10](../r70.10/results.md) | `cli_process` 3、宣言、仕様の例、WASM の配置制限。 | 6 | 0 |
| .11 | 固定の依存付き書き出し。追加で既存候補 49＋1 と `fmt/header.bnt` の理由・主位置を照合。 | 1 | 0 |

## K10 へ渡す差

| [比較への影響](../checks.md#k10-へ渡す比較への影響) | 渡すもの |
|---|---|
| F1 | 49＋1 の観測。ディレクトリ 49 は元指定を保持。`fmt/header.bnt` の補助検査だけ明示の `Project` とし、キー・理由・主位置に差はない。 |
| F2 | 固定一件のディレクトリ指定、`Dep.Inspect.inspect` と `package:Dep` の出力、四出力とパッケージハッシュの一致。外部の配置制限は lib の局所試験で確認した。 |
| F3 | At、区間、独立網羅性の元指定と出力の照合。区間は意図しない command を出力から除外扱いにせず、エラーで止める。実入力四件の計上を上表に置いた。旧から判定が変わったのは台本で明示した単体二件だけで、D47 の差である。 |
| F6・F7 | 診断期待の変更は 0 件。旧 `fmt/header.bnt` の E0908 の主位置と E0910 を維持。実 CLI の E0932 は承認済みの単体の依存拒否として対照した。文書例準備の E0933 とその案内、パッケージ CLI の E0927 の案内の変更は、交換・拒否の対応表・`rustDiagnostic` のいずれの比較入力にも現れない。 |
| F9 | 現行の Rust を用いた全比較は未実施。局所の一致だけで以前のバイナリ・入力の指紋を引用しない。K10 の F-CLOSE で最終候補の指紋と影響段を照合する。 |
| 比較外 | `examples/try_actions_inventory.rs` の `direct` はファイルを `check_path` で単体として検査する。依存を読む必要があるファイルでは型付きの結果を得られない。D47 に従う差であり、移行の案内は D10 へ渡す。 |

J-R70-11 で承認を要する比較キー・主位置・拒否理由の差はない。R70.12 以降の証明予算と、取りまとめが別機で行う既定 lib 全件・作業末の work・群レビューと受け入れ、K10 の全比較はこの記録の成功に含めない。

## 局所の検査

Cargo の実行の外側時間を記す。基準版の失敗、環境制約、負例が意図どおり失敗したことを区別する。既定の統合検査の後で直したのは、`formal-exchange` のときだけ読み込まれる試験入力である。この試験と機能付きの lint は修正後に再実行した。

| コマンドと条件 | 終了・外側時間 | 結果 |
|---|---|---|
| `cargo test -p benitoite --no-fail-fast --test golden --test desugar_export --test coverage_export --test verify`（B_WORK） | 101、281.35 秒 | `golden` の通信制約 10 ケース、固定の `named::export_extensible_package` の E0318。網羅性 5 件、bytecode 検証器 3 件は成功。 |
| `cargo test -p benitoite --test desugar_export export_fmt_header_preserves_rejection`（入口の修正前） | 101、5.02 秒 | 理由の列に余分な E0932 があり失敗。修正後は下記の統合検査で成功。 |
| `cargo run --example r711_entry_probe -- <crate> <inputs>`（R70.05 の隔離ビルド） | 0、77.78 秒 | 50 行。現行 lib にリンクした同じ台本のビルドは 0、0.40 秒、`r711_entry_probe <crate> <inputs> header-as-project` は 0、5.62 秒。共有ビルド先での予備実行は新旧を分離できなかったので証拠に使っていない。 |
| `cargo test -p benitoite --test desugar_export named::export_extensible_package -- --exact`（R70.05） | 0、87.91 秒 | 旧指定で固定入力を受理した。四出力を修正後の既定の統合検査の出力と照合した。 |
| `benitoite package add Dep --path=dep`（固定依存の複製、新旧バイナリ） | ともに 0、旧 1.21 秒、新 0.08 秒 | 出力した package hash と編集後の `main.bnt` が一致した。 |
| `cargo test -p benitoite --no-fail-fast --test cli_process --test desugar_export --test coverage_export`（途中） | 0、142.62 秒 | 64・108・5 件成功。修正後の At と網羅性の出力を B_WORK と照合した。 |
| `cargo test -p benitoite --no-fail-fast --test cli_process --test test_command --test package_command --test reference_examples --test skill_examples --test declarations --test desugar_export --test coverage_export --test golden --test spec_examples --test skill_docs --test verify` | 101、343.09 秒 | 312 成功・2 失敗・6 ignored。失敗は通信制約のみ。内訳は下表。 |
| `cargo build -p benitoite --all-targets` | 0、120.48 秒 | 全ターゲットをビルドした。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、75.83 秒 | 警告なし。 |
| `cargo fmt --all -- --check`（最終差分） | 0、4.58 秒 | 書式差なし。 |
| `cargo run -p benitoite --example gen_skill`、`git status --short` | 0、生成 0.56 秒 | 診断・文法・標準ライブラリ・埋め込み束を生成し直した。生成物の差分は 0。 |
| `cargo test -p benitoite --lib interval_inventory_matches_pipeline` | 0、7.46 秒 | 通常の 3 メモリ入力で計上が一致した。 |
| 同上（`BENITOITE_INTERVAL_INVENTORY` に [実入力](interval-inputs.json)、`BENITOITE_INTERVAL_RECORDS` に出力先） | 新 0、0.66 秒。旧 0、0.94 秒 | 実ソース四件。project の二件は全欄一致、単体の二件は D47 の差。 |
| 同上（[不正入力](interval-invalid.json)、R70.05 と現行） | 旧 0、53.77 秒。新 101、0.13 秒 | 旧は `tes` を test として 1 件受理・出力。新は `invalid inventory command` とし、出力は 0 bytes。 |
| `cargo test -p benitoite --lib external::tests::module_roots_and_package_wasm_boundaries` | 0、0.46 秒 | 外部宣言の配置制限、依存の root と元位置の対照 1 件成功。 |
| `cargo test -p benitoite --features formal-exchange --test cli_process formal_check::formal_check_reports_scope_host_and_reader_failures -- --exact`（修正した試験入力を R70.05 と現行で実行） | 旧 101、5.72 秒。新 0、6.59 秒 | 旧のファイル指定は受理されて子を起動し終了 1。新のファイル指定は E0932・終了 2、子は起動しない。新のディレクトリ指定は受理。 |
| `cargo clippy -p benitoite --features formal-exchange --lib --bin benitoite --test cli_process -- -D warnings`（最終差分） | 0、0.40 秒 | 機能付きの本体と実 CLI 試験に警告なし。 |
| `BENITOITE_GOLDEN_FILTER=fmt/header.bnt cargo test -p benitoite --test golden golden_suite -- --nocapture` | 0、6.86 秒 | 整形の期待 1 件成功。 |

明示の機能付き CLI の試行では、最初の入力が `language` の欠落で E0914（現行 41.52 秒、旧 40.66 秒）、次の入力が `main` の不正な型で E0415（現行・旧とも 4.26 秒）になった。いずれも終了 101 で、入口の退行を示す証拠には数えない。依存のバージョン宣言と `main() -> Unit` をそろえ、最終回で意図した差を確認した。旧版の隔離ビルドで不足したライセンスと形式化の固定入力は、同じコミットから取り出して再実行した。20 分で停止したコマンドはない。

| 既定の統合ターゲット | 成功 | 失敗 | ignored |
|---|---:|---:|---:|
| `cli_process` | 64 | 0 | 0 |
| `test_command` | 55 | 0 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 108 | 0 | 4 |
| `coverage_export` | 5 | 0 | 1 |
| `golden` | 1 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `verify` | 3 | 0 | 0 |

`golden_suite` の失敗の明細は B_WORK と最終の統合検査で一致した。参照比較・コア IR・整形の件数にも差はない。`skill_examples::code_examples_in_hand_written_documents_behave_as_written` は `skill/references/idioms.md:505` の `Http.listen` が同じ通信制約で終了 1 となった。いずれも通信可能な環境での取りまとめの検査に残す。

## 計画との差と申し送り

本番の Rust は 5 行追加・4 行削除、試験の Rust は 158 行追加・38 行削除（隔離ビルド用の観測台本を除く）。実装範囲のずれはない。`--no-fail-fast` で通信制約の後も検査し、指定の統合ターゲットに検査表の `verify` を加えた。既定では通らない `formal-check` は機能を有効にした局所試験と lint で検査した。`scripts/check-formal.sh`、既定 lib 全件、作業末の work は実行していない。R70.12 へ入口の移行待ちを残さない。
