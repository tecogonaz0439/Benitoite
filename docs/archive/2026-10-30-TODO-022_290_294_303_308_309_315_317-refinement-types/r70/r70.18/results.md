# R70.18 起点の登録を受け取る CLI の文法

基準 B_WORK は `df80cb1054ea6ee138c913ec3a04cf6f0359cb1e`、作業枝は `m014/r70.18`。着手時に追跡差分・未追跡ファイルはなかった。git は読み取りにだけ使った。

## 変更と署名

| ファイル（`crates/benitoite/` から） | 変更 |
|---|---|
| `src/runtime/run.rs` | S17 の `RegistrationPath`、`SecretsRegistration`、`PathRegistrations`、`RegistrationError` を定義した。絶対の語とホームからの接尾辞を分け、完全一致と木の区別を保持する。登録には root と cwd の欄を置かない。 |
| `src/cli/registration.rs`（新規） | 三つのオプション名の識別、UTF-8 とパスの字句の検査、重複と混在の拒否を共通化した。既存の `PathPattern` で完全一致と `/**` を読み、登録では他の glob の記号も拒否する。言語内の範囲の字句は変更していない。 |
| `src/cli/mod.rs`、`src/cli/tools/args.rs` | S14・S15 の `path_registrations` 欄に検証済みの登録を保持する。S16 の走査規則に従い、run はスクリプトの指定より前だけ、test はパスの前後で共通の解析を呼ぶ。check・`test --check`・fmt は登録を拒否する。使用法の誤りの文言は `cli::text` に追加した。 |
| `src/cli/tools/{args,formatter}/tests.rs`、`tests/{cli_process,test_command,fmt_command}.rs` | 既存の試験の `PathArgs` に未登録の欄を足した。使用法の誤りを検査する既存の表に、各コマンドで登録を拒否する行を足した。 |

S03〜S08・S20 の名前・型・公開範囲・構成子・欄に変更はない。S14・S15 の他の欄、設定と依存の読取り、`allow-effects`、WASM オプション、診断コード表、診断期待は変更していない。登録なしの非実行の報告は従来どおりであり、起点を固定したとは報告しない。

## テストの作成時の関門

| 持ち主の境界 | 守る観測と捕まえる退行 | 既存の試験で届かない理由 |
|---|---|---|
| `cli::tests::registrations_distinguish_unset_empty_and_patterns` | `run` と公開の `test` の解析結果で、未指定、明示空、完全一致・木を含む非空一覧を照合する。空の重複と混在の両順、work/tmp の重複と木、分離した値、自己参照、他の起点、ホーム・環境変数の展開に使う表記、相対形、非 UTF-8・NUL、不正な要素・glob の拒否を確かめる。run がスクリプト引数を奪う退行と test がパスより後の登録を拾わない退行も捕まえる。 | 上限の引数と範囲リテラルの試験は、登録の三状態、実行コマンドの引数順、失敗時の値の非表示を観測しない。 |
| `cli_process::check_usage_reports_respect_option_scope_and_argument_order` の追加行 | check の名前より前の分離値を走査で消費し、check の `usageError` と終了 2 を保つ。パス以後の `--secrets=…` を余分な引数とする際も値を報告しない。 | 他のオプションでの走査と報告だけでは、登録を既知の値付き引数として数えない退行や、秘密の値を余分な引数として出す退行を捕まえない。 |
| `test_command::check_report_usage_errors_scan_options_in_both_orders` の追加行 | `--check` の前後の登録を実行専用として拒否し、既存の `testCheckReport` の使用法エラーと終了 2 を返す。登録値を診断にも指定パスの欄にも出さない。 | 実行する test の解析結果と既存の報告対象だけでは、登録を非実行の経路で受けたり報告へ出したりする退行を捕まえない。 |
| `fmt_command::usage_errors_have_two_lines_and_exit_two` の追加行 | fmt が登録値を示さず、対象外のオプションとして終了 2 の二行を返す。整形できる入力を変更しない。 | 既存の拒否例は登録を fmt に誤って許した場合にも通る。 |

本番に試験専用の分岐、公開範囲の拡大、差し込み口はない。試験の削除や無効化はない。本番の Rust は 203 行追加・4 行削除、テストの Rust は 223 行追加・削除なし。処理系の変更前に、下の表の 4 試験が意図した理由で失敗することを確かめた。型を参照しない受理の対照を先に実行し、S17 の型を置いた後に値の内訳と残りの判定を同じ試験に加えた。

## 省略と不変条件

