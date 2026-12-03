# R70.22 test と doc の実行前の確認と集計

作業枝は `m014/r70.22`、B_WORK は `2b3614b2216b4140457ba7acf73427a160a71d26` である。着手時に枝と基準が一致し、追跡差分と未追跡ファイルがないことを確認した。Git は読み取りにだけ使った。

実行する `test` と `test --doc` に `--preflight=text|json` を追加した。明示したときだけ標準エラー出力に確認を出し、書き込みと flush が成功した後にその対象を実行する。許可を指定した場合は、全対象の照合が通るまで確認も実行も行わない。静的な文書例には実行前の確認を出さない。

## 変更と署名

表のファイルは `crates/benitoite/` からの相対パスである。

| ファイル | 対応と変更 |
|---|---|
| `src/cli/{mod,preflight}.rs`、`src/cli/tools/args.rs` | S15・S25〜S27。run と test で形式の解析を共用する。test と doc の実行時だけ受け付け、非実行の test と fmt では拒否する。既存の `runPreflight` 版 1 の描画に test の関数名と、元位置を含む文書例の名前を渡す。 |
| `src/cli/tools/test_runner/{mod,report}.rs` | S19・S20・S25〜S27。検査のスレッドで宣言上限の字面と位置、証明の会計を保持する。実行する対象ごとに、起点を照合した後で、同じ `ExecutionLimits` と固定済みの `PathEnv` から確認を作る。R0302 は従来の対象の実行結果へ返す。 |
| `src/cli/tools/test_runner/docs/{prepare,execute}.rs`、`src/cli/tools/doc_examples/source.rs`、`src/cli/check_report.rs`、`src/pipeline.rs` | S24・S26・S27。文書例には元の入口と入力を使う。仮の入力で検査した契約の字面はそのまま使い、契約の出どころと証明の位置を元コメントへ戻す。文書例の検査から依存の別名を含む既存の会計を受け取り、履歴と上限を再計算しない。S11 の署名は保持し、既存の内部の検査関数を呼ぶ。 |
| `src/cli/wasm.rs` | S20・J-R70-14。実行へ渡す WASM の三上限と CLI 指定の真偽を一緒に比較する。全対象で同じなら旧形、異なるなら最上位の `limits` と `overrides` を null とし、指定番号・入口・上限・CLI 指定の真偽を `targetLimits` に出す。 |
| `src/cli/mod.rs` の試験、`src/cli/tools/{args,formatter}/tests.rs`、`tests/{cli_process,test_command}.rs` | 明示の有無、出力・実行の順、対象と位置、集計、拒否時の無実行を検査する。 |

S22 の非実行の検査報告は変更していない。既存の版 1 と版 2 の出力、特に版 2 での `contracts`・`proofSteps`・`limits` の省略を維持する。S03〜S08・S20 の名前・型・公開範囲・構成子・欄、D47〜D50 の入口と設定・依存の選択、VM・ヒープ・値の保持、診断コード表は変更していない。

## テストの作成時の関門

持ち主の境界は CLI の入口から出力・診断・終了状態までである。一時ディレクトリの実ファイル、既存の標準出力の捕捉、実プロセスのパイプを使い、処理系の各段を置き換えていない。本番にテスト専用の引数、公開範囲、差し込み口は加えていない。

| 試験 | 守る観測と想定する退行 | 既存の試験で届かない理由 |
|---|---|---|
| `test_preflight_distinguishes_request_root_and_doc_location` | 収集から選んだ入口と単体指定を一回に実行し、元指定、入口、固定した root と cwd、上限の出どころを区別する。doc の元の位置・宣言・属性の上限、静的な例の非出力、秘密の未登録と明示空、統計の混合形と旧形を確かめる。E0512 が後の対象で出ても先の対象が書き込まないこと、R0302 が確認なしの場合と同じ結果に残ることを確認する。 | run の確認は一入口だけであり、既存の test の統計と doc の結果の試験は確認の内容と照合していない。 |
| `preflight_write_failure_does_not_execute_target` | 実プロセスの標準エラー出力の読み手を閉じる。確認なしなら対象がファイルに書き、確認を指定した text と JSON では終了 1 となり、書き込まない。run の既存試験を普通の test、文書例の run、文書例の test に広げた。 | run の試験だけでは test と doc の個別の実行入口が失敗した書き込みを無視する退行を検出できない。 |
| `doc_prepares_all_entries_and_limits_before_any_execution` の追加行 | 後の文書例が許可に反する場合、確認を指定しても E0512 の出力と終了 2 が変わらず、先の文書例は実行しない。 | 既存の行は確認を指定しないため、許可照合より先に確認を出す退行を検出できなかった。 |
| 既存の使い方の試験に加えた行 | 分離した値・不正値・重複を拒否する。fmt で拒否し、`test --check --report=json` の拒否は既存の `usageError` に収める。 | 既存の行は `--preflight` の値の形、適用範囲、報告の版を検査しない。 |

