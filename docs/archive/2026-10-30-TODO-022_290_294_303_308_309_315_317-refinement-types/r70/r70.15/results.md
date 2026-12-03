# R70.15 の実装結果

基準 B_WORK は `c43dbc2de185e93f6e0b8be0fe4a0fe672c17f34`（`m014/r70.15`）。開始時に作業木の差分はなく、Git の書き込み操作は行っていない。

型検査の出力に、採らなかった経路と再試行を含む義務ごとの使用数と問い合わせ件数を残す。採用済みの葉と、その葉を使う既存の報告欄は変えない。問い合わせごとの予算をそのまま使い、義務内の合計を一回の上限で切り詰めない。

## 変更箇所と署名

パスは `crates/benitoite/` からの相対パスである。

| ファイル | 変更と署名 |
|---|---|
| `src/typeck/mod.rs` | S13 の `ConditionAttempt`、`ConditionRoute`、`ConditionQuery`、`ConditionWork` と `TypeckOutput.condition_work` を定義した。S12 の既存の入口から試行の記録要求を渡す |
| `src/typeck/{decls,context}.rs` | S12 の要求を本体の後検査へ渡す。S13 の会計には、絞った文脈、全節、篩の事実を減らした文脈で実行した問い合わせを同じ義務の番号で記録する |
| `src/typeck/refine_check.rs` | 既存の葉の判定から、値の経路と型の経路を区別して S13 の会計を採る。上限ごとの判定と採用する葉の選択はそのままとした |
| `src/pipeline.rs` | S11 の `CheckRequest.proof_attempts` を S12 の `ProofCheckOptions.record_attempts` へ渡す |
| `src/pipeline/proof_steps.rs` | S13 の記録と、既存の選択済みの葉と集計の対照を試験に加えた。集計と描画の本体は変更していない |

S03〜S08・S20 の名前、型、公開範囲、構成子、欄は変更していない。S11・S12 の入口の署名と、属性・設定・CLI の上限の選択も変えていない。S13 の `ProofWorkSummary` と `ConditionWorkDetail` による集計、S24 の JSON は R70.16 の担当である。

## test-audit の作成時の関門

追加した `condition_work_adds_full_retry_without_changing_selected_route` は、実際の読み込み・名前解決・型検査を通し、型検査の出力と従来の集計を読む。守る契約は、実行した問い合わせを条件ごとに記録し、計測指定で採用済みの葉・判定・診断を変えないことである。既存の二試験は採らなかった葉を旧集計に入れないことを確かめており、新しい会計からその試行を落とす退行は検出できない。

| 対照 | 守る観測と検出する退行 |
|---|---|
| 絞った文脈から全節への再試行 | 絞った文脈の値・型の二経路が反例を返し、全節の値の経路で証明する。全節の使用数に等しい値を各問い合わせの上限とし、合計がその上限を超えても採用済みの葉は一件。予算の使い回し、採らなかった経路の脱落、条件の合計の切り詰めを検出する |
| 篩の事実を減らす再試行 | 絞った文脈と全節で値・型の両経路がそれぞれ停止し、事実を減らした文脈の値の経路で証明する。試行の順序と五件の会計を読み、選んだ葉が一件のままかを確認する |
| 係数の表現外 | 値の経路は反例、型の経路は E0481。採った型の経路の葉と診断全体は従来と同じで、会計には両経路の実使用数が残る。停止を上限値に置き換える退行も検出する |
| 自明な忘却と明示指定なし | 自明な義務は計測指定があっても 0 件・0 steps。要求を外した場合も義務番号と合計が同じで、内訳はすべて `None`。計測のためだけの判定と、指定しない場合の内訳の保存を検出する |

最初に S13 の型と試験だけを置き、記録がない状態で、新しい会計の行が存在しないため失敗することを確認した。その時点でも採用済みの葉は一件であった。実装後の記録では絞った文脈の値・型の経路がそれぞれ 105、811 steps、全節の値の経路が 25,701 steps で、合計は 26,617 steps となった。各問い合わせの上限は 25,701 steps である。

試験用の本番の引数、フラグ、公開範囲は追加していない。既存の二試験は残し、入力の組み立てだけを一方と共用した。試験は会計の結果と診断を比較し、判定器は置き換えていない。

## 失敗を隠さない分岐

| 箇所 | 分類と処置 |
|---|---|
| `add_condition_query` | 証明、反例、候補不足、上限停止、係数の表現外の `StepUsage.used` を足す。件数と使用数の `checked_add` のあふれは内部診断とし、途中の集計を載せない。不正証明書は `Rejected` のまま、採用経路では既存の内部診断、採らなかった経路でも内部診断とする |
| 絞った文脈の構築と全節の再試行 | 既存の `.ok()` と `unwrap_or_else` による絞り込み時の分岐を `if let` で書いた。絞った文脈が作れなければ検査済みの全節を使う。全節が作れない場合は先に E0407 または E0474 で止まる。既に使った文脈と等しい場合は再試行しない |
| 会計に載せないもの | 問い合わせを作れない場合や、入口で sort の誤りを返して判定結果がない場合には、その問い合わせの会計を作らない。診断は既存どおりである。既報の利用者エラーから回復中の sort 不整合では、既存の内部診断と採用済み葉の省略を保つ。変更箇所の `continue` はその義務に実行済みの会計が残らない場合に限り、すでに実行した葉がある場合は義務を対応付けて会計に残す |
| 自明な忘却、補助の問い合わせ | 自明な忘却の既存の `debug_assert_eq!` と合流、スロット、欄の関係の構築には記録先を渡さない。既存の葉の入口にだけ記録を足し、新しい判定を追加しない |
| 内訳を保存しない場合 | 記録要求なしの `None` は試行の内訳だけを省く。合計と件数の加算は同じであり、文脈・判定結果・証明書の複製は追加していない |