- 変更した本番コードに新規の `unwrap_or`、`=> true`、`continue`、`filter_map`、`unwrap`、`expect`、添字、数値の `as` はない。既存の `continue`・`filter_map` は選択済みのコマンド名を引数から除くか、オプションでない語を指定パスとして保存する。登録値と誤りを捨てる用途には使わない。
- コマンドの選択と run・check・test の引数の走査で、`=` のない登録名の直後の語を消費するのは、コマンド名・パス・報告指定と取り違えないためである。その語は登録値に使わず、実行側では `=PATH` を求める誤り、check と fmt では対象外のオプションとする。走査を続けても、すでに記録した使い方の誤りは上書きしない。
- オプション名の識別に使う既存の損失を伴う変換を、登録値の構築には使わない。元の `OsStr` を `to_str` で検査し、非 UTF-8 はそのオプションの不正値とする。パスの不正、重複、混在はエラーを返す。未指定の初期値と明示空は、不正な値を補うためには使わない。秘密の指定値は、使い方の診断に書く理由がないため、オプション名と失敗の分類だけを出す。
- test のオプション名の集合では登録名の挿入結果を使わない。この集合は `--check` との併用を検出するために使い、work/tmp の重複、空の重複・混在は共通の解析が値を見て拒否する。
- 非空の秘密一覧は、構文を検証した語を入力順のまま保持する。この時点では、表記の異なる語が同じ範囲に解決されるか分からない。字面での除去はせず、解決後に順序によらない集合にするのは R70.19 の担当である。

## 局所の検査

Cargo・Rust は 1.98.1。既定の機能で、依存の取得を無効にして実行した（`CARGO_NET_OFFLINE=true`）。時間はコマンドの外側の実時間である。最大常駐量は未取得（計画上の非採取）。

| コマンド | 終了・結果 | 実時間 |
|---|---|---:|
| `cargo test -p benitoite --lib registrations_distinguish_unset_empty_and_patterns`（処理系の変更前） | 101。1 件失敗。run が明示空の `--secrets=` を未知のオプションとして拒否した。 | 92.51 秒 |
| `cargo test -p benitoite --test cli_process check_usage_reports_respect_option_scope_and_argument_order`（変更前） | 101。1 件失敗。分離値を消費せず、check の JSON ではなく未知のオプションを示す二行を返した。 | 28.99 秒 |
| `cargo test -p benitoite --test test_command check_report_usage_errors_scan_options_in_both_orders`（変更前） | 101。1 件失敗。実行専用オプションの拒否ではなく、未知のオプションとして秘密の指定値を JSON に載せた。 | 2.09 秒 |
| `cargo test -p benitoite --test fmt_command usage_errors_have_two_lines_and_exit_two`（変更前） | 101。1 件失敗。対象外のオプションではなく、未知のオプションとして秘密の指定値を標準エラー出力に載せた。 | 1.63 秒 |
| `cargo fmt --all` | 0。変更した Rust を整形した。 | 4.25 秒 |
| `cargo test -p benitoite --lib registrations_distinguish_unset_empty_and_patterns` | 0。1 件成功。 | 36.94 秒 |
| `cargo run -p benitoite --example gen_skill`、次いで `git --no-optional-locks status --short --branch --untracked-files=all` | いずれも 0。68 ファイルを書き出し、診断の参照文書と同梱の生成物に差がないことを確認した。 | 20.84 秒、0.45 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットのビルド成功。 | 34.47 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットを警告なしで検査。 | 38.68 秒 |
| `cargo fmt --all -- --check` | 0。整形差分なし。 | 4.35 秒 |
| `cargo test -p benitoite --lib cli::tools::args::tests` | 0。引数解析 4 件成功。 | 1.42 秒 |
| `cargo test -p benitoite --lib cli::tools::formatter::tests` | 0。整形 17 件成功。 | 1.37 秒 |

統合試験の対象を `T` とする。起動依頼の指定に [検査表](../checks.md) の .18 が指定する `fmt_command` を加えた。

```sh
T=(--test cli_process --test test_command --test fmt_command --test package_command
   --test reference_examples --test skill_examples --test declarations --test desugar_export
   --test coverage_export --test golden --test spec_examples --test skill_docs)
```

| コマンド | 終了・結果 | 実時間 |
|---|---|---:|
| `cargo test -p benitoite "${T[@]}" -- --list` | 0。12 ターゲットに 345 件登録。 | 8.68 秒 |
| `cargo test -p benitoite "${T[@]}" -- --list --ignored` | 0。既存の ignored は 6 件。通常実行の対象は 339 件。 | 0.20 秒 |
| `cargo test -p benitoite "${T[@]}" --no-fail-fast` | 101。通常実行の 339 件をすべて実行し、337 件成功。失敗は通信制約による下記の 2 件だけで、未実行の対象はない。 | 168.96 秒 |
| ビルド済みの `benitoite` で下記の 3 コマンドを実行 | 0、0、2。受理、拒否、秘密の指定値の非表示を照合した。 | 計 0.25 秒 |
| `git --no-optional-locks diff --check`、`git --no-optional-locks status --short --branch --untracked-files=all` | いずれも 0。空白の誤りはなく、表に挙げた Rust 9 ファイルと本記録だけに差がある。 | 0.40 秒、0.47 秒 |

