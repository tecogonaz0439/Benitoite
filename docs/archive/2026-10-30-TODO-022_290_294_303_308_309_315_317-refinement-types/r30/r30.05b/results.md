# R30.05b の実装結果（2026-11-17）

## 状態と停止の根拠

**未完了。** 基準 B_WORK と開始時の HEAD は `0cad948339d1bd2020baa3431a6873b49f6c64a3` である。作業は `<repo>` の worktree で行い、git の書き込み操作とネットワークの利用はしていない。R30.05 の二回の作業の未コミットの差分を引き継いだ。

所属を `EffectDef.issuers` へ分け、R30.05 で残っていた交換器と三つの契約表の失敗を解消した。R30.05 の個別の完了条件6件も保っている。ただし、`Program.issuer_effects` の追加と脱糖・IR 検査器の接続は未実装である。lib 全件には、この不足を検出する追加テスト1件と sandbox の既知の6件の失敗がある。取り込み可能な完成物とは扱わない。

初期化の再集計で、触るファイルにない `src/ir/decision.rs` に `Program { ... }` が2箇所あることを確認した。共通指示2の「他のファイルを直す必要が生じたら、直さずに報告する」に従い、同ファイルは変更していない。変更範囲の確認を出し、回答待ちである。固定署名を変更する必要はない。追加が必要な2行は次である。

```rust
// src/ir/decision.rs: lower_program の下位 IR の初期化
issuer_effects: program.issuer_effects.clone(),
// 同ファイルの mod tests の program の初期化
issuer_effects: vec![],
```

この2箇所を変更できなければ、予定した `Program.issuer_effects` を追加すると初期化の必須欄が不足してビルドできない。未完成の欄を足して全ての検査をビルド不能にすることは避け、欄の追加前で止めた。`src/ir/core_ir.rs` と `src/ir/desugar/decls.rs` も未変更である。`src/ir/check.rs` は回帰テストだけを追加した。

## 変更したファイル

以下は今回新しく変更したファイルである。パスは `crates/benitoite/` からの相対パスである。

- `src/types/mod.rs`
- `src/typeck/decls.rs`
- `src/typeck/effects/handle.rs`
- `src/ir/check.rs`
- `src/ir/desugar/tests.rs`
- `src/typeck/effects/tests.rs`
- `src/builtins/table.rs`
- `src/resolve/tests.rs`
- `src/typeck/tests/refine_check.rs`
- `tests/desugar_export/exchange.rs`

記録は本書と [R30.05 の results.md](../r30.05/results.md) の「続き（2）」へ書いた。R30.05 の既存の本体・標準ソース・生成 Skill 文書の差分は保った。今回、生成文書を手で変えていない。

## 定義と初期化の棚卸し

`git grep -n 'EffectDef {'` の結果のうち、今回の `EffectDef` 自体の Rust の構造体式は `src/typeck/decls.rs` の2箇所であり、両方に空の `issuers` を追加した。`BuiltinEffectDef` は別の型である。`EffectDef` を直接作る試験の補助はなかった。

`git grep -n -E '(CoreProgram|LowerProgram|Program) \{' -- crates/benitoite` の結果を型で分類すると、`core_ir::Program` の Rust の構造体式は次の4箇所である（戻り値の型と `CompiledProgram`・型検査の内部の `Program` は除外）。

| ファイル | 初期化 | 状態 |
|---|---|---|
| `src/ir/desugar/decls.rs` | 本番の脱糖 | 予定した欄をまだ追加していない |
| `src/ir/check.rs` | 試験の `fixture` | 同上 |
| `src/ir/decision.rs` | 本番の `lower_program` | 指定外、未変更 |
| `src/ir/decision.rs` | 試験の `program` | 指定外、未変更 |

`LowerProgram` は `Program<LComp>` の型別名なので、下位 IR への受け渡しにも同じ欄が必要である。

## 完了条件の個別検査

コマンドは `rtk proxy` を経由して実行した。以下では実コマンドを示し、ログの出力の行を写す。全てを完全名の `--exact` で実行した。

### Environment の操作を全て扱っても pathBases の効果を差し引かない: 済み

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::environment_handler_does_not_remove_path_bases_effect
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.15s
```

終了0、コマンド全体0.26秒。

### 発行を呼ばない本体でもラベルを残す: 済み

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::issuer_keeps_label_even_without_path_bases_call
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.15s
```

終了0、コマンド全体0.31秒。

受理は `uses Process.Environment` あり、拒否は同じソースで宣言なしの E0501 である。本体は `Process.workingDirectory()` だけで、4操作の節を全て書く。型検査の `handled.names` が空であることも確認する。

### 発行を操作の表へ入れない: 操作表の部分は済み、issuer_effects の部分は未実施

