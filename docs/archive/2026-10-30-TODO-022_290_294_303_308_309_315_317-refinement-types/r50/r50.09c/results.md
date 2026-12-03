# R50.09c の結果

基準 B_WORK と HEAD は `9c8d4cd01d01a46862a7df70437f9674eb866693`、ブランチは `m014/r50.09c` である。R50.09a の採用葉の観測と、その専用試験 1 件を取り除いた。案 B は Lean が出した照会を Rust で解き、Lean の実入口で再検査する。通常の型検査が選んだ証明の来歴を読む経路は、この比較にはない。 [署名 C1〜C4](../signatures.md#1-証明書)

## 変更したファイル

| ファイル | 変更 |
|---|---|
| [generate.rs](../../../../../crates/benitoite/src/typeck/generate.rs) | 式、リスト要素、if・match の合流の出どころを採用葉の観測へ登録する処理を戻した。 |
| [context.rs](../../../../../crates/benitoite/src/typeck/context.rs) | 観測専用の来歴表、その合流展開時の引き継ぎ、テスト構成の判定の差し込み口を取り除いた。各再試行は、通常の型検査と同じ宣言表付きの入口を呼ぶ。 |
| [refine_check.rs](../../../../../crates/benitoite/src/typeck/refine_check.rs) | 採用経路・位置・証明書・操作列の記録と専用試験を取り除いた。両経路の葉は従来の順で判定し、宣言表を渡す入口では整数射影の宣言を照合してから解く。 |
| `results.md` | 監査の判断、検査結果、中-7 の対応を記録した。 |

## 専用試験の監査

基準版の `typeck::refine_check::observation_tests::refine_observation_preserves_verdicts_and_records_selected_return` は、R50.09a の `9a32082c1660e947ed740b947a5cca10de339a27` で、案 A の再生に要る採用葉の来歴を調べるために加わった。R50.09b は record の二つの整数射影を検査した。採用葉の観測を有効にする呼び出しは、この試験内の `capture` 1 箇所だけだった。通常の型検査は `finish_refine_obligations` から宣言表付きの判定へ進む。案 B の応答は入力束と Lean の照会を受け取る。 [R50.09a の試行](../r50.09a/results.md#再開) [R50.09b の対照](../r50.09b/results.md#既定構成の入力ごとの比較)

| 試験内の場面 | 観察する契約 | 捕まえる退行 | 残る検査と重複 | 差し込み口の要否 |
|---|---|---|---|---|
| 全7入力の診断、義務、判定の比較 | 採用葉を記録しても、型検査の全診断と義務・判定が一致する。 | 記録付きの解き手を使うと、それまでの受理や診断が変わる。 | 通常の判定は `export_connection_examples`、`refinement_domains` と同じ7入力の CLI で確かめる。比較機能の有無での受理・全診断の照合は R50.09 が行った。 | 記録付きの分岐を要する。唯一の利用元とともに戻した。 |
| 明示 `return` の受理 | 採用葉1件に、値式のノード、値経路、葉番号、4前提、ゴール、整数 sort、証明書と操作を記録する。 | 採用葉の位置を `return` 自体にする。記録だけから前提や操作が欠ける。 | `export_connection_examples` がソースの受理を確かめる。案 B では Lean の照会に対する応答と再検査で鍵・前提・sort・操作の契約を確かめる。Rust の採用葉の来歴は案 A の再生用だった。 | 来歴表と証明書の記録を要する。案 B の受け入れ条件から外れた。 |
| 前提を欠く明示 `return` の E0474 | 振る舞いとして E0474 で拒否し、観測には採用葉を出さない。 | 正値の前提なしで受理する。棄却した試行の記録が混ざる。 | `export_connection_examples` が拒否・診断全件の符号・一次位置を照合する。案 B の採否は Lean の再検査が確かめる。 | 拒否の確認は通常の入口でできる。棄却した Rust の試行の記録は案 A の用途だった。 |
| record の二つの正値欄 | 元のゴールに現れる射影の位置が欄0・欄1の順で、構成値に2欄ある。 | 観測に片方の射影だけが届く。葉の分解が別の形になる。 | `record_field_projection_typecheck` が受理、前提不足・偽の欄の E0474、手数上限の E0475、Scope の本体上限の E0519 を確かめる。案 B では `record_field_projection_exchange` と Lean の再検査が元の射影付き連言を確かめる。 | 内部の葉の数・順・問い合わせを固定するには要する。欄の型付けと交換の契約は既存の入口で確かめられる。 |
| 依存呼出し・U64 の返却 | 診断なしで受理する。採用葉は表示する。 | 型検査の受理が変わる。 | 入力そのものを `export_connection_examples` が検査する。 | 受理の確認には不要である。 |
| 展開付きの返却・`need(xs: [x])` | 診断なしで受理する。採用葉は表示する。 | 展開した要素や実引数の篩の判定が変わる。 | 通常の型検査には `list_spread_is_not_specialized`、`list_literal_elements_satisfy_refined_element` の正負と同じ入力の CLI がある。`need(xs: [x])` の交換は案 B の固定対照を使う。 | 受理の確認には不要である。表示した葉の数・来歴・操作に個別のアサーションはない。 |

観測が記録する来歴に独立した呼び出し元がなく、受理・拒否を確かめる試験が通常の入口にあるため、差し込み口と専用試験をまとめて戻した。観測の補助と本体の差分は合計34行追加・378行削除、専用試験は189行削除である。新規試験は0件である。

## 中-7 の対応

群 B の所見「中-7 案 A から外した保証の対応表が無い」と、取りまとめが用意した保証の対応表を照合した。次表の5行は R50.09c の範囲で対応先を確認した。群 C の受け入れでは、この表を使って取りまとめが未処置0を確認する。 [群 B の所見](../../reviews/RV-R50-replanC.md#中-7-案-a-から外した保証の対応表が無い) [保証の対応表](../replan-c/results.md#案-a-で予定していた保証の扱い)

| 保証の対応表の行 | R50.09c での扱い |
|---|---|
| 観測の有無で受理・全診断・判定が等しい | 旧試験は基準版で再実行した。段のスレッドで観測を有効にする旧条件は対応表で撤回済みである。今回の候補版は通常の CLI で同じ7入力の判定と診断を確かめた。 |
| 全外部照会の来歴と鍵 | Lean が発行した鍵を用いる。Rust の来歴表を戻した。鍵の同一性と代表の破損の確認は L.07a/b・.09 の担当である。 |
| Rust が採用した葉の全件再生 | P1 は Rust の受理入力を Lean の実入口が受理することを求める。案 B の局所の再検査では、使わなかった応答も検査の対象に含む。全入力での確認は群 F に残る。 |
| 再試行、手数超過、入れ子・合流・引数・欄の来歴 | 通常の狭い前提、全文脈での再試行、手数超過後の再試行の呼び出しを残した。Rust の来歴を強制する旧条件は対応表で撤回済みであり、入力の正負、予算、表示の採否は .09・.15・L.07a/b の担当である。 |
| 証明書・前提・sort・操作列 | 同じ Lean 照会への応答を L.07b の実入口で検査する。Rust と Lean の採用葉の前提列を一致させる旧条件は、対応表で撤回済みである。 |

## 完了条件と局所検査

Cargo は全実行で `CARGO_TARGET_DIR=<target>`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` を指定した。`<target>` は共有の Cargo 出力先、`T` は作業木外の一時ディレクトリである。書き出しの統合試験が作る成果物は、試験の既存の出力先検査に従って `<repo>/target/` に出た。外側の所要時間を示す。最大常駐量は採取の割り当てがないため未取得である。

| 対象 | 実行したコマンド | 終了・出力 |
|---|---|---|
| 基準版の観測試験 | `cargo test -p benitoite --lib refine_observation_preserves_verdicts_and_records_selected_return -- --nocapture` | 終了0、39.86秒。`1 passed; 0 failed; 0 ignored; 0 measured; 2171 filtered out`。7入力の全診断と義務・判定が観測の有無で一致した。 |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 終了0、54.45秒。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 54.39s``。 |
| 既定構成の全ターゲットの Clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0、17.63秒。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.51s``。 |
| 整形 | `cargo fmt --all -- --check` | 終了0、3.88秒。出力なし。 |
| 通常の型検査 | 同じ7入力に `<target>/debug/benitoite check --diagnostics=json <入力名>.bnt` | 7件で1.48秒。受理6件は終了0、診断0件。負例は終了2、診断1件。一次位置を含む E0474 の全欄は R50.09 の記録と一致した。 |
| 書き出しと篩の領域 | `cargo test -p benitoite --test desugar_export --test refinement_domains --no-fail-fast` | 終了0、35.06秒。`desugar_export` は `86 passed; 0 failed; 2 ignored`、`refinement_domains` は `80 passed; 0 failed; 0 ignored`。`export_connection_examples` と `record_field_projection_typecheck` はともに `ok`。 |
| 案 B の応答の試験 | `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 終了0、22.63秒。`record_field_projection_exchange` と `accounting_rejects_missing_work_and_reservation_overflow` が `ok`、`2 passed; 0 failed; 0 ignored`。 |
| 案 B の応答のビルド | `cargo build -p benitoite --features formal-exchange --example answer_proof_queries` | 終了0、0.94秒。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.88s``。 |
| 案 B の照会・応答・実入口の再検査 | 下の「案 B の局所比較」の三つのコマンドを固定3入力と通常の書き出し1入力に実行 | 固定3入力は計3.06秒、通常の書き出し1入力は1.37秒。計24照会が `proved`、4入力を実入口が受理した。 |
| 案 B の鍵・前提・操作の正負 | `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 終了0、13.87秒。鍵の path・index はどちらも `exit=1 … reason=missing or duplicate response`、前提順・sort の改変は `exit=1 … recorded queries differ from the recalculated query document`、操作欠落は `exit=1 … reason=rejectedCertificates`。 |

### 通常の型検査の対照

基準版の専用試験と同じソースを使った。先頭4件は `crates/benitoite/tests/desugar_export/` の固定入力、末尾3件は基準版の `refine_check.rs` の `RECORD`・`SPREAD`・`LIST` である。CLI 用の各入力の末尾に空の `main` を加え、相対ファイル名で検査した。負例で期待した診断 JSON は R50.09 の記録から固定した。 [R50.09 の判定と診断](../r50.09/results.md#局所-rust-検査)

| 入力 | 基準版の試験の出力 | 候補版の CLI の出力 |
|---|---|---|
| `connection-proof.bnt` | `diagnostics=0 accepted=true leaves=1` | `exit=0 diagnostics=0` |
| `connection-proof-rejected.bnt` | `diagnostics=1 accepted=false leaves=0` | `exit=2 diagnostics=1`、E0474、2行10–11列 |
| `connection-dependent.bnt` | `diagnostics=0 accepted=true leaves=1` | `exit=0 diagnostics=0` |
| `connection-return-u64.bnt` | `diagnostics=0 accepted=true leaves=0` | `exit=0 diagnostics=0` |
| record の二つの正値欄 | `diagnostics=0 accepted=true leaves=2` | `exit=0 diagnostics=0` |
| `[x, ..xs, x]` | `diagnostics=0 accepted=true leaves=2` | `exit=0 diagnostics=0` |
| `need(xs: [x])` | `diagnostics=0 accepted=true leaves=1` | `exit=0 diagnostics=0` |

```json
{"kind":"check","severity":"error","code":"E0474","message":"the refinement condition is not satisfied","primary":{"file":"connection-proof-rejected.bnt","start":{"line":2,"column":10,"offset":59},"end":{"line":2,"column":11,"offset":60},"label":""},"secondary":[],"notes":[],"helps":[]}
```

### 案 B の局所比較

固定入力は `formal/tests/test_proof_recheck.py` の `fixtures(T)` が作る3文書を用いた。通常の書き出しには、統合試験中の `export_connection_examples` が作った `connection-{corpus,builtins,stdlib}.json` を用いた。表の照会数・鍵・操作数・採否は R50.09、R50.09b の結果と固定入力の規則から先に定めた。実行した `surfaceCheck` の SHA-256 は `6123f89c3e8b54da3d8bf0d84b0b4acd91b4f8dc04ec1d4eddf0d0ddb87e0dcf` である。 [R50.09 の実行の再現](../r50.09/results.md#実行の再現) [R50.09b の固定入力](../r50.09b/results.md#固定入力と通常の交換)

以下の `Q` は `formal/.lake/build/bin/surfaceCheck`、`R` は `<target>/debug/examples/answer_proof_queries` である。`CORPUS`、`BUILTINS`、`STDLIB` は各入力束の3文書、`T` は入力ごとの出力先とする。二つ目のコマンドの後で `basis`・`round`・`queriesSha256` を確認し、R50.09 の再現手順に従って実バイトを参照する索引を作った。

```sh
"$Q" "$CORPUS" "$BUILTINS" "$STDLIB" "$GROUP" "$CASE" "$T/initial.json" \
  --write-queries "$T" --proof-multiplier 10 --proof-steps 100000
"$R" "$CORPUS" "$BUILTINS" "$STDLIB" "$T/queries.json" "$T/responses.json"
"$Q" "$CORPUS" "$BUILTINS" "$STDLIB" "$GROUP" "$CASE" "$T/recheck.json" \
  --read-answers "$T/answer-index.json" --write-queries "$T/next" \
  --write-certificates "$T/certificates" --proof-multiplier 10 --proof-steps 100000
```

| `GROUP/CASE` | 照会の出力 | Rust の応答の出力 | Lean の再検査の出力 |
|---|---|---|---|
| `certificate-scan/return` | `exit=0 stage=collected ok=false rows=6 key=([0, 0, 1, 0, 0], 0)` | `exit=0 proved=6`、各1,050操作 | `exit=0 stage=rechecked ok=true round=1 used=1 unused=5 rejected=0` |
| `certificate-scan/list` | `exit=0 stage=collected ok=false rows=6 key=([0, 1, 1, 0, 0, 1, 0, 0], 0)` | `exit=0 proved=6`、各1,050操作 | 同上 |
| `certificate-scan/record` | `exit=0 stage=collected ok=false rows=6 key=([0, 0, 1, 0, 0], 0)` | `exit=0 proved=6 operations=[9474, 9474, 6737, 9474, 9474, 6737]` | 同上 |
| `golden/connection-proof.bnt` | `exit=0 stage=collected ok=false rows=6 key=([0, 0, 1, 0, 0], 0)` | `exit=0 proved=6`、各1,050操作 | 同上 |

明示 `return` の鍵の path・index の改変では再検査が終了1となった。操作を欠く未使用の応答は、別の応答によって実入口が受理できる場合も、交換全体が終了1となった。

```text
bad unselected answer: strict acceptance retained, exchange rejected
```

### 既定構成の lib 全件

`cargo test -p benitoite --lib` は終了101、118.74秒。出力は次のとおりである。

```text
test result: FAILED. 2131 passed; 6 failed; 34 ignored; 0 measured; 0 filtered out; finished in 117.50s
```

失敗した6件はすべて `runtime::io::http::tests` のソケット作成が `Operation not permitted`（OS エラー1）で拒否された、sandbox の既知の失敗である。試験名は次のとおりである。 [R50.09 の同じ6件](../r50.09/results.md#局所-rust-検査)

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

`proof::steps::tests::recorded_actions_replay_to_the_same_state` は `ok` だった。

### 差分の検査

`git diff --check` は終了0。下の指定の検査は該当0行で、`grep` は終了1だった。

```sh
git diff 9c8d4cd01d01a46862a7df70437f9674eb866693 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

`rg` で Rust の本体・試験・example を検索し、外した観測の型、来歴表と観測の入口の参照は0件だった。差分を読んで、値経路から型経路へ進む条件、問い合わせの失敗の伝播、宣言表を渡す整数射影の照合、義務ごとの上限と再試行が従来どおりであることを確かめた。

## 計画との差と申し送り

計画との差はない。R50.09c の監査で、中-7 の対応表の5行に未処置は0件だった。群 C の受け入れでは、取りまとめが同表と本記録を照合する。R50.09 が記録した展開の交換での `UnsupportedKey` は、本単位では再検査していない（未実施）。全入力の P1 の判定は予定の全比較で行う。 [R50.09 の展開の対照](../r50.09/results.md#完了条件の確認)

| 取りまとめの担当 | 本単位の実行 | 見込み |
|---|---|---|
| 作業末の work（既定 lib、関連統合試験、Clippy、fmt、規約検査） | 未実施 | 不明 |
| sandbox 外の HTTP 試験と別機の実行、全比較 | 未実施 | 不明 |
| 群 C の独立レビュー、処置の確認、受け入れ | 未実施 | 不明 |

## 作業末の work（取りまとめ）

基準は `9c8d4cd01d01a46862a7df70437f9674eb866693`。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 9c8d4cd01d01a46862a7df70437f9674eb866693 --test desugar_export --test refinement_domains` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally |
| 終了状態と時間 | 終了 0、外側の時間 177 秒、`selected checks passed` |
| lib | `2137 passed; 0 failed; 34 ignored`（専用の試験 1 件を戻したので前の単位より 1 件少ない） |
| 統合試験 | `desugar_export` `86 passed; 0 failed; 2 ignored`、`refinement_domains` `80 passed; 0 failed` |
| 記録 | 生のログ 212,856 バイト、SHA-256 `c6059002073ba1e6be522279944930892c28121d4173c885fd76fda8959b4979` |

## 群 C のレビューの追試

基準 `9c8d4cd01`（R50.11）と変更後 `cef282c8e` を既定構成でビルドした。同じ一時のソースの写しで、確認対象の Rust 本体の三ファイルを二版の間で切り替えた。履歴からファイルへ書き直して更新時刻を更新し、両版の Cargo の成果物で `fresh=false` を確かめた。 [採取と照合の台本](compare-checks.py)

`compare-checks.py instrument <写し>` で試験の写しに採取を足し、各版で `cargo test --offline --locked -p benitoite --test golden --test refinement_domains --no-run --message-format=json` を実行し、得た試験の実行ファイルを退避した。各実行ファイルをクレートのディレクトリから `--test-threads=1 --nocapture` で実行した。元の期待の検査も実行した。`compare-checks.py compare <基準ログ> <変更後ログ>` で、ゴールデンは入力のパス・方式、篩の領域は入力のファイル名・バイト列・同じ入力の出現順で照合した。型検査は受理・拒否と JSON の診断列全体、CLI は終了値と診断列全体を照合した。文章形式を明示する CLI の入力では、その診断の出力を採った。

| 対象 | 各版の記録 | 新規受理 | 新規拒否 | 診断の差 |
|---|---:|---:|---:|---:|
| ゴールデンの CLI（Direct 803、Request 343、fmt と fmt-check 29） | 1,175 | 0 | 0 | 0 |
| ゴールデンの内部の型検査（run 320、check 71、ベンチ 14） | 405 | 0 | 0 | 0 |
| `refinement_domains` | 650 | 0 | 0 | 0 |

CLI の終了値の差も 0 件であった。ゴールデンは両版とも 846 入力を走らせ、VM と参照実行器の差分検査 296 件、check のコア IR の検査 71 件で一致した。両版のゴールデン試験は終了 101 であった。ネットワークの 10 入力の Direct と Request が、両版ともソケット作成時の `Operation not permitted` で期待の出力に達しなかった。`refinement_domains` は両版とも 80 試験が成功した。

| 生の採取ログ | バイト数 | SHA-256 |
|---|---:|---|
| ゴールデン、基準 | 570,056 | `1ccdb223f2de6b1cdb5683fdb268b1496e895581e843b9e7e386132272f02119` |
| ゴールデン、変更後 | 570,056 | `1c5a33a9aa3525cb77e551f3cf1de62c954ace6b83dea7e4401229aba67dee63` |
| 篩の領域、基準 | 2,013,579 | `0a6304aa58a4f5d928346fde7c7c560c9de76a33d18f5866bfc43bb507d497a4` |
| 篩の領域、変更後 | 2,013,579 | `146166b4cddd1bd536e3345c84da19ce5adb55d57c236b5634f776bb09f5c122` |
