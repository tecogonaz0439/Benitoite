# R30.19 実装の結果

2026-11-18。担当は Codex。基準 B_WORK は `f25bcef25c2495d7450191c217126ddfcba2cce0`、作業ブランチは `m014/r30.19` である。開始時の HEAD は B_WORK と一致し、既存の差分はなかった。git の書き込み操作とネットワークへのアクセスは行っていない。

## 変更したファイル

| ファイル（`<repo>/` からの相対パス） | 変更と理由 |
|---|---|
| `crates/benitoite/tests/runtime_builtins.rs` | 既存の `http_request_in_projection_and_widen_return_the_original_objects` を指定名 `request_in_survives_widen_and_projection` に改名し、非空のヘッダと五欄の保持の検査を追加した。既存の静的範囲の不一致の拒否、wrapper・元の要求の `same_object`、保持 host・port の検査も残した。同じ契約の試験を重複して作らなかった。 |
| `crates/benitoite/tests/scoped_calls/http_io.rs` | `request_in_without_request_is_rejected` と `http_handler_clause_sees_same_request` を追加した。要求を持たない検査値の拒否と、ハンドラの引数・再開を通る要求全欄の保持を通常のソースで確かめる。 |
| `crates/benitoite/tests/l32_http_client.rs` | `send_in_uses_retained_endpoint` を追加した。check→拡大→射影→sendIn を実通信へつなぎ、保持 endpoint と wire、射影から作った別要求の宛先への未接続を照合する。 |
| 本ファイル | 完了条件、検査、作成時の関門、制約と申し送りを記録した。 |

本番コード・固定署名・Lean の定義は変更していない。指定外の読者の変更、後の単位まで `#[cfg(test)]` を付ける項目、誤りの構成子の追加はない。テストの行数は追加234行・削除2行（差引232行）、本番コードは増減0行である。

## 完了条件の個別確認

以下はすべて `<repo>` で実行した。コマンドは `rtk proxy` 経由で実行し、Cargo の生の出力を記録した。各コマンドには20分の上限を設けた。20分を超えたコマンドはない。

### 要求と wrapper の同一性: 済み

```sh
cargo test -p benitoite --test runtime_builtins -- --exact request_in_survives_widen_and_projection
```

```text
test request_in_survives_widen_and_projection ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 0.03s
```

終了0、外側0.23秒。要求の method、query 付き URL、非空の headers、body、timeoutMilliseconds の五欄を持つ入力を使った。check→明示拡大→射影の前後で wrapper と要求が同じオブジェクトであり、参照する四欄も同じオブジェクト、timeout は1234である。静的範囲が別 endpoint の場合は `Result.Error` である。構造の等値だけでは済ませていない。

### 要求なしの値の拒否: 済み

```sh
cargo test -p benitoite --test scoped_calls -- --exact http_io::request_in_without_request_is_rejected
```

```text
test http_io::request_in_without_request_is_rejected ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 59 filtered out; finished in 0.52s
```

終了0、外側1.47秒。表の行は次のとおりである。要求を保持しない checked 値の区別は、公開の型検査入口で確かめた。要求の At は公開していない。

| sendIn の入力型 | 期待 |
|---|---|
| `Http.RequestIn` | 受理。脱糖後の IR の検査も成功 |
| `Scope.CheckedEndpoint` | E0401。端点だけの検査値は要求ではない |
| `Scope.PathIn` | E0401。パスの保持値は要求ではない |
| `Http.ClientRequest` | E0401。生の要求から暗黙に RequestIn を作れない |

### ハンドラ節の要求全欄と再開: 済み

```sh
cargo test -p benitoite --test scoped_calls -- --exact http_io::http_handler_clause_sees_same_request
```

```text
test http_io::http_handler_clause_sees_same_request ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 59 filtered out; finished in 0.56s
```

終了0、外側0.65秒。受理した二行を `ExecMode::Direct`・`ExecMode::Request` と `HeapConfig { stress: true, .. }` で実行した。いずれも五欄が一致し、射影から別要求を作った後も再射影の結果が変わらず、節が返した応答を再開後に検査できた。標準出力・標準エラーは空、`Returned`・終了0・報告なしである。

