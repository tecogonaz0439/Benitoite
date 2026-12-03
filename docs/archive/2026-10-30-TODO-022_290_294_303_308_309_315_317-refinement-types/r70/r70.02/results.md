# R70.02 の結果

作業枝は `m014/r70.02`、B_WORK は `c8dc68db7cba357fa5c94be201bdec335bddc888`。開始時に両方と差分なしを確認した。git への書き込みは行っていない。E0930〜E0932 は基準版の診断表・処理系・期待に別の割り当てがなかった。

`package.bnt` の `limits` を認識し、鍵と文字列の値を元のバイト位置付きで保持する。構文とヘッダの置き場所を検査する。**上限の適用は未接続である。** 文字列の形式・範囲、依存側での入口限定鍵の検査、優先順の選択もこの単位の完了には含めない。

## 変更と署名

| ファイル（`crates/benitoite/` から） | 変更と対応する署名 |
|---|---|
| `src/syntax/{ast,header}.rs`、`src/syntax/parser/{header,text}.rs` | S01・S02・S29。単独の `limits` をヘッダとして読み、隣接した ASCII 小文字の字句とハイフンから鍵を作る。値は同じ物理行の補間のない文字列である。鍵と、引用符を含めた値の範囲を別に保持する。二鍵・二ブロックは E0902 で二つ目と最初を指す。非文字列・補間・欠落は E0201 で、後の鍵から読み直す。字句解析、予約語、式の減算は変えない |
| `src/modules/{package,text}.rs` | S28・S31。未知欄は E0901 で鍵全体を指し、入口設定と依存設定で書ける鍵の一覧を分ける。入口ファイルと import 先の `limits` は開きの語を、`dependency`・`package` の欄に置いた既知の上限は鍵全体を E0931 で指す。既存のヘッダと同じく、import や宣言より後に現れるヘッダの順序違反は構文段の E0252 である |
| `src/diag/codes.rs`、`skill/references/diagnostics.md`、`testdata/packages/{config-declaration,dependency-config-declaration}.diag.json` | S30〜S33。E0930・E0931・E0932 の診断を定義し、E0912 の主文だけを置き換えた。E0930 の `reason` に使う十進・スタック・WASM サイズの定型文も表に置いた。生成物は `gen_skill` で更新した |
| `src/cli/tools/formatter/roles/walk.rs` | S01・S02。ブロックの字下げと閉じを既存のブロックと同じ規則に従わせる。鍵を構成する字句の間は空白を挟まず、式の減算にはこの扱いを適用しない |
| `src/modules/load.rs`、`src/pipeline/proof_steps.rs`、`src/external/check.rs`、`src/cli/tools/package/{mod,edit}.rs`、`src/cli/tools/test_runner/docs/prepare.rs`、`examples/derive_inventory/mod.rs` | S02。既存の読者で新しい構成子を用途に応じて扱う。内訳は次表のとおり |
| `tests/cli_process/limit_reports.rs`、`tests/fmt_command.rs`、`src/syntax/parser/header.rs` 内のテスト | S01・S02・S28・S29・S31 の元位置、回復、置き場所、整形の検査を加えた |

S03〜S08・S20 の署名、`modules/settings.rs`、`LoadOutput`、CLI の上限、VM・WASM に渡す値は変更していない。依存設定で既知の入口限定鍵を未知欄に分類しない。後続の設定の検証が、同じ鍵と値の位置を読める。

## `HeaderItem` の読者