```text
cargo test -p benitoite --lib -- --exact ir::desugar::tests::issuer_is_not_a_core_operation
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.09s
```

終了0、コマンド全体0.2秒。

このテストは発行が `core.ops` にないことと Environment の4操作があることを確認する。固定した欄の追加前なので `issuer_effects` に Environment があることはまだ検査していない。テストの終了0だけをもってこの完了条件全体を済みとはしない。

操作の表の行は `arguments`・`scriptDirectory`・`environmentVariable`・`workingDirectory` の4件で、各束縛が所属と `core.ops` に一度ずつあることを確認する。`pathBases` の束縛は `core.ops` にないことを確認する。

### 通常のソースの4操作のハンドラと独立した IR 検査: 失敗、未完了

```text
cargo test -p benitoite --lib -- --exact ir::check::tests::environment_handler_keeps_issuer_effect
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.09s
```

終了101、コマンド全体0.21秒。

出力の原因の行:

```text
message: "expected handled effects EffectSet { failures: [], names: [Builtin(BuiltinEffectId(8), RangeIndex(None))], vars: [] }, found EffectSet { failures: [], names: [], vars: [] }"
```

型検査と脱糖は Environment を `handle.handled` に入れないが、IR 検査器が操作の表だけから Environment を再計算している。これは sandbox の失敗ではない。予定した `issuer_effects` の接続が必要な箇所である。

### 交換器と三つの契約表: 済み

```text
cargo test -p benitoite --lib -- --exact exchange_tests::typed_try_exchange_matches_independent_corpus_ten
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 1.45s
```

終了0、コマンド全体1.59秒。

```text
cargo test -p benitoite --lib -- --exact builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.00s
```

終了0、コマンド全体0.15秒。

```text
cargo test -p benitoite --lib -- --exact resolve::tests::stdlib_source_and_table_contracts
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.13s
```

終了0、コマンド全体0.25秒。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::builtin_variances_match_d14
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.00s
```

終了0、コマンド全体0.14秒。

組込みの末尾の部分表に1項目を加え、既存の61部分の長さと順序を保った。計62部分、524名、能力の件数 `[441, 16, 67]`、追加名 `Benitoite.IO.Process.pathBases` の番号523を確認する。名前の `Benitoite.` 接頭辞と IO 能力の同値の照合を保ち、発行の許可表をこの1名に固定し、Declared の分類だけにこの例外を認める。通常の関数の旧制約を残し、発行の行だけを IO かつ操作の束縛なしと照合した。交換器の `missing core operation`・束縛種別の照合は保ち、`issuers` が `core.ops` にないことの照合を追加した。

変性の表は次の39行である。既存の引数不一致の拒否側の照合も残した。

| 行 | 引数の数 | 変性 |
|---|---:|---|
| `INTEGER` | 0 | 空 |
| `FLOAT` | 0 | 空 |
| `STRING` | 0 | 空 |
| `CHARACTER` | 0 | 空 |
| `BOOLEAN` | 0 | 空 |
| `UNIT` | 0 | 空 |
| `BYTE` | 0 | 空 |
| `DECIMAL` | 0 | 空 |
| `LIST` | 1 | `covariant` |
| `MAP` | 2 | `invariant, covariant` |
| `SET` | 1 | `invariant` |
| `BYTES` | 0 | 空 |
| `REFERENCE` | 1 | `invariant` |
| `LAZY` | 1 | `covariant` |
| `TASK` | 1 | `invariant` |
| `TASK_GROUP` | 0 | 空 |
| `IO_ERROR` | 0 | 空 |
| `NETWORK_ERROR` | 0 | 空 |
| `FILE_READER` | 0 | 空 |
| `FILE_WRITER` | 0 | 空 |
| `RANDOM_GENERATOR` | 0 | 空 |
| `REGEX_PATTERN` | 0 | 空 |
| `REGEX_MATCH` | 0 | 空 |
| `HTTP_LISTENER` | 0 | 空 |
| `HTTP_EXCHANGE` | 0 | 空 |
| `INTEGER8` | 0 | 空 |
| `INTEGER16` | 0 | 空 |
| `INTEGER32` | 0 | 空 |
| `UNSIGNED_INTEGER16` | 0 | 空 |
| `UNSIGNED_INTEGER32` | 0 | 空 |
| `UNSIGNED_INTEGER64` | 0 | 空 |
| `FLOAT32` | 0 | 空 |
| `PATH_IN` | 0 | 空 |
| `REQUEST_IN` | 0 | 空 |
| `PATH_BASES` | 0 | 空 |
| `INTEGER64` | 0 | 空 |
| `FLOAT64` | 0 | 空 |
| `UNSIGNED_INTEGER8` | 0 | 空 |
| `UNSIGNED_INTEGER` | 0 | 空 |

### pathBases の実行と gc-stress: 済み

```text
cargo test -p benitoite --test runtime_builtins -- --exact process_path_bases_runs_without_handler_search
    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out; finished in 0.12s
