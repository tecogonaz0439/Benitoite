# R70.20 実行上限とパスの起点の適用

作業枝は `m014/r70.20`、B_WORK は `b2463324e312b216fbc072505aeeef3e3b2374ab`。着手時に枝と基準が一致し、追跡差分と未追跡ファイルがないことを確認した。Git は読み取りにだけ使った。

`run`・`test`・`test --doc` は、検査で選んだスタック・WASM メモリ・燃料・転送の上限を実行に使う。選択順は CLI、入口の設定、処理系既定の順である。VM と外部の実行で上限を選び直さず、明示した小さい値も引き上げない。

## 変更と署名

| ファイル（`crates/benitoite/src/cli/` から） | 変更と署名 |
|---|---|
| `mod.rs`、`check_report.rs` | S07・S20 と群 A の L1。検証済みの CLI 指定を一組の `LimitOverrides` にして検査へ渡す。実行では `CheckResult.limits` のスタックを `VmConfig` に渡す。WASM も同じ結果から設定する。非実行の検査では VM を起動しない。 |
| `wasm.rs`、`tools.rs` | S14 と S20。WASM メモリと転送の指定の字面を解析時に保持する。外部の実行と統計には同じ三上限を渡す。同じ三上限なら旧 JSON 形式を保ち、違うときは `limits` と `overrides` を null にし、実行に渡した順で `targetLimits` を列挙する。値が同じでも明示 CLI の指定を `overrides` に残す。 |
| `tools/args.rs`、`tools/{args,formatter}/tests.rs` | S15。既存の `max_call_stack` に加えて指定の字面を保存する。値を解析するのは一度で、使い方の診断は従来どおりである。fmt の構築では値を持たない。 |
| `tools/test_runner/{mod,check_report}.rs` | S18・S19・S34。実行する test は cwd・home・work・tmp・secrets を一度解決する。指定元ごとに正規化した project root を再利用し、物理スクリプトの親は各入口から得る。非実行の検査では実行用の入力と外部実行のセッションを作らない。 |
| `tools/test_runner/docs.rs`、`tools/test_runner/docs/{prepare,execute}.rs` | S07・S18〜S20・S34。文書例へ元の入口の `RunInput` を渡す。設定の写しと共通の CLI 指定で例を検査し、例の選択済みの上限をコンパイル結果とともに保持する。例の `run` 分岐と `test` 分岐はその値を使う。 |

S03〜S08・S20 の名前・型・公開範囲・構成子・欄は変えていない。S18・S19・S34 の既存の関数を使い、起点の不足を報告する R0302 と実行前の停止は従来のランタイムに任せる。D47〜D50 の入口の選択、設定と依存の読み込み、E0932 は変更していない。許可した効果を指定した場合と文書例がある場合の先行照合を保った。VM・ヒープ・値の保持、診断コード表、既存の診断期待は変更していない。

## テストの作成時の関門

持ち主の境界は `cli::tests::limits_and_bases_reach_run_test_and_doc` が通る CLI の実行入口である。一時ディレクトリの実ファイルを用い、型検査・コード生成・VM・Wasmtime は置き換えていない。本番にテスト専用の公開範囲、フラグ、差し込み口は加えていない。

| 守る観測 | 捕まえる退行 | 既存試験で届かない理由 |
|---|---|---|
| 同じ main が低い設定値で R0901（スタック）、R0904（燃料）、R0905（メモリ・転送）となり、単体指定または高い CLI 指定では完走する。 | 設定を検査結果に残すだけで適用しない。CLI の優先を失う。明示した上限を引き上げる。 | 設定の選択の試験は VM と外部実行に届かない。既存の `wasm_limits_and_stats_reach_run_and_test` とスタックの実行試験は CLI 指定を使い、入口設定との対照を持たない。 |
| 一回の test で、2 MiB の線形メモリを必要とする同じ部品が 1 MiB の対象だけで失敗する。混在した場合は対象別の三上限と CLI 指定の真偽を報告し、CLI で揃えれば両方成功して旧形式になる。 | 実行ごとの上限を既定値や最初の対象の値で置き換える。混在を単一の統計として示す。 | 従来の統計の実行試験は、一起動に一組の CLI 指定か既定値だけを与える。 |
| 下位ディレクトリの文書例が work と project root の絶対対象を取り出し、物理スクリプトの親を出力する。低い設定値では文書例の実行が R0905 となるが、同じ入力の非実行の検査は成功する。 | 登録を実行入力に渡さない。文書例の仮の入口や cwd を物理スクリプトの親として使う。文書例の実行だけ設定を無視する。 | 起点の既存試験は main または組み立て済みの実行入力を使い、文書例を実行する test の入口を通らない。 |