基準版では、主試験で確認なしの doc の成功と後の対象の E0512 を再現した後、明示した `--preflight=json` が未知のオプションとなり失敗した。閉じたパイプの対照も、基準版では test の text 指定で、期待した書き込み失敗の終了 1 ではなく使い方の終了 2 だった。実装後、確認の書き込み結果を捨てる変更を一時的に加えると、同じ test が終了 0 で実行されて失敗した。その変更は戻した。試験の削除・無効化はない。本番の Rust は 370 行追加・129 行削除、試験は 383 行追加・24 行削除である。

## 省略と不変条件

- 追加した本番コードに `unwrap_or`・`=> true`・`continue`・`filter_map`・`unwrap`・`expect`・添字・数値の `as` はない。文書例の位置の `try_from(...).ok()?` は、変換できない値を成功としない。対応する元位置がなければ実行前の確認は内部エラー（終了 3）とし、従来の診断が使う例全体の位置へ置き換えない。
- 非実行の検査と確認の無指定では、実行前の契約や会計を描画しない。実行を伴わない文書例と、テスト関数がない入口には確認の対象がない。実行する対象に必要な契約・会計・固定値が欠ける場合は内部エラーを返す。固定した起点の照合で拒否された場合は R0302 を既存の結果に残し、成功した確認を出さない。
- 通常の test は関数名、文書例の run は元ファイル・行・例番号を含む名前、文書例の test はその名前と関数名を示す。契約に現れない値と秘密のパスは表示しない。秘密の登録の未指定は `notRegistered` と null、明示空は `commandLine` と 0 である。
- 統計は、同じ指定番号・入口の連続する実行について、上限と上書きの真偽も同じ場合だけ重複を除く。複数対象の値を最初の対象の値に置き換えない。起点の不足で停止した試行も、従来どおり選択済みの上限で数え、外部の呼び出し数は増えない。外部実行の設定を渡す対象がない起動の旧形と、統計自体の書き出しの扱いも維持した。実行前の確認の書き込みに失敗した場合は終了 1 で、その対象を実行しない。

## 局所の検査

macOS arm64、Rust・Cargo 1.98.1、既定の機能、`CARGO_NET_OFFLINE=true` で実行した。時間はコマンドの外側の実時間である。最大常駐量は未取得（計画上の非採取）。

| コマンド | 終了と結果 | 実時間 |
|---|---|---:|
| `git rev-parse HEAD`、`git status --short --branch`（着手時） | いずれも 0。基準と枝はいずれも一致し、差分なし。 | 各 1 秒未満 |
| `cargo test -p benitoite --lib test_preflight_distinguishes_request_root_and_doc_location`（基準版） | 101。初稿は試験のタプルの分解で型が合わず修正した。修正後は、確認なしの実行と E0512 の対照を通ってから、未知のオプションで 1 件失敗した。 | 初稿は未計測。対照は 46.05 秒、確認なしの doc の対照も先に通す順に改めた再実行は 6.80 秒 |
| `cargo test -p benitoite --test cli_process preflight_write_failure_does_not_execute_target`（基準版） | 101。run の行は通り、test の text 指定は終了 2 になり、1 件失敗した。 | 27.68 秒 |
| `cargo test -p benitoite --lib test_preflight_distinguishes_request_root_and_doc_location`（実装直後） | 0。1 件成功。 | 27.50 秒 |
| `cargo test -p benitoite --lib cli::` | 0。主試験、引数の既存の表と追加行、run の確認、WASM 上限の適用を含む 99 件成功。 | 14.73 秒 |
| `cargo test -p benitoite --test cli_process preflight_write_failure_does_not_execute_target`（書き込み失敗を無視する一時的な対照） | 101。test の text 指定で終了 0 となり、実行結果が出て 1 件失敗した。変更は復元済み。最終の同試験は下記の統合検査で成功した。 | 14.96 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットをビルドした。 | 37.64 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットを警告なしで検査した。 | 38.30 秒 |
| `cargo fmt --all -- --check` | 0。整形の差分なし。 | 4.43 秒 |
| `cargo run -p benitoite --example gen_skill`、次いで `git --no-optional-locks status --short --branch --untracked-files=all` | いずれも 0。68 ファイルを書き出した。診断の参照文書と同梱物に差分なし。 | 0.54 秒、0.32 秒 |
| 実 CLI の `test --preflight=json project`、`test --doc --check --report=json project` と preflight 指定付きの対照 | 順に 0、0、2。下位のテストを収集し、相対の指定と入口に対して root と cwd は絶対で示した。非実行の doc は版 2 と三欄の省略を維持し、preflight 指定時は版 2 の `usageError` で拒否した。 | 計 0.26 秒 |
| 下記の統合ターゲットを `-- --list` で列挙 | 0。12 ターゲットの試験の一覧を取得した。 | 15.76 秒 |
| `scripts/check.sh --level work --base <B_WORK> --test test_command --test cli_process --test stdlib_doc_examples --dry-run` | 0。既定 lib、指定統合、lint、整形、ソース規約、Skill 生成、仕様カバレッジが選択された。検査本体は実行していない。 | 0.51 秒 |