```

終了0、コマンド全体6.15秒。

```text
cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test runtime_builtins
    Finished `test` profile [unoptimized + debuginfo] target(s) in 12.39s
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.17s
```

終了0、コマンド全体16.54秒。

## 途中の検査と最終の局所検査

```text
cargo test -p benitoite --lib typeck::effects
    Finished `test` profile [unoptimized + debuginfo] target(s) in 20.96s
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 1977 filtered out; finished in 2.72s
```

終了0、コマンド全体24.93秒。

```text
cargo test -p benitoite --lib exchange_tests
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 1.44s
```

終了0、コマンド全体1.59秒。

```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 10.46s
```

終了0、コマンド全体10.58秒。

```text
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.18s
```

終了0、コマンド全体0.27秒。

```text
cargo fmt --all -- --check

```

終了0、コマンド全体3.62秒。

```text
cargo test -p benitoite --lib
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: FAILED. 1974 passed; 7 failed; 33 ignored; 0 measured; 0 filtered out; finished in 90.59s
```

終了101、コマンド全体90.75秒。

```text
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify vm::
    Finished `test` profile [unoptimized + debuginfo] target(s) in 22.68s
test result: ok. 160 passed; 0 failed; 6 ignored; 0 measured; 1855 filtered out; finished in 13.05s
```

終了0、コマンド全体36.98秒。

```text
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify builtins::funcs::process
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.08s
```

終了0、コマンド全体0.19秒。

```text
cargo test -p benitoite --test runtime_builtins
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.75s
```

終了0、コマンド全体2.91秒。

```text
cargo test -p benitoite --test stdlib_doc_examples --test skill_docs --test skill_examples
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.19s
```

終了101、コマンド全体6.72秒。

```text
cargo test -p benitoite --test stdlib_doc_examples
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.85s
```

終了0、コマンド全体3.88秒。

lib 全件の失敗7件は、上記の `ir::check::tests::environment_handler_keeps_issuer_effect` と、次の sandbox の既知の失敗6件である。HTTP の6件は全て `Operation not permitted (os error 1)` による。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

一括の文書検査は `skill_examples` の失敗で `stdlib_doc_examples` に到達しないため、標準文書だけを改めて実行した。Skill の失敗は `code_examples_in_hand_written_documents_behave_as_written` の中の `skill/references/idioms.md:505` の HTTP 待ち受けの1例であり、sandbox の既知の失敗である。期待や例を変更していない。

### golden と vm_handlers

```text
cargo test -p benitoite --test golden
    Finished `test` profile [unoptimized + debuginfo] target(s) in 12.79s
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 68.12s
```

終了101、コマンド全体81.97秒。

```text
cargo test -p benitoite --test vm_handlers
    Finished `test` profile [unoptimized + debuginfo] target(s) in 12.30s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 29.85s
```

終了0、コマンド全体43.02秒。

出力の集計:

```text
golden: 842 cases; differential (golden run and bench): 290 matched
check mode core IR: 71 matched
gc-stress excluded: 0
```

差分があった入力は次の既知の10件だけで、Direct と Request のソケットの操作が `Operation not permitted (os error 1)` になった。golden の失敗0は sandbox では確認できていない。Environment の全操作のハンドラで効果が消えることを前提にした既存の期待の変更は0件である。

- `testdata/network/address-in-use.bnt`
- `testdata/network/redirect.bnt`
- `testdata/network/respond-twice.bnt`
- `testdata/network/routes-and-post.bnt`
- `testdata/network/status-above-range.bnt`
- `testdata/network/status-below-range.bnt`
- `testdata/network/status-informational.bnt`
- `testdata/network/todo194-json-parse-server.bnt`
- `testdata/network/todo198-cancelled-accept-reregisters.bnt`
- `testdata/network/unanswered-exchange.bnt`

`check.sh --level work` は取りまとめの担当なので実行していない。各コマンドは20分で打ち切る監視を付け、20分を超えたコマンドはない。fmt は最初の差分を `cargo fmt --all` で直してから再確認した。テスト作成中の import の順序と可変借用、clippy のワイルドカード分岐の指摘は修正済みである。最終の build・clippy・fmt は上記の終了0である。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

Lean の `handled`・`issuesSelected` に従う効果の差し引き、脱糖の操作表と発行の区別、独立した IR 検査、組込みの部分表の番号・権限・名前と通常の関数の分類、型引数の変性の契約を守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

発行を操作表に戻す、発行がある効果を全操作のハンドラで消す、型検査だけを直して IR 検査器を直さない、発行以外の IO の署名の制約を緩める、既存の番号をずらす場合に失敗する。修正前の脱糖テストは `!core.ops.iter().any(|op| op.binding == issuer)` で失敗した。所属の分離後の IR テストは `expected handled effects` で失敗し、未修正である。新しい型検査テストは旧実装でも通るため、このテストを修正前の不具合の再現とは記録しない。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

型検査の既存の pathBases のテストに準備を共有し、発行を呼ばない場合を足した。脱糖は所属を操作表へ誤って書く危険、IR の検査器は型検査と別の handled の再計算をする危険を受け持つ。交換器と三つの契約表は既存の試験へ照合や行を足し、旧制約を保った。IR の負の入力（handled を偽造）は本体の受理で止まるため、現状ではその拒否の確認まで到達していない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

要しない。既存の型検査、脱糖、check_program の入口を使う。本番の公開範囲やテスト専用のフラグを増やしていない。

試験を削除せず、ignore を付けず、期待する拒否を減らしていない。新しい深い入れ子・長いリストの試験はなく、追加テストは個別に0.2秒未満である。10秒超の試験は追加していない。B_WORK からの追跡済みの Rust ソース差分は、R30.05 の持ち越しを含め、本番が追加40行・削除3行、試験が追加361行・削除12行である（標準 .bnt の追加8行を別に除く）。追跡されていない持ち越しの `scope/bases.rs` はこの集計に含まない。

## 共通指示9の grep

```sh
git diff 0cad948339d1bd2020baa3431a6873b49f6c64a3 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は次の37行で、全て試験のモジュール内である。本番のコードに該当する追加行はない。試験の失敗を panic で表す既存の許可に従う。

