# R40.15a の実装結果

2026-11-20。基準 B_WORK は `bc9892e7f35b8fc3852b3dc958f1cc9c158a1c9b`。作業場所は `<repo>`、ブランチは `m014/r40.15a` である。git の書き込み操作は行っていない。単位の完了条件をすべて確認した。最後の lib 全件は sandbox の既知の6件を除いて成功した。

## 実装と判断

非公開の `@builtin("List.getFront") function getFront[T](xs: List[T], index: Integer) -> T` を標準の List に一つ加えた。`%List.getFront` の既存の本体を呼ぶ組込み `List.getFront` を `list::DECLS` の末尾へ加えた。既存の項目の順序は変えていない。`%` の名前は標準のソースに宣言しない。

既存の本体は、添字の u32 への変換に失敗すると `Stop::Internal("invalid list pattern front index")`、要素が無ければ `Stop::Internal("list pattern front index out of bounds")` を返す。新しい入口もこの本体を使う。範囲の検査を省かず、既定値を返さない。`List.get` の型と本体、型検査の受理と診断の規則、標準の本体の検査方式は変えていない。

A11 は「確かめた形」である。後続の二つの安全な入口の本体は、この非公開の取り出しを呼べる。公開の `List.at` と `Range.getFrom` 自体は、この単位では追加しない。signatures.md 第2.1節の例と同じ型・名前に確定でき、署名の変更は不要である。

## 変更したファイル

| ファイル（`crates/benitoite/` からの相対パス） | 内容 |
|---|---|
| `src/builtins/funcs/list.rs` | 同じ本体を呼ぶ組込みの追加、宣言表の末尾への登録、両入口の値・停止の表の試験 |
| `src/prelude/stdlib/List.bnt` | 非公開の篩なしの宣言を一つ追加 |
| `src/builtins/table.rs` | 登録数の固定値を List 18→19、全体538→539、Pure 455→456 に追随。後方の pathBases の番号535→536にも追随 |
| `src/typeck/tests/refinement.rs` | 末尾に実宣言の署名と利用者からの E0330 の試験を追加 |

`std/List.bnt` は計画での略記であり、この作業木の実際の場所は `src/prelude/stdlib/List.bnt` である。文書の例は変更していない。既存の試験の受理・拒否の期待は変えていない。登録表の固定値だけを、組込みの追加に追随させた。

## P1 と Lean の実入口

Lean のファイルは `formal/Benitoite/Release/Refinement/` 以下を読むだけで確認した。Lean のビルドは実行していない。

| 確認対象 | 読んだ定義と対応 |
|---|---|
| 実入口の判定 | `Surface/CheckAccept.lean` の `checkProgramAccepted` は `checkProgram` 成功後に同じプログラムを `acceptProgram` で判定する |
| 実入口が使う標準表 | `Surface/CheckInput.lean` の `Input.B` → `CheckBuiltinSource.lean` の `BuiltinSource.standard` → `StandardModelResponse.lean` の `builtins`・`baseBuiltins` → `StandardModelSignatures.lean` の `signature`・`Primitive.signature` |
| 内部の取り出し | `StandardModelSignatures.lean` の p377 の名前は `%List.getFront`。provider は `source25 = StandardSafe.builtins`、signature は `StandardSafe.frontSig`。`StandardModelResponse.delta` は `row.provider.delta` を呼ぶので、応答も `StandardSafe.builtins` から採る |
| 署名 | `StandardSafeAccess.lean` の `frontSig` は型変数一つ、引数名 `["xs", "index"]`、引数 `[List[T], Integer]`、結果 `T`、空のエフェクト。篩はない |
| 停止 | 同ファイルの `frontReply` は負数・u32 上限超過に `.err "invalid list pattern front index"`、要素なしに `.err "list pattern front index out of bounds"` を返す |
| 公開名の fresh の二行 | `PublicNames.lean` の `safeEntries` は `List.at` → `Internal.safeGet`、`Range.getFrom` → `Internal.sameLengthGet` を登録する |
| 本体の実際の参照 | `StandardModelDeclarations.lean` の `Body.definition` → `Body.original` の b086→`StandardSafe.getRow.definition`、b088→`StandardSafe.sameRow.definition`。`StandardSafeBodies.lean` の `getRow`・`sameRow` は `safeGetBody`・`sameLengthBody` を持ち、どちらも `%List.getFront` を直接呼ぶ。`Body.definition` は関数の参照名だけを写し、依存列は `Body.tel` の等号で保つ |

この単位は公開の入口を増やさず、新しい利用者プログラムの受理も加えない。同じ入力の Lean の `#guard` を対応させる新規の受理例はない。可視性の試験の受理の対照行は、従来の `List.get` の呼び出しである。後続の R40.15 で、安全な二つの公開の入口の受理・拒否と同じ入力の `#guard` を対応させる。checks.md 第10節の P3 の表に R40.15a の担当行はない（行10は R40.15）。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   実際の非公開の標準宣言の型が Lean の `frontSig` と一致すること、利用者のファイルからの呼び出しが E0330 になること、両方の組込みが正しい位置の値を返して範囲外で同じ `Stop::Internal` を返すことを守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   宣言の引数・型変数・戻り値・篩・エフェクトの取り違え、`public` の付け間違い、Option を返す組込みへの配線の誤り、範囲外で既定値や最後の値を返す変更、u32 の端点の検査の誤りを捕まえる。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の List の試験は `%List.getFront` を対象とし、新しい非公開名の宣言・可視性・本体との接続を対象としない。署名は本物の標準ソースを型検査した `decl_types`、可視性は利用者のファイルの名前解決、値と停止は組込みの型付きの本体の境界でそれぞれ一つの試験にした。値と停止の表は両入口と7入力をまとめ、期待を Lean の `frontReply` から独立して定めた。受理の対照行と拒否の行を同じ表に置いた。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の `checked_scheme`・`check_files` と組込みの直接の呼び出しの補助を使い、試験専用の本番 API を足していない。新しい非公開の組込みは後続の標準の本体が必要とする入口である。

