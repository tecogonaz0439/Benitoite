# R30.16 実装の結果

2026-11-18。基準 B_WORK / HEAD は `a76f10383b1feeccab3a5066145a487a9adfc961`（ブランチ `m014/r30.16`）である。git は読み取りだけを行い、コミット・取り込みは行っていない。

## 実装と変更したファイル

直接の `Scope.checkPathInAt` の既知入力を、pattern の形式、対象の形式、絶対形どうしの所属の順で検査する。形式不良は E0459 / E0460、不所属は E0462 とする。At の解析には固定署名の `parse_pattern_text` / `parse_target_text` を用いる。起点の環境や OS の現在値は読まない。

| ファイル（`<repo>/` からの相対パス） | 変更と理由 |
|---|---|
| `crates/benitoite/src/typeck/scope/accept.rs` | 既知入力の判定と E0459 の診断の補助を追加した。絶対形どうしだけを所属判定へ渡す |
| `crates/benitoite/src/typeck/checked_args.rs` | 読者の追随。既存の定数引数の取得・直接呼び出しの同定・診断の順序と位置の処理へ At を接続した。bases を除いた pattern / path の位置を指定する |
| `crates/benitoite/src/typeck/scoped_calls.rs` | 読者の追随。既知 pattern の解析失敗が添字選択で先に E0520 になっていたため、形式不良と入力記録の欠落を私有の `AtLiteralError` で分けた。形式不良だけを E0459 にし、両方とも引き続き拒否する |
| `crates/benitoite/src/typeck/scope/accept_tests.rs` | 完了条件4件を、型検査の公開入口を通す表の試験として追加した。26行を、宣言順と並べ替えた名前付き引数の2通り、計52入力で確認する |
| `crates/benitoite/src/typeck/scoped_calls_tests.rs` | 既存の `at_literal_pattern_selects_based_index` の不正 pattern の拒否行を残し、符号を J-R30-2 の E0459 に更新した。実装出力に合わせるための期待の緩和ではなく、今回の完了条件に明記された診断変更である |
| 本ファイル | 実装・検査・申し送りの記録 |

`local.rs` は変更していない。旧 API の診断の実際の持ち主は `checked_args.rs` だった。依頼文の写しと `units.md` / `detail.md` の対象節に食い違いはないが、計画のファイルと実コード上の診断の所在にこの差があった。上記2ファイルの読者の追随は取りまとめの補足の許可による。

起点付き・secrets・相対形 / home の対象・動的入力は、静的な不所属の対象にしない。解析の失敗を Top や空の範囲に置き換える処理は追加していない。新しい固定署名・誤りの構成子・後の単位用の `#[cfg(test)]` 項目はない。`AtLiteralError` はこの単位で本番から呼ぶ私有の分類である。

## 完了条件の個別実行

以下はリポジトリの根で実行したコマンドと出力である。コマンド実行には `rtk proxy` を用い、生の cargo 出力を取得した。

### `at_known_invalid_pattern_is_reported`

済み。終了 0、外側時間 7.53 秒。

```sh
cargo test -p benitoite --lib -- --exact typeck::scope::accept_tests::at_known_invalid_pattern_is_reported
```

```text
test typeck::scope::accept_tests::at_known_invalid_pattern_is_reported ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2075 filtered out; finished in 0.67s
```

### `at_known_invalid_target_is_reported`

済み。終了 0、外側時間 0.78 秒。

```sh
cargo test -p benitoite --lib -- --exact typeck::scope::accept_tests::at_known_invalid_target_is_reported
```

```text
test typeck::scope::accept_tests::at_known_invalid_target_is_reported ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2075 filtered out; finished in 0.64s
```

### `at_absolute_outside_is_reported`

済み。終了 0、外側時間 1.10 秒。

```sh
cargo test -p benitoite --lib -- --exact typeck::scope::accept_tests::at_absolute_outside_is_reported
```

```text
test typeck::scope::accept_tests::at_absolute_outside_is_reported ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2075 filtered out; finished in 0.96s
```

### `at_based_pattern_is_not_reported_as_outside`

済み。終了 0、外側時間 2.03 秒。

```sh
cargo test -p benitoite --lib -- --exact typeck::scope::accept_tests::at_based_pattern_is_not_reported_as_outside
```

```text
test typeck::scope::accept_tests::at_based_pattern_is_not_reported_as_outside ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2075 filtered out; finished in 1.90s
```

