# R70.D-fix 群 D のレビューの処置

基準 B_WORK は `c95a0b8f3af78cb9961ae84ede3302db4a3ccbae`、作業枝は `m014/r70.d-fix`。着手時に HEAD、枝、作業木に差分がないことを照合した。Git は読み取りにだけ使った。

## 実装の判断

- **H1**　S17・D54 と設計者の 2026-11-28 の決定に従い、work・tmp では未作成の要素を登録の誤りにする。実体がディレクトリでない場合の拒否は維持した。未作成の起点自身はリンクを解決して固定できないためである。secrets では、既存の親から未作成の幹を正規化する場合だけ、親の探索を続ける。秘密の値を出さない既存の登録診断を使い、[R70.19 の記録](../r70.19/results.md#群-d-のレビュー後の訂正2026-11-28)を訂正した。
- **M1**　run・test・doc は確認の指定によらず、起点の不足を調べてから実行用の上限を統計へ登録する。R0302 の対象は従来の失敗として報告し、適用済みの上限には数えない。run の R0302 も通常の終了報告と開発用の確保統計を通る。実際に実行した対象がない場合の既存の統計形式（CLI で選んだ値）、異なる値で実行した複数対象の `targetLimits`、埋め込み用ランタイムの準備検査は維持した。test/doc が実際に行った静的な宣言照合の回数は、実行の集計と分けて従来どおり記録する。
- **M2**　`cli::text` の help に三つの登録を加え、既存の `--preflight` の行とともに、実行する test が対象であることを示した。設計書 02-09・06-01 への反映は、[R70.25 の行](../units.md#群-e--既定値の判断と引き渡し)に日付付きで申し送った。
- **L1**　run の登録の解決を、test と同じく入口の選択後、ソースの検査より前に移した。登録は起動側がソースとは別に与える入力であり、先に報告すれば、どちらのコマンドでも同じ入力の誤りから直せる。S34 に従い、cwd・HOME と登録は一度だけ解決し、入口の root は検査後に加える。非実行の検査は登録を解決しない。
- **L2**　通常起動と `--probe` で共通の処理を使い、実行した `command` の行にリポジトリ相対の `source` と `dependency` を加えた。依存がなければ null。計時区間・実引数・cwd は変えていない。既存の `tools/bench/results/` は変更していない。
- **I2**　W0406 の案内に、有効な起動側の HOME から `{home}` を設定する説明を加えた。案内文以外の診断・判定は変えていない。

S16〜S20・S25〜S27・S34 の既存の型と署名、VM・ヒープ・値の保持、R70.24 の領域は変更していない。I1・I3 の確認結果はそのままとした。

## テストの作成時の関門

| 既存テストの追加行 | 守る観測、捕まえる退行、旧試験に届かなかった理由 |
|---|---|
| ランタイムの `registered_run_input_preserves_entry_root_and_script_directory_snapshot` と `registered_run_input_rejects_unresolvable_registrations` | 公開の入力作成で、work と tmp の未作成を別々に拒否し、secrets の未作成の幹だけを正規化して受理する。以前は欠けた work/tmp を受理する期待だった。既存の権限エラーの対照を secrets に移し、親の探索が許される経路で権限不足を未作成と扱わないことを引き続き確かめる。 |
| CLI の `registered_run_input_preserves_entry_root_and_script_directory` | 不正な秘密の登録と型の誤りを同時に与え、run・test が同じ順で終了 2 を報告し、秘密の値を表示しないことを守る。従来の登録エラーの行はソースが正しく、検査との順序を判別できなかった。 |
| CLI の `run_preflight_matches_checked_limits_and_fixed_bases` | R0302 で実行しないとき、確認あり・なしの全出力が同じで、実行していない package のメモリ上限を適用済みと報告しないことを守る。旧 R0302 の行は WASM 統計と確保統計を指定していなかった。 |
| CLI の `test_preflight_distinguishes_request_root_and_doc_location` | 同じ project の test と doc の main を R0302 とし、別の入口の成功だけが WASM の適用済み上限に残ることを守る。どちらか一方でも不実行の上限を登録すると、混合形になり失敗する。旧行では統計を出していなかった。 |
| 実 CLI の `cli_process_contracts` と `path_base_warning_remains_when_run_observes_the_same_base` | 標準出力の help と、出力した W0406 の案内を守る。旧試験は登録の help と HOME の案内を照合していなかった。ゴールデンでは `{home}` を含む通常と deny の診断本文も照合する。 |

本番に試験用の分岐・差し込み口を加えていない。試験の削除・無効化はない。

## 診断の期待の照合

基準は B_WORK。四つの期待ファイルから追加した案内文を各三箇所取り除くと、元のバイト列と一致する。主位置は順に `[324,337)`、`[417,432)`、`[522,530)` で、通常は warning、deny は error のままである。[診断の期待の照合](../checks.md#診断の期待の照合)に従い、バイト数と SHA-256 を記す。

| 比較キー | パス | 操作 | 旧 bytes | 旧 SHA-256 | 新 bytes | 新 SHA-256 | 判定・符号・位置・終了の新旧 | 承認元 |
|---|---|---|---:|---|---:|---|---|---|
| `golden / testdata/warnings/w0406-path-bases / program / null` | `crates/benitoite/testdata/warnings/w0406-path-bases.diag.json` | M | 2960 | `4e331ebab5968c5e38b999555ed0a4314614fbaa28922ef2ba289f669b60bb75` | 3074 | `a111af4765b8b4f1e3521b33af5d4e391b8a2d536f69ea9905301d0aa081e641` | 旧新とも受理・終了 0・W0406 3 件・上記三位置 | [RV-R70.D](../../reviews/RV-R70.D.md) の I2 と 2026-11-28 の処置依頼 |
| `golden / testdata/warnings/w0406-path-bases / program / null` | `crates/benitoite/testdata/warnings/w0406-path-bases.text.stderr` | M | 2812 | `5ce2ff8dc7b9b1f457ccb1fbc64281ab5fb33029d193c4d74943007dbc419fb7` | 2926 | `c67331290fc20b504c2a4f80ca0f0288aefd54e762e68e172c60981bfaa54979` | 旧新とも受理・終了 0・W0406 3 件・上記三位置 | [RV-R70.D](../../reviews/RV-R70.D.md) の I2 と 2026-11-28 の処置依頼 |
| `golden / testdata/warnings/w0406-path-bases-denied / program / null` | `crates/benitoite/testdata/warnings/w0406-path-bases-denied.diag.json` | M | 3156 | `f4e301728f38a7fbffd4229cacdce216c2ea8c332fbf76dca674d5fb84682da9` | 3270 | `8e81f5f37fc4d35ad71d289fd90a27ba82d3a5aa3432b963f9771732660c992d` | 旧新とも拒否・終了 2・W0406 3 件・上記三位置 | [RV-R70.D](../../reviews/RV-R70.D.md) の I2 と 2026-11-28 の処置依頼 |
| `golden / testdata/warnings/w0406-path-bases-denied / program / null` | `crates/benitoite/testdata/warnings/w0406-path-bases-denied.text.stderr` | M | 3080 | `50495396491f2f5f00e76af1b1a60a067fd5e94ac9054e3791f5cd7dd797ecc6` | 3194 | `d9d4937b41fbf4035fadc65abba1286096bea82683fc7d28c04e92ebf92cae79` | 旧新とも拒否・終了 2・W0406 3 件・上記三位置 | [RV-R70.D](../../reviews/RV-R70.D.md) の I2 と 2026-11-28 の処置依頼 |

## 基準版との対照

本番の Rust を変更する前に、追加した試験を基準版で実行した。関係する lib の 5 件中 4 件が、未作成の work の受理、run の E0401 の先行、run の確認の有無による出力の不一致、test/doc の不実行対象を含めた `limits: null` で失敗した。実 CLI の help は登録の行がないため、W0406 の対照は HOME の説明がないため、それぞれ失敗した。修正後は関係する lib 5 件が成功した。

| コマンド | 終了状態 | 実時間 |
|---|---:|---:|
| `cargo test -p benitoite --lib -- registered_run_input run_preflight_matches_checked_limits_and_fixed_bases test_preflight_distinguishes_request_root_and_doc_location`（基準版） | 101 | 92.03 秒 |
| `cargo test -p benitoite --test cli_process -- cli_process_contracts w0406`（基準版。該当したのは help の 1 件） | 101 | 28.59 秒 |
| `cargo test -p benitoite --test cli_process path_base_warning_remains_when_run_observes_the_same_base`（基準版） | 101 | 1.16 秒 |
| 関係する lib の同じ 5 件（修正後） | 0 | 19.54 秒 |

Rust の差分は本番 131 行追加・103 行削除、試験 128 行追加・23 行削除である。実行に進まない枝を分けたため、VM に渡す既存の設定を含めて字下げが変わった行も数えた。

## 実 CLI と WASM の記録の対照

一時ディレクトリの実ディレクトリをリンク経由で指定し、その下に存在しない二要素を加えた。run・test と work・tmp の四つの組がすべて登録エラーで終了 2、同じパスを secrets にだけ登録した二つの対照が終了 0 となった。診断と確認のいずれにもパス中の識別用の語は現れず、確認には secrets の件数 1 が出た。登録によってディレクトリは作られなかった。

WASM の台本 9 本の入口を用意し、依存のある 6 本の元台本・依存と、依存のない 3 本の元台本を照合した。1 KiB の同じ JSON 入力で、通常起動と共通の処理を通した `json-a` と `json-c` は終了 0 で結果のダイジェストが一致した。`--probe` の関数にも同サイズの入力だけを与え、既定・引上げの上限と六操作を組み合わせた 12 件を実 CLI で実行した。一時プロジェクトの削除後、どの記録にも元の台本と解決済みの依存先への相対パスが残ることを確認した。実 CLI の登録と WASM の記録をまとめた試行は終了 0、10.62 秒。本測定は行っていない。

## 局所の検査

macOS arm64、Rust・Cargo 1.98.1、既定の機能、`CARGO_NET_OFFLINE=true` で実行した。以下はコマンド全体の実時間である。生成後の `git status` では、同梱 Skill の変更は `skill/references/diagnostics.md` の W0406 の一行だけだった。

| コマンド | 終了状態と結果 | 実時間 |
|---|---|---:|
| `cargo build -p benitoite --all-targets` | 0 | 59.04 秒 |
| `cargo run -p benitoite --example gen_skill` | 0 | 0.62 秒 |
| `git --no-optional-locks status --short --untracked-files=all`（生成直後） | 0 | 0.62 秒 |
| `cargo fmt --all -- --check` | 0 | 4.47 秒 |
| `cargo test -p benitoite --lib` | 101。2,190 件成功、通信制約の 6 件失敗、既存の ignored 34 件 | 115.15 秒 |
| `cargo test -p benitoite --test cli_process --test test_command --test golden --test spec_examples --test skill_docs --no-fail-fast` | 101。143 件成功、通信制約で `golden_suite` のみ失敗 | 100.29 秒 |
| `BENITOITE_GOLDEN_FILTER=w0406-path-bases cargo test -p benitoite --test golden golden_suite` | 0。変更した通常・deny の二入力が成功 | 0.44 秒 |
| `python3 -m py_compile tools/bench/wasm_bench.py`（キャッシュ先のみ変更） | 0 | 0.04 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 38.92 秒 |

統合テストでは `cli_process` 71 件、`test_command` 56 件、`spec_examples` 7 件、`skill_docs` 8 件が成功した。ゴールデンの全 940 入力を検査し、参照インタプリタとの差分 296 件、検査時コア IR の比較 83 件が一致した。整形の性質は 755 件を検査した。

### Sandbox の通信制約による失敗

全 lib の失敗は、次の `runtime::io::http::tests` の 6 件に限られた。いずれも通信に必要な操作が `Operation not permitted (os error 1)` となった。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

統合テストでは `golden::golden_suite` の次の `testdata/network/` の 10 入力が Direct・Request の両方式で同じ OS エラーになった。[R70.23 の記録](../r70.23/results.md#局所の検査)と同じ入力である。

- `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`
- `status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`
- `todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`

通信を使う試験の入力、期待、ignored は変更していない。20 分の上限に達したコマンドはない。最後に `git diff --check` が成功し、HEAD が B_WORK のままであること、R70.24・設計書本文・既存の測定記録に差分がないことを確認した。