既存の試験の削除・無視指定の追加はない。本番の変更は篩なしの宣言と既存の本体を呼ぶ入口に限る。新しい試験は深い入れ子や長いリストを作らない。差分は Rust の本番のコードが追加8行・削除0行、標準ソースが追加3行・削除0行、試験が追加120行・削除4行である。試験の削除4行は登録表の固定値の置換であり、試験の条件を除いていない。

## 検査の結果

すべての cargo コマンドは、出力を要約しない `rtk proxy` を介して実行した。

### 完全名の存在の確認

コマンド: `cargo test -p benitoite --lib -- --list`。終了0。出力の該当行:

```text
typeck::tests::refinement::front_getter_signature_matches_lean: test
builtins::funcs::list::tests::front_getters_match_lean_reply: test
typeck::tests::refinement::private_front_getter_is_not_callable: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
resolve::tests::all_stdlib_sources_resolve: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent: test
2143 tests, 0 benchmarks
```

### 完了条件の個別の実行

以下はすべて終了0である。標準ソースを変えた単位の必須4件も含む。

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::front_getter_signature_matches_lean
```

```text
test typeck::tests::refinement::front_getter_signature_matches_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.09s
```

```sh
cargo test -p benitoite --lib -- --exact builtins::funcs::list::tests::front_getters_match_lean_reply
```

```text
test builtins::funcs::list::tests::front_getters_match_lean_reply ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.00s
```

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::private_front_getter_is_not_callable
```

```text
test typeck::tests::refinement::private_front_getter_is_not_callable ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.11s
```

```sh
cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
```

```text
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.37s
```

```sh
cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
```

```text
test ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.42s
```

```sh
cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
```

```text
test resolve::tests::all_stdlib_sources_resolve ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.06s
```

```sh
cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
```

```text
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.11s
```

```sh
cargo test -p benitoite --lib -- --exact builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent
```

```text
test builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2142 filtered out; finished in 0.00s
```

新しい3件の試験の本体の実行時間は、それぞれ0.09秒・0.00秒・0.11秒であり、10秒を超える試験はない。長い試験にはしない。

### 途中の検査と生成物・局所の検査

| コマンド | 結果の出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- builtins::funcs::list typeck::tests::refinement` | `test result: ok. 132 passed; 0 failed; 0 ignored; 0 measured; 2011 filtered out; finished in 7.96s` |
| `cargo run -p benitoite --example gen_skill` | 終了0。`wrote <repo>/crates/benitoite/skill/references/stdlib/List.md`、`wrote <repo>/crates/benitoite/src/cli/tools/skill/bundle.rs`。生成後の差分なし |
| `cargo build -p benitoite --all-targets` | 終了0。Finished `dev` profile [unoptimized + debuginfo] target(s) in 33.99s |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。Finished `dev` profile [unoptimized + debuginfo] target(s) in 38.21s |
| `cargo fmt --all -- --check` | 終了0。出力なし |

### 最後の lib 全件

コマンド: `cargo test -p benitoite --lib`。局所の検査の最後に一度実行した。終了101、コマンド全体の時間は111.07秒である。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
test result: FAILED. 2104 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 110.73s
```

上の6件は **sandbox の既知の失敗** である。最初の4件の出力は次の行である。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
```

最後の2件の出力は次の行である。

```text
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

既知の6件以外の失敗はない。33件の既存の ignored は実行していない。試験を消す・無視する変更は行っていない。

## 共通の指示10の差分の検索

実行したコマンド（出力を要約しない `rtk proxy` を介して実行）:

```sh
git diff bc9892e7f35b8fc3852b3dc958f1cc9c158a1c9b -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は1行である。

```diff
+                    .unwrap();
```

`src/builtins/funcs/list.rs` の `#[cfg(test)] mod tests` 内の準備用リストの構築の成功を確かめる行である。試験のモジュールの外に一致はない。追加した本番のコードには事実・義務を捨てる処理はない。既存の本体の停止をそのまま伝える。

## 計画からのずれと申し送り

- 依頼文の単位の写しと units.md の当該節に食い違いはなかった。設計者の了承に関する古い一文は、依頼文の補足に従って読み替えた。
- 取りまとめの補足に従い、`scripts/check.sh --level work` は未実施である。統合試験を含む work、レビュー、受け入れは取りまとめが行う。
- 新宣言は篩を持たないので、共通の指示14の「標準の宣言に篩を置く」条件には当たらない。`desugar_export` の全件・交換試験の個別実行は未実施である。
- 初回の途中検査は、試験で `Value` に `PartialEq` を要求する `assert_eq!` を書いたため E0369 でビルドに失敗した。`Ok(Value::Int(actual))` のパターンと独立した整数の期待で確認する形へ直し、不要な import も除いた。再実行は成功した。最初の fmt の差も `cargo fmt --all` で直した。
- Lean の `%List.getFront` と Rust の標準ソースの非公開名 `List.getFront` の交換の名前の対応は、計画どおり R50 へ申し送る。
- 標準の本体の注釈の追加、受理の規則・公開 API・既存の試験の受理と拒否の期待の変更は不要であった。

`git diff --check` は終了0、出力なし。変更は上の4ファイルとこの記録だけであり、単位の触るファイルの外の追随修正は不要であった。`gen_skill` は生成物を作り直したが差分を生じなかった。次の検査・レビュー・受け入れは取りまとめの担当である。
