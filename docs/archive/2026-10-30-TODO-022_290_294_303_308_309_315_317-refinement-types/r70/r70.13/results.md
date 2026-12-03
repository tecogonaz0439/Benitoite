# R70.13 の実装結果

基準 B_WORK は `1c47cf166256be75014ebbbd759a8ca18d724f6d`（`m014/r70.13`）。Git の書き込み操作は行っていない。

読み込みに成功した設定と CLI 指定を `check_stages_counted` で解決し、`typecheck_with` へ証明の上限を渡す。型検査は本体の初期化時に所属と属性から上限を決める。同じ上限を `finish_refine_obligations` と `join_limit` が使う。参照先の宣言から篩を要求する型を引く。その宣言の所属から証明の上限は選び直さない。

## 変更箇所と署名

| ファイル | 変更と署名 |
|---|---|
| `src/pipeline.rs` | S06 の `LoadOutput.limits` と S08 の `resolve_limits` を既存の形で使う。S08 の `proof_limit_for_module` を指定どおり追加する。解決済みの `ProofLimits` の未使用の分解を取り除き、S12 の入口へ渡す |
| `src/typeck/{mod,decls,context,solve}.rs` | S12 の `ProofCheckOptions` と `typecheck_with` を指定どおりにする。本体の定義と `StepLimit` を一組で保持し、義務と合流の両方から使う |
| `src/typeck/{generate,consts,refine_ctx}.rs` | 関数・実装メソッド・定数の初期化を共用する。合流の含意で義務を組み立てるときも、本体に保持した定義を引く |
| `src/pipeline/interval_inventory.rs` | 同じ project を再度検査する区間解析の観測で、通常の検査と同じ S08 の選択と S12 の内部経路を使う |
| `src/diag/codes.rs`、`skill/references/diagnostics.md` | E0475 の解説に、本体の所属と出どころに応じた上限の上げ方を加えた。実際の診断の符号・主位置・注記・修正案の型板は変更していない |
| `src/pipeline.rs` の試験、`src/typeck/{solve/layers,tests/refine_check}.rs`、`tests/cli_process/limit_reports.rs` | 所有者別の葉と診断、合流で選んだ型、実 CLI の終了を照合する。解く段の既存の試験も本番の本体初期化を使う |

表のパスは `crates/benitoite/` からの相対パスである。S03〜S07・S20 の名前・型・公開範囲・構成子・欄は変更していない。S08 の `ProofLimits` と `resolve_limits`、公開の `typecheck` と `typecheck_with_interval_observations` の署名も変更していない。設定表を受け取らない後者二つは、定義の所属を検査したうえで、従来の既定値と属性で検査する。

## 本体と予算の対応

| 検査する本体 | 所属と上限 | 義務と合流 |
|---|---|---|
| 入口またはローカル import のトップレベル関数 | 関数の宣言の束縛から Entry または User を引く。CLI、入口設定、処理系既定の順に選び、関数の属性があればその値と位置を優先する | 依存の関数を呼ぶ式の引数の義務も、呼ぶ側の本体の上限で判定する |
| 依存のトップレベル関数 | 関数の宣言の束縛から Package を引き、S06 の表で設定モジュールの ID を引く。依存自身の設定、CLI、処理系既定の順に選び、関数の属性があればその値と位置を優先する | 自身の宣言や別のパッケージの宣言を参照しても同じ上限を使う。同じ package 名でも設定 ID が異なれば別々に選ぶ |
| ラムダ | 外側の関数、定数、実装のメソッドと同じ `Body` を使う。ラムダに属性を追加する構文は設けない | ラムダに入って戻り値や効果の状態を入れ替えても、外側の定義と上限は変えない |
| 定数の値 | 定数の宣言の束縛から引く。属性はない。区間解析の内側の所有者とは別に定数の定義を持つ | 初期化式の義務と合流に、その定数が属する入口側または依存側の上限を使う |
| 実装のメソッド | 実装のメソッドを定義した束縛から引く。型クラスの宣言やメソッドの呼び出し側の所属は使わない。属性はない | 関数と同じ初期化と後検査を通る |
| Prelude と Stdlib | S08 は両種別に処理系既定を返す。CLI と設定を継承しない | 標準ソースの本体は既存の規則どおり篩の義務を作らない。今回、義務の生成範囲は変えていない（設計書 02-05「篩の層の決定」） |
| 型クラスの制約だけを解く補助の文脈 | 宣言の本体ではないため、予算を持たない | 等値・鍵・集まりの制約を解くための文脈であり、葉の証明は行わない。この経路に義務が渡れば内部診断を出す |

## test-audit の作成時の関門

