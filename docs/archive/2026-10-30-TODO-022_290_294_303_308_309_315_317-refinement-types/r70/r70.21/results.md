# R70.21 の結果

基準 B_WORK は `384aca783961e29b1c8e21ff1cf7eff01a99635b`。ブランチ `m014/r70.21` の開始時に差分はなかった。Git の書き込み操作は行っていない。

## 変更と署名

| ファイル | 対応と変更 |
|---|---|
| `src/cli/mod.rs` | S25。公開の `PreflightFormat` と S14 の `Options.preflight` を追加した。run のパスより前で `--preflight=text\|json` を一度だけ受理する。check では使用法の誤りとし、run のパスより後の引数はスクリプトへ渡す。main の許可の照合を保ち、確認を指定したときだけ検査のスレッドで契約の字面と元位置を描画する。 |
| `src/cli/check_report.rs` | S21・S23〜S24・S26。宣言原子の正規名・字面・範囲・出どころを非実行の検査報告と共用する。check は従来の `observed`、実行前の確認は `fixed` を加える。check の形式・版・使用法の誤りの形は変更していない。上限と証明の会計は同じ欄の組み立てを使う。 |
| `src/cli/effect_limit.rs` | S26。許可の照合に使った ID の集合から正規名を出す。照合の判定、E0512 の符号と主位置は変えていない。 |
| `src/cli/preflight.rs`（新規） | S25〜S27。共通の報告欄から text と `runPreflight` 版 1 の JSON 一行を描画する。固定した起点とその出どころ、宣言上限、選択済みの上限、証明の会計を示す。 |
| `src/cli/mod.rs` の試験、`tests/cli_process.rs` | CLI の実行・診断・書き込み失敗を照合する。 |

表のソースと試験のパスは `crates/benitoite/` からの相対パスである。S03〜S08・S20 の名前・型・公開範囲・構成子・欄を変えていない。VM・ヒープ・値の保持、入口の選択、設定と依存の読み込み、診断コード表にも変更はない。

群 A の L1 の指摘に対し、実行入口の `CheckRequest` が .20 の `WasmOptions::overrides` で作った四つの明示指定を受け取ることを確認した。読込みと検査を通って選ばれた一組の `ExecutionLimits` を `execute_script` で一度取り出し、その参照を報告、`execution_vm_config`、WASM 実行の設定に渡す。上限を報告のために選び直さず、CLI 優先を失っていないことを出どころと数値の両方で確かめた。

起点は `run_input_registered` が固定した `RunInput.path_env` を使う。許可の照合、コンパイル、入力の準備、S19 の照合が成功したあとに報告を書き、書き込みと flush に成功してから実行する。報告時点の `executed: false` は後の実行の成功を表さない。確認の待ちは設けない。確認の書き込みまたは flush が失敗した場合は終了 1 とし、VM を呼ばない。

## テストの作成時の関門

持ち主の境界は CLI の入口から実行と出力までである。既存の標準入出力の捕捉と一時ディレクトリを用い、検査・コード生成・VM を置き換えていない。閉じたパイプの試験は実プロセスを起動する。本番にテストのためだけの公開範囲、フラグ、差し込み口は加えていない。

| 試験 | 守る観測と失敗する退行 | 既存試験で届かない理由 |
|---|---|---|
| `run_preflight_matches_checked_limits_and_fixed_bases` | 無指定なら通常の出力と警告一件だけを出す。指定すると報告は標準エラー出力で警告とスクリプトの出力の間にあり、main は実行される。JSON 一行の形式と check との上限・会計・宣言原子の照合、CLI で上書きしたメモリと固定した起点、秘密の値の非出力、明示空を確認する。E0512・R0302・W0406 の deny の場合は無指定時と同一の診断と終了状態で、報告と実行の印がない。root と cwd が一致しても W0406 は警告のまま残る。 | .19 の起点の試験と既存の W0406 の試験は実行・診断を確認するが、確認の内容、既存出力との順序、拒否時の確認の非出力を検査しない。 |
| `run_preflight_option_scope_and_passthrough` | 値の省略・不正値・重複を拒否する。check の `usageError` を従来の JSON に収め、パスの後ではスクリプトの引数として扱う。 | 既存試験が検査するオプションの適用範囲と引数の境界に `--preflight` はなかった。 |
| `limits_and_bases_reach_run_test_and_doc` の run の行 | 低い設定上限で報告を出した後、同じ四上限で R0901・R0904・R0905 が出る。単体指定と高い CLI 指定の対照は成功のまま。確認だけが別の上限を報告する退行を捕まえる。 | .20 の行は実際の制限を検査したが、報告の値との突き合わせはなかった。同じ入力と実行を使うため、新しい試験に複製せず既存の行を拡張した。 |
| `run_preflight_write_failure_does_not_execute_main` | 読み手を閉じたパイプを標準エラー出力へ渡す。確認なしでは main が成功し、text と JSON では終了 1 で実行の印がない。出力失敗を無視して実行する退行を捕まえる。 | check の出力失敗の試験には実行されうる main がなく、捕捉した通常の出力では OS の書き込みの失敗を観測できない。 |