| 節内の操作 | 期待 |
|---|---|
| Top の captured を直接射影 | 受理・実行成功 |
| Top の captured を Top へ明示拡大して射影 | 受理・実行成功 |
| Top の captured を `["api.example", 443]` へ拡大しようとする | E0519、`unknownSource` |

要求と wrapper のオブジェクト同一性の主な検査は前述の raw 境界の一件であり、ここでは節へ渡す引数と再開後の観察結果を確かめる。

### 保持 endpoint の実通信: sandbox の既知の失敗

```sh
cargo test -p benitoite --test l32_http_client -- --exact send_in_uses_retained_endpoint
```

```text
test send_in_uses_retained_endpoint ... FAILED
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 14 filtered out; finished in 0.30s
```

終了101、外側0.40秒。ソケットの前に置いた通常ソースの型検査・脱糖・IR 検査・コード生成・バイトコード検証は成功し、最初の `TcpListener::bind` で sandbox に拒否された。`#[ignore]` は付けていない。

期待は両 IO 方式で `retained endpoint\n`、元の listener への要求が一件、`POST /retained?q=%2F HTTP/1.1`、元の host・port、二つの X-Probe ヘッダ、`posted猫` の本体である。射影から URL・method・body を変えた別要求を作っても、元の要求を保持する RequestIn の送信先は変わらず、別要求の listener には接続しない。timeout の欄の保持は raw とハンドラで確かめ、実時間の待ちによる検査は加えていない。

取りまとめによる sandbox 外の実行結果: **未実施・未受領**。上の完全名を実行し、実際のコマンド・出力・終了状態を本節へ追記する必要がある。通信の成功を記録したものではない。

## 局所の検査

| コマンド | 結果 | 外側の時間 |
|---|---|---:|
| `cargo build -p benitoite --all-targets` | 終了0。`Finished dev profile [unoptimized + debuginfo] target(s) in 14.08s` | 14.16秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。`Finished dev profile [unoptimized + debuginfo] target(s) in 7.24s` | 7.42秒 |
| `cargo fmt --all -- --check` | 終了0、差分出力なし | 3.62秒 |

最初の fmt の検査は追加箇所の整形差分で終了1となったため、`cargo fmt --all` で直してから上の検査を実行した。

局所の検査の後に、個別の完全名を再確認し、次の三つを順に一度ずつ実行した。

| コマンド | 結果 | 外側の時間 |
|---|---|---:|
| `cargo test -p benitoite --lib` | 終了101。2046成功、6失敗、33 ignored。失敗は下記の sandbox の既知の失敗のみ | 100.38秒 |
| `cargo test -p benitoite --test runtime_builtins` | 終了0。31成功、失敗0 | 3.07秒 |
| `cargo test -p benitoite --test scoped_calls` | 終了0。60成功、失敗0 | 4.74秒 |

出力の集計行は次のとおりである。

```text
test result: FAILED. 2046 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 99.16s
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.97s
test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.64s
```

lib の失敗は、次の既知の六件である。いずれもソケットの操作が `Operation not permitted (os error 1)` または `PermissionDenied` で拒否された。一般の試験失敗と混ぜて成功扱いにしていない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

