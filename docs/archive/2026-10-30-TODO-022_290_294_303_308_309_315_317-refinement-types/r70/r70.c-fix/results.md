# R70.C-fix の結果

基準 B_WORK は `76b277cafe3fa754f9a0e694d5a067e2da75edc7`、作業枝は `m014/r70.c-fix` である。開始時の作業木に差分はなかった。Git の書き込み操作は行っていない。[群 C のレビュー](../../reviews/RV-R70.C.md)の所見と 2026-11-28 の設計者の決定に従った。[所見ごとの処置](../../reviews/RV-R70.C-handling.md)を別表に示す。

## 前処理と証明の予算（M1）

`relation_type` は、引数などのスロット、注釈のない束縛、リストの要素型を選ぶ合流の三箇所で同じ `field_relation` を呼ぶ。射影と照合の欄も同じ演算で関係を作るため、三箇所に既存の `FIELD_RELATION_BUILD_STEPS`（100,000）を渡す。既存の署名を保つため、値は `FIELD_RELATION_BUILD_LIMIT` に包む。前処理では `StepLimit` の出どころを読まず、報告に出さない。

`resolve_pending_facts` の `closed_true` は、条件の型を開いた原子が閉じて真かを評価する。この操作は関係の構築とは異なるため、同じ値の別定数 `BRANCH_FACT_BUILD_LIMIT`（100,000）を使う。いずれも従来の既定値と同じ手数で、計上段と `NoRecord` を保つ。新しい打切りや成功の代用は加えない。枝の事実を作れないときは連言の一部だけを前提に加えず、値の関係を作れないときも必須の義務を省かない。合流の含意は引き続き本体の予算で判定する。本体のない制約検査では、従来どおり合流の値の関係を作らない。

`rg` で `StepLimit::default_limit()`・`DEFAULT_PROOF_STEPS` の本番の直接参照を数えた。定数自身の宣言、`default_limit()` の定義内の参照、コメント、試験を除くと 6 箇所である。

| 箇所（`crates/benitoite/src/` 以下） | 用途 |
|---|---|
| `pipeline.rs` の `resolve_limits` と `proof_limit_for_module`（2 箇所） | CLI・入口の設定の選択で使う既定値と、標準本体の既定値 |
| `typeck/context.rs` の `Body::for_definition`（1 箇所） | 設定表のない低水準の入口の既定値 |
| `pipeline/proof_steps.rs` の `ProofStepsSummary::default`（1 箇所） | 集計の初期値。報告では解決済みの入口の値で上書きする |
| `cli/formal_check.rs` の `production_steps` と比較出力の `proof.steps`（2 箇所） | R70.25 で製品既定値を変えると、形式検査の比較に使う値も変わる |