| 試験 | 守る観測と捕まえる退行 | 既存試験との差、本番への差し込み口 |
|---|---|---|
| `proof_budget_is_owned_by_the_body_not_the_referenced_definition` | 設定だけの入口の 1 と CLI の 2 が、依存の引数を要求する入口の二つの位置で E0475 を出す。CLI の 2 では空設定の依存も止まる。CLI の 3000 で両方の参照と依存の自己参照が証明でき、最初の依存の関数・定数・メソッドは自身の 4000、ローカル import のラムダは外側の属性の 5000 を使う。標準の二種別の選択は 100,000・既定 | 候補値を検査する既存試験だけでは、葉の上限が参照先や入口の値に置き換わっても通る。実ローダ・名前解決・型検査を使い、ファイルシステムだけメモリで代える |
| `resolved_limits_preserve_source_when_values_are_equal` の追加行 | 設定モジュール二種、存在しないモジュール ID、欠けた依存の設定値の行、欠けた所有者をそれぞれ内部失敗にする | 実ローダが正常に作った表だけでは欠落を表せない。S08 の入口で表の不変条件を検査し、異常な表を作る本番の引数は足さない |
| `join_implication_uses_the_body_proof_budget` | 同じ二枝の合流が設定 1 では篩を忘れ、4000 では弱い側の篩を保つ。合流だけ既定の上限を使う退行で失敗する | 葉の結果には候補の合流の判定が含まれない。公開のメモリ project 検査から、式に確定した型を読む |
| `project_proof_budget_is_applied_and_command_line_can_raise_it` | 実 `check` を同じ `main.bnt` に対して実行する。project の設定だけなら E0475・終了 2、CLI の 3000 なら証明済みの葉 1・終了 0。単体指定では隣の設定を使わず終了 0 | 型検査の試験は、実 CLI が入口をどう解釈し、終了状態と診断をどう返したかを見ない。既存の実プロセスの補助だけを使う |
| `interval_inventory_matches_pipeline` の追加行 | 低い設定を持つ project で、観測付き検査と通常の検査が同じ区間解析を返し、通常側は型検査で拒否する | 無設定の既存行では観測側が設定を捨てても差が出ない。既存の交換用の入口を使う |

試験を削除していない。本番の Rust は 227 行追加・81 行削除、試験専用の Rust は 327 行追加・12 行削除である。実行上限の報告だけを見る既存試験の成功例は、不要な篩の義務を持たない本体に替えた。設定で実際に止まる場合と証明できる場合は実 CLI の対照で検査する。

## 失敗を隠さない分岐

| 分岐 | 分類と処置 |
|---|---|
| S08 の `get` と `ok_or_else` | 設定 ID をキーにした解決済みの表を引く。所有者の行がない、設定 ID が `PackageConfig` を指さない、予算の行がない場合は `InternalError`。Config と PackageConfig 自身を本体として渡した場合や、本体のモジュールが存在しない場合も内部失敗。入口や既定へ落とさない |
| `Body::for_definition` と定数の `continue` | 本体の束縛が引けない、所属の表が不整合、または属性の値が不正なら内部診断を追加してその本体を検査できないものとする。定数は評価待ちへ加えず、関数・メソッドはその本体から戻る。ほかの本体の診断は検査する |
| `None` と `default_limit` | 設定を受け取らない既存 API の明示的な入口では、設定の選択を行わず従来の既定値を使う。S08 で既定を返すのは所属が Prelude または Stdlib と分かった場合だけである。依存の未指定鍵は既存の解決処理で CLI または既定に決まっている。所有者の欠落を未指定鍵と見なさない |
| `join_limit` と `finish` | 旧来の `.ok()` による属性エラーの消去を除き、属性を解決した上限だけを引く。本体を持たない補助だけが上限なしとなる。必要な葉の問い合わせ、証明書の独立検査、型の不一致、候補の含意が成立しない場合の合流規則、E0474・E0481 は変更していない |
| 試行の記録 | `_proof_attempts` は未接続のまま。採用済みの葉と拒否の記録は変更しない。新しい内部上限や `unknown` は追加していない |

上の `continue` 以外に、今回の本体の接続で `unwrap_or`、`=> true`、`continue`、`filter_map` によって結果を捨てる分岐は追加していない。既存のローダの誤りがある間は上限の解決と型検査へ進まない。

## 退行の再現と実 CLI の対照

変更前に、所有者の試験と実 CLI の試験を新設して実行した。所有者の試験は設定だけの入口で E0475 が 0 件だったため失敗した。実 CLI は同じ入力を終了 0 とし、E0475・終了 2 の期待に反した。