```diff
+            ScopePath::parse("/entry").unwrap(),
+            ScopePath::parse("/").unwrap(),
+            home.map(|s| ScopePath::parse(s).unwrap()),
+            work.map(|s| ScopePath::parse(s).unwrap()),
+            tmp.map(|s| ScopePath::parse(s).unwrap()),
+                    .map(|s| PathPattern::parse(s).unwrap())
+        .unwrap();
+                        .unwrap(),
+                .unwrap() else {
+                assert_eq!(read_path_bases(ctx, value).unwrap(), env);
+                read_path_bases(ctx, alloc_path_bases(ctx, &env).unwrap()).unwrap(),
+            let root = ctx.alloc_str("/entry", "test").unwrap();
+                .unwrap();
+            let some_bad_list = super::super::option(ctx, Some(Value::Int(1))).unwrap();
+            let bad_path = ctx.alloc_str("relative", "test").unwrap();
+            let bad_pattern = ctx.alloc_str("/a/../b", "test").unwrap();
+            let list = crate::runtime::list::from_values(ctx, &[bad_pattern], "test").unwrap();
+            let bad_secrets = super::super::option(ctx, Some(list)).unwrap();
+                    .unwrap(),
+                    .unwrap(),
+                .unwrap(),
+                .unwrap(),
+                .unwrap(),
+                .unwrap(),
+    let id = crate::builtins::lookup_builtin("Benitoite.IO.Process.pathBases").unwrap();
+    crate::bytecode::verify::verify(&program).unwrap();
+    let other = crate::builtins::lookup_builtin("Benitoite.IO.Process.workingDirectory").unwrap();
+    let mut lower = crate::ir::decision::lower_program(&core).unwrap();
+            .get(resolved.stdlib("Benitoite.IO.Process.Environment").unwrap())
+            .unwrap()
+            .unwrap()
+    let issuer = resolved.stdlib("Benitoite.IO.Process.pathBases").unwrap();
+    let environment = resolved.stdlib("Benitoite.IO.Process.Environment").unwrap();
+    let effect = types.effects.get(environment).unwrap();
+            .unwrap();
+                        assert!(out.builtin_ops.get(*out.decls.get(f.id).unwrap()).is_none());
+            .unwrap()

```

## 計画からのずれと申し送り

1. 指定外の `src/ir/decision.rs` の2行が必要になった。変更範囲の確認待ちであり、未変更である。固定署名と Lean の判定を変える必要はない。
2. 予定の `Program.issuer_effects`、脱糖での登録、IR 検査器の `!issuesSelected` 相当の条件、脱糖テストの同欄の照合は未実装である。これが非 sandbox の失敗1件の原因である。IR テストを外して失敗0にはしていない。
3. units.md の「StandardVariance の PathBases の行」は実ファイルに明示の行がない。実際には `Types.lean` の引数なしの `Ty.pathBases`、`VarianceSyntax.lean` の `Ty.ParamOccurs`、`MeaningOrder.lean` の PathBases の変性の場合を読み、0引数・空の変性を決めた。現在の Rust の出力から期待を作っていない。
4. golden の network 10入力と、lib HTTP 6件、Skill の HTTP 1例は取りまとめによる sandbox 外の確認が必要である。
5. R50 では、組込みの効果の所属（ops と issuers）、IR の issuer_effects、Lean の issuesSelected を交換の版へ反映するという既定の申し送りを保つ。

