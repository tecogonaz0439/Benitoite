# R60.20 の結果（試験・台本・道具の作業 ID、TODO-317）

基準 B_WORK は `ca40388f3e5dc0f98eb08871aabc5673432689d2` である。[単位の定義](../units.md)と[詳細の第3.4節](../detail.md#34-作業の-id-の残りtodo-317)に従い、56 ファイルの 458 行にあった作業・レビュー・義務・判断の番号と改造文書の節への参照を置き換えた。同じ検索と除外を適用した編集後の対象は 0 行である。試験の名前、ファイル名、台本の引数、試験入力と期待値、受理と拒否の判定・照合は変えていない。

## 検索と除外

`git ls-tree -r --name-only "$B_WORK" -- crates/benitoite/tests scripts tools <formal の対象>` でファイルを列挙した。基準は `git show "$B_WORK:<パス>"`、編集後は作業木の同じファイルを読んだ。R60.19 の記録（`1b1de054a`）の正規表現を変更せず OR で結び、一行ずつ照合した。同じ行で複数の形が一致しても一行と数えた。`formal/` の Lean は指定された申し送りと追加で見つかったラベルに限り、`IO.println`・`#guard`・`#list_literal_result` の出力とラベルを調べた。

別に拾ったのは、`refinement_domains.rs` と Lean の表示用ラベルの旧レビューの探りの番号（`b16`・`c03`・`q01` など）、`desugar_export.rs` の短縮した `.15L`、比較の実施回や所見を指す `F-CONN` などの記号である。Lean の定義を参照する識別子（例は `ListLiteralEntryExamples` の `q01`）は表示用ラベルと区別した。

| 範囲 | 基準の対象行 | ファイル | 編集後の対象行 |
|---|---:|---:|---:|
| `crates/benitoite/tests/` | 371 | 32 | 0 |
| `formal/` | 35 | 9 | 0 |
| `scripts/` | 20 | 2 | 0 |
| `tools/` | 32 | 13 | 0 |
| 合計 | 458 | 56 | 0 |

除外前の一致は基準 906 行・98 ファイル、編集後 454 行・60 ファイルである。この数は測定記録を除いた後、次の誤検出を除く前の値である。

- `tools/bench/results/`、`tools/syntax-measure/results/`、`tools/skill-eval/results/` は測定時の記録なので検索・変更の対象としない。凍結した構文基準の出典と実在する保管場所のパスは、作業 ID で本文の根拠を代用する参照ではない。README の保管場所の案内は、リンク先を変えず表示名を内容に置き換えた。
- `P1` と `P1-scoped` は処理系の受理と Lean の受理との包含を照合する現行の性質を指す（設計書 07-04「証明する性質」「道具と置き場所」）。`V00`〜`V15` と `T01`〜`T15` は構文の測定が受け取る案・課題の識別子である。`V4`・`V6` は IP の構成子、`D16`・`F32` などは WIT のフラグや数値の型名である。`T13`、`A2`、`%G0`、`\u{E000}`、`.25m` は型・符号化・リテラルの検査入力である。診断の区分 `E01`・`E02`、`noqa` の符号、CSV の用紙名も作業 ID ではない。
- `results.md` のうち台本が読む実行結果のファイル名、`formal/reviews/*` など検査方針と移行器のパス条件や、その自己検査の架空のパスは変えていない。一般名詞の「改造の」や、ソースから切り出した「単位」の説明も具体的な実装計画を指さない。元の testdata のファイル名に含まれる番号は、manifest と同じ名前を読む契約の一部である。

## ファイルごとの件数

「対象行」は基準で真に該当した行である。追加・削除には、根拠を言い直すために編集した前後の行も含む。

| ファイル | 対象行 | 追加行 | 削除行 |
|---|---:|---:|---:|
| `crates/benitoite/tests/coverage_export.rs` | 1 | 1 | 1 |
| `crates/benitoite/tests/declarations.rs` | 2 | 2 | 2 |
| `crates/benitoite/tests/desugar_export.rs` | 7 | 7 | 7 |
| `crates/benitoite/tests/desugar_export/batch5.rs` | 1 | 1 | 1 |
| `crates/benitoite/tests/desugar_export/builtins.rs` | 1 | 1 | 1 |
| `crates/benitoite/tests/desugar_export/check_at.py` | 2 | 2 | 2 |
| `crates/benitoite/tests/desugar_export/check_batch3.py` | 1 | 1 | 1 |
| `crates/benitoite/tests/desugar_export/check_failure.py` | 1 | 1 | 1 |
| `crates/benitoite/tests/desugar_export/check_named.py` | 2 | 2 | 3 |
| `crates/benitoite/tests/desugar_export/exchange.rs` | 3 | 3 | 3 |
| `crates/benitoite/tests/desugar_export/interval.rs` | 3 | 3 | 3 |
| `crates/benitoite/tests/desugar_export/interval/README.md` | 4 | 4 | 4 |
| `crates/benitoite/tests/desugar_export/interval/check-manifest.py` | 1 | 1 | 1 |
| `crates/benitoite/tests/desugar_export/interval/prepare-range.py` | 2 | 2 | 2 |
| `crates/benitoite/tests/desugar_export/interval/range-expectations.json` | 1 | 1 | 1 |
| `crates/benitoite/tests/desugar_export/interval/source.rs` | 1 | 1 | 1 |
| `crates/benitoite/tests/desugar_export/proof_queries.rs` | 2 | 2 | 2 |
| `crates/benitoite/tests/desugar_export/result_annotations.rs` | 1 | 1 | 1 |
| `crates/benitoite/tests/desugar_export/scope_tables.rs` | 1 | 1 | 1 |
| `crates/benitoite/tests/l21_json.rs` | 2 | 2 | 2 |
| `crates/benitoite/tests/open_062.rs` | 10 | 10 | 10 |
| `crates/benitoite/tests/open_062_http.rs` | 5 | 5 | 5 |
| `crates/benitoite/tests/property_library.rs` | 10 | 11 | 12 |
| `crates/benitoite/tests/random_programs/generator.rs` | 8 | 8 | 8 |
| `crates/benitoite/tests/refinement_domains.rs` | 250 | 261 | 271 |
| `crates/benitoite/tests/scope_annotations.rs` | 1 | 1 | 1 |
| `crates/benitoite/tests/scoped_calls.rs` | 1 | 1 | 1 |
| `crates/benitoite/tests/scoped_calls/at.rs` | 5 | 5 | 5 |
| `crates/benitoite/tests/scoped_calls/at_instantiation.rs` | 1 | 1 | 1 |
| `crates/benitoite/tests/scoped_calls/file_io.rs` | 26 | 26 | 26 |
| `crates/benitoite/tests/scoped_calls/http_io.rs` | 6 | 6 | 6 |
| `crates/benitoite/tests/vm_handlers.rs` | 9 | 9 | 9 |
| `formal/Benitoite/Release/Refinement/Surface/ExpectedBranchEntryExamples.lean` | 7 | 7 | 7 |
| `formal/Benitoite/Release/Refinement/Surface/ListLiteralEntryExamples.lean` | 9 | 9 | 9 |
| `formal/Benitoite/Release/Refinement/Surface/SafeGetEntryExamples.lean` | 1 | 1 | 1 |
| `formal/README.md` | 2 | 9 | 2 |
| `formal/tests/CertificateScan.lean` | 5 | 5 | 5 |
| `formal/tests/batch4-exchange/README.md` | 7 | 8 | 8 |
| `formal/tests/batch5-exchange/README.md` | 1 | 1 | 1 |
| `formal/tests/range-exchange/standard-scope-declarations.json` | 1 | 1 | 1 |
| `formal/tests/test_certificate_scan.py` | 2 | 2 | 2 |
| `scripts/check/formal_plan.py` | 14 | 14 | 16 |
| `scripts/check/formal_proof_compare.py` | 6 | 6 | 6 |
| `tools/bench/README.md` | 8 | 8 | 8 |
| `tools/bench/compare/README.md` | 2 | 2 | 2 |
| `tools/bench/compare/run.py` | 1 | 1 | 1 |
| `tools/bench/compare/test_scenarios.py` | 8 | 8 | 8 |
| `tools/bench/report_html.py` | 1 | 1 | 1 |
| `tools/bench/run.py` | 1 | 1 | 1 |
| `tools/skill-eval/README.md` | 4 | 4 | 4 |
| `tools/skill-eval/harnesses.json` | 1 | 1 | 1 |
| `tools/skill-eval/skill_eval.py` | 1 | 1 | 1 |
| `tools/source-migrate/README.md` | 1 | 1 | 1 |
| `tools/syntax-measure/README.md` | 2 | 2 | 2 |
| `tools/syntax-measure/bntmeasure/checker.py` | 1 | 1 | 1 |
| `tools/syntax-measure/run.py` | 1 | 1 | 1 |
| 合計 | 458 | 478 | 485 |

## 置き換えの例

| ファイル | 旧 | 新 |
|---|---|---|
| `refinement_domains.rs` | `O124` | `integer widths and signs` |
| `refinement_domains.rs` | `O167` と `DET-L` の列 | 推論できる形とできない形を対にする理由と、設計書 01-12「篩の正規形と制約の読み方」「篩を含む表層の検査と受理」 |
| `property_library.rs` | `p309 の精密な契約（signatures.md 2.5a）` | 文字の List の長さと変換後の String の文字数が等しいという契約 |
| `scoped_calls/at.rs` | `J-R30-5` | 設計書 02-09「パスの起点の固定と実行の準備」 |
| `scoped_calls/file_io.rs` | `I2 stored wide` | `wide value stored in a narrow slot` |
| `formal_plan.py` | `D1` | 必須の義務は受理済みの別候補について証明書を伴わない打ち切りに限って許すことを明記 |
| `CertificateScan.lean` | `C17 batch` | `batch query reuse` |
| `ExpectedBranchEntryExamples.lean` | `(A 対照 事実なし) c03 の拒否` | `条件から非負の事実を得られない if を拒否` |
| `batch4-exchange/README.md` | `Q11の件数[1,0]` | 末尾の match を含む注釈の集計 [1,0] |
| `tools/bench/compare/test_scenarios.py` | `R17 map/old I(10000)` | `map/old incremental cost at 10000 functions` |

## K10 へ渡す `source` の変更

`scripts/check/formal_plan.py` の設定で変更した `source` は一つである。`_TIMEOUTS` の値、キー、上書き設定と `_MEMORY_LIMITS` は変えていない。

| 計画の欄 | 旧 | 新 | 値 |
|---|---|---|---:|
| `config.timeoutSeconds.stageDefault.source`（`_TIMEOUTS["stageDefault"]["source"]`） | `R50.17・F-LOCAL の局所段` | `個別の検査段の既定打切り` | 300 秒 |

この欄は計画の SHA-256 に含まれる。計画の読者は `config.timeoutSeconds` の全体を `_TIMEOUTS` と照合するので、古い計画に含まれる旧文字列は新しい台本では一致しない。既存の計画や部分報告のハッシュは書き換えず、取りまとめが F-CLOSE の計画を作る際に新しい値を使う。

計画設定とは別に、`crates/benitoite/tests/desugar_export/interval/range-expectations.json` の説明用の `source` も `L21 x03-range-cases.md の手書きの独立期待値。数値は十進文字列。interval=nullはBottom。` から `Range の正常値・失敗・到達を手計算した独立期待値。数値は十進文字列。interval=nullはBottom。` に変更した。`prepare-range.py` が出力する `status` と、`formal/tests/range-exchange/standard-scope-declarations.json` の `about` も説明だけを変えた。範囲交換のデータと期待値、`acceptedByD1` などの既存 JSON キー、報告の照合条件は基準と同じである。

## 差分の分類

`git diff -U0 "$B_WORK" -- <対象>` の各追加・削除行を、コメント、文字列、文書に分けた。Rust は通常の文字列、raw 文字列、文字、コメントを区別した。差のある 74 個は通常の試験用文字列であり、その他の字句、raw 文字列のスクリプト、試験関数名と期待診断の符号は基準と一致した。`file_io.rs` は行の表示名と、その行を選ぶ比較の文字列を同じ名前に置き換えた。比較の目標ラベルも、台本の自己検査の期待と同じ対応で置き換えた。

Python は文字列を同じ印にした抽象構文木を照合した。変更した JSON 3 ファイルは該当する説明欄だけを除いて構造が一致した。Lean 4 ファイルは表示文字列の最初のリテラルだけを新旧で同じ印にするとソース全体が一致した。`#guard` の検査式、Lean の定義・言明・証明は変えていない。

| 分類 | 追加行 | 削除行 |
|---|---:|---:|
| コメント（文書コメントを含む） | 303 | 316 |
| Rust の試験文字列 | 74 | 74 |
| Python の文字列（文書文字列を含む） | 37 | 38 |
| Lean の表示文字列 | 22 | 22 |
| JSON の説明文字列 | 3 | 3 |
| Markdown の文書 | 39 | 32 |
| その他 | 0 | 0 |
| 合計 | 478 | 485 |

テストの持ち主は、篩・範囲の受理と診断を返す公開の型検査、Property・IO・ハンドラの実行を観測する公開のパイプラインと実行器、交換の出力と独立期待値を照合する比較台本である。いずれも試験入力や期待を変更せず、既存の試験が捕まえる退行をそのままにした。試験の追加・削除、本体への差し込み口の追加はない。

## 局所の検査

Rust 1.98.1 を使い、Cargo はオフラインで実行した。規定の 20 分で打ち切った局所コマンドはない。最大常駐量は計画上の非採取である。

| 検査 | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | 6.07 秒 | 全ターゲットをビルド |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 9.74 秒 | 全ターゲットで警告なし |
| `cargo fmt --all -- --check` | 0 | 5.17 秒（最終） | 書式の差分なし |
| 統合試験の初回（下記 A） | 101 | 85.75 秒 | 159 成功、6 ignored。`open_062_http` の 4 件のみループバックの権限拒否（`Operation not permitted`）。Cargo はここで後続のターゲットをスキップ |
| 未実行だった統合試験（下記 B） | 0 | 155.59 秒 | 207 成功、2 ignored |
| `cargo test -p benitoite --test refinement_domains` | 0 | 19.18 秒 | 見直し後、81 成功 |
| `cargo test -p benitoite --test desugar_export result_annotations::tail_match_count_follows_lean_replacements -- --exact` | 0 | 2.89 秒 | 末尾の match の注釈を再確認、1 成功 |
| `python3 -B scripts/check/formal_plan.py --self-test` | 2 | 3.75 秒 | 子の実行中の証明交換で中断。診断の再実行（2、7.46 秒）では `proof/timeout/command-0000.log` が `[Errno 1] Operation not permitted: 'ps'` を記録 |
| `python3 -B scripts/check/test_policy.py` | 1 | 95.46 秒 | 39 件中 38 成功。上の計画の自己検査を起動する `test_formal_plan_self_test` だけ失敗 |
| `python3 -B scripts/check/formal_proof_compare.py --self-test` | 0 | 0.18 秒 | 保存結果と証明交換の照合 |
| `python3 -B crates/benitoite/tests/desugar_export/check_at.py --self-test` | 0 | 0.07 秒 | At の対応と受理・拒否の照合 |
| `python3 -B tools/syntax-measure/run.py selftest` | 0 | 2.53 秒 | 凍結した文法と各案の自己検査 |
| `python3 -B -m unittest discover -s tools/bench/compare -p 'test_*.py'` | 0 | 471.97 秒 | 42 成功。変更した比較目標の自己検査も単独で成功（0.18 秒） |
| `formal/tests/test_certificate_scan.py` の生成物の照合（`check_generation`） | 0 | 0.31 秒 | 生成済みの Lean 2 ファイルの一致と負例を確認。実入口の部分はビルド済みの `surfaceCheck` がないため未実行 |
| `python3 -B tools/skill-eval/skill_eval.py --self-test --benitoite target/debug/benitoite` | 1 | 2.22 秒 | 先行 4 課題は成功。HTTP のループバック bind が権限拒否。LLM は未起動 |
| `bash scripts/check.sh --level work --base "$B_WORK" --dry-run`（A と同じ試験指定、末尾注釈のコメントを直す前） | 0 | 0.31 秒 | Rust の既定 lib・関係統合・fmt・lint、Python の構文と検査方針、Lean の既定ビルドなどを選択。実行はしていない |

統合試験 A と B のコマンドは次のとおりである。

```sh
cargo test -p benitoite --test refinement_domains --test property_library --test scoped_calls \
  --test coverage_export --test declarations --test desugar_export --test l21_json \
  --test random_programs --test open_062 --test open_062_http --test scope_annotations --test vm_handlers
cargo test -p benitoite --no-fail-fast --test property_library --test refinement_domains \
  --test scoped_calls --test random_programs --test scope_annotations --test vm_handlers
```

計 366 成功・4 失敗・8 ignored である（再確認した篩の試験は重複して数えない）。テストが要求する受理・拒否・診断コードに変更はない。失敗した HTTP 4 件は通信の前提が満たされず、結果を照合できていない。ゴールデンの診断と期待ファイルの変更は 0 件である。

## 申し送り

| 残る確認 | 担当・時期 | 見込み |
|---|---|---|
| 作業末の work。Rust の既定 lib と関係統合・静的検査、Python の構文と自己検査、Lean の既定ビルド（`sorry` の拒否）を確認する。HTTP と `ps` を利用できる環境で再確認する | 取りまとめ、別機での作業末 | 不明 |
| `surfaceCheck` を用意して証明書走査を実行し、変更した Lean の表示と検査式を確認する | 取りまとめ、Lean のビルド後 | 不明 |
| `source` の新しい値で計画を固定し、比較台本・Lean・入力の指紋の変更を F-CLOSE の再利用可否に反映する | K10、最終の関係状態の照合時 | 不明 |

この作業木で `lake`、実際の work、全比較、対象版の性能測定は実行していない。作業木の Git への書き込みは行っていない。
