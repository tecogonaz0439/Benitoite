# K10.01 選んだ上限の保存

2026-11-28。基準 `B_WORK` は `a94fa21d50d0a9122db3add6d8450e68fa1fa709`（`m014/k10.01` の作業開始時）。型検査で選んだ上限の値と出どころを保存した。上限を選ぶ規則、通常の受理と拒否、診断の符号・主位置・終了状態、交換の書き出しは変更していない。

## 変更と署名

| ファイル | 変更 |
|---|---|
| [`typeck/mod.rs`](../../../../../crates/benitoite/src/typeck/mod.rs) | S01。 `TypeckOutput` に `pub(crate) selected_body_proof_steps: BindingMap<crate::proof::query::StepLimit>` を追加した。公開の読取りは `pub fn selected_body_proof_steps(&self, body: crate::base::BindingId) -> Option<crate::proof::query::StepLimit>` の一つだけである。 |
| [`typeck/generate.rs`](../../../../../crates/benitoite/src/typeck/generate.rs) | S02。 `check_function` は `Body::for_definition` が成功した直後に、定義の `BindingId` で選択済みの `StepLimit` を記録する。再推論で値と出どころの両方が一致する場合は最初の記録を保ち、不一致または上限未解決の場合は既存の `report_body_error` で内部エラーを報告する。 |
| [`pipeline.rs`](../../../../../crates/benitoite/src/pipeline.rs) | 試験だけを変更した。プロジェクトを検査して脱糖し、通常の関数と実装メソッドを `CoreDef.binding` で照合する。既存の到達範囲の試験には未検査と全件検査の読取りを加えた。 |
| [`typeck/tests.rs`](../../../../../crates/benitoite/src/typeck/tests.rs) | 設定表を受け取らない低水準入口と、ハンドラの再推論を通る本体の対照を追加した。 |

`Body::for_definition` の署名と、`resolve_limits`・`proof_limit_for_module`・`function_limit` の選択は維持した。低水準入口は引き続き設定表を受け取らず、有効な所有者には従来どおり既定を使ってから属性を適用する。実装メソッドはこの時点では属性を持たず、所属に従って継承する。

## 試験の作成時の関門

| 試験 | 守る観測と捕まえる退行 | 既存の試験で届かない理由 |
|---|---|---|
| `selected_body_proof_steps_follow_core_bindings_without_queries` | 全 6 利用者本体の値と出どころを、CLI 指定なし・ありの 2 条件で照合する。入口は 17,000（入口設定）または 23,000（CLI）、属性付きは 9,000（整数のソース位置も照合）、一方の依存は 100,000（依存設定）、もう一方は 100,000（既定）または 23,000（CLI）である。同名の関数とメソッドを依存ごとに区別する。同値の既定への置換、入口設定の流用、名前による取り違え、問い合わせのない本体の記録漏れ、定数と生成 getter の混入を捕まえる。 | 既存の上限の試験は設定の選択と葉の判定を調べる。問い合わせのない本体の表や、脱糖後の束縛からの読取りは確かめない。 |
| `cli_entry_checks_reachable_standard_bodies_only` への追加 | 未到達の関数は `None` であり、同じ `List.filter` でも全件検査で本体を検査すれば `Some(100_000, Default)` となる。宣言を読んだだけで記録する退行、実際に検査した標準のソース本体を落とす退行を捕まえる。 | 既存の試験は飛ばした宣言と後続段の成功を観測する。宣言に対する上限の読取りは観測しない。 |
| `selected_body_proof_steps_at_the_low_level_entry` | 設定を読み込んだプロジェクトでも、低水準入口の本体は 100,000（既定）であり、型クラスの本体なしの宣言は `None` である。入口によって選択済みの値が保存されない退行、未検査の宣言に値を補う退行を捕まえる。 | 設定表を渡すパイプラインの試験からは低水準入口の契約を確認できない。 |
| `selected_body_proof_steps_survive_handler_reinference` | 再推論を実際に行う属性付き本体で、受理と 9,000・属性位置を保つ。等しい選択を拒む退行、再推論で上限を取り直す退行を捕まえる。 | 一巡で決まる本体の試験では同じ束縛への二回目の記録に届かない。 |

いずれも本物の名前解決と型検査を使い、上限は本番用の S01 から読む。再推論の対照は、既存のテスト用観測値で実際に再推論したことを確かめる。新しいフラグ、差し替え用引数、テスト専用の公開口は加えていない。既存試験は削除していない。本番の Rust は 37 行追加、試験の Rust は 233 行追加・2 行削除である。

## 省略と不変条件