| 残る手順 | 内容 | 見込み |
|---|---|---:|
| 変更範囲の回答 | decision.rs の上記2行だけを対象へ追加するか | 不明 |
| IR の実装 | 固定署名の欄、初期化、脱糖、独立検査と検査の行 | 5〜10分 |
| 検査 | 完全名、lib 全件、指定された局所・統合検査の再確認 | 10〜15分 |
| 受け入れ条件の照合 | 両 results.md と差分、取りまとめへの申し送り | 5分 |


## 続き（2026-11-17、decision.rs の初期化の追加許可後）

### 状態と今回の変更

担当範囲の実装と sandbox 内で実行できる検査を完了した。基準 B_WORK と HEAD は `0cad948339d1bd2020baa3431a6873b49f6c64a3` である。前回までの未コミットの差分と本書の記録を保ち、git の書き込み操作とネットワークの利用はしていない。前節までの「未完了」と「未実装」は、その時点の記録である。以下が再開後の最終状態である。

`Program.issuer_effects` を固定署名どおりに追加し、脱糖が `EffectDef.issuers` の空でない効果を書き、IR 検査器がその効果を `handled` に入れないようにした。これで、型検査と IR 検査器の両方が Lean の `handled` の `!issuesSelected` に従う。Environment の操作4件を全て扱い、本体が `Process.workingDirectory()` だけでも Environment の効果を残す。発行は `core.ops` に入れず、ハンドラで差し替えない。下位 IR にも同じ集合を引き継ぐ。

今回変更したファイルは、`crates/benitoite/` からの相対パスで次の5件である。

- `src/ir/core_ir.rs`: `Program.issuer_effects` の追加。
- `src/ir/desugar/decls.rs`: 空の集合の初期化と、発行を持つ効果の登録。
- `src/ir/check.rs`: 独立した `handled` の計算と、試験の Program の初期化。
- `src/ir/decision.rs`: 本番の `program.issuer_effects.clone()` と試験の空集合の2行だけ。
- `src/ir/desugar/tests.rs`: Environment の集合への所属と、下位 IR への保持の照合を既存の試験へ追加。

記録は本書と [R30.05 の結果](../r30.05/results.md) の既存の「続き（2）」の末尾へ追記した。前回の所属・契約表の変更と、R30.05 の型・組込み本体・標準宣言・生成文書を保持した。今回、標準署名と生成文書は変更していない。

### 初期化の棚卸しと差分レビュー

`git grep -n 'EffectDef {' -- crates/benitoite` で再集計した。`EffectDef` 自体の初期化は `src/typeck/decls.rs` の2箇所であり、前回の `issuers: vec![]` を保持した。`BuiltinEffectDef` は別の型である。

`git grep -n -E '(CoreProgram|LowerProgram|Program) \{' -- crates/benitoite/src crates/benitoite/tests` で再集計した。`core_ir::Program` の構造体式は次の4箇所で、全て追随した。別の型、戻り値の型、宣言の行は数えていない。`--all-targets` の build でも、他の初期化の不足がないことを確認した。

| ファイル | 初期化 | 追加した値 |
|---|---|---|
| `src/ir/desugar/decls.rs` | `program` | 空で初期化し、`issuers` の空でない効果を登録 |
| `src/ir/check.rs` | 試験の `fixture` | 空 |
| `src/ir/decision.rs` | `lower_program_with`（`lower_program` の委譲先） | `program.issuer_effects.clone()` |
| `src/ir/decision.rs` | 試験の `program` | 空 |

`git diff --check` は出力なし、終了0である。`decision.rs` の差分は上記2行のみである。固定署名、Lean、VM の呼び出し規約、ヒープ内部は変えていない。

### 修正前の失敗と修正後の個別完了条件

再開時に、前回追加した IR 検査のテストが、意図した理由で失敗することを再現した。

```text
cargo test -p benitoite --lib -- --exact ir::check::tests::environment_handler_keeps_issuer_effect
message: "expected handled effects EffectSet { failures: [], names: [Builtin(BuiltinEffectId(8), RangeIndex(None))], vars: [] }, found EffectSet { failures: [], names: [], vars: [] }"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.12s
```

終了101。修正後の R30.05b の個別条件は次のとおりで、各テストは完全名で実行した。コマンドは `rtk proxy` 経由の実行器から起動し、以下には cargo の実コマンドと出力の行を書く。再開後の一括検査にはコマンドごとに1200秒の制限を付けた。

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::environment_handler_does_not_remove_path_bases_effect
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.15s
```

終了0、コマンド全体0.29秒。

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::issuer_keeps_label_even_without_path_bases_call
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.16s
```