合流と区間解析の観測では、実装後に設定を使う箇所だけを別々に旧経路に戻した状態でも確かめた。合流が既定の予算を使うと、設定 1 の例で合流に篩を残し、後の義務が E0475 になった。観測付き検査だけ設定を除くと、通常の検査が E0475 で除いた本体を観測側が解析し、区間解析の結果が一致しなかった。旧経路の試行は作業木に残していない。

[実 CLI の試験](../../../../../crates/benitoite/tests/cli_process/limit_reports.rs)と同じ入力を、一時ディレクトリの `main.bnt` と `package.bnt` に置いた。設定は `proof-steps "1"` とし、`main.bnt` の `shift` は正の整数を受け取り、`x + 1` を返す。ビルド済みの同じ実行ファイルで、次の三条件を `check` と `run` の両方について `--diagnostics=json` 付きで実行した。

| 引数 | check / run の終了 | 診断と観測 |
|---|---:|---|
| `.` | 2 / 2 | E0475 が 1 件。一次位置は `main.bnt` の `x + 1`（UTF-8 バイト 69〜74 の半開区間）。1 / 1 steps、出どころは入口の設定、計上の版は `proof-steps-v1` |
| `--proof-steps=3000 .` | 0 / 0 | 診断なし。別の実 CLI 試験で `check --report=json` の証明済みの葉が 1 件であることも確認 |
| `main.bnt` | 0 / 0 | 診断なし。同じソースを単体で指定した場合は隣の設定を読まない |

## 検査

Cargo は既定の機能で `CARGO_NET_OFFLINE=true` を使った。所要は外側の実時間である。最大常駐量は計画上の非採取である。

| コマンド | 終了と出力の要約 | 実時間 |
|---|---|---:|
| `git rev-parse HEAD` | 0。指定の B_WORK と一致 | 1 秒未満 |
| `cargo test -p benitoite --lib proof_budget_is_owned_by_the_body_not_the_referenced_definition`（変更前） | 101。設定だけの入口で E0475 が 0 件 | 153.16 秒 |
| `cargo test -p benitoite --test cli_process project_proof_budget_is_applied_and_command_line_can_raise_it`（変更前） | 101。設定だけの project を受理して終了 0 | 28.69 秒 |
| `cargo test -p benitoite --lib proof_budget_is_owned_by_the_body_not_the_referenced_definition`、`cargo test -p benitoite --lib proof_budget`（試験の初稿） | 101。標準本体から葉を観測しようとして失敗した。標準の非公式モジュールの取り込み名を直し、義務を作らない既存の規則を確認したうえで S08 の選択を観測する形に替えた | 38.06、23.15、13.74 秒 |
| `cargo test -p benitoite --lib join_implication_uses_the_body_proof_budget`（合流を旧予算に置換） | 101。合流で残した篩への義務が E0475 | 12.05 秒 |
| `cargo test -p benitoite --lib interval_inventory_matches_pipeline`（観測付き検査を旧経路に置換） | 101。通常の検査と観測付き検査の区間解析が不一致 | 0.51 秒 |
| `cargo test -p benitoite --lib proof_budget` | 0。所有者と合流の 2 件成功。lint の指摘を修正し、標準の期待値を明示した最終差分でも 2 件成功 | 14.79、最終 1.86 秒 |
| `cargo test -p benitoite --lib resolved_limits_preserve_source_when_values_are_equal` | 0。優先順と内部不変条件の試験 1 件成功 | 0.13 秒 |
| `cargo test -p benitoite --lib interval_inventory_matches_pipeline` | 0。観測付きと通常の検査の一致 1 件成功 | 0.51 秒 |
| `cargo test -p benitoite --lib three_phase_invariants_hold`、同 `layers_follow_sources_after_cores` | ともに 0。既存の解く段の観測が各 1 件成功 | 0.84、3.44 秒 |
| `cargo test -p benitoite --lib proof_steps_` | 0。CLI の文法、採用した再試行・経路と葉の記録、既存の会計など 7 件成功 | 0.29 秒 |
| `cargo test -p benitoite --lib all_standard_library_sources_are_checked_without_diagnostics`、同 `cli_entry_checks_reachable_standard_bodies_only` | ともに 0。標準本体全件と CLI から届く標準本体の検査が各 1 件成功 | 0.45、0.51 秒 |
| `cargo test -p benitoite --test cli_process project_proof_budget_is_applied_and_command_line_can_raise_it` | 0。実 CLI の対照 1 件成功 | 5.74 秒 |
| `benitoite check --diagnostics=json`、`benitoite run --diagnostics=json`（引数は上の 3 行） | 上に示した 6 コマンド。診断の符号、位置、終了が一致 | 計 0.21 秒 |
| `cargo run -p benitoite --example gen_skill`、`git --no-optional-locks status --short` | ともに 0。生成物の差は E0475 の `skill/references/diagnostics.md` の解説 1 行のみ。`.diag.json` の差は 0 件 | 23.67 秒、1 秒未満 |
| `cargo build -p benitoite --all-targets` | 0。すべてのターゲットをビルド。試験の分岐の書き方を直した後の再実行も 0 | 35.15、最終 24.91 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 初回 101。合流の試験の AST 検索にあった列挙型のワイルドカードを `if let` に替えた。再実行は 0 | 41.17、最終 6.81 秒 |
| `cargo fmt --all -- --check` | 0。最終差分を確認 | 4.52 秒 |
| `cargo test -p benitoite "${T[@]}" -- --list` | 0。指定の 11 ターゲット、登録済み 318 件 | 8.15 秒 |
| `cargo test -p benitoite "${T[@]}" --no-fail-fast` | 101。通常の対象 312 件を実行し、310 件成功。失敗した 2 件は下記の通信制約 | 187.81 秒 |
| `cargo test -p benitoite --no-fail-fast --test refinement_domains --test named_arguments --test checked_args` | 0。作業票の所有者と呼び出しの検査も照合し、順に 81、22、11 件成功 | 27.26 秒 |
| `git --no-optional-locks diff --check`、`git --no-optional-locks status --short --branch --untracked-files=all` | ともに 0。空白の誤りなし。上記の Rust、生成診断文書とこの記録だけ | 各 1 秒未満 |