| 分岐 | 省略するデータと理由 |
|---|---|
| `TypeckOutput::selected_body_proof_steps` の `get`・`copied` | 記録がなければ `None` をそのまま返す。未到達・未検査と、既定値を選んだ本体の `Some` を区別する。交換対象の本体に値がない場合の拒否は後続の書き出しで行う。 |
| `check_function` の `let Some(limit) … else` | 本体の文脈なのに上限が解決していない状態は、既定ではなく内部エラーである。所有者や設定表の欠落を `Body::for_definition` が検出した場合も、従来の内部エラー経路から先へ進まない。 |
| 記録表の `match` | 未登録の束縛にだけ挿入する。等しい再試行は重複を作らず、値か出どころが違う再試行は内部エラーを報告して元の記録を上書きしない。 |
| 本体検査に入らない定義 | 本体なし・無効の宣言は既存の早期分岐、未到達は既存の到達範囲の判定が本体検査を行わない。定数の初期化は別の入口、生成 accessor/tester は `check_function` を通らない。上位クラス用の単位と Lean の標準固定表にも登録経路はない。Rust の標準ソースの本体を実際に検査した場合の値は、Lean の標準固定値と区別する。 |

本番差分に `unwrap_or`、`=> true`、`continue`、`filter_map` の追加はない。既存の再推論の `continue` は変更せず、その前の記録を次の巡で照合する。試験の `unwrap_or_else` は期待表にない本体・重複した本体を失敗にする。標準ソースを利用者本体の照合から分ける `filter` は `DefOrigin` を使う。期待表を空にする検査により、利用者本体が誤って標準扱いになった場合も欠落として失敗する。

## 検査

コマンドの外側の時間を記録した。最大常駐量は未取得（計画上の非採取）。Cargo は `CARGO_NET_OFFLINE=true`、生成先は `<tmp>/target` とした。対照のための差分は実行直後に戻し、製品と試験の最終差分に含めていない。

| コマンドと条件 | 終了・出力の要約 | 外側の時間 |
|---|---|---:|
| `git rev-parse HEAD` | 0。指定の `B_WORK` と一致。 | 未計測 |
| `cargo test -p benitoite --lib selected_body_proof_steps`（S01 の読取りのみ） | 101。問い合わせなしの属性付き本体と低水準入口の両方で、期待した `Some` に対して `None`。 | 98.49 秒 |
| `cargo fmt --all` | 0。Rust 差分を整形。 | 4.28 秒 |
| `cargo test -p benitoite --lib selected_body_proof_steps`（保存を接続） | 0。3 件成功。ハンドラ再推論の対照を含む。 | 17.99 秒 |
| `cargo test -p benitoite --lib -- selected_body_proof_steps cli_entry_checks_reachable_standard_bodies_only`（保存処理だけを除いた対照） | 101。4 件とも期待した `Some` に対して `None`。 | 17.75 秒 |
| `cargo test -p benitoite --lib typeck::tests::selected_body_proof_steps_survive_handler_reinference`（再推論時だけ出どころを変えた対照） | 101。9,000 は同じまま `Function` を `EntryPackage` にすると、符号・主位置なしの `Internal` となり、受理を期待する試験が失敗した。 | 17.65 秒 |
| `cargo test -p benitoite --lib pipeline::` | 0。24 件成功、既存の 6 件は `ignore`。 | 11.17 秒 |
| `cargo test -p benitoite --lib typeck::` | 0。632 件成功、既存の 2 件は `ignore`。 | 44.42 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットのビルド成功。 | 57.57 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットで警告なし。 | 40.83 秒 |
| `cargo test -p benitoite --lib typeck::tests::selected_body_proof_steps_at_the_low_level_entry`（17,000 の設定を読み込んだことの確認を追加） | 0。1 件成功。 | 2.02 秒 |
| `cargo fmt --all -- --check` | 0。初回・最終差分とも整形差分なし。 | 4.61 秒、4.78 秒 |
| `git diff --check` | 0。初回・最終差分とも空白の指摘なし。 | 0.56 秒、0.57 秒 |

今回の局所試験はネットワークを使わない。既定 lib 全件で既知の sandbox の通信制約に該当するのは、次の `runtime::io::http::tests` の試験である。ここでは実行していない。ゴールデンのネットワーク入力 10 件と手書き Skill の `Http.listen` の例も今回の対象外である。[既定 lib の記録](../../r70/r70.d-fix/results.md#sandbox-の通信制約による失敗)・[統合試験の記録](../../r70/r70.13/results.md#検査)

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

## 計画との差と申し送り

S01/S02 の署名・対象に計画との差はない。比較器と writer、属性を許す実装メソッドの構文、通常の CLI 報告は変更していない。既定 lib 全件を含む作業末の共通検査は、割り当てどおり取りまとめが `mpgz690edgew` で実行する。

K10.11 は実装メソッドの明示属性を本体の束縛に対応させる。K10.02 は設定表を使った検査の結果を `CoreDef.binding` で引き、S04 の `effectiveProofSteps` に選択済みの値を書く。利用者の実在する書き出し対象本体で `None` なら交換の誤りとして拒み、独立入力の継承用 `null` と混同しない。上位クラス用の単位は利用者本体の件数に含めず、標準固定表の値を Rust の通常検査で選んだ値から置き換えない。
