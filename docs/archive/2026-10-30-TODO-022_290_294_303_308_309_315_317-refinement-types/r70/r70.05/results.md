# R70.05 の結果

作業枝は `m014/r70.05`、B_WORK は `4a656ff9c6b2eddd24b9f78cb6d2f1d8e6e582bd`。開始時に枝・基準が一致し、作業木に差分がないことを確認した。git の書き込み操作は行っていない。

設定の読み込みが成功したときだけ上限を解決する。検査報告は解決した実行上限を表示し、型検査で拒否した場合も保持する。設定が不正な場合は元の診断を返し、上限を未解決として扱う。**適用は未接続**。証明の予算も解決するが、型検査・VM・外部実行には渡していない。報告の `limits` は選択を示す。`proofSteps` は引き続き従来の型検査が実際に使った上限と会計を示す。

## 変更と署名

| ファイル（`crates/benitoite/` から） | 対応と変更 |
|---|---|
| `src/pipeline.rs` | S06 の検証済み設定を S08 の `resolve_limits` に渡し、S07 の `ExecutionLimits` と `ProofLimits` を得る。実行四上限と入口の証明上限は CLI、入口設定、既定の順。依存の証明上限は自身の設定、CLI、既定の順。依存から来た本体と設定の対応はモジュール ID で保持する。S11 の `CheckRequest` と `CheckResult.limits` を追加し、読み込みに成功した時点で結果に値を置く |
| `src/cli/check_report.rs` | S21/S23 の `limits_value(&ExecutionLimits)` は型付きの選択結果だけを JSON にする。R60 と同じ四鍵、字面・バイト数・燃料の整数を保つ。`EffectiveLimits` と `for_test_check` は削除した。使用法の誤りには従来どおり `limits` を置かない |
| `src/cli/mod.rs` | 既存の明示 `--max-call-stack` の字面と検証済みバイト数を `CheckRequest` に渡す。段の外へ返す検査結果に `limits` を残す。CLI で受け付ける引数と VM の設定は変更していない |
| `src/cli/tools/test_runner/{mod,check_report,docs/prepare}.rs` | S11 の呼び出しに追随する。S22/S23 の版 1 では各 Target の検査結果だけから上限を出し、未解決なら null。版 2 での `contracts`・`proofSteps`・`limits` の省略は維持する |
| `src/pipeline/declarations.rs` | 宣言だけを集める入口の内部結果を S11 の欄追加に合わせる。この入口は上限を解決せず `None` とする |
| `tests/cli_process/{limit_reports,test_reports}.rs`・`tests/test_command.rs` | R60 の実 CLI 報告の期待を拡張した。入口・依存の不正設定の診断と主位置、読み込み失敗と型検査の拒否、字面と同値の出どころ、中断による未着手、版 2 の省略を照合する |

S03〜S07・S20 の既存の署名、型、公開範囲、構成子、欄は変更していない。S08 の所有者別検索は .13 の担当である。S24 の証明会計は変更していない。S25〜S27 の実行前確認は、S23 と同じ `ExecutionLimits` を受け取り、JSON では `limits_value` を使う。text もその値の字面・バイト数・燃料・出どころを読み、選び直さない。実行前確認を発行する CLI・起点・描画は .18〜.22 の担当であり、この単位では発行しない。

## 群 A の選択例

入力 `main.bnt` は次のとおりである。

```bnt
function main() -> Unit
  ()
end function
```

その隣の `package.bnt` に次を書く。

```bnt
limits
  proof-steps "1"
  max-call-stack "512MiB"
  wasm-memory "67108864"
  wasm-fuel "10000000"
end limits
```

このディレクトリで `benitoite check --report=json --max-call-stack=1048576KiB .` を実行した。`status` は `ok`、`executed` は false、報告全体と Target の `limits` は次の同じ値であった。

