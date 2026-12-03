# R40.35a 標準の宣言の header と組込みの表の篩型

2026-11-19。基準 B_WORK は `ed26c9d34505ceae50f4e86412d7fa5994184502`、作業枝は依頼文の `m014/r40.35a` である。作業場所は `<repo>` と表記する。git の書き込み操作は行っていない。

完了条件 (a)・(b)・(c) を満たした。指定の build・clippy・fmt は成功した。最後の lib 全件は sandbox の既知の失敗6件で終了101となった。独立レビューと受け入れは取りまとめに残す。

## 対象と変更

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange.rs` | 標準の header から篩型を出す入口を接続した。型の再帰走査を共用し、基の型と述語を `refined` の行で出す。関数の内部の型と Failure の型にも同じ指定を伝える。述語の写しの失敗と、閉じた署名の層の除去は停止とする |
| `crates/benitoite/tests/desugar_export/builtins.rs` | `export_prim` の引数・結果・エフェクトの型を、篩を保つ出力へ接続した |
| `crates/benitoite/tests/desugar_export/named.rs` | `named::export_refined_stdlib_header_and_builtin` を追加した。検査済みの入力を脱糖してから、map と head の `decl_types` と `core.schemes` の両方を書き換える。map の header 全文と head の prim 全文、および両経路の写しの失敗の停止を検査する |
| 本ファイル | 完了条件と検査の記録 |

単位の列挙外の実装ファイルは変更していない。標準のソース・`src/`・`examples/`・Lean・公開 API・既存の試験の期待は変更していない。P1 の受理は変わらない。checks.md 第10節の P3 の表には、この単位を担当とする行は無い。標準のソースを変えた単位に限る `gen_skill` と四件の名指しは対象外である。

`Surface` の欄は増やしていない。再帰走査へ大きな局所を加えず、篩の処理は `#[inline(never)]` の補助へ分けた。`ty_mode` も `#[inline(never)]` とし、既存の走査の局所をそのまま使う。

## Lean の期待との対応

先に R40.34 と R40-L.11b の結果、`formal/Benitoite/Exchange/StandardRefinedEntryExamples.lean`、signatures.md 第3.6節・第3.6.2節を読んだ。R40.34 の Member は絶対範囲で足りるという判断を依頼文から引き継いだ。この単位は Member の出力を変更しない。

正の行のコメントに `StandardRefinedEntryExamples.mapJson`・`headJson` の定義名を記し、期待はその JSON の字面から書いた。map の self は `var 0`、元の xs は `var 2`、head の元の xs は `var 1` である。二つの Scheme の両方の表を更新し、`named_stdlib_declarations` の一致の assert は維持した。head にも `decl_types` の項目が存在するため、代わりの Ty の組立ては不要だった。

map の header は Lean の全文と一致する。head の prim も全文を照合するが、型名 `Option` と構成子名 `Option.None` だけは、既存の交換形式の `data:<Option の束縛番号>` と `con:<Option の束縛番号>:<None のタグ>` へ対応させる。対応は解決済みの標準の束縛と構成子の種別から決め、述語や番号を実装の出力から作っていない。生の JSON 全体のバイト一致を主張するものではない。既存の交換の命名は変更していない。

拒否の行は、map の関数の束縛を構成子として使う述語だけを差し替え、両経路で `refinement constructor binding is not a constructor` を含む写しの失敗が伝わることを検査する。任意の panic を成功として数えない。これは書き出しの失敗の検査であり、Lean の `headBadSignatureJson` の署名照合を Rust で再実装するものではない。

## 作成時の関門

以下の四問は test-audit の SKILL.md の文をそのまま引用する。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 標準の宣言と組込みの表という交換境界で、篩の基・述語・変数番号を落とさず、Lean が読む JSON の構造で出す契約を守る。書き出しの失敗を篩の除去として隠さないことも守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 篩を版の外にする、基の型だけ出す、標準の宣言を出力から外す、述語の変数番号をずらす、head の構成子の判定を落とす、写しの失敗を成功へ変える退行で失敗する。実装の接続前に、篩型が版の外になる失敗を実際に確認した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の標準呼び出しの試験には篩付きの標準の Scheme が無い。述語単体の試験も、header と組込みの表からの接続漏れは検出しない。この交換境界の一つの試験に両経路と負例をまとめ、プログラム・脱糖・標準の準備を共用した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の検査・脱糖・交換の入口と公開の型表を使う。追加した出力の指定は試験内の交換器が実際に標準の署名を出すための非公開の処理であり、処理系の本番のコードへ試験用の口を追加していない。

大きな合成・深い入れ子・長いリストは加えていない。新しい試験は10秒未満であり、長い試験へ分ける必要は無い。既存の試験の削除、ignore の追加、期待の変更は無い。処理系の本番のコードの増減は0行であり、試験内の交換器と試験は合計182行追加・14行削除である。