`with_meter`、`limit.value`、`proof_limit`、`StepLimit` と `relation_type` の呼出しを追った。型検査の前処理で本体の予算に依存していた計上箇所は 2 箇所（`relation_type` と `closed_true`）、接続は上記の 4 経路であった。変更後、前処理が製品の既定値や本体の上限値を読む経路は 0 である。`typeck/text.rs` の `float_singleton` にある `u64::MAX` は診断の文の組み立てに使う既存の値であり、判定の前処理ではない。固定値の目録と K10 の比較条件を [checks.md](../checks.md#固定の内部予算) に反映した。

## 義務番号と証明書の扱い（L2・L3）

sort の不一致から回復中の義務は実行済み問い合わせが 1 件以上の場合だけ、`refine_obligations` と `refine_results` に同じ番号で残す。番号は `start.checked_add(outcomes.len())` で求めるため、後続の番号は変わりうる。回復中の義務の葉は採用せず、診断も重ねない。実装は変更しない。

| 読む側 | 検索結果と影響 |
|---|---|
| 検査報告 | 本番の読者は `pipeline/proof_steps.rs` の `obligation_binding` 1 箇所である。採った葉と全問い合わせの 2 経路が同時に生成した番号で義務を引く。報告はその義務の位置・束縛・所属を使い、番号自体を出さない |
| 交換・書き出し | `tests/`・`examples/`・`tools/`・`formal/` の交換器・読者に両欄を直接読む箇所は 0。交換の番号や期待の変更はない |
| 試験 | 関係するファイルは 5 件（`typeck/tests/{refine_check,refine_query,refinement}.rs`、`pipeline.rs`、`pipeline/proof_steps.rs`）。同じ出力の番号での照合、義務の順序・件数・内容・結果の確認であり、回復中の義務の次に来る番号を外部の期待として固定していない。ほかの参照は型検査内の公開出力への追記・採番か、採番前の内部の義務列である |

2026-11-28 の設計者の決定に従い、採らなかった試行で証明書が拒否されても内部診断を出す（終了 3）。別の経路が受理できる場合も、不正な証明書を解き手の不具合として検出する。既存の `recorder.finish(index)` の分岐は変えない。02-05 の文案を [R70.25 の行](../units.md#群-e--既定値の判断と引き渡し) に記録し、K10 の F4 では利用者のプログラムの受理差と区別した。

## 残りの所見

- L1。 `cli::text::HELP` に `--proof-steps=N` と run・check・test の一問い合わせあたりの上限であることを加えた。引数解析は変更していない。
- L4。D10 で反映する `proofSteps` の会計・選択値、開発用の環境変数、オプションと選択順、E0475・E0474 の解説を R70.25 の行に加えた。設計書本文の更新はその単位に残す。
- I1・I2。設定付きの交換入力では設定表を使う検査入口が必要で、製品既定値を変えれば形式検査の値も変わることを [R70.17 の申し送り](../r70.17/results.md#群-d-と段末への申し送り) に加えた。
- I3。 `TestCheck::request` と文書例は `proof_attempts: false` のままである。
- I4。全問い合わせの集計では、標準本体を除外しつつ依存の行番号の有無を決める。内訳で二度目の所有者の振り分けをしないため、到達しない `continue` は残らない。

## 退行試験と対照

| 試験と持ち主の境界 | 守る観測と既存試験との差 |
|---|---|
| `preprocessing_facts_survive_a_small_proof_budget`（型検査） | 束縛のリテラルとの等号、引数側のスロットと義務の型の等号、閉じた評価を必要とする枝の事実を型検査出力で確かめる。R70.14 の射影と照合の対照では、これらの経路が小さい予算で事実を失っても検出できない |
| `proof_budget_exhausts_the_query_without_losing_the_argument_relation`（実 CLI） | 250 要素のリストを非空を要求する引数へ渡す。750 steps では E0475、100,000 steps では診断なしで証明済みとなる。既存の CLI の予算試験は、前処理の停止を葉の E0474 と取り違える退行を検出できない |
| `cli_process_contracts` の追加確認（実 CLI） | 起動時の help で、構文と対象の三コマンドを読める。既存試験は usage の見出しだけを確かめる。引数解析の試験を重ねず、help の既存の実行に期待を足した |

試験に本番の差し込み口を追加していない。試験の削除・無効化はない。Rust の差分は本番で 36 行追加・15 行削除、試験で 97 行追加・1 行削除である。

R70.14 と同様に、製品の既定値だけを `DEFAULT_PROOF_STEPS = 1` に替えて型検査の試験を実行した。変更前は属性なしの入力で上の三つの事実がすべて失われた。変更後は属性なしと `@proofSteps(1)` の両方で三つとも保たれた。

リストの合流では、含意が 1 step で停止する場合にも関係の構築を観測できるよう、`related` に構築の成否だけを出す一時の記録を置いた。`destination_rule_follows_lean` の `[n, idT(x: n), 1]` を束縛して `List[Integer{v | 0 < v}]` を要求する入力を、製品既定値 1 の実 CLI で検査した。他の前処理は固定済みのまま、合流の接続だけを修正前後で比較した。修正前は値の候補があった一箇所で関係を作れず、修正後は同じ箇所で関係を作った。後続の義務は両方で E0475 が 2 件、終了 2 だった。観測用の記録は除き、製品既定値を 100,000 に戻して CLI を再ビルドした。

修正前後の実行ファイルで、同一の入力を `check --report=json --proof-steps=N` で検査した。両版の標準エラーは空であった。低い上限での主位置はどちらも引数リスト全体（バイト範囲 `[114, 864)`）である。この対照は [CLI の試験](../../../../../crates/benitoite/tests/cli_process/limit_reports.rs) の入力と同じで、共有の `.diag.json` の期待は変えていない。

| N | 修正前 | 修正後 |
|---:|---|---|
| 750 | E0474、終了 2 | E0475、終了 2 |
| 100,000 | 証明済みの葉 1、終了 0 | 証明済みの葉 1、終了 0 |

## 局所の検査

既定の機能を使い、Cargo はオフラインで実行した。時間は外側の実時間である。20 分に達したコマンドはない。

| コマンドまたは実行内容 | 終了と結果 | 実時間 |
|---|---|---:|
| `cargo build -p benitoite --bin benitoite`（基準版） | 0。実 CLI の対照用に構築 | 67 秒 |
| `cargo test -p benitoite --lib preprocessing_facts_survive_a_small_proof_budget`（製品既定値のみ 1） | 修正前は 101、三つの事実が消失。修正後は 0、対照 1 件成功 | 101.01 秒、18.79 秒 |
| 既定値 1 で `join_list_type` の関係を一時的に観測（実 CLI） | 修正前は関係なし、修正後は関係あり。初回は対照の要素型で括弧を誤り、E0406 を検出して入力を訂正した。既定値と観測箇所を戻した後の `cargo build -p benitoite --bin benitoite` も 0 | 対照の再実行 19.04 秒、復元後のビルド 17.87 秒 |
| 同じ入力を修正前後の実 CLI の二つの上限で検査し、`--help` を比較 | 0。診断・主位置・終了は上表のとおり。help は修正後にだけ掲載 | 1.70 秒 |
| `cargo test -p benitoite --test cli_process -- proof_budget_exhausts_the_query_without_losing_the_argument_relation cli_process_contracts` | 0。実 CLI の二件成功 | 29.55 秒 |
| `cargo build -p benitoite --all-targets` | いずれも 0。全ターゲットのビルド成功。試験の lint 修正後に再検査 | 33.82 秒、15.05 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 初回 101。新しい試験の列挙型のワイルドカード二箇所を `matches!` に替え、再検査は 0 | 38.34 秒、20.80 秒 |
| `cargo run -p benitoite --example gen_skill` の後に `git status` | 0。生成文書と埋め込み一覧の差分なし | 0.55 秒 |
| `scripts/check.sh --level work --base <B_WORK> --only fmt,lib_default,source_rules,spec_tally` | 整形は成功。既定の lib 全件（`cargo test -p benitoite --lib`）は 2,182 件成功、通信 6 件失敗、既存の ignored 34 件。work は終了 1 で停止し、後続の `source_rules` と `spec_tally` は未実行 | 117.80 秒 |
| `cargo test -p benitoite --lib -- preprocessing_facts_survive_a_small_proof_budget join_implication_uses_the_body_proof_budget destination_rule_follows_lean`（試験の lint 修正後） | 0。新しい対照と、合流の含意の上限・リスト要素型の既存試験の計 3 件成功 | 23.03 秒 |
| `cargo fmt --all -- --check`（試験の lint 修正後） | 0。整形差なし | 17.15 秒 |
| `cargo test -p benitoite --no-fail-fast --test cli_process --test test_command --test golden --test spec_examples --test skill_docs` | 101。141 件成功、通信を使う `golden_suite` 1 件のみ失敗 | 132.44 秒 |

lib の失敗はすべて `runtime::io::http::tests` で、ソケット操作が `Operation not permitted (os error 1)` になった。試験を除外せず、入力・期待・実行条件も変えていない。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

work の実行出力は 204,471 バイト、SHA-256 は `f30859c24c312cd594fd819e70480bf1685a55cd42401c4b20ef14e146e84356` である。

統合試験は `cli_process` 69 件、`test_command` 56 件、`spec_examples` 7 件、`skill_docs` 8 件がすべて成功した。`golden` は `testdata_components_match_their_text` が成功し、`golden_suite` は 940 ケース中、次の `testdata/network/` の 10 入力だけで不一致となった。Direct・Request ともソケット操作が `Operation not permitted (os error 1)` になった。参照インタプリタとの比較 296 件と check のコア IR 比較 83 件はすべて一致した。

- `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`
- `status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`
- `todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`

統合試験の実行出力は 25,965 バイト、SHA-256 は `24bd3a165b83be22fad0745d51f8a0bfa435c4810011cea8f0d9d656903929ee` である。

既存の診断表とゴールデンの `.diag.json` に変更はない。公開の型と署名、製品既定値も変えていない。R70.18 と編集箇所が重なる `cli/mod.rs` の差分は help の 1 行だけである。

## 処置の確認の後の N1〜N3

R70.C-fix2 の基準 B_WORK は `459970086586b3aba6c03dc7c391e4129a1fc4b9`、作業枝は `m014/r70.c-fix2` である。開始時の作業木に差分はなかった。

| 所見 | 処置 |
|---|---|
| N1（軽） | この作業では変更しない。`@proofSteps` を持つ入力の受理差は K10 の F4 で扱う。 |
| N2（軽） | `preprocessing_facts_survive_a_small_proof_budget` に `[1, one()]` を加えた。属性なしと `@proofSteps(1)` の両方で、`expr_types` のリストの要素型に `v = 1` が残ることを確かめる。 |
| N3（情報） | `cli::text::USAGE` に `(default: 100000)` を加えた。`cli_process_contracts` で実 CLI の表示を `DEFAULT_PROOF_STEPS` と照合する。既定値と引数解析は変えていない。 |

`one()` の結果型は `Integer{v | v = 1}` である。リテラル `1` に関係を足すと両要素の型が一致するため、含意の問い合わせなしでこの篩を選べる。先の対照では後続の義務の診断が同じだったため、今回の試験では合流後の型を直接確かめる。本番コードの差し込み口は追加していない。

対照では、`refine_ctx.rs` だけを固定予算に移す前の版（`76b277caf`）へ一時的に戻した。属性なしでは篩が残り、`@proofSteps(1)` では要素型が `Integer` になったため、追加した検査が失敗した。対照後、同ファイルを B_WORK と同じ内容に戻した。

### R70.C-fix2 の局所の検査

既定の機能を使い、Cargo はオフラインで実行した。

| 実行内容 | 終了と結果 | 実時間 |
|---|---|---:|
| `cargo test -p benitoite --lib preprocessing_facts_survive_a_small_proof_budget` | 旧実装は 101。固定予算へ戻すと 0、1 件成功 | 21.07 秒、22.40 秒 |
| `cargo test -p benitoite --lib` | 101。2,182 件成功、HTTP のソケット操作 6 件が `Operation not permitted`、既存の ignored 34 件 | 125.64 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットで警告なし | 58.32 秒 |
| `cargo fmt --all -- --check` | 0。整形差なし | 未計測 |
| `cargo test -p benitoite --test cli_process` | 0。実 CLI の 69 件成功 | 50.27 秒 |
| `cargo run -p benitoite --example gen_skill` の後に `git status` | いずれも 0。生成文書と埋め込み一覧の差分なし | 0.74 秒、0.27 秒 |

lib で失敗した試験は R70.C-fix の局所の検査と同じ 6 件である。試験を除外せずに実行した。出力は 203,635 バイト、SHA-256 は `bfcff25d8f9015513f1ea68f2af2a5816b19d1f2d994ee0cdc8ba36e77070751` である。

Rust の差分は本番で 1 行追加・1 行削除、試験で 20 行追加・2 行削除である。試験の削除・無効化はない。R70.19 の担当箇所に差分はなく、Git の書き込み操作は行っていない。
