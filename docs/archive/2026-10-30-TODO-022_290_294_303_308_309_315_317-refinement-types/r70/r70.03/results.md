# R70.03 の結果

作業枝は `m014/r70.03`、B_WORK は `2c46dac097c6ad5b54a41a0c7e251bc2ee218d9f`。開始時に両方と差分なしを確認した。git への書き込みは行っていない。

入口と依存の `package.bnt` をそれぞれの役割で検証する。構文解析に使ったソースの AST から値を読み、値の形式と範囲の誤りは E0930、依存に置いた入口限定の鍵は E0931 で拒否する。検証済みの指定と依存の所有者を読み込みの結果に保持する。**上限の選択と適用は未接続である。**

## 変更と署名

| ファイル（`crates/benitoite/` から） | 変更と対応する署名 |
|---|---|
| `src/modules/settings.rs` | S03・S04。指定された鍵と役割の型、`parse_config_limits`、`parse_steps` を追加した。証明と燃料は正の ASCII 十進整数を読み、三つのサイズは既存の共通変換を使う。S05 の型と S07 の公開型は変更していない |
| `src/modules/{package,text}.rs`、`src/syntax/header.rs` | S28・S31。鍵の綴りと役割別の一覧を共有する。未知欄 E0901 の文言と主位置はそのまま。依存で認識した入口限定鍵には E0931 を出し、鍵を指す。先頭の文法と、E0909・E0910 の規則は変更していない |
| `src/modules/{mod,settings,load}.rs` | S06。`LoadOutput.limits` を指定どおり追加した。依存の設定は `PackageConfig` の ID をキーに持ち、設定が空の依存にも行を作る。読み込んだ依存本体は探索で選んだ設定 ID を所有者とする。ソース表・AST・コメント・モジュール表の行を保持する |
| `src/modules/load.rs` | S03・S06・S29・S30。構文と従来のヘッダ検査の診断を保持し、上限の診断はその設定のソースに追加する。上限が不正でも従来の条件でハッシュを照合する。項目名が完全に一致したら読み込みを試み、同名のディレクトリと壊れたリンクを不在とは扱わない |
| `src/modules/tests.rs`、`tests/cli_process/limit_reports.rs` | 読み込みの値・位置・表、設定の I/O、依存のハッシュと重複、CLI 指定があっても終了 2 になることを検査した |

`find.rs` に手を入れず、既存の `Pending.package` の ID を使った。`check_overlap`・`dependency_roots` の署名と判定も変更していない。E0911 が依存の両側記述なら入口の依存だけを辿り、言語の版だけが重複した場合は設定の依存を辿る。後者は E0911 が出ても依存への辺が確定することで区別できる。

S08 の解決関数と S20 の実行への接続は追加していない。S32 の単体指定の分岐も変更していない。S30 と S31 は R70.02 の診断表を使うため、診断コード表とゴールデンの `.diag.json` は変更していない。

## テストの作成時の関門

| 持ち主とテスト | 守る観測と捕まえる退行 | 既存テストが届かなかった点 |
|---|---|---|
| 読み込み `project_limits_reject_every_invalid_entry_and_dependency_value` | 五鍵の形式・範囲、依存で使えない四鍵、鍵・ブロックの重複、非文字列・補間・欠落を、元ファイル、UTF-8 バイト位置、符号、補助位置で区別する。文字列の検証を省いたり、構文エラー後に別の値の診断を重ねたりすると失敗する | 構文解析の既存試験は文字列を AST に残すところまでしか見ない。入口と依存の役割も決めない |
| 読み込み `unreadable_package_settings_are_not_treated_as_missing` | 一覧にある設定のディレクトリと壊れたリンクを不在に落とさない。入口は E0101、依存は E0916。読めなかった設定にはソース ID を振らない | 既存の完全一致とサイズの試験は、同名の項目が存在して読み取れない場合を通らない |
| 読み込み `invalid_dependency_limit_does_not_mask_a_hash_mismatch` | 同じ依存で E0919 と E0930 が両方出る。上限が不正なだけでハッシュを省くと失敗する | 既存のハッシュ不一致の試験は不正な上限との組合せを通らない |
| 読み込み `dependency_configs_precede_prelude_and_imported_modules`、`duplicate_dependency_locations_do_not_also_report_root_overlap` の既存ケースを拡張 | 入口の五つの値とサイズの字面、同じパッケージ名を持つ別名の所有者、空・ブロックなし・未 import の依存の行を確認する。E0911 の原因を区別し、選ばれなかった依存を探索したり、設定から辿るべき依存を飛ばしたりすると失敗する | 既存の試験はソースと ID の順を守るが、検証した値や依存所有者の表を観察できなかった。E0911 の既存ケースは依存重複だけだった |
| 実 CLI `command_line_limit_does_not_mask_invalid_project_settings`。既存の `limits_headers_are_rejected_outside_their_config_block` も維持 | `--max-call-stack=1MiB` を渡しても、入口の値誤りと依存の配置誤りは各々 E0930 と E0931、終了 2 になる。主位置は前者が値、後者が鍵である。既存の表で両役割の `allow-effects` が E0901 になることも照合する | 読み込み試験は CLI オプションや終了状態を通らない。既存の CLI 表には有効な CLI 指定と不正設定の組合せがなかった |

