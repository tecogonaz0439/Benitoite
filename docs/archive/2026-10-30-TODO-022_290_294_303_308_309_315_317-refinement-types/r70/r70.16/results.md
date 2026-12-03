# R70.16 の実装結果

基準 B_WORK は `2339426a11e6bfaa22dc335320732f43aa8f69d4`、作業枝は `m014/r70.16` である。[起動単位](../units.md)の R70.16、[署名](../signatures.md)の S11・S13・S21〜S24、および[設計者の決定](../detail.md)の J-R70-7・J-R70-15 に従った。作業の開始時に未コミット差分はなかった。

## 変更と署名の対応

| ファイル（`crates/benitoite/` からの相対パス） | 変更と対応 |
|---|---|
| `src/pipeline.rs`、`src/pipeline/proof_steps.rs` | S11・S13・S24。型検査に渡した `ProofLimits` を集計にも渡す。依存本体のモジュール ID から設定モジュール ID を引き、パッケージ行・関数行・義務の内訳に同じ別名を使う。パッケージの宣言名は別名とともに残す。集計は型検査の直後に作るため、型の誤りがあっても保持される。 |
| `src/cli/check_report.rs`、`src/cli/mod.rs` | S21〜S24。`check --report=json` の版 1 の報告全体と Target に同じ `proofSteps` を出す。旧七欄と `limits` の形を変えず、入口と依存の上限は実際の選択値と出どころに訂正した。計測指定は `CliEnv` から既存の `CheckRequest.proof_attempts` へ渡す。使用法の誤りには従来どおり集計の欄を置かない。既存の `test --check` 版 1 の Target は同じ直列化を使い、版 2 の省略は変更していない。 |
| `src/typeck/mod.rs`、`src/typeck/refine_check.rs` | `ConditionQuery` と `LeafRecord` に `Eq` を導出し、内訳を追加した後も `ProofStepsSummary` の `Eq` を保つ。検査・記録の処理は変更していない。 |
| `src/diag/codes.rs`、`skill/references/diagnostics.md` | E0474 の解説に、値全体への注釈を勧める場合と、入れ子でその案内を出さない場合の区別を追記した。診断の組み立てと help の出し分けは既存のままである。 |
| `tests/cli_process.rs`、`tests/cli_process/limit_reports.rs` | 上限の出どころ 5 種、二通りの集計、元の義務位置、同名依存の別名、型検査前後、診断、入口の元指定と root を実 CLI の報告で確認する。 |
| `src/cli/tools/{formatter,skill}/tests.rs`、`tests/{doc_examples/mod,external_signals,golden,golden/formatting,network_faults,stdlib_doc_examples,test_command}.rs` | S24 の `CliEnv.dev_proof_attempts` を既存のテスト用環境で false に初期化する。 |

保護対象の S03〜S08・S20 の名前・型・公開範囲・構成子・欄を確認し、変更していない。S11 の既存の検査入口と、S23 の四上限の直列化も変更していない。従来は型検査の出力だけから呼べた公開補助 `proof_steps::summarize` を廃止した。その引数からは未使用の依存を含む選択済み上限と所有者が得られず、旧入口を残すと同じ集計名で既定値を返してしまうためである。リポジトリにあった二つの読者はテストであり、実際のパイプラインが返す `CheckResult.proof_steps` に切り替えた。

J-R70-7 の採用済みの合計を `proofSteps.totalUsed` に置いた。対象は `maxUsed`・`measures` と同じ採用済みの葉である。`proofSteps.work` の `queries`・`totalUsed`・`maxPerCondition` は、採らなかった経路と再試行を含む実行済みの問い合わせを数える。計測時の `work.conditionDetails` は型検査が記録した義務順と問い合わせの実行順を保つ。同じ位置の義務も行を統合しない。義務の番号は位置と束縛を引くためだけに使い、JSON に出さない。

## test-audit の作成時の関門

