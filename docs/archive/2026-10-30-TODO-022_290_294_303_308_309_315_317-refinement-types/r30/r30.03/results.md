# R30.03 の結果

2026-11-17。状態は実装前の停止である。共通の指示2「他のファイルを直す必要が生じたら、直さずに報告する」に該当する。完了条件は満たしていない。

## 基準と変更

- B_WORK: `6ea316b7f18902e7823d736a40852adee9951a1b`。
- `git log -1 --format='%H %D'` の出力: `6ea316b7f18902e7823d736a40852adee9951a1b HEAD -> m014/r30.03, m014/r30.02`。
- 作業開始時の `git diff --stat` は差分なし。
- 変更したファイルは本書だけである。本番のコードと試験の行数の増減はともに0行である。
- git の書き込み操作、ネットワークの利用、サブエージェントの起動は行っていない。
- `private/AGENTS.md` は存在しなかった。

## 停止の根拠と申し送り

`src/` は `<repo>/crates/benitoite/src/` を指す。下記は基準版を読んで確定する型の依存であり、コンパイルの失敗や実行時の反例を再現した記録ではない。

| 場所 | 基準版の形と依存 |
|---|---|
| `src/types/signature.rs:384`、`RangeSignature::clause_ranges` | 戻り値は `Vec<Range>`。393行の `index.range().cloned().unwrap_or(Range::Top)` が、範囲の式へ変わる読者である。 |
| `src/typeck/effects/handle.rs:25`、`Selection::ranges` | 保存型を `BTreeMap<BindingId, Vec<Range>>` と明記している。 |
| `src/typeck/effects/handle.rs:63`、`select` | `signature.clause_ranges(scheme, body)` の結果を上記の保存欄へ入れる。 |
| `src/typeck/effects/handle.rs:470`、節の署名の具体化 | 保存した列を `RangeSignature::instantiate` へ渡す。具体化が `None` なら、直後で既存の内部診断を出す。 |

閉じた式を保持するために `clause_ranges` の戻り値を `Vec<RangeExpr>` へ追随させると、`Selection::ranges` の保存型も追随が必要である。しかし、`src/typeck/effects/handle.rs` は units.md の R30.03 の「触るファイル」に含まれない。

絶対形だけを受ける読者にする場合も、`clause_ranges` の現在の戻り値 `Vec<Range>` には明示の誤りを返す経路がない。`absolute_range()` の `None` を従来の `unwrap_or(Range::Top)` へ流すと、起点付き・secrets を Top へ落とす。空列を返しても同じく共通の指示3に反する。署名や呼び出し側に誤りの経路を追加する場合にも、対象外の同ファイルの追随が必要になる。このため、本番のコードを変える前に止めた。

再開には、少なくとも `src/typeck/effects/handle.rs` を読者の型の追随に限って対象へ加える必要がある。推す処置は、`Selection::ranges` に範囲の式を保存して、既存の具体化失敗の内部診断を保つことである。固定署名そのものの変更が必要であるとは判定していない。Lean の定義と異なる判定が必要であるとも判定していない。

依頼文の写しと、確認した detail.md 第5.0節・units.md の冒頭と R30.03・signatures.md 第3節と第4.1節との食い違いは見つからなかった。対象ファイルの不足は文書本体にもある。

## 完了条件と局所の検査

以下のコマンドは全て未実施であり、成功した出力はない。停止条件に該当し、コードと試験を変更していないため実行していない。

| 項目 | コマンドまたは照合 | 結果 |
|---|---|---|
| 絶対形の往復と Top の正規化 | `cargo test -p benitoite --lib -- --exact types::builtin::tests::fixed_absolute_round_trips` | 未実施。試験は未作成。 |
| 起点付きの被覆と Var・Clause の維持 | `cargo test -p benitoite --lib -- --exact types::builtin::tests::fixed_expr_covers_follows_range_expr` | 未実施。試験は未作成。表の行も未作成。 |
| 読者一覧の件数一致 | `readers.md` と試験外の `.range()` の行数の照合 | 未実施。基準の `git grep -n '\.range()' -- crates/benitoite/src` は試験外25行。分類一覧は未作成。 |
| lib 全件（途中と局所の検査の最後） | `cargo test -p benitoite --lib` | 未実施。実行件数と失敗件数は未測定。 |
| 指定の統合試験 | `cargo test -p benitoite --test scoped_calls --test scope_annotations --test runtime_builtins --test vm_handlers` | 未実施。 |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 未実施。 |
| 全ターゲットの lint | `cargo clippy -p benitoite --all-targets -- -D warnings` | 未実施。 |
| 書式 | `cargo fmt --all -- --check` | 未実施。 |
| R10b の反例の台本の final 列 | `r10b/sweep/` の台本 | 未実施。依頼どおり取りまとめの担当。 |
| 作業末の work | detail.md 第7.2節の work | 未実施。依頼の補足どおり取りまとめの担当。 |