実 CLI の対照では、一時ディレクトリに次の `main.bnt` を置いた。単体を実行する例で、登録した起点を本体からは参照しない。

```bnt
function main() -> Unit
  ()
end function
@test
function sample() -> Unit
  ()
end function
```

```sh
benitoite run --work=/example/not-created --secrets= main.bnt
benitoite test main.bnt '--tmp=~' '--secrets=/example/tree/**' '--secrets=~/other'
benitoite run '--secrets=/private-placeholder/./x' missing.bnt
```

最初の二つは終了 0 で標準エラー出力なし。run は標準出力なし、test は成功 1 件を報告した。三つ目はファイルを探す前に終了 2 とし、標準エラー出力は `` error: invalid path for `--secrets` `` と既存のヘルプ案内の二行だった。この対照は字句の受理を確認するものであり、登録が実行に適用された証拠ではない。

| 統合試験 | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 68 | 0 | 0 |
| `coverage_export` | 5 | 0 | 1 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 108 | 0 | 4 |
| `fmt_command` | 23 | 0 | 0 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 56 | 0 | 0 |
| 合計 | 337 | 2 | 6 |

`golden::golden_suite` は全 940 ケースを実行した。Direct・Request とも下記の `testdata/network/` の 10 入力だけが `Operation not permitted (os error 1)` により不一致で、[R70.11 の記録](../r70.11/results.md#既存期待と入口の照合)と一致する。参照インタプリタとの差分比較 296 件と check のコア IR 比較 83 件は一致し、整形の性質は 755 件を検査した。

- `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`
- `status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`
- `todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`

`skill_examples::code_examples_in_hand_written_documents_behave_as_written` は 63 例中 62 例が成功した。唯一の失敗は `skill/references/idioms.md:505` の `Http.listen` で、同じ通信制約による。[R70.09 の記録](../r70.09/results.md#局所の検査)と一致する。両試験の入力・期待・ignored は変更していない。`runtime::io::http::tests` の既知の通信失敗 6 件は、担当の局所検査の対象外である。

統合実行の出力は 41,402 バイト、SHA-256 は `8760210c1140a2a48740986b80be85c9b38fdc6502379d4d4be18d025c339282`。登録一覧は 21,845 バイト、`bb5913b81a3720c2ea96b31be007da51679406b1100b2c98fb1216e2a6347669`。ignored の一覧は 1,694 バイト、`487a110a7406be672d88e4a955e01f697f9017ecd9483dd5d6e0e99352e88718`。20 分の上限に達したコマンドはない。

## 計画との差と申し送り

実装の範囲は [R70.18 の行](../units.md#群-d--固定する起点と実行前の確認)のとおりである。局所の統合実行では、既知の通信失敗で後続のターゲットが止まらないよう `--no-fail-fast` を指定した。

O085・O092・O096・O168 のうち、明示登録と既存の root/cwd の区別、秘密の登録の三状態と混在拒否、登録字句の拒否、非実行での登録拒否を確認した。まだ HOME の取得、ディレクトリの存在確認、リンクの解決は行わず、`RunInput` や `PathEnv` に登録を適用しない。R70 の統合枝で単位を先に積む J-R70-13 の決定に従い、この状態を公開時の実行契約としない。

| 残る工程 | 担当 | 見込み |
|---|---|---|
| 既定 lib 全件、`cli_process`・`test_command`・`fmt_command`、lint・整形・ソース規則・生成物・仕様の集計を含む作業末の work | 取りまとめ、別機 | 5〜18 分の参考値 |
| S18・S19・S34 の起点の解決と実行準備。HOME を一度取得し、登録の存在・権限・壊れたリンクを区別する。未作成の幹は既存の親から正規化できる場合だけ扱い、解決済みの秘密の範囲を入力順によらない集合にする | R70.19 の担当 | 計画の能動時間 50〜60 分 |
| run/test/doc への接続と実行前の確認。未登録と明示空、root/cwd と各登録、固定した値と非実行の観測を区別する | R70.20〜.22 の担当 | 計画の能動時間 135〜180 分 |
| ファイル指定・省略 run・シェバンの対照と、依存を使う測定の入口の移行 | R70.23・.27 の担当 | 計画の能動時間 80〜110 分 |
| 群 D の独立レビュー、処置、比較測定 short | レビュー担当・取りまとめ | レビューと処置は不明。short は二版のビルド済みで 15 分以内の見込み |
| 段末と V10 の実 CLI の照合、受け入れ | 取りまとめ・設計者 | 不明 |