| 境界と試験 | 守る観測と捕まえる退行 | 既存の試験で届かなかった理由 |
|---|---|---|
| 実 CLI の `proof_steps_report_function_limits_and_leaf_outcomes` | 異なる入力に対する `default`・`function`・`commandLine`・`entryPackage`・`dependencyPackage` を、選択値と葉の内訳で照合する。上限超過と表現外を別々に表示し、型の拒否でも会計を失わない。値を保持した積を流す E0474 は元の主位置、二段の型引数の注記、空の help を保つ。 | 旧試験は主に採った葉を見ており、JSON が選択値の代わりに既定値を返すことや、内訳で停止理由を取り違えることを検出しなかった。積をその場で構築する旧の入力では、構成子の引数に対する最外層の篩を検査するため、入れ子の型引数への help を比較できない。 |
| 実 CLI の `proof_steps_report_attempts_only_when_requested` | 先に失敗した値・型の経路と、全節で証明した経路を順に照合する。別の義務と合わせ、採用済みの合計・全問い合わせの合計・義務一件の最大・証明書の節数を区別する。設定の有無で内訳以外は同じであり、不正値は初期化時の使い方の誤りになる。 | R70.15 の型検査試験は元の会計を読む。CLI の読み取り、誤った集計欄、無指定時の位置の漏れ、元位置の取り違えには届かない。 |
| 実 CLI の `proof_steps_reports_null_only_before_typechecking`、`dependency_packages_report_their_conditions_and_function_limits` | 構文・名前解決での `null` を、型検査済みの 0 件と区別する。計測時の 0 件は空配列である。同名依存の別名・上限・件数・関数・内訳が宣言順を逆にしても食い違わない。 | 旧の試験は `work` と計測時の空配列を読まず、同名依存の設定値にも差がなかった。 |
| 実 CLI の `project_proof_budget_is_applied_and_command_line_can_raise_it` | 同じファイルの単体指定とディレクトリ指定について、元のパス・`requestIndex`・解決した入口・読み込みの root・設定の適用が対応する。 | 旧試験は設定が効くことを診断と件数で確かめていたが、報告が元の指定と読み込みの root を別欄に保つことと、効いた値の出どころを組み合わせていなかった。 |
| パイプラインの既存の会計試験 | 型検査の葉の使用数から独立に採用済みの合計を検算する。計測モードと通常モードの差は内訳だけである。 | CLI の照合に使う表示上の値と、型検査が実際に採った葉を直接比較するため。 |

新規のテスト専用の公開範囲・引数・大域の状態はない。計測指定は本番 CLI の入り口で使う。既存の試験は削除していない。基準版に試験を先に足したとき、CLI の上限が `1 / commandLine` でなく `100000 / default` となり、型検査済みの 0 件に `work` がないため、二件が失敗した。基準版の実 CLI に `BENITOITE_DEV_PROOF_ATTEMPTS=1` を渡しても内訳はなく、`0` が拒否されないことも確認した。入れ子の E0474 は仕様の保持を確かめる対照であり、基準版でも同じ診断である。

## 失敗を隠さない分岐

- 集計から既存の `unwrap_or(steps.span)` と、所有者・AST・束縛・集計行の欠落を捨てる分岐を除いた。モジュール種別、設定 ID、義務番号、名前の位置が不正なら `InternalError` を返す。連動する集計行と別名の数や参照が合わない場合も同じである。診断の主位置を属性位置から補うことはしない。E0474・E0475・E0481 の拒否と、これらの内部不変条件の違反を区別した。
- 追加した `continue` は `Owner::Standard` のみである。Prelude・Stdlib は旧欄と S13 の対象外であり、設定モジュールと不明なモジュールはここに分類しない。`find_map` は検証済みの設定の AST から `Package` ヘッダだけを探し、他の三種のヘッダは名前の候補にしない。必要なヘッダがなければ内部エラーとなる。
- 新しい使用数と問い合わせ数は `checked_add` で足し、あふれたら途中の集計を出さない。従来の条件数と `measures` の計算は変更していない。合流、スロットの補助判定、問い合わせを構築しなかった場合、デバッグの照合は S13 の計上範囲外であり、判定を足して埋めない。
- 無指定の `None` は内訳の割当て、義務位置の直列化と `conditionDetails` だけを省く。入口の義務に依存の別名がないのは仕様どおりである。要求と型検査の内訳保持が食い違う場合は内部エラーになる。報告の組み立てに失敗した場合は内部診断を返し、同じ会計を再利用して別名や位置が欠けた報告を作らない。
- 追加した本番処理に `unwrap`・`unwrap_or`・`expect`・添字・数値の `as`・`=> true`・`filter_map` はない。試験の `unwrap`・添字は観測が欠落した場合に試験を失敗させる。