```json
{
  "maxCallStack": {"value": "1048576KiB", "bytes": 1073741824, "source": "commandLine"},
  "wasmMemory": {"value": "67108864", "bytes": 67108864, "source": "entryPackage"},
  "wasmFuel": {"value": 10000000, "source": "entryPackage"},
  "wasmTransfer": {"value": "256MiB", "bytes": 268435456, "source": "default"}
}
```

スタックとメモリの選択値は既定と同じバイト数だが、出どころと字面は異なる。入口の証明上限の選択は 1・`EntryPackage` である。適用は未接続なので、この CLI の `proofSteps.limit` は従来どおり 100,000・`default` を示す。この実例は `runPreflight` の出力でも、実行時の上限を確認した結果でもない。

## テストの作成時の関門

| 持ち主と試験 | 守る観測と捕まえる退行 | 既存の試験で届かなかった理由 |
|---|---|---|
| S08 の `pipeline::tests::resolved_limits_preserve_source_when_values_are_equal` | 実ローダで読み込んだ同名の依存二つを設定 ID で区別する。依存の明示値は CLI と同値でも依存由来、空設定は CLI 又は既定由来。入口の設定を依存に継承しない。スタック・燃料が既定と同値でも、明示 CLI を既定として扱わない | ローダは候補と所有者までしか作らず、型検査へ未接続の選択結果を CLI からは観測できない |
| `limit_reports::limits_report_command_line_values_and_defaults` | R60 の無指定・明示 CLI の JSON を維持し、設定を加えた行でサイズの字面、バイト数、燃料、出どころを確かめる。設定が有効なら型検査の拒否後も `limits` を保持する。未接続の証明上限は実測の欄に出さない | 既存行は設定の入力がなく、設定を既定化しても、拒否後に選択済み値を捨てても通った |
| `limit_reports::command_line_limit_does_not_mask_invalid_project_settings` | E0930 と E0931 の診断全体・主位置・終了 2 を従来の診断出力と照合し、報告全体と Target の両方で `limits` と `proofSteps` が null であることを確かめる | 従来は診断ストリームだけを検査しており、報告側が CLI や既定値で不正設定の結果を補っても捕まらなかった |
| `test_check_reports_carry_contracts_and_limits_only_in_version_one`、`check_report_keeps_completed_and_unstarted_targets_on_interrupt` | 型検査に進んだ入口と、構文の失敗または中断で読み込みを完了しなかった入口を区別する。未解決値を一律の既定へ戻すと失敗する。doc 版 2 の欄省略は既存の対照で確認する | main の報告では test の Target への取り違えを捕まえない。既存の test の期待は未解決の入口も既定値としていた |

基準版の CLI 転記を変えずに、上の報告の変更箇所が意図した理由で失敗することを確認した。新設した S08 の境界は基準版にないので、その試験では同値の明示 CLI の出どころだけを一時的に `Default` へ変え、値と字面が一致したまま、出どころの比較が失敗することを確認した。変更を戻して同じ試験を通した。入力の準備には実ローダと既存のメモリファイルシステム、または実 CLI と一時ディレクトリを使い、本番に試験専用の公開範囲・フラグ・処理の差し込み口を設けていない。テストの削除はない。Rust の本番は 297 行追加・169 行削除、テストは 160 行追加・11 行削除である。

## 省略と不変条件