終了0、コマンド全体0.29秒。

```text
cargo test -p benitoite --lib -- --exact ir::desugar::tests::issuer_is_not_a_core_operation
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.09s
```

終了0、コマンド全体0.18秒。

```text
cargo test -p benitoite --lib -- --exact ir::check::tests::environment_handler_keeps_issuer_effect
    Finished `test` profile [unoptimized + debuginfo] target(s) in 19.17s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.12s
```

終了0、コマンド全体20.5秒。

```text
cargo test -p benitoite --lib -- --exact exchange_tests::typed_try_exchange_matches_independent_corpus_ten
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 1.40s
```

終了0、コマンド全体1.54秒。

```text
cargo test -p benitoite --lib -- --exact builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.00s
```

終了0、コマンド全体0.13秒。

```text
cargo test -p benitoite --lib -- --exact resolve::tests::stdlib_source_and_table_contracts
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.13s
```

終了0、コマンド全体0.23秒。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::builtin_variances_match_d14
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.00s
```

終了0、コマンド全体0.13秒。

```text
cargo test -p benitoite --test runtime_builtins -- --exact process_path_bases_runs_without_handler_search
    Finished `test` profile [unoptimized + debuginfo] target(s) in 12.20s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out; finished in 0.12s
```

終了0、コマンド全体13.29秒。

全て `test result: ok. 1 passed` である。IR の試験は、通常のソースの脱糖と `check_program` の結果が空であること、4操作の節があり `handle.handled` に Environment がないこと、その後に Environment を挿入して偽造した IR を `expected handled effects` で拒むことを確認した。

表の行は、前節の契約表と R30.05 の既存の行を保った。今回の照合を含む行は次のとおりである。

| 試験 | 行と期待 |
|---|---|
| `environment_handler_does_not_remove_path_bases_effect` | 本体が `Process.pathBases()`。`uses Process.Environment` ありは受理、なしは E0501 |
| `issuer_keeps_label_even_without_path_bases_call` | 本体が `Process.workingDirectory()`。同じ受理と拒否。どちらも Environment の4操作を全て扱う |
| `issuer_is_not_a_core_operation` | `pathBases` は `core.ops` に不在。`arguments`・`scriptDirectory`・`environmentVariable`・`workingDirectory` は各1件。`issuer_effects` に Environment があり、下位 IR でも同じ集合を保持 |
| `environment_handler_keeps_issuer_effect` | 正しい IR は検査結果が空。`handled` に Environment を挿入した IR は独立の再計算で拒否 |
| 組込みの契約表 | 既存61部分を保ち末尾に1部分。計62部分・524名、能力 `[441, 16, 67]`、追加番号523。発行の例外は `Benitoite.IO.Process.pathBases` だけ。未登録名と範囲外の番号の拒否を保持 |
| 標準宣言の契約表 | 許可表の発行だけを IO かつ操作束縛なしと分類。通常の関数の接頭辞と非 IO の制約、操作と宣言の照合を保持 |
| 変性の表 | 前節に列挙した39行を保持。`PATH_BASES` は0引数・空の変性。引数不一致の拒否を保持 |

R30.05 の6件も全て完全名で実行し直し、各 `test result: ok. 1 passed` を確認した。重なる2件を除くコマンドと出力は [R30.05 の追記](../r30.05/results.md) に写した。

### 途中の検査と最終の局所検査

```text
cargo test -p benitoite --lib typeck::effects
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.11s
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 1977 filtered out; finished in 9.85s
```

終了0、コマンド全体10.07秒。

```text
cargo test -p benitoite --lib exchange_tests
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 2.84s
```

終了0、コマンド全体3.04秒。

```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.84s
```

終了0、コマンド全体15.96秒。

```text
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.81s
```

終了0、コマンド全体8.94秒。

```text
cargo fmt --all -- --check

```

終了0、コマンド全体3.75秒。

```text
cargo test -p benitoite --test golden
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.16s
golden: 842 cases; differential (golden run and bench): 290 matched
check mode core IR: 71 matched
gc-stress excluded: 0
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 70.37s
```

終了101、コマンド全体71.54秒。

```text
cargo test -p benitoite --test vm_handlers
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.26s
```

終了0、コマンド全体15.33秒。

```text
cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test runtime_builtins
    Finished `test` profile [unoptimized + debuginfo] target(s) in 13.00s
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.25s
```

終了0、コマンド全体17.21秒。

```text
cargo test -p benitoite --lib
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: FAILED. 1975 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 95.57s
```

終了101、コマンド全体95.71秒。

```text
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify vm::
    Finished `test` profile [unoptimized + debuginfo] target(s) in 20.54s