## 表の行

以下の「受理」は診断に誤りがないことを確認した行である。pattern / target の入力は文字列の内容で示し、`pattern` / `path` は動的な関数引数とする。`badPattern` は定数 `"/data/*/x"`、`badTarget` は定数 `"/data//x"` である。各行の対応する Lean の定義名は試験ソースにコメントで記した。

| 試験 | 行名 | pattern | target | 期待 |
|---|---|---|---|---|
| invalid pattern | both invalid | badPattern | badTarget | E0459 |
| invalid pattern | unknown target | `{unknown}/x` | path | E0459 |
| invalid pattern | invalid based pattern | `{root}/data//x` | `/data/x` | E0459 |
| invalid pattern | valid based pattern | `data/**` | `/data/x` | 受理 |
| invalid target | known pattern | `/data/**` | badTarget | E0460 |
| invalid target | unknown pattern | pattern | `a/../b` | E0460 |
| invalid target | invalid home target | `{home}/**` | `~user/x` | E0460 |
| invalid target | valid relative target | `/data/**` | `data/x` | 受理 |
| absolute outside | outside tree | `/data/**` | `/other/x` | E0462 |
| absolute outside | component boundary | `/data/**` | `/database/x` | E0462 |
| absolute outside | exact excludes child | `/data` | `/data/x` | E0462 |
| absolute outside | tree root | `/data/**` | `/data` | 受理 |
| absolute outside | tree child | `/data/**` | `/data/x` | 受理 |
| absolute outside | exact match | `/data` | `/data` | 受理 |
| based pattern | root base | `{root}/data/**` | `/other/x` | 受理 |
| based pattern | cwd base | `{cwd}/data/**` | `/other/x` | 受理 |
| based pattern | home base | `~/data/**` | `/other/x` | 受理 |
| based pattern | work base | `{work}/data/**` | `/other/x` | 受理 |
| based pattern | tmp base | `{tmp}/data/**` | `/other/x` | 受理 |
| based pattern | secrets | `{secrets}` | `/other/x` | 受理 |
| based pattern | relative target | `/data/**` | `other/x` | 受理 |
| based pattern | home target | `/data/**` | `~/other/x` | 受理 |
| based pattern | different bases | `{root}/data/**` | `other/x` | 受理 |
| based pattern | dynamic pattern | pattern | `/other/x` | 受理 |
| based pattern | dynamic target | `/data/**` | path | 受理 |
| based pattern | absolute outside | `/data/**` | `/other/x` | E0462 |

## 修正前の失敗の確認と途中の検査

基準版の本番ソースに追加試験だけを置いて、次を実行した。git の復元操作は使わず、`git show` の出力をファイルへ写してから、保存してあった実装を戻した。

```sh
cargo test -p benitoite --lib typeck::scope::accept_tests::at_
```

```text
both invalid: left: [Some(E0520)] / right: [Some(E0459)]
known pattern: left: [] / right: [Some(E0460)]
outside tree: left: [] / right: [Some(E0462)]
absolute outside: left: [] / right: [Some(E0462)]
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 2072 filtered out; finished in 1.91s
```

この確認より前の試行では、試験の定数名を大文字で始めて E0201 にした誤り、At の接続だけを外したため未使用の補助に warnings=deny がかかった誤り、名前付き引数が必須の入口へ位置引数を渡して E0449 にした誤りがあった。いずれも試験の準備・確認手順の誤りとして修正し、上の基準版の確認を取り直した。これらの失敗を退行の確認の根拠にはしていない。

実装途中の scope 関連の検査は、最終の本番コードと同じ内容で次の結果となった（この後の差分は試験の Lean 定義名のコメントの修正だけである）。外側時間は未計測。

```sh
cargo test -p benitoite --lib typeck::scope
```

```text
test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 2026 filtered out; finished in 3.72s
```

添字選択の既存試験で不正 pattern の診断が E0520 という旧期待で失敗したことも確認した。拒否行を保持し、J-R30-2 の E0459 に更新した後で上の結果となった。

再帰の枠の退行を途中で確認した。新しい処理を再帰の振り分け関数へ置かず、診断の生成は `#[cold]` / `#[inline(never)]` の補助へ分けた。外側時間は未計測。