| 読者 | `Limits` の扱い |
|---|---|
| `syntax::parser::header`、`syntax::header::keyword` | AST と重複診断を作り、開きの語の位置を返す。閉じ忘れでは次のヘッダまたは宣言を残す |
| `modules::package` | `check_header` は配置と未知欄を検査する。`check_overlap` は引き続き言語の版と依存だけを比較し、依存の根の探索も依存の項目だけを使う。パッケージ名・版の要件・依存の禁止に `Limits` を数えない |
| `modules::load` | 依存宣言の有無とパッケージ名の選択に `Limits` を使わない。設定の AST には保持する。値の読者は .03 に置く |
| `pipeline::proof_steps`、`external::check` | パッケージ名の抽出に使わない。上限や出どころを推測しない |
| `cli::tools::formatter::roles::walk` | ブロック全体、閉じ、各欄の位置を読み、鍵の内部の空白を変えない |
| `cli::tools::package::{mod,edit}` | ヘッダ全体の編集範囲、件数、移した項目の表示には含める。依存の別名・参照先・検査元の抽出、パッケージ名の抽出、移動先の言語・依存の重複判定には使わない |
| `cli::tools::test_runner::docs::prepare` | 仮の入口には既存どおり言語・依存だけを写す。元の入口に書いた `Limits` は元の診断で拒否する |
| `derive_inventory` | 宣言の挿入位置を計算するとき、ヘッダ全体の末尾に含める |
| `tests/spec_examples.rs`、`cli::tools::package::tests`、`modules::package::tests` | 既存の依存や言語の版だけを取り出す箇所はそのままとした。構文解析の種類別の照合には `Limits` を加えた |

## E0912 の期待の照合

旧ファイルは B_WORK のバイト列であり、[R60.23 の固定期待](../../r60/r60.23/expected.json)のバイト数と SHA-256 に一致した。新旧の JSON から `message` だけを除くと同一であり、`.exit` も変更していない。新旧の実 CLI でも、両入力の JSON 診断と終了 2 をそれぞれの期待と照合した。

| パス | 旧 bytes | 旧 SHA-256 | 新 bytes | 新 SHA-256 |
|---|---:|---|---:|---|
| `crates/benitoite/testdata/packages/config-declaration.diag.json` | 363 | `b51bd2a8aca20f83263349e91108030058ea1de16ae0800b012a2d902b8fd663` | 373 | `996caa7b857c2e255ec0ee904e1328429beb1d7e3fd9ef38360c2004962f4f78` |
| `crates/benitoite/testdata/packages/dependency-config-declaration.diag.json` | 387 | `ed4566af91b3e6ad1b268a797058aeaf42aef7f7525e50ed7dd2c1220d19b716` | 397 | `434f5e2100b172e1eb31c97800b690dc94788e577c0378a23b8a00c22192108c` |