新しい試験は読み込みの公開入口か実 CLI を呼ぶ。本番に試験専用の関数・フラグ・公開欄は加えていない。テストの削除・無効化はない。本番の Rust は 301 行追加・85 行削除、テストは 271 行追加・23 行削除である。新しい受理結果の欄は基準版では存在しないため、その欄を読む比較の代わりに、実装前は読み込みの診断と実 CLI の終了を観察した。既存の受理・探索の対照は互換性の検査である。

## 省略と不変条件

| 箇所 | 省いたものと、その条件 |
|---|---|
| `read_config` の項目照合 | 一覧に完全一致する名前がないときだけ不在とする。入口での不在は任意の設定なので許し、依存での不在は E0917 にする。一致した項目の読み取りに失敗すれば E0101 又は E0916 を返す |
| `read_config` の `header_valid` と設定値の `Option` | 字句・構文・従来のヘッダ検査に誤りがあれば値の検証に進まない。値の検証で失敗した場合は元診断を追加し、検証済みの行を作らない。両方の失敗を `None` で表すが診断はそれぞれ保持する。ハッシュの条件には値の検証より前の結果を使う |
| `LimitKey::of_name` と `key.store(…).err().map(…)` | 五鍵に当たらない名前は E0901 にする。値の検証成功では診断を作らず、形式・範囲の両方の失敗を E0930 にする。大きさの積があふれても既定値へ置き換えない。診断表の定型文が欠けた場合は内部失敗にする |
| `load_with_limits` の `find_map`、`filter` と `take` | `find_map` は依存のパッケージ名だけを探し、残りのヘッダをソース・AST・診断から取り除かない。設定側の依存を探索から除く既存の条件は E0911 のうち依存の両側記述である。`take` は検証済みの値を結果へ移すためにだけ使う。ハッシュで拒否した依存は探索の対象にならない |
| 所有者と設定 ID | 依存本体の所有者がなければ内部診断を出す。誤りのない読み込みで所有者の指す検証済み設定がなければ内部診断を出す。不正な設定の診断がある結果で、欠けた設定を空設定として読まない |

本番の差分に新しい `unwrap_or`、`=> true`、`continue`、`filter_map` はない。成功した空設定は `Ok` の値であり、解析失敗から作った既定値ではない。

## 検査