最終の試験を本番変更のない B_WORK に適用すると、四つの低い設定でいずれも終了 0、混在する二対象も両方成功した。文書例では work が渡らず R0302 となった。低いメモリを与えた文書例も期待した R0905 ではなく R0302 で停止した。構文や入力ファイルの誤りによる失敗ではないことを確認してから、変更後の同じ試験を通した。試験の削除と無効化はない。WASM の転送を検査する部品は既存試験と共用した。本番の Rust は 513 行追加・222 行削除、試験は 207 行追加・15 行削除である。

## 省略と不変条件

- 新しい本番コードに `unwrap_or`、`=> true`、`continue`、`filter_map`、`unwrap`、`expect`、添字、数値の `as`、lint の例外はない。run の実行引数を空で補っていた既存の `unwrap_or_default` は、非実行の枝と実行時の引数を区別する分岐に替えた。
- 検証済みのサイズでは、字面とバイト数の両方がそろわなければ内部エラーにする。両方がない場合だけ未指定とする。燃料も明示時のゼロを内部エラーにする。実行する準備ができても `ExecutionLimits` がない場合は終了 3 とし、既定値を補わない。
- 実行入力のない `Inspect` はコンパイルしない。実行用のコンパイルに入力がなければ内部エラーとする。登録の解決失敗は run と同じ使い方の診断で終了 2、OS の入力エラーは内部エラーで終了 3 とする。単体には project root を渡さない。起点の解決済み入力から入口を作る段で登録エラーを受けた場合は不変条件違反であり、登録値は出さず終了 3 とする。明示した起点を cwd などで補わない。
- 統計には実行へ渡した上限だけを対象別の記録として加える。同じ対象の連続する実行で対象・三上限・指定の真偽が同じときだけ重複を除く。実行に渡した対象がない起動では `calls: 0` と従来の CLI 指定・既定値の形式を保つ。読み取っただけの package の値は報告しない。統計の生成と書き出しの既存の処置は変えていない。
- 文書例の仮想ファイルは検査対象であり、実行時の起点にはしない。設定の写しが取れなかった場合の元診断と、既存の例の位置変換は変えていない。

## 局所の検査

macOS arm64、Cargo・Rust 1.98.1、既定の機能、`CARGO_NET_OFFLINE=true` で実行した。時間はコマンドの外側の実時間であり、最大常駐量は未取得（計画上の非採取）。一コマンドの 20 分制限に達したものはない。

| コマンド | 終了・結果 | 実時間 |
|---|---|---:|
| `cargo build -p benitoite --lib` | 0。基準版の依存と lib をビルドした。 | 66.14 秒 |
| `cargo test -p benitoite --lib limits_and_bases_reach_run_test_and_doc`（基準版で試験の入力を調整） | 101。試験用のクロージャの寿命、project の外部宣言の配置、登録の字句と文書例の構文・型を順に修正した。これらの失敗は退行の証拠に含めない。 | 60.20、47.46、14.66、7.61 秒 |
| 同じコマンド（基準版と修正後） | 基準版では 101。低い四上限と対象別メモリ上限が適用されず、doc の登録が R0302 になった。修正後は 0 で 1 件成功。 | 40.39、41.61 秒 |
| `cargo test -p benitoite --lib cli::` | 0。新規試験と既存の実行・解析試験を含む 96 件成功。既定 lib 全件は実行していない。 | 41.48 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットをビルドした。 | 55.24 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットを警告なしで検査した。 | 38.51 秒 |
| `cargo fmt --all`、`cargo fmt --all -- --check` | 0。整形し、整形の差分がないことを確認した。 | 最終確認前の適用 4.09、確認 4.38 秒 |
| `cargo run -p benitoite --example gen_skill`、次いで `git status --short --branch --untracked-files=all` | いずれも 0。68 ファイルを書き出した。診断の参照文書を含め、生成物の差分はない。 | 0.56、0.38 秒 |
| `cargo test -p benitoite --lib limits_and_bases_reach_run_test_and_doc` と `cargo test -p benitoite --lib wasm_limits_and_stats_reach_run_and_test`（WASM の部品の共用後） | いずれも 0、各 1 件成功。 | 20.65、1.50 秒 |
| 全ターゲットのビルド、Clippy、整形確認（部品の共用後） | いずれも 0。本番コードに変更はない。 | 18.77、7.32、4.50 秒 |