test result: ok. 160 passed; 0 failed; 6 ignored; 0 measured; 1855 filtered out; finished in 13.14s
```

終了0、コマンド全体34.9秒。

```text
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify builtins::funcs::process
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.07s
```

終了0、コマンド全体0.18秒。

```text
cargo test -p benitoite --test runtime_builtins
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.87s
```

終了0、コマンド全体3.0秒。

```text
cargo test -p benitoite --test stdlib_doc_examples --test skill_docs --test skill_examples
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.20s
```

終了101、コマンド全体7.04秒。

```text
cargo test -p benitoite --test stdlib_doc_examples
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.89s
```

終了0、コマンド全体4.17秒。

lib 全件の非 sandbox の失敗は0件である。前回残った IR 検査の1件を解消した。失敗は次の HTTP 6件だけで、全て `Operation not permitted (os error 1)` による sandbox の既知の失敗である。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

通常の `runtime_builtins` と gc-stress の同ターゲットは各30件成功した。heap-verify の `vm::` は160件成功・既存の6件 ignored、Process は11件成功した。新たな ignore は加えていない。`vm_handlers` は5件成功した。

golden の差分は次の10入力だけである。Direct と Request のソケット操作が拒否され、それ以外の入力には差分がない。golden の「失敗0」は sandbox 外で取りまとめが確認する必要がある。

- `testdata/network/address-in-use.bnt`
- `testdata/network/redirect.bnt`
- `testdata/network/respond-twice.bnt`
- `testdata/network/routes-and-post.bnt`
- `testdata/network/status-above-range.bnt`
- `testdata/network/status-below-range.bnt`
- `testdata/network/status-informational.bnt`
- `testdata/network/todo194-json-parse-server.bnt`
- `testdata/network/todo198-cancelled-accept-reregisters.bnt`
- `testdata/network/unanswered-exchange.bnt`

Environment の全操作のハンドラで効果が消えることを前提にした既存の期待の修正は0件である。`rg -n 'case Process\.(arguments|scriptDirectory|environmentVariable|workingDirectory)' crates/benitoite/testdata crates/benitoite/tests crates/benitoite/skill docs/reference` の結果は、R30.05 で追加済みの `runtime_builtins.rs` の4節だけだった。既存の golden・`vm_handlers` の期待は変えていない。

文書の一括検査は `skill_docs` の8件が成功し、`skill_examples` の3件成功・1件失敗で終了した。失敗は `code_examples_in_hand_written_documents_behave_as_written` の63例中、`skill/references/idioms.md:505` の HTTP 待ち受け1例だけで、`Operation not permitted (os error 1)` による sandbox の既知の失敗である。一括実行はその失敗で `stdlib_doc_examples` へ進まないため、同ターゲットを単独で実行し、1件成功を確認した。

最終の局所検査は build・clippy・fmt の後、lib 全件、heap-verify の `vm::` と Process、通常の `runtime_builtins`、文書3ターゲットの順で各一度実行した。全コマンドが20分以内で終了した。今回の `fmt --check` は最初から終了0であり、追加の整形修正は不要だった。`check.sh --level work` は取りまとめの担当なので未実施である。

### test-audit の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

脱糖が返す操作表と発行を持つ効果の集合、その集合の下位 IR への保持、IR 検査器による `handled` の独立した再計算を守る。前回の型検査・契約表と R30.05 の6件の契約も保つ。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

脱糖が発行の情報を書かない、下位 IR への変換で失う、IR 検査器が情報を使わず Environment を差し引く変更で失敗する。再開時に IR の既存の回帰テストが `expected handled effects` で失敗し、修正後に通ることを実行で確認した。正常な IR の受理後に、処理済みの効果を偽造した拒否の行にも到達した。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

型検査の試験だけでは IR の独立した再計算の不整合を検出できない。前回追加した IR の試験を使い、その脱糖の試験に集合への所属と下位 IR への保持の照合を加えた。新しい試験関数や重複する準備は増やしていない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

要しない。既存の脱糖・下位 IR への変換・`check_program` の入口を使った。追加した Program の欄は、本番の脱糖と IR 検査器が必要とする情報である。

試験の削除、ignore の追加、期待する拒否の削減はない。今回の再開で追加した Rust の行は、本番9行・試験5行で、削除は0行である（`decision.rs` の本番1行・試験1行と、`check.rs` の本番1行・試験1行を分けて数えた）。深い入れ子や長いリストの試験を追加していない。変更した脱糖の試験の実行部分は0.09秒であり、10秒を超える試験の追加はない。gc-stress の `runtime_builtins` 全30件の実行部分は3.25秒である。

### 共通指示9の最終 grep

```sh
git diff 0cad948339d1bd2020baa3431a6873b49f6c64a3 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は次の38行で、全て試験のモジュール内である。本番のコードの該当行は0行である。未追跡の持ち越しの `src/builtins/funcs/scope/bases.rs` も同じ式を `rg -n` で照合し、0行を確認した。