## 検査

Cargo の最終検査は既定の機能で実行し、依存の取得を行わないよう `--offline` を指定した。時間は待ちを含む外側の実時間である。最大常駐量は未取得（計画上の非採取）である。

| コマンド | 終了と出力の要約 | 実時間 |
|---|---|---:|
| `git rev-parse HEAD`、`git branch --show-current`、`git --no-optional-locks status --short --branch` | 0。基準と枝名が指定どおりで、開始時の差分なし | 各 1 秒未満 |
| `cargo test -p benitoite --test cli_process -- proof_steps_report`（本体の変更前） | 101。CLI 指定の出どころと 0 件の `work` がそれぞれ期待と異なり、2 件失敗 | 69.39 秒 |
| `cargo test -p benitoite --test cli_process -- proof_steps_report dependency_packages_report_their project_proof_budget_is_applied`（実装途中） | 101。使わなくなった import を除去し、試験の一時値を変数へ移した。入れ子の対照は構成子の引数を検査する形から、完成した積を返す形へ改めた | 18.35、3.62、3.14、2.50 秒 |
| 同じ実 CLI の絞り込み（修正後） | 0。5 件成功 | 2.81 秒 |
| 基準と変更後の `benitoite check --report=json` の対照 | 0。単体・project、成功・構文・名前解決・属性の拒否・E0474/E0475/E0481 の 11 入力で状態、終了、診断全体、元指定と root、選択済み葉の旧欄が一致。別途、計測指定の有無と不正値を対照 | 2.52 秒 |
| `cargo run -p benitoite --example gen_skill`、続けて `git --no-optional-locks status --short --branch --untracked-files=all` | 0。生成物の実差分は `skill/references/diagnostics.md` の E0474 の解説だけ | 0.85 秒、1 秒未満 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットのビルド成功 | 59.94 秒 |
| `cargo test -p benitoite --lib proof_steps` | 0。会計、直列化、既存の証明上限の関連試験 10 件成功 | 1.84 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。警告なし | 38.18 秒 |
| `cargo fmt --all -- --check` | 0。整形差なし | 4.46 秒 |
| `cargo test -p benitoite "${T[@]}" -- --list` | 0。11 ターゲット、登録 320 件 | 31.52 秒 |
| `cargo test -p benitoite "${T[@]}" --no-fail-fast` | 101。実行 314 件のうち 312 件成功。通信を要する 2 件だけが失敗し、既存の ignored は 6 件 | 166.44 秒 |
| `git --no-optional-locks diff --check` | 0。空白の誤りなし | 1 秒未満 |

`T` は以下の 11 ターゲットである。実行では `--no-fail-fast` を付け、ネットワークの制約で失敗した後も残りを実行した。

```sh
T=(--test cli_process --test test_command --test package_command
   --test reference_examples --test skill_examples --test declarations
   --test desugar_export --test coverage_export --test golden --test spec_examples --test skill_docs)
```

| ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 67 | 0 | 0 |
| `coverage_export` | 5 | 0 | 1 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 108 | 0 | 4 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 55 | 0 | 0 |
| 合計 | 312 | 2 | 6 |