実装途中の試験の初回コンパイルは、`PathBase` の参照先と S15 の字面欄の未接続で終了 101（15.59 秒）となった。参照先を直し、S15 の指定どおりに欄と解析を追加した。

統合試験は下記の対象を実行した。通信制約で失敗しても後続のターゲットを実行するため、`--no-fail-fast` を指定した。

```sh
cargo test -p benitoite --test cli_process --test test_command --test package_command \
  --test reference_examples --test skill_examples --test declarations --test desugar_export \
  --test coverage_export --test golden --test spec_examples --test skill_docs --no-fail-fast
```

終了 101、実時間 195.21 秒。通常の 317 件をすべて実行し、315 件成功した。既存の ignored は 6 件。出力は 40,009 バイト、SHA-256 は `d8fd7281e4217bd5e9ba96e7125f5ffb27c48a8f84e24500810f934dcd770764`。

| 統合ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 69 | 0 | 0 |
| `coverage_export` | 5 | 0 | 1 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 108 | 0 | 4 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 56 | 0 | 0 |
| 合計 | 315 | 2 | 6 |

失敗は [R70.19 の記録](../r70.19/results.md#局所の検査) と同じ通信制約によるもので、いずれも `Operation not permitted (os error 1)` が原因である。対象と期待を変えていない。

- `golden::golden_suite` は 940 ケースを実行し、Direct・Request の両方で `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` の 10 入力だけが不一致であった。参照インタプリタとの比較 296 件、検査時コア IR 83 件は一致し、整形の性質は 755 件で検査した。
- `skill_examples::code_examples_in_hand_written_documents_behave_as_written` は `skill/references/idioms.md:505` の `Http.listen` の例だけが失敗した。

最後に `git diff --check` と `git status --short --branch --untracked-files=all` を実行した。いずれも終了 0（各 1 秒未満）。差分は表に挙げた Rust 12 ファイルと本記録で、整形済みのソースと生成物に予定外の差分はない。

## 計画との差と申し送り

S14/S15 の指定の字面は開始版で未接続だったため、この単位で追加した。`CliEnv`・公開の実行 API・VM の設定型は変えていない。統計の処置は J-R70-14 の形式と実行値の受け渡しまでである。既定 lib 全件と作業末の work は依頼どおり取りまとめが別機で行う。

O148・O153・O163 のうち、実行の四上限、入口設定の有無と CLI 優先、test の複数入口を局所で照合した。F8 の前後差は上の退行試験で確認した。Lean の全比較、実行前の表示、候補の受け入れを済ませたとは扱わない。

| 残る工程 | 担当 | 見込み |
|---|---|---|
| `run` の実行前確認に、VM に渡す `ExecutionLimits` と `RunInput.path_env` を使う。S19 の照合を済ませてから報告し、報告の書き込みに失敗した場合は実行しない。 | R70.21 | 計画の能動時間 45〜60 分 |
| test/doc の実行前確認と集計。既存の全対象の許可の先行照合を保ち、対象の指定番号・元の実ファイルの位置・実行に渡した上限と起点を使う。 | R70.22 | 計画の能動時間 45〜60 分 |
| 既定 lib 全件、関係する統合、lint、整形、生成物の work と、通信を使う試験の確認。群 D の独立レビュー、処置、short、段末の受け入れ。 | 取りまとめ・レビュー担当・設計者 | work は前の単位の参考値で 5〜18 分。short は二版をビルド済みなら 15 分以内。他は不明 |