| コマンド | 終了・結果 | 外側の時間 |
|---|---|---:|
| `git rev-parse HEAD`、`git status --short --branch` | 0。指定の基準と枝に一致。開始時の差分なし | 各 1 秒未満 |
| `cargo test -p benitoite --lib project_limits_reject_every_invalid_entry_and_dependency_value`（実装前） | 101。入口の `proof-steps "+1"` を受理し、E0930 が出なかった | 96.88 秒 |
| `cargo test -p benitoite --lib unreadable_package_settings_are_not_treated_as_missing`（実装前） | 101。入口の同名ディレクトリを不在扱いし、E0101 が出なかった | 0.11 秒 |
| `cargo test -p benitoite --lib invalid_dependency_limit_does_not_mask_a_hash_mismatch`（実装前） | 101。E0919 だけが出て E0930 が出なかった | 0.10 秒 |
| `cargo test -p benitoite --test cli_process command_line_limit_does_not_mask_invalid_project_settings`（実装前） | 101。CLI の指定を受理したが不正な設定も受理し、終了 0 になった | 29.47 秒 |
| `cargo test -p benitoite --lib modules::`（初回実装後） | 101。43 件成功、1 件失敗。依存テストのモジュールコメントをヘッダの後に置いてしまい、依存の値検証に届かず E0229 になった。コメントをファイルの先頭に移した | 42.93 秒 |
| `cargo test -p benitoite --lib modules::`（修正後） | 0。44 件成功、2,169 件対象外。読み込み、I/O、ハッシュ、言語の版、所有者、共通の値変換を照合 | 9.87 秒 |
| `cargo run -p benitoite --example gen_skill`、続けて `git status --short --branch` | 0。診断文書、標準ライブラリの参照文書、埋め込みのコードを再生成。生成物に差分なし | 23.09 秒、status は 1 秒未満 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットのビルド成功 | 37.06 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。警告をエラーにした静的検査に成功 | 39.11 秒 |
| `cargo fmt --all -- --check` | 0。書式の差分なし | 4.29 秒 |
| `target/debug/benitoite check --diagnostics=json .`（一時ディレクトリ、Python で終了と符号を比較） | 0（比較台本）。入口・依存それぞれで、設定の不在・同名ディレクトリ・壊れたリンクの 6 例を照合。不在は入口で終了 0、依存で E0917・終了 2。読めない項目は入口 E0101、依存 E0916 で、いずれも終了 2 | 0.33 秒 |
| `cargo test -p benitoite --test cli_process --test test_command --test golden --test spec_examples --test skill_docs --test package_command --test declarations --no-fail-fast` | 101。ゴールデンの不一致は下記の通信 10 件のみ。他のターゲットは成功 | 121.95 秒 |
| `BENITOITE_GOLDEN_FILTER=packages/ cargo test -p benitoite --test golden golden_suite -- --nocapture` | 0。パッケージ関係の 50 ケースが成功。差分 17 件、検査時のコア IR 7 件が一致し、49 件で整形の性質を検査した | 23.90 秒 |
| `git diff --check`、`git status --short --branch --untracked-files=all` | 0。差分の空白の誤りはなく、変更は上記の処理系・テストと本記録に限る | 各 1 秒未満 |

| 統合ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 63 | 0 | 0 |
| `declarations` | 37 | 0 | 1 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 16 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 52 | 0 | 0 |

既存の ignored は `declarations::diagnosed_binding_chain_scales_with_input_length`。ゴールデンの 940 ケースのうち、参照インタプリタとの比較は 296 件、検査時のコア IR の比較は 83 件が一致した。整形の性質は 755 件を検査した。統合実行の出力は 29,643 バイト、SHA-256 は `27a0bc8c3a1862027bdcca08b90a5eed05bf96264294a753aad15c589a9b9765` であった。

通信の制約で失敗したのは `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` の 10 件である。Direct と Request の両方で `Operation not permitted (os error 1)` となり、既知の失敗と入力名が一致した。試験と期待は変更していない。[R70.02 の結果](../r70.02/results.md#検査)

既定 lib の通信で失敗することが既知なのは、`runtime::io::http::tests` の `continue_waits_for_writable_before_reading_body_and_sends_once`、`rejected_connection_closes_only_after_discard_limit`、`rejected_connection_closes_when_peer_shuts_down_write`、`rejected_connection_deadline_survives_registration_retry`、`resume_finishes_pending_response_without_replacement_bytes`、`stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting` の 6 件である。この単位で実行した lib の範囲外であり、候補での失敗としては数えていない。[R70.02 の結果](../r70.02/results.md#検査)

最大常駐量は未取得（計画上の非採取）。既定 lib 全件と作業末の work は取りまとめが別機で行う。

## 計画との差と申し送り

- 実装の割り当てからのずれはない。指定の統合ターゲットに、検査表の .03 にある `package_command` と `declarations` を加えた。`.diag.json` の追加・変更はなく、F6 に渡す新旧の行はない。[検査表](../checks.md#作業末の既定-lib統合lint-と群の-short)
- O147・O148 は、設定から読んだ値と所有者、および依存に置けない四鍵の拒否までを確認した。O149 は入口・依存の両方で `allow-effects` の E0901 を確認した。CLI の許可指定と実行前の照合は .21 と V10 に残る。F2 の局所証拠は依存の設定・元位置・ハッシュの試験であり、K10 の関係状態の比較は未実施である。
- .04 は入口の指定形を保持する。.05 は誤りがない読み込み結果の `LoadOutput.limits` から S08 を解決し、誤りを伴う空欄を既定値の選択に使わない。.06 は単体指定と project の読み込み条件を分ける。`parse_steps` の CLI 側の読者は .12、証明予算の適用は .13、実行四上限の適用は .20 に残る。S07 と S20 の型は変更していない。上限が実際に使われた証拠は、この単位では採っていない。

## 取りまとめの作業末の検査

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 作業末の work（mpgz690edgew、`4e67bd734`） | `bash scripts/check.sh --level work --base 2c46dac097c6ad5b54a41a0c7e251bc2ee218d9f` | 0（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally。試験は計 2,890 件成功、失敗 0） | 877 秒 |