| 差分で確かめた箇所 | 分類と扱い |
|---|---|
| `resolve_limits` の `None` と優先順 | 入力は S03/S04 で検証済みである。各 `None` は指定がない鍵であり、無効な文字列ではない。ローダのエラーがある間は解決を呼ばず、診断をそのまま返す。ロード成功時の依存の所有者欠落・設定 ID 欠落は既存ローダの内部診断で捕まえる |
| `execution_override` の `(Some(value), _)` | 下位の候補はすでに検証済みであり、優先が低いだけなので選ばない。値が等しくても選んだ候補の出どころを保持する |
| 依存の実行上限 | 選択の入力に依存の実行四鍵を含めない。依存に置いた四鍵は S03 の E0931 で拒否するので、有効値を捨てて通す形ではない |
| `size_text` の整数の表示 | 既定サイズに従来の整除の規則を使い、割り切れる単位がないときは同じ数を十進で表示する。指定の解析結果・元の字面の補正には使わない |
| `prepare_script` のスタック指定 | 字面の `None` は未指定、`Some` なら既に解析したバイト数を使う。明示指定に 0 が組み合わされた場合は処理系の不具合として扱う。文字列を解析し直したり、0 を既定として扱ったりしない |
| `limits.as_ref().map_or(Value::Null, limits_value)` | 検査結果の `None` は解決未実施、`Some` は選択済みである。報告で既定値・出どころを再生成しない。失敗や中断の状態と診断は別の欄に残す。doc 版 2 の省略はバージョンの契約である |
| `_proof_attempts` と `ProofLimits` の分解 | 型検査への接続前なので、記録要求と選択した証明上限を型検査や会計に反映しない。設定の誤りを捨てる分岐ではない。型検査が実際に返した篩の会計と診断は保持する |
| test の Target の JSON | オブジェクトでない値を組み立てた場合は内部の不変条件違反を返す。既存の版に必要な欄を添字で追加したり、変換の失敗を省略したりしない |
| 宣言の収集・panic とスレッド起動失敗・test の未着手 | 解決結果を持たない構築箇所で明示的に `limits: None` とする。宣言収集は選択しない。失敗は既存の内部診断、中断は既存の状態で区別する |

新たな `unwrap_or`・`=> true`・`continue`・`filter_map`、本番の `unwrap`・`expect`・数値の `as` はない。未確定の効果を表す既存の `unwrap_or(Value::Null)`、未着手の状態を全体の中止理由で示す `unwrap_or(context.status)`、doc のソース ID を集める `filter_map` は変更していない。診断コード表、`.diag.json`、言語仕様と Lean は変更していない。

## 検査

Cargo は既定の機能を使い、依存はローカルのキャッシュから取得した（`CARGO_NET_OFFLINE=true`）。表の時間はコマンドの外側の時間である。各コマンドの上限は 20 分で、上限に達したものはない。最大常駐量は未取得（計画上の非採取）。

| コマンド | 終了・結果 | 外側の時間 |
|---|---|---:|
| `cargo test -p benitoite --test cli_process report -- --nocapture`（基準版の処理系） | 101。32 件成功、3 件は意図した失敗。入口設定が反映されず、不正設定と構文失敗にも上限が出た | 88.51 秒 |
| `cargo test -p benitoite --test test_command check_report_keeps_completed_and_unstarted_targets_on_interrupt`（基準版の処理系） | 101。未着手の Target が `null` でなく既定値を報告した | 2.11 秒 |
| `cargo test -p benitoite --lib resolved_limits_preserve_source_when_values_are_equal` | 0。1 件成功。一時的に出どころだけを既定へ変えた版は 101 で、字面とバイト数は一致し出どころだけが不一致。変更を戻した後と最終のビルド後にも 1 件成功 | 48.12 秒、14.73 秒、14.37 秒、1.38 秒 |
| `cargo test -p benitoite --lib cli::check_report::tests` | 0。既存の会計の表示 1 件成功。既定 lib 全件は実行していない | 8.65 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットをビルドした。lint の修正後にも通した | 62.39 秒、38.84 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 初回 101。Target の JSON の欄追加に添字を使ったため 6 箇所で拒否。JSON オブジェクトを取り出して `insert` で加える形に直した後は 0 | 42.14 秒、38.13 秒 |
| `cargo fmt --all -- --check` | 0。初回と lint の修正後ともに整形差分なし | 4.43 秒、17.01 秒 |
| `cargo run -p benitoite --example gen_skill`、続けて `git status --short --branch --untracked-files=all` | ともに 0。診断・文法・標準ライブラリの参照文書と埋め込みのコードを再生成し、生成物の差分がないことを確認した | 0.56 秒、1.66 秒 |
| `cargo test -p benitoite --test cli_process --test test_command --test golden --test spec_examples --test skill_docs --test desugar_export -- --list` | 0。6 ターゲットを列挙し、下表の実行済み・既存 ignored の合計と一致した | 11.41 秒 |
| `cargo test -p benitoite --test cli_process --test test_command --test golden --test spec_examples --test skill_docs --test desugar_export --no-fail-fast` | 101。6 ターゲットをすべて実行した。失敗はゴールデンの既知の通信 10 ケースだけ | 191.24 秒 |
| `cargo test -p benitoite --test cli_process --test test_command --no-fail-fast`（lint 修正後） | 0。JSON の組み立てを直したため両ターゲットを再実行し、63 件と 52 件が成功した | 49.98 秒 |
| `BENITOITE_GOLDEN_FILTER=packages/ cargo test -p benitoite --test golden golden_suite -- --nocapture` | 0。50 ケースに不一致なし。参照インタプリタとの比較 17 件、検査時コア IR 7 件が一致し、整形の性質 49 件を検査した | 24.08 秒 |
| `formal/tests/test_range_sources.py` の `check_reports` を Python の `runpy.run_path` で呼び、`target/debug/benitoite` と一時出力先を渡す（lint 修正後） | 0。`report-expected.json` の独立期待 26 入力・50 コマンドと照合した。Lean は呼んでいない | 5.41 秒 |
| 群 A の一時 project で `benitoite check --report=json --max-call-stack=1048576KiB .`（lint 修正後） | 0。上の例の `limits` と `proofSteps.limit` を確認した。標準エラー出力なし | 0.19 秒 |
| `git status --short --branch --untracked-files=all`、`git diff --check` | ともに 0。差分は表に挙げた Rust 10 ファイルと本記録だけで、空白の誤りはない | 1.39 秒、1.28 秒 |