通信の二件は [R70.15 の検査](../r70.15/results.md#検査)と同じ入力で再現した。ソケット操作は `Operation not permitted (os error 1)` で拒否された。試験や実行条件を緩めていない。統合検査の出力は 39,670 バイト、SHA-256 は `8e06a03939ea22ed1141940504ce600de59615c0a0fd751be6953ab287bba232` である。

- `golden::golden_suite` は 940 ケースを実行した。失敗は `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` の 10 入力（Direct・Request の両方）だけである。参照インタプリタとの比較 296 件と、check のコア IR 比較 83 件は一致した。
- `skill_examples::code_examples_in_hand_written_documents_behave_as_written` は全 63 例のうち、`skill/references/idioms.md:505` の `Http.listen` の例だけが失敗した。

Rust の行数は本番が 381 行追加・159 行削除、試験専用の部分が 382 行追加・18 行削除である。20 分に達したコマンドはなかった。

共有の `.diag.json` は差分なし。生成した `skill/references/diagnostics.md` は 139,578 バイト（SHA-256 `ccb0120895a23dd546754646069072008ae89c4c04f3167dfd3cecf2be0dc1ee`）から 139,788 バイト（`185bb25404f80d5bd52ebeba094a5bb3d6f3b3d21983b3c4f7b976034976face`）になった。文法・標準ライブラリ文書と埋め込み一覧は差分なし。

## 計画との差と申し送り

- `BENITOITE_DEV_PROOF_ATTEMPTS` の読み取りにビルド条件はない。`BENITOITE_DEV_IO_MODE` と同じ起動時の読み取りに置き、`BENITOITE_DEV_PANIC` の `debug_assertions` や `alloc-stats` の機能条件に含めていない。従ってデバッグ・最適化ビルドの両方が対象である。実 CLI の観測に使ったのは既定のデバッグビルドである。無指定では内訳を確保しない。有効値は `1` のみで、他の値は既存の開発用環境の誤りと同じ終了 2 になる。
- S21/S22 の `entryForm`・`rootSource` は R70.17 に残した。R70.16 は `requestedTargets[].path` と `targets[].requestIndex`・`entry`・`root` を保ち、追加欄の `work` は `proofSteps` の中にだけ置いた。R70.17 では選択済み Target 自身に二欄を置く。版 2 の `contracts`・`proofSteps`・`limits` の省略はそのままである。
- 本作業の証拠は O025・O146・O147・O151・O152 の check JSON 分と、O107・O112 の元指定と root の対照、O153 の check JSON の互換維持である。実行前の確認、各 Target の上限、全比較、候補版の照合を完了扱いにはしない。既定値 100,000 の確定と O154 の互換登録の判断は本作業の範囲外である。
- 既定 lib 全件、別機の work、群の short とレビューは取りまとめが行う。ここでは 07-03 と [検査の割り当て](../checks.md)に従い重ねて実行していない。git の書き込みは行っていない。

### R70.25 へ渡す文案

06-01「開発用の設定」には追記が要る。現行の章は IO の開発用設定だけを説明しており、証明の計測の有効値、どのビルドで読むか、通常の報告との違いを示していない。本文は R70.25 で反映する。

> 証明の問い合わせの内訳を計測するときは、`BENITOITE_DEV_PROOF_ATTEMPTS=1` を設定して `check --report=json` を実行する。この開発用の環境変数は、デバッグ用と最適化したビルドの両方で読む。指定がなければ、各義務の位置と問い合わせの内訳は保持せず、報告にも含めない。`1` 以外を指定すると使い方の誤りとなる。指定の有無によって証明の判定や採った葉の会計は変わらない。

06-01「main の非実行の検査報告」では、`proofSteps.totalUsed` を採用済みの葉の使用数の合計、`work` を実行した問い合わせの件数・使用数の合計・義務一件あたりの最大として示す。計測時だけ `work.conditionDetails` に、義務の元位置・束縛名・依存の別名・使用数の合計・問い合わせの列を置く。型検査前は `proofSteps` が `null` であり、型の誤りがあっても集計を保持する。

## 取りまとめの確認

廃止した `pipeline::proof_steps::summarize` は、R60.15 で足した関数であり、公開した版（v0.0.13 以前）には無い。0.0.14 はまだ公開していないので、利用者の互換への影響は無い。リポジトリの中の読み手は同じファイルの試験だけだった（2026-11-28、取りまとめ）。