| 比較キー | パス | 操作 | 旧 bytes | 旧 SHA-256 | 新 bytes | 新 SHA-256 | 判定・符号・位置・終了の新旧 | 承認元 |
|---|---|---|---:|---|---:|---|---|---|
| `golden / testdata/packages/config-declaration / program / null` | `crates/benitoite/testdata/packages/config-declaration.diag.json` | M | 363 | `b51bd2a8aca20f83263349e91108030058ea1de16ae0800b012a2d902b8fd663` | 373 | `996caa7b857c2e255ec0ee904e1328429beb1d7e3fd9ef38360c2004962f4f78` | 新旧とも拒否・E0912、`testdata/packages/config-declaration/package.bnt` の `[18, 41)`、終了 2 | [S33](../signatures.md#診断) と [2026-11-27 の設計者の決定](../detail.md#5-設計者の判断) |
| `golden / testdata/packages/dependency-config-declaration / program / null` | `crates/benitoite/testdata/packages/dependency-config-declaration.diag.json` | M | 387 | `ed4566af91b3e6ad1b268a797058aeaf42aef7f7525e50ed7dd2c1220d19b716` | 397 | `434f5e2100b172e1eb31c97800b690dc94788e577c0378a23b8a00c22192108c` | 新旧とも拒否・E0912、`testdata/packages/dependency-config-declaration/deps/textkit/package.bnt` の `[46, 59)`、終了 2 | 同上 |

## テストの作成時の関門

| 持ち主とテスト | 守る観測と捕まえる退行 | 既存のテストで届かなかった点 |
|---|---|---|
| 構文解析 `limits_header_reports_exact_key_and_value_spans` | CRLF・UTF-8 を含む入力で、各鍵と引用符付きの値の位置を別々に保つ。空白のあるハイフン結合、非文字列、補間、欠落を誤った字句に指さず断り、次の鍵を残す。二度目と最初の鍵・ブロックの位置を取り違えない | 既存のヘッダ試験は名前一字句の欄だけを扱い、ハイフンや補間後の回復を通らない |
| 構文解析 `limits_header_does_not_change_function_names_or_swallow_later_items` と `misplaced_headers_are_discarded_and_do_not_hide_the_next_declaration` | 閉じ忘れや遅い位置の `limits` が後の関数を隠さない。関数名と本体の束縛の名前 `limits`、空白のない減算を普通の構文として読める | 既存の回復の表は `limits` の開きに届かず、通常の識別子との区別も確かめなかった |
| 実 CLI `limits_headers_are_rejected_outside_their_config_block` | E0901・E0931 の符号、終了 2、診断元のファイル、バイト位置、ラベル、補助位置、役割別の許される鍵を JSON で照合する。未知欄として扱うべき入力と、既知だが置き場所が違う入力を取り違えない | 構文解析では入口設定・依存設定・入口ファイル・import 先の区別が確定しない |
| 実 `fmt` `directory_walk_formats_package_settings` | 設定のブロックの字下げと鍵の綴りを確認し、二度目の実整形で同じバイト列になることを確かめる | 既存の設定の整形は字句一つの欄だけで、減算と同じ字句で表現した鍵を整形で分ける退行を捕まえられない |

各試験は公開の構文解析か実 CLI を使い、本番にテスト用の差し込み口を加えていない。既存のテストは削除・無効化していない。E0912 の期待は構造と終了を維持し、承認済みの主文だけを変えた。本番の Rust と example は 339 行追加・64 行削除、試験と期待は 276 行追加・5 行削除である。

## 省略と失敗の確認

| 箇所 | 省いたものと捕まえる条件 |
|---|---|
| `limit_field` と `recover_limit_line` | 構文を満たさない行には `StrArg` を作らない。E0201 または既出の字句診断で拒否し、次の行の鍵を残す。値が正しい構文の未知欄は AST に残し E0901、重複は最初の位置を保持して E0902 とする |
| `limit_key_ahead` の `?` と `.ok()?`、`ends_physical_line` の `is_none_or` | 適格な字句と隣接範囲がそろわなければ結合しない。`limits` 内で名前を取れなければ構文診断に進む。コメントや空白を除去して名前を補う処理はない。字句列の終端は単独の開きの候補にするが、閉じを欠けば E0214 になる |
| `syntax::header::keyword` の既存 `unwrap_or(0)` | 変換するのは固定の ASCII の語の長さである。新しい語も 6 バイトで `u32` に収まる。設定の値や出どころには使わない |
| `check_field` の既知の上限の分岐 | `dependency`・`package` の既知の上限について、未知欄 E0901 を重ねない。欄は AST に残し、`check_header` が E0931 を返す |
| `find_map`・`filter_map` の `Limits => None` と doc の `continue` | 前者はパッケージ名か依存だけを選ぶ箇所で、設定の AST や診断を取り除かない。後者は元の入口で拒否した設定専用の項目を仮の doc 入口へ写さない。診断は元の入口に残る |
| `formatter::roles::walk` の鍵先頭字句の省略 | `skip(1)` は鍵の内側だけで空白を抑えるためである。鍵の手前と値の手前には通常の整形規則を使い、鍵の字句は省かない |

新しい `unwrap_or`、`=> true`、解析失敗から作る仮の文字列・既定値・`unknown` はない。共有の文字列読取りからは、字句に文字列値がなければ空文字列を作る分岐を除いた。

## 検査

| コマンド | 終了・結果 | 外側の時間 |
|---|---|---:|
| `git rev-parse HEAD`、`git status --short --branch` と診断符号の検索 | 0。指定の完全 ID と枝、開始時の差分なし、E0930〜E0932 の空きを確認 | 各 1 秒未満 |
| `cargo test -p benitoite --lib limits_header_reports_exact_key_and_value_spans`（実装前の最初の試験） | 101。基準版では `limits` が宣言として拒否されて E0201 になった | 99.59 秒 |
| `cargo test -p benitoite --test fmt_command directory_walk_formats_package_settings`（実装前） | 101。`package.bnt` の `limits` が E0201 になり、期待した整形の成功が終了 2 になった | 28.98 秒 |
| `cargo test -p benitoite --test cli_process limits_headers_are_rejected_outside_their_config_block`（実装前） | 101。`allow-effects` の位置に E0901 1 件という期待に対し、`limits` 自体の E0201 と E0912 が出た | 2.62 秒 |
| `cargo test -p benitoite --lib limits_header`（実装前） | 101。新規 2 件が意図した理由で失敗した。通常のヘッダ受理と閉じ忘れの E0214 に対し、基準版は `limits` の E0201 を返した | 16.44 秒 |
| `cargo test -p benitoite --lib syntax::parser::header::tests`（最初の実装後） | 101。11 件成功、1 件失敗。テストが最初の `end limits` の語を二つ目の開きとして数えていたため、行頭の鍵だけを数えるよう期待の位置の求め方を直した | 50.00 秒 |
| `cargo test -p benitoite --lib syntax::parser::header::tests`（修正後） | 0。12 件成功、2,198 件対象外。新しい構文、元位置、回復と既存の先頭の部分を確認した | 13.94 秒 |
| `cargo run -p benitoite --example gen_skill` と `git status --short --branch` | 0。生成物の差分は `skill/references/diagnostics.md` のみ。`bundle.rs` の差はなかった | 32.02 秒、status は 1 秒未満 |
| `cargo test -p benitoite --test cli_process --test test_command --test golden --test spec_examples --test skill_docs --test fmt_command --test package_command --test declarations -- --list` | 0。実行直前に 8 ターゲットのテスト名・件数を列挙した。件数は下表 | 10.61 秒 |
| 同じ統合 8 ターゲットを `--no-fail-fast` で実行 | 101。ゴールデン 940 ケースのうち不一致は sandbox の既知の通信 10 件のみ。ほかの 7 ターゲットは成功した | 121.57 秒 |
| `cargo build -p benitoite --all-targets` | 0。example とテストを含む全ターゲットのビルド成功 | 38.61 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 初回 101。補間の回復で `TokenKind` のワイルドカード分岐が `wildcard_enum_match_arm` に該当した。補間の開始・終了を明示的に比較する形に直し、再実行は 0 | 初回 38.41 秒、再実行 21.14 秒 |
| `cargo test -p benitoite --lib syntax::parser::header::tests`（Clippy 指摘の修正後） | 0。12 件成功、2,198 件対象外 | 16.04 秒 |
| `BENITOITE_GOLDEN_FILTER=packages/ cargo test -p benitoite --test golden golden_suite -- --nocapture` | 0。E0912 の新期待 2 件を含む 50 ケース成功。差分 17 件、検査のコア IR 7 件が一致し、49 件で整形の性質を検査した | 33.76 秒 |
| `BENITOITE_GOLDEN_FILTER=fmt/header.bnt cargo test -p benitoite --test golden golden_suite -- --nocapture` | 0。既存のヘッダの整形期待 1 ケースが成功 | 0.13 秒 |
| `cargo build -p benitoite --all-targets`（Clippy 指摘の修正後） | 0。指定した全ターゲットを再ビルドした | 15.33 秒 |
| `cargo fmt --all -- --check`、`git diff --check` | 0。Rust の書式と差分の空白の誤りはない | 最終 4.63 秒、差分の検査は 1 秒未満 |
| Python による B_WORK と候補の `.diag.json`・`.exit` の比較、基準版と候補の実 `check --diagnostics=json` | 0。2 件とも E0912 の主文だけが変わり、ラベル・元位置・終了 2 は不変。設定内の鍵とブロックの E0902 も実 CLI の JSON で主位置と補助位置を照合した | 各 1 秒未満 |
| 仮のプロジェクトで `benitoite package move main.bnt` | 0。`package.bnt` の `limits` とその値を保ち、`language` だけを入口から移した。補助台本では最初に `--version` の Unicode の版を誤って使い E0907、続く試行で未搭載の `tomllib` により実行前に終了 1 となった。`benitoite` の版を読むよう直して再実行した | 各 1 秒未満 |

| 統合ターゲット | 列挙 | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|---:|
| `cli_process` | 62 | 62 | 0 | 0 |
| `declarations` | 38 | 37 | 0 | 1 |
| `fmt_command` | 23 | 23 | 0 | 0 |
| `golden` | 2 | 1 | 1 | 0 |
| `package_command` | 16 | 16 | 0 | 0 |
| `skill_docs` | 8 | 8 | 0 | 0 |
| `spec_examples` | 7 | 7 | 0 | 0 |
| `test_command` | 52 | 52 | 0 | 0 |

既存の ignored は `declarations::diagnosed_binding_chain_scales_with_input_length`。ゴールデンでは参照インタプリタの差分が 296 件、検査時のコア IR が 83 件一致し、整形の性質は 755 件を検査した。列挙の生出力は 14,206 バイト（SHA-256 `08e5baa4a974e5db32acca36f316d11920810cad9a19230a270094de5c43c109`）、統合実行の生出力は 31,157 バイト（SHA-256 `5c9fe876d87f02714dfd0888ea32d176cedeea626ce77eaf2afb4c73c5946809`）であった。

通信で失敗したのは `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` の 10 件である。Direct・Request とも `Operation not permitted (os error 1)` となり、[既知の失敗](../../r60/r60.f1/results.md)と入力名が一致した。これらの試験と期待は変えていない。

既知の lib の通信試験は `runtime::io::http::tests` の `continue_waits_for_writable_before_reading_body_and_sends_once`、`rejected_connection_closes_only_after_discard_limit`、`rejected_connection_closes_when_peer_shuts_down_write`、`rejected_connection_deadline_survives_registration_retry`、`resume_finishes_pending_response_without_replacement_bytes`、`stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting` の 6 件である。この単位では既定の lib 全件を実行していないため、6 件を作業版で失敗として観測したわけではない。

最大常駐量は未取得（計画上の非採取）。既定の lib 全件、作業末の work、深い構文の `stages_fit_the_measured_stack_` 10 件の照合は取りまとめが別機で行う。

## 計画との差と申し送り

- 実装範囲のずれはない。指定の統合ターゲットに、[検査表](../checks.md#作業末の既定-lib統合lint-と群の-short)の .02 にある `fmt_command`・`package_command`・`declarations` を加えた。全ゴールデンで通信の制約を確認した後、`packages/` と既存の `fmt/header.bnt` を名指しして通した。
- .02 では S03 が読む AST と診断の準備までを完了した。.03 では E0930 の主位置に `StrArg.span`、依存の既知の入口限定鍵の E0931 の主位置に `Name.span` を使う。S03・S04 の `parse_steps`・S06 をここでは置いていない。E0930 の診断表の定型文の鍵は `decimal`、`stack_units`、`wasm_size` である。
- 単体指定での依存の E0932 は .06 で接続する。E0932 の案内の鍵は `project` である。E0927 の案内とパッケージ編集の対象・検証の変更は .08 に残す。
- O149 のうち、入口設定と依存設定の `allow-effects` は E0901 で拒否した。CLI の名前 ID と実行前の E0512 との照合は .21 と V10 に残る。F6 の E0912 の 2 件は上の表を .26 の照合へ渡す。F7 のこの単位の証拠は E0931 の実 CLI の符号・元位置・終了 2 であり、設定値・単体指定の検査や Lean への比較は未実施である。
- 実行予算の選択と適用は後続単位で行う。.13 の証明予算と .20 の実行四上限が接続されるまで、この段階の成功を上限の有効性の証拠にしない。

## 取りまとめの作業末の検査

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 作業末の work（mpgz690edgew、`2c46dac09`） | `bash scripts/check.sh --level work --base c8dc68db7cba357fa5c94be201bdec335bddc888` | 0（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally。試験は計 2,886 件成功、失敗 0） | 891 秒 |