スタック上限の試験は、lib 全件で既定の五件が成功した。長い試験として既存の `ignored` が付いた五件は実行していない。本番の再帰の関数を変更していないため、追加の長い検査は行っていない。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
```

golden の `network/` はこの単位の指定の検査ではないため未実施である。新たな ignored、試験の除外、期待の引き下げは加えていない。

## test-audit の作成時の関門

問いは `.claude/skills/test-audit/SKILL.md` の文のまま示す。四件は純粋な同一性、静的な拒否、節への引渡し、実通信という異なる契約の境界に置いた。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `request_in_survives_widen_and_projection`: 五欄の元要求と wrapper のオブジェクト同一性、保持 host・port、静的範囲の検査。
   - `request_in_without_request_is_rejected`: 要求を持たない検査値や生の ClientRequest を RequestIn として送れないこと。
   - `http_handler_clause_sees_same_request`: 操作の節が要求全欄を観察でき、拡大・射影と別レコードの更新を経ても元の要求が保たれ、再開後の応答へ反映されること。
   - `send_in_uses_retained_endpoint`: check→拡大→射影を通した RequestIn が、元の endpoint へ元の method・URL・headers・body を送ること。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   - 同一性: 拡大や射影が同値のレコードを複製する、欄や保持 endpoint を落とす、静的範囲の検査を省く。
   - 拒否: sendIn が要求を持たない端点の検査値や生の要求を受け付ける。
   - 節: sendIn の引数の保存・引渡しが別の値になり、欄が欠ける。再開後へ誤った応答を渡す。
   - 実通信: 拡大後の静的範囲や射影から作った別要求から送信先を選び直す。要求の method・headers・body を作り直す際に落とす。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   - 同一性: 既存の主となる試験自体を改名・拡充した。非空のヘッダと五欄を明示して契約を確かめる。同じ試験を別に増やしていない。
   - 拒否: 既存の ClientRequest 拒否だけでは、同じ endpoint の種類を持つ CheckedEndpoint の誤受理を捕まえない。共通のソースを使う四行の表にした。
   - 節: 既存の http_io は主に型・脱糖の検査であり、節の引数と resume の実行結果へ届かない。raw の同一性試験も VM の操作の引渡しを通らない。
   - 実通信: 既存の redirect 試験は拡大を挟まない。純粋な同一性と節内の置換だけでは、本番 sendIn の実際の送信先を観察できない。既存の `raw_server`・`run_script` を使い、外部の通信相手以外の段は差し替えていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   - 四件とも不要である。既存の公開の組込み表・ヒープ API・pipeline・runtime の入口を使う。本番コードへの差し込み口、フラグ、公開範囲の変更はない。

試験の削除はなく、既存の同一性試験一件を指定名へ改名した。既存の拒否行や既存の期待を減らしていない。本番のコードの簡素化は対象外である。深い入れ子・長いリストは追加していない。追加した非通信の試験は個別実行で一件1秒未満であり、長い試験への移動は不要である。実通信は sandbox 外の実測が未実施であり、その所要時間については主張しない。

## 共通の指示9の grep

```sh
git diff f25bcef25c2495d7450191c217126ddfcba2cce0 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力0行、grep は終了1（該当なし）である。`src/` に差分がないため、本番コードの例外の理由を要する行もない。`git diff --check` は終了0である。

## 計画との差と申し送り

- 依頼文の detail.md 第5.0節・units.md 冒頭・R30.19 節の写しについて、実ファイルと作業範囲に関わる食い違いはない。
- runtime-cases R1・R2 の非 Top の節の受理や R5 の暗黙拡大は、この単位では変更していない。現在の型検査では、RequestIn の異なる添字間の単なる代入は E0401、非 Top の局所の由来を持たない値の射影・拡大は E0519 となる。試験の準備は、check の `Result.Ok` 分岐内で局所の由来を保ち、既存の明示拡大を使った。節での五欄の保持は Top へ明示拡大して観察した。非 Top の節の既存の拒否試験は残した。R30.21 の期待の対応表では、本結果が R1・R2 の全ソース形の新しい受理を証明するものではない点を引き継ぐ必要がある。
- 追加の試験の準備中に、`lambda(_)` の E0210、`Result.mapError` の仮引数名を `_error` にした場合の E0454、`try` 後の値の局所の由来を要求する明示拡大の E0519 を確認した。準備のソースを既存の規則に適合させたものであり、処理系や既存の期待を変更したものではない。
- 取りまとめの補足に従い、`scripts/check.sh --level work` は担当では実行していない。取りまとめが実行する。
- 実通信の完全名の試験、sandbox 外での lib の既知の六件、改造全体の検査・レビュー・受け入れは取りまとめへ残す。sandbox 外の実通信結果が届くまでは、その完了条件を成功として扱えない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。本番のコードは変わっていない。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base f25bcef25c2495d7450191c217126ddfcba2cce0`）を走らせ、終了 0、外側 579 秒だった。実の送受信の完了条件 `cargo test -p benitoite --test l32_http_client -- --exact send_in_uses_retained_endpoint` も sandbox の外で走らせ、`test result: ok. 1 passed; 0 failed` だった。