差分に `unwrap_or`、`=> true`、`filter_map` の追加はない。Reduced の既存の `filter_map` は採った型を変更せず、試行の文脈から事実を除く。証明できた場合だけその結果を採る。試験の `unwrap` と添字は、観測が欠落した場合に試験を失敗させる。

## 検査

Cargo は既定の機能と `--offline` で実行した。時間は外側の実時間である。最大常駐量は計画上の非採取とした。20 分に達したコマンドはない。

| コマンド | 終了と出力の要約 | 実時間 |
|---|---|---:|
| `git rev-parse HEAD`、`git branch --show-current`、`git status --short` | いずれも 0。B_WORK・枝名が指定と一致し、差分なし | 各 1 秒未満 |
| `cargo test -p benitoite --lib condition_work_adds_full_retry_without_changing_selected_route`（記録の実装前） | 101。採用済みの葉は一件だが、会計が `None` で失敗 | 91.86 秒 |
| 上と同じ試験（入力・期待の調整。後半二回は `-- --nocapture`） | 101。全節の成功まで三件と分かり、型の経路を期待に追加。Reduced の対照は無関係な引数だけでは停止せず、結論が読む引数に選言を置いた。予算を 256 から 1,024 に調整して Reduced で証明できるようにした。係数表現外の入力では値の経路が反例であることを確認し、型の経路の表現外と区別した | 38.17、19.32、18.39、22.33、20.53 秒 |
| `cargo test -p benitoite --lib pipeline::proof_steps::tests::` | 0。新規試験と採用済みの葉・経路などの既存試験、計 4 件成功 | 15.77 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットをビルド。試験の調整後も成功 | 60.60、17.65 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。警告なし | 76.48 秒 |
| `cargo fmt --all -- --check` | 0。整形の差なし | 10.33 秒 |
| `cargo run -p benitoite --example gen_skill`、`git --no-optional-locks status --short --branch --untracked-files=all` | ともに 0。診断表はこの単位では変更していない。診断・文法・標準ライブラリ文書と埋め込み一覧の再生成差なし | 7.81 秒、1 秒未満 |
| `cargo test -p benitoite "${T[@]}" -- --list` | 0。12 ターゲットの 400 件を列挙 | 18.68 秒 |
| `cargo test -p benitoite "${T[@]}" --no-fail-fast` | 101。実行 394 件のうち 392 件成功、通信制約で 2 件失敗。既存の ignored は 6 件 | 210.54 秒 |
| `git --no-optional-locks diff --check`、`git --no-optional-locks status --short --branch --untracked-files=all` | ともに 0。空白の誤りなし。差分は上記の Rust とこの記録だけ | 各 1 秒未満 |

`T` は次の対象とした。R70.15 の検査表にある `refinement_domains` を依頼の一覧に加えた。通信の失敗後も残りを実行するため `--no-fail-fast` を指定した。統合検査の出力は 44,010 バイト、SHA-256 は `8e978b429819172dfaf4737c78d116a43f698660a3535d526adafccfcab525bb` である。

```sh
T=(--test cli_process --test test_command --test package_command
   --test reference_examples --test skill_examples --test declarations
   --test desugar_export --test coverage_export --test golden --test spec_examples
   --test skill_docs --test refinement_domains)
```

| ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 66 | 0 | 0 |
| `coverage_export` | 5 | 0 | 1 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 108 | 0 | 4 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `refinement_domains` | 81 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 55 | 0 | 0 |
| 合計 | 392 | 2 | 6 |

失敗した二件は [R70.14 の局所検査](../r70.14/results.md#検査)と同じである。ソケット操作が `Operation not permitted (os error 1)` になった。入力・期待値・実行条件は変えていない。

- `golden::golden_suite` は 940 ケースを実行した。失敗は `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` の 10 入力（Direct・Request の両方）。参照インタプリタとの比較 296 件と check のコア IR 比較 83 件は一致した。
- `skill_examples::code_examples_in_hand_written_documents_behave_as_written` は 63 例のうち `skill/references/idioms.md:505` の `Http.listen` を使う例だけが失敗した。

Rust 本体は 259 行追加・74 行削除、試験専用の Rust は 221 行追加・7 行削除である。

## 計画との差と申し送り

実装範囲と署名に計画との差はない。基準には `BENITOITE_DEV_PROOF_ATTEMPTS` の読み取りがなかった。この単位は型検査での記録と S11/S12 の接続までとし、開発用環境変数の読み取りと S24 の出力は実装していない。

| 残りの範囲 | 担当と確認 | 見込み |
|---|---|---|
| R70.16 | 型検査の `condition_work` を、型検査に着手した時点の集計から読む。`obligation` で元の義務と結び、所有者・別名・位置を引く。計測要求は条件行が 0 件でも識別できるよう、既存の要求の値を集計まで渡す。S24 の環境変数と JSON を接続し、型検査前の null、型の拒否での会計、R60 の旧欄の不変を照合する | 計画の能動時間 45〜60 分 |
| 群 C の検査・測定・レビュー | 取りまとめが別機の work で、既定 lib 全件、深い入れ子のスタックの試験、通信を要する二つの失敗を再確認する。群の short と独立レビューも取りまとめが行う | この局所検査からは不明 |
| 段の受け入れ | 取りまとめが J-R70-13 に従い、群の結果と全上限の適用を確認してから R70 を取り込む | この局所検査からは不明 |