## 完了条件と実行の証拠

### 修正前の失敗

`cargo test -p benitoite --test desugar_export -- --exact named::export_refined_stdlib_header_and_builtin` を接続前に実行し、終了101だった。初回の依存を含むビルドは2分01秒である。

```text
unsupported stdlib signature: {"refinement type"}
test named::export_refined_stdlib_header_and_builtin ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 64 filtered out; finished in 0.37s
```

### 完了条件 (c): 交換試験の全件

`cargo test -p benitoite --test desugar_export` は終了0である。

```text
test named::export_refined_stdlib_header_and_builtin ... ok
test export_rejects_dependent_function_type - should panic ... ok
test export_rejects_refined_record_field - should panic ... ok
test export_rejects_refined_type - should panic ... ok
test result: ok. 64 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 38.19s
```

ignored は既存の `export_desugar_corpus` であり、この単位で増やしていない。全 corpus と形式化の全比較は依頼の対象外である。

### 完全名の存在と成功

存在の確認として `cargo test -p benitoite --lib -- --list` と `cargo test -p benitoite --test desugar_export -- --list` を実行し、いずれも終了0だった。前者の初回 lib ビルドは3分00秒だった。列挙の出力は次のとおりである。

```text
exchange_tests::refinement_exchange_contracts_match_lean: test
2120 tests, 0 benchmarks
named::export_refined_stdlib_header_and_builtin: test
named::standard_library_calls_require_named_arguments: test
65 tests, 0 benchmarks
```

成功の確認は列挙と分けて実行した。完了条件 (a) と (b) は、新しい試験の header と prim の全文の比較が受け持つ。(a) の既存の方式の維持も併せて名指しした。

| 完了条件 | 実行したコマンド | 終了 |
|---|---|---|
| (a) 篩付き header と (b) 新しい試験 | `cargo test -p benitoite --test desugar_export -- --exact named::export_refined_stdlib_header_and_builtin` | 0 |
| (a) の元となる標準の宣言の既存試験 | `cargo test -p benitoite --test desugar_export -- --exact named::standard_library_calls_require_named_arguments` | 0 |

出力の該当行は次のとおりである。

```text
test named::export_refined_stdlib_header_and_builtin ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 64 filtered out; finished in 1.51s
test named::standard_library_calls_require_named_arguments ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 64 filtered out; finished in 0.61s
```

以上の Cargo の実行は `rtk proxy` を通し、出力を加工せずに取得した。

## 局所の検査

| 検査 | 出力の行・終了 |
|---|---|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 41s``、終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 39s``、終了0 |
| `cargo fmt --all -- --check` | 出力0行、終了0。実装を接続した後に `cargo fmt --all` で整形した |

局所の検査の最後に `cargo test -p benitoite --lib` を一度実行した。終了101である。出力は次のとおりである。

```text
running 2120 tests
test exchange_tests::refinement_exchange_contracts_match_lean ... ok
test result: FAILED. 2081 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 120.06s
```

sandbox の既知の失敗は次の6件だけである。各件で `Operation not permitted`（OS のエラー1）が出た。既知の失敗を成功とは数えない。ほかの失敗は無かった。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

失敗の出力にある二つの形を写す。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

## 差分の監査

共通の指示10のコマンドを実行した。

```sh
git diff ed26c9d34505ceae50f4e86412d7fa5994184502 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep 終了1である。`src/` と `examples/` に差分が無いため、対象の本番の行に事実や義務を落とす追加は無い。試験内の交換器の `expect` は、述語の写しの失敗を停止として伝える。`Image::Dropped` も閉じた署名では停止し、基の型だけを成功として返さない。

`git diff --check` は終了0、出力0行である。改造の本ファイルに手元の絶対パスと一時資料への参照が無いことを検索で確認した。各 Cargo コマンドは20分以内に終了した。

## 計画からのずれと申し送り

`units.md` の群 X は `units-x.md` に分かれている。依頼文の R40.35a の節と文書の条件に実質的な相違は無かった。補足の計画了承と judgments.md 冒頭の設計者の回答に従った。署名の欄・構成子・引数・戻り値の変更は無い。

利用者の header・式の型・型引数・区間の材料を接続する R40.35b は未着手である。今回は `ty_mode` の非公開の指定で標準の型の出力を接続し、利用者の既存の版の外の試験を維持した。R40.35b では `ty_in` の文脈を接続するときに、この指定を共通の出力へ統合できる。依存する関数型と篩付きの record の欄の既存の境界も維持した。

Lean のビルド、`scripts/check-formal.sh`、work は実行していない。work と取り込み前の独立レビュー・受け入れは取りまとめが行う。

## 取りまとめの work

取りまとめの work の正は `r40/results.md` の「群 X の締め」の当該行とする。