基準版に最初の試験を適用し、無指定の対照が通ったあと `--preflight=json` が未知のオプションとして終了 2 になることを確認した。書き込み失敗の試験では、書き込み結果を捨てる変更を一時的に加えると、text の行で終了 0 と `ran` が出て失敗した。その変更は戻した。試験の削除、無効化、本番の差し込み口の追加はない。行差分は本番 373 行追加・30 行削除、試験 328 行追加・7 行削除である。

## 省略と不変条件

- 新しく加えた本番コードに `unwrap_or`・`=> true`・`continue`・`filter_map`・`unwrap`・`expect`・添字・数値の `as` はない。既存の引数解析や診断の表示にあるこれらの処理を、新しい報告へ流用して失敗を落とすこともしていない。許可の表示で ID が正規名に対応しなければ内部エラーとなる。宣言の位置・字面・範囲を描画できない場合にも内部エラーを返す。
- 報告対象は宣言上限である。重複する効果名は一件にするが、範囲の異なる原子と各原子の出どころは省略しない。絶対形・Top 等は固定し直す起点がないので `fixed: null` とする。起点付きの原子の固定値は幹の絶対パスであり、範囲の種類は `scope`、元字面は `written` に残す。S19 に必要な起点がなければ R0302、S19 の照合後に必要な固定値が欠けていれば内部エラーで止める。
- `homeEnvironment` と null は HOME を取得できなかった場合であり、work・tmp・secrets の未登録とは区別する。秘密の登録は解決済み一覧の件数だけを読む。未指定は `notRegistered` と null、明示空は `commandLine` と 0 とする。パスの一覧を描画する処理へ渡さない。`requested` と `entry` は既存 CLI と同じパスの表示であり、固定した起点は別途 `PathEnv` の検証済みの要素から作る。
- 四上限・契約・証明の会計が成功した検査から得られない場合は、既定値・空の報告で置き換えず内部エラーとする。無指定なら表示のための契約と起点の描画を行わない。実行前の診断・事後の実行結果は確認の JSON に混ぜない。

## 局所の検査

macOS arm64、Cargo・Rust 1.98.1、既定の機能。基準版での試行はローカルにある依存でビルドでき、最終検査は `CARGO_NET_OFFLINE=true` で実行した。時間はコマンドの外側の実時間である。最大常駐量は未取得（計画上の非採取）。

| コマンド | 終了と結果 | 外側の実時間 |
|---|---|---:|
| `git rev-parse HEAD`、`git branch --show-current`、`git status --short` | 各 0。指定の基準と枝に一致。開始時に差分なし。 | 各 1 秒未満 |
| `cargo test -p benitoite --lib run_preflight_matches_checked_limits_and_fixed_bases`（基準版） | 101。無指定の対照は成功し、明示した `--preflight=json` が未知のオプションで 1 件失敗した。 | 91.35 秒 |
| `cargo test -p benitoite --lib run_preflight`（実装直後） | 0。主試験と引数の試験の 2 件成功。 | 36.69 秒 |
| `cargo test -p benitoite --test cli_process run_preflight_write_failure_does_not_execute_main`（書き込みの失敗を無視する変更を加えた対照） | 101。閉じたパイプでも終了 0 と `ran` が出て 1 件失敗した。 | 27.51 秒 |
| `cargo test -p benitoite --lib cli::`（最終状態） | 0。新規の試験と .20 の上限の表を含む 98 件成功。 | 21.55 秒 |
| `cargo test -p benitoite --test cli_process run_preflight_write_failure_does_not_execute_main`（最終状態） | 0。書き込みの実プロセス試験 1 件成功。 | 8.30 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットをビルドした。 | 30.43 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットを警告なしで検査した。 | 38.11 秒 |
| `cargo fmt --all`、`cargo fmt --all -- --check` | いずれも 0。整形済みで差分なし。 | 4.08 秒、4.38 秒 |
| `cargo run -p benitoite --example gen_skill`、次いで `git --no-optional-locks status --short --branch --untracked-files=all` | いずれも 0。68 ファイルを書き出し、診断の参照文書と同梱の生成物に差分なし。 | 0.56 秒、0.63 秒 |
| 実 CLI で `run main.bnt` と `run --preflight=json --tmp=… .`・`run --preflight=json --tmp=… main.bnt`（HOME を除いた環境） | 各 0。無指定時の無出力、入口の形に応じた root の出どころ、HOME の取得不能、tmp の登録、work と secrets の未登録を照合した。 | 計 0.17 秒 |