| 統合ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 63 | 0 | 0 |
| `desugar_export` | 107 | 0 | 4 |
| `golden` | 1 | 1 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 52 | 0 | 0 |

ゴールデンは 940 ケース中、既知の通信 10 ケースだけが不一致であった。参照インタプリタとの比較 296 件と、検査時コア IR 83 件が一致し、整形の性質を 755 件で検査した。不一致は `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` である。Direct・Request とも `Operation not permitted (os error 1)` で失敗し、[基準版までの記録](../r70.04/results.md#検査)の入力名と一致した。期待も実行対象も変更していない。既知の `runtime::io::http::tests` の 6 件は局所の対象外であり、実行していない。統合実行の出力は 32,051 バイト、SHA-256 は `d5b0832141bdb239f6d317797326d2a2edfeb704a35aa2e12883d1bd489eb805` である。

## 群 A から後続へ渡す接続

| 接続 | 現時点の持ち主と残りの担当 |
|---|---|
| 入口の方式と設定 | `EntrySpec` は .04 が元の形と根を保持した。.05 は検証済みの `LoadOutput.limits` を使う。.06 が単体と project の設定・依存の読み込みを分け、.07〜.11 が収集・編集・doc・メモリ・交換の読者を移行する |
| CLI の指定と型検査への適用 | .05 の `CheckRequest` が既存の CLI のスタック上限を受ける。新しい証明上限の CLI は .12、`proof_limit_for_module` と本文の所有者・関数属性・問い合わせへの接続は .13。標準の本体と固定の構築予算は .13/.14 が区別する |
| 証明の会計と非実行の報告 | .05 は選択済みの実行上限と未解決の区別を S21〜S23 の既存報告につないだ。.15 が試行の計上、.16 が main の証明会計と入口の任意欄、.17 が test の指定・doc への受け渡しと入口の任意欄、異なる設定を持つ Target の最終照合を行う |
| 実行上限と実行前確認 | .20 が選択済みの四上限を VM・WASM・test/doc に適用する。run の WASM 引数にはこの単位では字面を足していない。実行時に固定する起点は .18/.19、同じ上限を使う main と test/doc の text/JSON の発行は .21/.22、実 CLI の入口の対照は .23 |
| 取り込みと公開 | 取りまとめが統合の枝で .05 の work（既定 lib 全件、`cli_process`・`test_command`・`desugar_export`、lint 等）を実行し、群 A の独立レビューを Claude に依頼し、処置と short を行う。群の work では上の選択例に対応する実 CLI の試験も確認する。J-R70-13 に従い、.13/.20 の適用と段末の照合が済むまで `san_benito` へ入れない。利用者向け文書の追随は D10、候補と配布の確認は V10 |

### 起動時の承認事項と残る判断

| 事項 | 状態と扱い |
|---|---|
| U08/U09 | 2026-10-30 に承認済み。判定に別の内部上限を足さない。依存の証明は自身の設定を優先し、未指定なら CLI または既定。依存の入口限定鍵は拒否する |
| J-R70-1・2・4〜15 | 独立レビューの処置後、2026-11-27 に推す案で起動を承認済み。構文・診断（1・2）、CLI・起点・実行前確認・証明会計（4〜7）、測定入力とレビュー（8・9）、埋込み API・既存の比較入力・WASM 測定の入口（10〜12）、統合の枝のみへの取り込み（13）、統計の混合と報告の入口の任意欄（14・15）を再び未決として扱わない。3 は D47〜D52 で既決のため欠番 |
| U04 | 最終の既定値は未承認である。取りまとめが承認済みの採集方針で実スクリプトの候補と提供時期を確認し、.24 の短い試行で見積もった測定を設計者が了承してから本測定を行う。.25 は測定後に承認された場合だけ値を変える |
| 署名・判定・期待の変更 | 指定した署名や公開範囲の変更が必要なら止め、取りまとめの再指定を待つ。予定外に受理・拒否・診断の符号や主位置・終了が変われば、入力と影響を示して設計者の承認を得る。形式化の規則を変える必要が出た場合も、承認と Lean 先行の手順へ戻る |

根拠は [R70 の起動条件と設計者の決定](../detail.md)、[設計者の決定](../../README.md#設計者の決定)、[単位の割り当て](../units.md)、[検査の割り当て](../checks.md) である。この単位では新しい設計判断を求めていない。

## 義務と計画との差

O148 は、実行四上限の選択と不正な依存設定の診断まで確認した。実行の強制は .20 と V10 に残る。O150/O151 の局所証拠は同値時の出どころと依存の選択であり、関数・依存の実際の適用と報告は .13/.16 に残る。O153 の証拠は上の実 CLI と、型検査で拒否しても上限を保持する test/check の版 1 である。異なる設定を持つ test Target、強制と実行前確認は .17/.20/.21 に残る。F5 は固定期待の報告側だけを局所で確認し、Lean との全比較を済ませたとは扱わない。

実装範囲の変更はない。S11 の呼び出しと結果の構築、S23 の旧 `for_test_check` の廃止に必要な呼び出し元も編集した。局所の統合対象には検査表の .05 行の `desugar_export` を加えた。通信の制約があるゴールデンの後も残りのターゲットを実行するため `--no-fail-fast` を付けた。既定 lib 全件と作業末の work は指定どおり取りまとめが別機で行う。

| 群 A の残り | 担当 | 見込み |
|---|---|---|
| 統合枝への取り込みと、既定 lib 全件・関連統合・lint・書式・生成物の work。Rust の接続と実 CLI の最初の例も照合 | 取りまとめ、別機 | work は計画上 5〜18 分の参考値。取り込みは不明 |
| 群 A の独立レビューと指摘の処置確認 | Claude と取りまとめ | 不明 |
| 群 A の版どうしの short | 取りまとめ、m4macmini | 二版をビルド済みなら 15 分以内の見込み |
| 群 B の起動、および段末の適用・検査・レビュー後の受け入れ | 取りまとめと設計者 | 不明 |

## 取りまとめの作業末の検査

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 作業末の work（mpgz690edgew、`2656c3362`） | `bash scripts/check.sh --level work --base 4a656ff9c6b2eddd24b9f78cb6d2f1d8e6e582bd` | 0（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally。試験は計 2,892 件成功、失敗 0） | 882 秒 |