```sh
cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack_
```

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2066 filtered out; finished in 1.34s
```

既存の長い試験5件は既定の ignore であり、本作業では追加・変更していない。

## 局所の最終検査

局所の検査は以下の順で行った。lib 全件と単位の途中の検査は、この並びの最後に各一度実行した。

| コマンド | 終了 | 外側時間（秒） | 結果 |
|---|---:|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | 29.80 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 29.71s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 7.87 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.73s`` |
| `cargo fmt --all -- --check` | 0 | 3.75 | `出力なし、整形済み` |
| `cargo test -p benitoite --lib` | 101 | 99.52 | `test result: FAILED. 2037 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 99.36s（sandbox の既知の失敗6件）` |
| `cargo test -p benitoite --lib typeck::scope` | 0 | 3.46 | `test result: ok. 49 passed; 0 failed; 1 ignored; 0 measured; 2026 filtered out; finished in 3.35s` |

lib 全件の失敗は、次の6件だけである。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

各件の失敗はソケット操作の拒否であり、出力は次のとおりである。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

これらを「sandbox の既知の失敗」として区別する。その他の lib の失敗はない。スタック上限の既定の5件は lib 全件でも成功した。

`cargo fmt --all` で整形した後、上表の `--check` を通した。`git diff --check` も終了0であった。最終検査の各 cargo コマンドには20分の上限を設け、超えたコマンドはなかった。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   型検査の公開入口から返る診断と受理を守る。pattern の E0459、対象形式の E0460、絶対形どうしの不所属の E0462 を別の契約として確かめる。両方が不良なら pattern を先に報告し、σ に依る形・動的な入力は静的に断らない。各表に受理と拒否の行を置く。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   At を既知引数の検査から外す、bases の追加で pattern / path の位置を誤る、名前付き引数のソース順で診断順を変える、At に旧絶対形のパーサを使う、字句的な文字列の接頭辞だけで所属させる、観測した起点で E0462 にする、起点付きや secrets を静的に拒否する、という退行を捕まえる。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   旧 API の既知入力の試験は At の宣言と解析を通らない。既存の At の試験は添字選択・型の適合が主であり、既知の対象形式、不所属、全 σ の限定、失敗順を検査しない。本物の読み込み・名前解決・型検査を使い、準備と診断の比較を `check_at_rows` で共有した。4件は単位の完了条件の名前を保ち、各契約内は表でまとめた。他の段や実行時に同じ試験を追加していない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の `test_support::check_files` から型検査の公開入口を呼び、診断だけを比較する。本番の補助は本番の At から呼ばれ、試験のための引数・フラグ・公開の拡大はない。

追加した各試験は10秒以内であり、長い試験にはしない。深い入れ子・長いリストの試験は追加していないため、大きさを下げた gc-stress の局所試験は対象外である。既存試験の削除や ignore の追加はない。本番は67行追加・5行削除、試験は133行追加・1行削除である。

## 共通の指示9の grep

```sh
git diff a76f10383b1feeccab3a5066145a487a9adfc961 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力なし（grep 終了1、該当0行）。試験の外の理由の記載が必要な行はない。

## 計画からのずれと申し送り

- 変更対象への `checked_args.rs` / `scoped_calls.rs` の追加は、取りまとめが許可した読者の追随である。旧 API の受理、At の添字の規則、起点付き・secrets の意味、固定署名は変えていない。既知の不良と絶対形どうしの不所属という本単位の対象だけを拒否する。
- 既知の不正 pattern が先に通る添字選択の診断を E0459 に統一した。既存の同じ入力の拒否試験も J-R30-2 に従って更新した。
- 単位の完了条件4件と指定の局所検査は実施した。lib 全件の sandbox の既知の失敗6件は、取りまとめの環境で再実行が必要である。
- `scripts/check.sh --level work`、golden、全件の特殊構成、Lean の再ビルドは未実施である。work は取りまとめが行うという補足に従い、その他は本単位に指定された局所の検査の範囲外である。
- 起点差の警告、診断の文言・表示位置の照合は計画どおり R60 へ残す。実行時の At の挙動は変更していない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。静的に断るのは、既知のリテラルの形式不良（E0459・E0460）と、絶対形どうしの不所属（E0462）だけである。起点付き・secrets・相対形・home の対象・動的な入力は静的に断らず、σ の今の値を読まない（D62）。既存の拒否の行の期待の符号を E0459 に変えたのは J-R30-2 の案 A に合わせたもので、拒否は保たれている。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base a76f10383b1feeccab3a5066145a487a9adfc961`）を走らせ、終了 0、外側 589 秒だった。