指定された 11 ターゲットに、[検査表の .22 の行](../checks.md)の `stdlib_doc_examples` を加えた。既知の通信制約による失敗後も残りを実行するため、`--no-fail-fast` を指定した。

```sh
cargo test -p benitoite --test cli_process --test test_command --test package_command \
  --test reference_examples --test skill_examples --test declarations --test desugar_export \
  --test coverage_export --test golden --test spec_examples --test skill_docs --test stdlib_doc_examples \
  --no-fail-fast
```

終了 101、実時間 168.40 秒。12 ターゲットにある通常の 319 件をすべて実行し、317 件が成功した。既存の ignored は 6 件。出力は 40,211 バイト、SHA-256 は `2191be4a29a2b68fc3d7df23b01ea177051808c40f512c007d611ba194221fa8`。

| 統合ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 70 | 0 | 0 |
| `coverage_export` | 5 | 0 | 1 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 108 | 0 | 4 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `stdlib_doc_examples` | 1 | 0 | 0 |
| `test_command` | 56 | 0 | 0 |
| 計 | 317 | 2 | 6 |

失敗したのは [R70.21](../r70.21/results.md#局所の検査) と同じ二つの試験である。いずれも sandbox の通信制約による `Operation not permitted (os error 1)` が出た。試験入力と期待は変更していない。

- `golden::golden_suite` は 940 ケースを実行した。参照インタプリタとの差分比較 296 件と検査時コア IR 83 件は一致した。不一致は Direct・Request とも `testdata/network/` の次の 10 本に限られた。`address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`。
- `skill_examples::code_examples_in_hand_written_documents_behave_as_written` は、63 例のうち `skill/references/idioms.md:505` の `Http.listen` を使う例だけが失敗した。

最終の `git diff --check` と `git --no-optional-locks status --short --branch --untracked-files=all` はいずれも終了 0（各 1 秒未満）。差分は変更表の Rust 15 ファイルと本記録に限られる。一コマンドの 20 分制限に達したものはない。

## 計画との差と申し送り

実装の範囲に差はない。WASM 統計の混合形は R70.20 で導入済みであり、この単位では共通の旧形を使う条件を CLI 指定の真偽まで含めてそろえ、確認を併用した場合も実 CLI の出力を照合した。診断コード表は変更せず、生成をやり直して同梱物の差分がないことを確認した。O115 の test・doc の確認と統計は局所で照合済みである。候補での確認と利用者向け文書は後段の担当とする。

| 残る工程 | 担当 | 見込み |
|---|---|---|
| 暗黙の run・シェバン・明示のファイルとディレクトリの対照を実 CLI で固定する。この単位は入口の規則を変えていない。 | R70.23 | 計画の能動時間 35〜50 分 |
| 既定 lib 全件、関係する統合、lint、整形と生成物を work で確認し、通信を使う試験も別機で照合する。 | 取りまとめ | work は前単位の参考値で 5〜18 分。通信試験の別見込みは不明 |
| 群 D の独立レビュー・処置、short、段末の受け入れを行う。D10/V10 では混合時の `targetLimits` と同一上限の旧形を区別する。 | 取りまとめ・レビュー担当・設計者 | short は二版をビルド済みなら 15 分以内。レビュー・処置・受け入れは不明 |