`runtime::io::http::tests` の6件は依頼で示された「sandbox の既知の失敗」である。本作業では実行していないので、実測の失敗6件とは記録しない。

## test-audit の作成時の関門

試験の作成・変更には未着手である。以下は再開後に要求される二つの試験についての関門の回答であり、検査を終えたという記録ではない。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   `RangeIndex` の公開の境界で、絶対形の取り出しと Top の正規化、および Lean の `RangeIx.Covers` に対応する固定添字の被覆と既存の Var・Clause の被覆を守る。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   絶対形の取り出しに失敗する、Top を別の表現のまま保持する、異なる起点を被覆する、固定添字の比較時に起点を落とす、Top が通常の境界で Var・Clause を覆う、といった退行で失敗する試験にする。具体的な表と期待値は未作成である。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   基準の `RangeIndex` は起点付きの固定添字を構築できず、新しい `absolute_range`・`fixed_expr` の契約を既存の試験から直接確かめられない。既存の `RangeExpr` の試験は、添字の Top の正規化と Var・Clause の腕を通らない。試験は指定された `types::builtin::tests` に置く予定である。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。固定署名にある公開の `RangeIndex` の関数を使う。

消した試験はない。長い試験の追加と gc-stress の大きさの調整は行っていない。再帰の関数への局所変数や欄の追加も行っていない。

## 共通の指示9の grep

実行したコマンド（実際には `rtk proxy` 経由）:

```sh
git diff 6ea316b7f18902e7823d736a40852adee9951a1b -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

該当行0、grep の終了状態1。本番のコードと試験に差分がないため、理由を付ける行はない。

## 計画からのずれ

対象外の読者の保存型の追随が必要なため、実装・試験の作成・検査・読者一覧の作成を行う前に停止した。一つのコマンドが20分を超える事象はなかった。取りまとめが対象の追加を判断した後、実装と全ての未実施項目を行う必要がある。

## 再開（2026-11-17）

上の停止の記録は前のセッションの履歴として残す。この節以後が、取りまとめの追加の許可を受けた今回の作業の記録である。B_WORK は `6ea316b7f18902e7823d736a40852adee9951a1b` のままであり、git の書き込み操作・ネットワークの利用・サブエージェントの起動は行っていない。`private/AGENTS.md` は存在しない。

### 実装した内容と変更ファイル

`Index::Fixed` は `RangeExpr` を保持する。`fixed(Range)` は Absolute へ包み、`fixed_expr` は Top を正規化する。`range` は式を返し、`absolute_range` は絶対形の原子だけを返す。固定添字の被覆は、既存の `RangeExpr::covers` へ渡す。Var・Clause と節の境界の腕は変更していない。起点付きの幹の文字列は `allocation_bytes` で保守的に数える。

組込みの範囲の列は、署名の具体化・節の選択・コード生成の表とキャッシュ・BuiltinRef・VM の実行文脈・参照インタプリタを通して `RangeExpr` のまま保持する。旧 check／widen の本体は Absolute だけを受け、起点付き・secrets は `Stop::Internal` にする。widen の被覆は式で比べる。静的な絶対形の解析結果を署名へ渡す箇所は、Absolute で包むだけにとどめた。解析器と利用者向けの受理の入口は変えていない。

変更したコードと試験は次の30ファイルである。`src/` と `tests/` はそれぞれ `<repo>/crates/benitoite/src/` と `<repo>/crates/benitoite/tests/` を指す。

- `examples/derive_inventory/ranges.rs`。
- `src/builtins/funcs/http_client/checked_request.rs`。
- `src/builtins/funcs/scope.rs`。
- `src/builtins/iface.rs`。
- `src/builtins/table.rs`。
- `src/bytecode/asm.rs`。
- `src/bytecode/codegen/emit.rs`。
- `src/bytecode/codegen/mod.rs`。
- `src/bytecode/codegen/tables.rs`。
- `src/bytecode/codegen/tests.rs`。
- `src/bytecode/program.rs`。
- `src/cli/inspection.rs`。
- `src/ir/check.rs`。
- `src/ir/decision/arena.rs`。
- `src/ir/desugar.rs`。
- `src/refinterp/convert.rs`。
- `src/refinterp/eval.rs`。
- `src/refinterp/value.rs`。
- `src/typeck/decls.rs`。
- `src/typeck/effects/handle.rs`。
- `src/typeck/scoped_calls.rs`。
- `src/typeck/solve.rs`。
- `src/typeck/text.rs`。
- `src/types/builtin.rs`。
- `src/types/mod.rs`。
- `src/types/signature.rs`。
- `src/vm/dispatch/tasks/io.rs`。
- `tests/desugar_export/exchange.rs`。
- `tests/desugar_export/scope.rs`。
- `tests/runtime_builtins.rs`。

このほか、本書を追記し、[readers.md](readers.md) を新規に作った。再開で明示に追加された `src/typeck/effects/handle.rs` は、`Selection::ranges` の保存型だけを式の列へ追随させた。元の一覧にない `examples/derive_inventory/ranges.rs` は、全ターゲットのビルドが報告した `expected &Range, found &RangeExpr` 等の3件への追随である。`absolute_range().ok_or(text::INVALID_SCHEMA)?` で既存の明示のスキーマエラーを保った。その他の追加の対象はない。`bytecode/liveness.rs` と `verify.rs` は型推論で追随し、編集を要しなかった。


変更したコードと試験の30ファイルは次のとおりである。パスは `<repo>/` からの相対パスである。

```text
crates/benitoite/examples/derive_inventory/ranges.rs
crates/benitoite/src/builtins/funcs/http_client/checked_request.rs
crates/benitoite/src/builtins/funcs/scope.rs
crates/benitoite/src/builtins/iface.rs
crates/benitoite/src/builtins/table.rs
crates/benitoite/src/bytecode/asm.rs
crates/benitoite/src/bytecode/codegen/emit.rs
crates/benitoite/src/bytecode/codegen/mod.rs
crates/benitoite/src/bytecode/codegen/tables.rs
crates/benitoite/src/bytecode/codegen/tests.rs
crates/benitoite/src/bytecode/program.rs
crates/benitoite/src/cli/inspection.rs
crates/benitoite/src/ir/check.rs
crates/benitoite/src/ir/decision/arena.rs
crates/benitoite/src/ir/desugar.rs
crates/benitoite/src/refinterp/convert.rs
crates/benitoite/src/refinterp/eval.rs
crates/benitoite/src/refinterp/value.rs
crates/benitoite/src/typeck/decls.rs
crates/benitoite/src/typeck/effects/handle.rs
crates/benitoite/src/typeck/scoped_calls.rs
crates/benitoite/src/typeck/solve.rs
crates/benitoite/src/typeck/text.rs
crates/benitoite/src/types/builtin.rs
crates/benitoite/src/types/mod.rs
crates/benitoite/src/types/signature.rs
crates/benitoite/src/vm/dispatch/tasks/io.rs
crates/benitoite/tests/desugar_export/exchange.rs
crates/benitoite/tests/desugar_export/scope.rs
crates/benitoite/tests/runtime_builtins.rs
```

記録の変更は、本書の「再開」以後と、新規の [readers.md](readers.md) である。

### 完了条件の個別の確かめ

実際のコマンドは `rtk proxy` 経由で実行した。以下は要約フィルタを通さない cargo の出力の行である。

`cargo test -p benitoite --lib -- --exact types::builtin::tests::fixed_absolute_round_trips`（終了0）:

```text
test types::builtin::tests::fixed_absolute_round_trips ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2000 filtered out; finished in 0.00s
```

表の入力は、Absolute の Top・`/data/**`・`example.com` の往復、`fixed(Top)` と `fixed_expr(TOP)` の正規化、cwd の `/data/**` と secrets の `absolute_range() == None`、両式の変数0への具体化、Var と Clause の `absolute_range() == None`、空列で変数を保持する場合である。

`cargo test -p benitoite --lib -- --exact types::builtin::tests::fixed_expr_covers_follows_range_expr`（終了0）:

```text
test types::builtin::tests::fixed_expr_covers_follows_range_expr ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2000 filtered out; finished in 0.00s
```

被覆の表の行は次のとおりである。Fixed の8行は、式の被覆と添字の被覆を、それぞれ独立に定めた期待値へ照合する。各行のソースに Lean の定義名を付けた。

| 行名 | 外側／内側の要点 | 期待 |
|---|---|---|
| same_base_tree_leaf | cwd の木／cwd の葉 | true |
| same_base_leaf_tree | cwd の葉／cwd の木 | false |
| different_base | cwd／home | false |
| based_absolute | cwd／絶対形 | false |
| top_based | Top／cwd | true |
| based_top | cwd／Top | false |
| secrets_same | secrets／secrets | true |
| secrets_based | secrets／cwd | false |
| var_same | 変数0／変数0 | true |
| var_different | 変数0／変数1 | false |
| top_var | Top／変数0 | false |
| var_fixed | 変数0／固定の cwd | false |
| clause_same | 同じ節・同じ番号 | true |
| clause_different | 異なる節 | false |
| clause_index_different | 同じ節・異なる番号 | false |
| top_clause | 通常の境界の Top／節の変数 | false |

このほか、節の境界では、閉じる節の NodeId が一致する場合だけ Top がその節の変数を覆うことも確かめた。

`git grep -n '\.range()' -- crates/benitoite/src` の結果と readers.md の第一の表を、場所まで一対一で照合した。出力は次のとおりである（終了0）。検査の最初の試行では、照合用スクリプトがコード中の `:` まで場所に含めたため False になり、パス・行番号・コードの3欄へ分けるよう直して再実行した。ソースと一覧に食い違いはない。

```text
grep_total=27, test_rows=2, production_rows=25, reader_rows=25
reader_locations_match=True
```

試験外25行には、新しい `absolute_range` 内の1行を含む。基準の CLI の1行は `.absolute_range()` に移ったため、readers.md の第二の表に記した。メソッド参照、交換の書き出し、旧 API の本体も同じ文書に記録した。

### 指定された統合試験

`cargo test -p benitoite --test scoped_calls --test scope_annotations --test runtime_builtins --test vm_handlers`（終了0）。86件成功、失敗0。

```text
Running tests/runtime_builtins.rs
test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.75s
Running tests/scope_annotations.rs
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.68s
Running tests/scoped_calls.rs
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.89s
Running tests/vm_handlers.rs
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.97s
```

### 局所の検査

| コマンド | 結果と出力の行 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.02s``。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.26s``。 |
| `cargo fmt --all` | 終了0。書式を整えた。 |
| `cargo fmt --all -- --check` | 最後の再確認も終了0、出力なし。 |
| `git diff --check` | 終了0、出力なし。 |

clippy の最初の試行は、新しい `types/builtin.rs` の試験の `unwrap` 5箇所に対して失敗した。AGENTS.md「`#[allow]` を書いてよい箇所」の試験モジュールの規則に従い、理由のコメントと `#[allow(clippy::unwrap_used)]` を `#[cfg(test)] mod tests` の内側に限定して加え、上記のコマンドを通した。本番のコードの lint は弱めていない。

lib 全件は、途中と局所の検査の最後の二回実行した。両方とも `cargo test -p benitoite --lib` であり、HTTP を除外していない。

途中（終了101）:

```text
test result: FAILED. 1962 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 90.57s
```

最後（終了101、局所の検査の最後に実行）:

```text
test result: FAILED. 1962 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 90.73s
```

失敗は次の6件だけであり、全て sandbox の既知の失敗である。最初の4件の出力は `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、後の2件は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

既定で実行するスタック深さの5件の結果も最後の全件実行で確認した。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
```

担当範囲の実装と検査を完了した。指定の統合試験と、既知の HTTP の6件以外の lib の失敗は0である。sandbox の外での HTTP と取りまとめの受け入れは未実施であり、下記のとおり引き継ぐ。

HTTP の6件は「sandbox の既知の失敗」である。完全名と出力の要点は上記のとおりである。33件の ignored は既存の指定であり、今回追加したものではない。今回の二つの試験はいずれも0.00秒であり、深い入れ子・長いリストを追加していない。長い試験への分類と gc-stress の大きさの調整は不要である。

### test-audit の四つの問い

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   `RangeIndex` の公開の境界で、Absolute の往復・Top の一つの表現への正規化・絶対形でない添字の区別・範囲の式を保った具体化・固定添字の被覆を守る。既存の Var・Clause と節の境界の被覆を変えないことも同じ表で確かめる。既存の試験の追随は入力と期待値を Absolute へ包むだけであり、元の契約を保つ。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   起点や secrets を Top に落とす、絶対形として取り出す、Top の正規化を忘れる、変数の具体化で式を失う、異なる起点を被覆する、被覆の向きを逆にする、Top が通常の境界で Var・Clause を覆う、といった退行を捕まえる。期待値は実装から生成せず、Lean の規則に対応する真偽を明記した。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   基準版では起点付き・secrets の固定添字を構築できず、新しい取り出しと具体化の契約へ届かない。既存の RangeExpr の試験は、RangeIndex の Top の正規化、変数の具体化、Var・Clause の腕を通らない。指定された二つの試験に表としてまとめ、別の層に同じ試験を増やしていない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。固定署名の RangeIndex の関数を使い、試験用の公開 API・フラグ・注入は足していない。

試験を消していない。既存の拒否の行・gc-stress の試験・期待する失敗を減らしていない。本番のコード（examples の読み取り用の道具を含む）は正味117行増、試験は正味170行増である。行数は変更したファイルを、`tests/`・`src/bytecode/codegen/tests.rs`・ソースの `#[cfg(test)]` 以後と、それ以外に分けて B_WORK と比較した。簡素化を目的とする作業ではなく、型の追随と明示の失敗のための増分である。

### 再帰の関数と枠

再帰で型を辿る `Ty::instantiate_ranges` 等は、範囲の列の要素の型だけを変更し、局所や欄は増やしていない。`ir::decision::arena::ty_bytes` は既存の局所のまま、範囲の計数を非再帰の `index_range_bytes` へ出した。Based の文字列は RangeIndex 側で既に数えるので、同じ分を二重に数えない。`candidate` は再帰を保つが、戻り値を `Option<Range>` から `Result<Option<Range>, ()>` にして絶対形でない場合を区別した。診断の作成は `#[cold] #[inline(never)]` の `absolute_range_error` に出し、再帰の戻り値に大きな診断の値を持たせていない。再帰の関数に新しい名前付きの局所や構造体の欄を足していない。

### 共通の指示9の grep（再開後）

実行したコマンド（`git diff` は `rtk proxy` 経由）:

```sh
git diff 6ea316b7f18902e7823d736a40852adee9951a1b -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力（終了0、8行）:

```diff
+                PathPattern::parse("/data/**").unwrap()
+                PathPattern::parse("/other/**").unwrap()
+            HostPattern::parse("example.com").unwrap(),
+            Range::Path(PathPattern::parse("/data/**").unwrap()),
+            Range::Host(HostPattern::parse("example.com").unwrap()),
+            RangeExpr::Based(PathBase::Cwd, PathPattern::parse("/data/**").unwrap()),
+        let tree = PathPattern::parse("/data/**").unwrap();
+        let leaf = PathPattern::parse("/data/input").unwrap();
```

前の3行は `src/bytecode/codegen/tests.rs`、後の5行は `src/types/builtin.rs` の `#[cfg(test)] mod tests` 内である。全行が試験内で、本番のコードに該当する追加の行はない。`expect` と数値の `as` の追加もない。

### 計画からのずれと申し送り

- 前回の停止点を、取りまとめが追加した許可に従って解消した。固定署名の想定外の変更、新しい受理規則、Lean と違う被覆の判定は加えていない。
- 詳細の「Lean の `Val.prim .. rs`」の説明について、現在の `formal/Benitoite/Release/Refinement/Syntax.lean:144` の `rs` の型は `List RangeIx` である。本単位の `BuiltinRef.ranges: Vec<RangeExpr>` は、閉じた Fixed の中身を保存する段階の表現として実装した。IR の列は引き続き RangeIndex を保ち、開いた列を黙って落とさない。Lean と詳細の文書は修正していない。後続の開いた列の受け渡しは計画どおり別単位である。
- 途中の開いた組込み・関数・操作・メソッドの列は、既存のコード生成の `internal(..)` と参照インタプリタの `fault(..)` を維持する。起点付き・secrets を読めない旧 API・解析・書き出しでは上記の明示の失敗にする。
- `r10b/sweep/` の `final` 列、作業末の work、sandbox の外での HTTP の6件の受け入れは、依頼の補足どおり取りまとめが行う。本担当は未実施であり、これらを済みとはしていない。
- 一つのコマンドが20分を超える事象はない。90〜120分の見込みの上端の2倍を超えていない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。`absolute_range()` の `None`（起点付き・secrets の閉じた添字）は、型検査の読者では内部診断、コード生成と実行では明示の誤りにしており、Top・空の列・`continue` へ落とす読者は無い。`unwrap_or(Range::Top)` が残るのは範囲変数と節の添字の場合（変更前と同じ既定）だけである。sandbox の外で detail.md 第7.2節の固定集合に `--test vm_handlers` を足した work（基準 `6ea316b7f18902e7823d736a40852adee9951a1b`。VM と参照インタプリタに触れたため）を走らせ、終了 0、外側 428 秒（作業ツリーの target を消した後の全体のビルドを含む）だった。自動の選択にあって固定集合に無い検査の単位は無かった。