```diff
+            ScopePath::parse("/entry").unwrap(),
+            ScopePath::parse("/").unwrap(),
+            home.map(|s| ScopePath::parse(s).unwrap()),
+            work.map(|s| ScopePath::parse(s).unwrap()),
+            tmp.map(|s| ScopePath::parse(s).unwrap()),
+                    .map(|s| PathPattern::parse(s).unwrap())
+        .unwrap();
+                        .unwrap(),
+                .unwrap() else {
+                assert_eq!(read_path_bases(ctx, value).unwrap(), env);
+                read_path_bases(ctx, alloc_path_bases(ctx, &env).unwrap()).unwrap(),
+            let root = ctx.alloc_str("/entry", "test").unwrap();
+                .unwrap();
+            let some_bad_list = super::super::option(ctx, Some(Value::Int(1))).unwrap();
+            let bad_path = ctx.alloc_str("relative", "test").unwrap();
+            let bad_pattern = ctx.alloc_str("/a/../b", "test").unwrap();
+            let list = crate::runtime::list::from_values(ctx, &[bad_pattern], "test").unwrap();
+            let bad_secrets = super::super::option(ctx, Some(list)).unwrap();
+                    .unwrap(),
+                    .unwrap(),
+                .unwrap(),
+                .unwrap(),
+                .unwrap(),
+                .unwrap(),
+    let id = crate::builtins::lookup_builtin("Benitoite.IO.Process.pathBases").unwrap();
+    crate::bytecode::verify::verify(&program).unwrap();
+    let other = crate::builtins::lookup_builtin("Benitoite.IO.Process.workingDirectory").unwrap();
+    let mut lower = crate::ir::decision::lower_program(&core).unwrap();
+            .get(resolved.stdlib("Benitoite.IO.Process.Environment").unwrap())
+            .unwrap()
+            .unwrap()
+    let issuer = resolved.stdlib("Benitoite.IO.Process.pathBases").unwrap();
+    let environment = resolved.stdlib("Benitoite.IO.Process.Environment").unwrap();
+    let effect = types.effects.get(environment).unwrap();
+    let lower = crate::ir::decision::lower_program(&core).unwrap();
+            .unwrap();
+                        assert!(out.builtin_ops.get(*out.decls.get(f.id).unwrap()).is_none());
+            .unwrap()
```

### 計画からのずれと申し送り

- 前回の停止理由は、取りまとめの明示指示で `decision.rs` の初期化2箇所を対象に加えたことで解消した。他の初期化への指定外の追随は不要だった。固定署名と Lean の判定の変更はない。
- 依頼文の写しと対象文書に、新たな食い違いは見つからなかった。ただし前回記録したとおり、`StandardVariance.lean` に明示の PathBases の行はない。0引数・空の変性の根拠は `Types.lean` の `Ty.pathBases`、`VarianceSyntax.lean` の `Ty.ParamOccurs`、`MeaningOrder.lean` の PathBases の場合である。
- sandbox 外での lib HTTP 6件、golden network 10入力、Skill の HTTP 待ち受け1例の確認と、改造の work 検査・受け入れは取りまとめが行う。既知の失敗を除外するような試験の変更はしていない。
- R30.14 で `read_path_bases`・`option_payload` と専用 import の `#[cfg(test)]` を外すという既存の申し送りを保つ。
- R50 で、組込みの効果の所属（`ops` と `issuers`）、`Program.issuer_effects`、Lean の `issuesSelected` を交換の版に反映するという既定の申し送りを保つ。今回の交換器の `missing core operation` と束縛種別の照合も保持した。

| 残る手順 | 担当 | 見込み |
|---|---|---:|
| 完全名・grep の再照合、共通の work 検査、R10b の final の台本 | 取りまとめ | 不明 |
| sandbox 外での HTTP・golden・Skill の既知の失敗の確認 | 取りまとめ | 不明 |
| 差分レビューと受け入れ | 取りまとめ | 不明 |

## 取りまとめの確かめと work（R30.05 と R30.05b）

取りまとめ（Claude）が差分を読んだ。型検査の `select`（`src/typeck/effects/handle.rs`）と IR の検査器の `handled`（`src/ir/check.rs`）は、どちらも発行を持つ効果（`issuers` が空でない効果、IR の `issuer_effects`）を差し引かない。これは Lean の `handled` の `!issuesSelected` と一致する。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base 8630b268190a1d5a52e43ea09cb872c671107d94`）を走らせ、終了 0、外側 561 秒だった。担当の環境で落ちた sandbox の既知の失敗（lib の HTTP 6 件、golden の `network/`、`skill_examples` の HTTP の待ち受けの 1 例）もここで成功した。

申し送り: R30.14 で、`read_path_bases` と専用の補助に付けた `#[cfg(test)]` を外す。