`T` は依頼で指定された統合テストの一覧である。通信の失敗で後続のターゲットを止めないため、実行には `--no-fail-fast` を指定した。

```sh
T=(--test cli_process --test test_command --test package_command
   --test reference_examples --test skill_examples --test declarations
   --test desugar_export --test coverage_export --test golden
   --test spec_examples --test skill_docs)
```

| ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 65 | 0 | 0 |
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
| 合計 | 310 | 2 | 6 |

失敗した 2 件の内容は [R70.12 の局所検査](../r70.12/results.md)と一致した。いずれもソケットの操作が `Operation not permitted (os error 1)` になった。試験の入力・期待値・実行条件の変更は行っていない。

- `golden::golden_suite` は全 940 ケースを実行した。不一致は `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` の 10 入力で、Direct・Request とも同じ制約で失敗した。参照インタプリタとの比較 296 件と check のコア IR 比較 83 件は一致した。
- `skill_examples::code_examples_in_hand_written_documents_behave_as_written` は `skill/references/idioms.md:505` の `Http.listen` を使う例だけが不一致だった。

統合実行の出力は 39,547 バイト、SHA-256 は `6a080ce470e75e99d9765191ec562e658df84df8026c03280aff8d18e9f94ada`。一覧は 20,239 バイト、SHA-256 は `54512ec7445c9b6e47c08a935929645c97654917f8290a3533087ce4e3a83e6f`。個々の検査コマンドに設けた 20 分の上限に達したものはない。

## 計画との差と申し送り

標準の本体に篩の義務を追加する変更は行わなかった。既存の規則では標準の本体に検査済みの葉がないため、標準の二種別の予算は S08 の検索で確認した。標準の本体全件と CLI から届く本体の既存試験はともに通過した。実装の範囲と署名に計画との差はない。

O145〜O147・O151 について、CLI・設定・関数の指定が本体の実際の判定へ反映されることと、E0475 の出どころの局所証拠を得た。R60 の報告の件数・会計は引き続き採用した葉から得る。この単位の `proofSteps.limit` とパッケージ別の上限欄は旧集計のままで、設定や CLI の適用値を示す証拠には使わない。

| 残りの範囲 | 担当と確認 | 見込み |
|---|---|---|
| R70.14 | 固定の欄関係構築の予算を分離し、必要な証拠がないときの拒否を確認する | 計画の能動時間 45〜60 分 |
| R70.15 | `_proof_attempts` を接続し、採用しなかった試行の会計と採用済みの葉を別々に検査する | 計画の能動時間 50〜60 分 |
| R70.16 | S08 の設定 ID と報告の別名を対応させ、実際の上限と出どころを JSON で照合する | 計画の能動時間 50〜60 分 |
| 群 C の検査・測定・レビュー | 取りまとめが別機で既定 lib 全件と作業末の work を行う。通信制約で失敗した対象は除外せず確認する。群の short と独立レビューを行い、K10 の比較と V10 の受け入れへ証拠を渡す | この局所検査からは不明 |