統合試験は指定の 11 ターゲットに、[検査の .21 行](../checks.md)の `scoped_calls` を加えた。既知の通信制約で失敗しても残りを実行するよう `--no-fail-fast` を指定した。

```sh
cargo test -p benitoite --test cli_process --test test_command --test package_command \
  --test reference_examples --test skill_examples --test declarations --test desugar_export \
  --test coverage_export --test golden --test spec_examples --test skill_docs --test scoped_calls \
  --no-fail-fast
```

終了 101、実時間 189.13 秒。通常の 387 件を実行し、385 件成功した。既存の ignored は 6 件。出力は 45,106 バイト、SHA-256 は `b3df8ff132edfc18db48fe1b5c6823687598b482bf7ccaa2a93d04f599640376`。

| 統合ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 70 | 0 | 0 |
| `coverage_export` | 5 | 0 | 1 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 108 | 0 | 4 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `scoped_calls` | 69 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 56 | 0 | 0 |
| 合計 | 385 | 2 | 6 |

失敗は [R70.20 の記録](../r70.20/results.md#局所の検査)と同じ通信制約によるもので、いずれも `Operation not permitted (os error 1)` であった。試験の入力と期待を変えていない。

- `golden::golden_suite` は 940 ケースを実行した。参照インタプリタとの差分 296 件と検査時コア IR 83 件は一致した。不一致の入力は Direct・Request とも `testdata/network/` の次の 10 本に限られた。`address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`。
- `skill_examples::code_examples_in_hand_written_documents_behave_as_written` は `skill/references/idioms.md:505` の `Http.listen` の例だけが失敗した。

最終の `git diff --check` と `git --no-optional-locks status --short --branch --untracked-files=all` はいずれも終了 0（各 1 秒未満）。差分は変更表の Rust 5 ファイルと本記録に限られ、同梱の生成物に差分はない。一コマンドの 20 分制限に達したものはない。

## 計画との差と申し送り

診断コード表は変更せず、既存の使い方の誤りと実行前の診断を使った。依頼どおり `gen_skill` を実行して生成物を照合した。設計書への段末の反映、既定 lib 全件と作業末の work はこの単位の担当に含めていない。

.21 で確かめたのは、O082・O083 の固定した起点と実行順、O110 の通常と deny の対照、O115・O149 の run の報告と CLI の許可、O152・O153 の run の証明の会計と四上限である。依存を含む根の照合（O095）の残り、test/doc、入口の全対照、候補での確認は、[義務の表](../obligations.md)に従って後段で確認する。

| 残る工程 | 担当 | 見込み |
|---|---|---|
| 実行する test/doc で確認を出す。元の入口と例の位置を使い、全対象の許可の先行照合を保つ。 `render_contract` で各契約を準備し、`preflight::Target` の対象種別を増やして `Preflight` を共用する。対象ごとに S19 の照合を済ませ、実行へ渡す上限と起点で出力する。 | R70.22 の担当 | 計画の能動時間 45〜60 分 |
| 既定 lib 全件・統合試験・lint・整形と通信を使う試験の確認。群 D の独立レビューと処置、short、段末の受け入れ。 | 取りまとめ・レビュー担当・設計者 | work は前単位の参考値 5〜18 分。両版をビルド済みの short は 15 分以内。通信試験・レビュー・処置・受け入れは不明 |
