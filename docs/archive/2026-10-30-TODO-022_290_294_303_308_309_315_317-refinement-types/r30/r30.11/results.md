# R30.11 実装結果

2026-11-17。基準 B_WORK: `67fafd22c48b22d0c52d7240397719ed94255692`。
作業ディレクトリは `<repo>`、ブランチは `m014/r30.11` である。git の書き込み操作は行っていない。
`detail.md` 第5.0節、`units.md` の冒頭と R30.11、`signatures.md` 第2・3・10節、D55・DET-R01〜R07、および Lean の `AtInput.lean` の解析の定義に照合した。当該の依頼の写しと文書の相違はない。`private/AGENTS.md` はこの worktree にはない。

## 変更したファイル

| ファイル（`<repo>` からの相対パス） | 内容・理由 |
|---|---|
| `crates/benitoite/src/resolve/mod.rs` | `ResolveOutput.scopes` を固定署名の `NodeMap<RangeExpr>` に変更する。起点を保持する出力の契約をコメントに書く。 |
| `crates/benitoite/src/resolve/scope.rs` | 閉じた原子の解析を `parse_pattern_text` と `fits_kind` に接続し、範囲の式を保存する。端点のホスト成分も種類を確かめ、既存のポートの検査を保つ。不正な文字列は E0520 とする。 |
| `crates/benitoite/src/resolve/tests.rs` | 起点・secrets の保存、非パス位置と不正な相対形の拒否を公開の解決結果で検査する。既存の絶対形の期待値を `Absolute` で包む。混在の群の拒否入力を更新する。 |
| `crates/benitoite/src/typeck/decls.rs` | 解決結果を読む3箇所を `RangeIndex::fixed_expr` に追随させ、効果・値型・別名の添字を保持する。 |
| `crates/benitoite/src/typeck/effects/declarations.rs` | 解決結果を読む1箇所を `fixed_expr` に追随させ、宣言の比較にも範囲の式を使う。 |
| `crates/benitoite/src/typeck/scoped_calls_tests.rs` | 完了条件が名指す `based_index_reaches_typed_effect` を追加する。「触るファイル」の列挙にはないが、完了条件に指定された試験の配置先である。通常ソースからの型検査結果で効果・PathIn・型別名の添字を確かめる。 |
| `crates/benitoite/tests/scope_annotations.rs` | 公開の検査入口で相対注釈と起点の区別を確かめ、既存の拒否入力を更新する。 |
| 本書 | 実行した検査と判断の証拠を残す。 |

`scope/local.rs` の旧 API の解析は変えていない。At の本番の呼び出し元は後の単位なので、未使用の補助は追加していない。固定署名への追加、誤りの構成子の追加、`#[cfg(test)]` で待機させる項目、`#[allow(dead_code)]` の追加はない。再帰の関数に局所や欄を追加していない。起点付き・secrets を Top や絶対形に変換する処理は追加していない。

## 完了条件の個別確認

各コマンドは `rtk proxy` 経由で実行し、cargo の未加工の出力を確認した。時間はコマンドの外側で測った経過秒である。

### 解決結果の起点・secrets の保持

済み。終了 0、7.40 秒。

```sh
cargo test -p benitoite --lib -- --exact resolve::tests::relative_effect_argument_is_rooted
```

```text
test resolve::tests::relative_effect_argument_is_rooted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2051 filtered out; finished in 0.21s
```

### 非パス位置の E0520

済み。終了 0、0.29 秒。

```sh
cargo test -p benitoite --lib -- --exact resolve::tests::based_range_on_host_kind_is_rejected
```

```text
test resolve::tests::based_range_on_host_kind_is_rejected ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2051 filtered out; finished in 0.14s
```

### 不正な相対形の E0520

済み。終了 0、0.40 秒。

```sh
cargo test -p benitoite --lib -- --exact resolve::tests::invalid_relative_argument_is_rejected
```

```text
test resolve::tests::invalid_relative_argument_is_rejected ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2051 filtered out; finished in 0.26s
```

### 型検査結果の効果・PathIn の添字

済み。終了 0、0.34 秒。

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::based_index_reaches_typed_effect
```

```text
test typeck::scoped_calls_tests::based_index_reaches_typed_effect ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2051 filtered out; finished in 0.23s
```

### 公開の検査入口の相対注釈

済み。終了 0、13.09 秒。

```sh
cargo test -p benitoite --test scope_annotations -- --exact relative_scope_annotation_is_accepted
```

```text
test relative_scope_annotation_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 18 filtered out; finished in 0.30s
```

## 表の行と期待

`relative_effect_argument_is_rooted` の行は以下のとおりである。パターンの期待値は環境を解決せず構築し、起点と幹と exact/tree を含めて解決結果と比較する。

| 入力 | 期待 |
|---|---|
| `data/**` | `Based(Root, tree data)` |
| `./data/a` | `Based(Root, exact data/a)` |
| `.` | `Based(Root, exact 空の幹)` |
| `{cwd}/x` | `Based(Cwd, exact x)` |
| `~/x` | `Based(Home, exact x)` |
| `{work}/out/**` | `Based(Work, tree out)` |
| `{secrets}` | `Secrets` |
| `data/../invalid` | E0520、範囲の表は空 |

`based_range_on_host_kind_is_rejected` は `Http.Connect[ホスト文字列, 443]` のホスト成分を検査する。`{cwd}/x`、`~/x`、`{work}/out/**`、`{secrets}` の4行は、いずれも E0520 がちょうど1件となる。端点のポートの形を正しく与えており、別の引数の失敗による拒否ではない。

`invalid_relative_argument_is_rejected` は次の11行を検査する。各行で E0520 がちょうど1件となり、範囲の表が空であることを確かめる。

| 入力 | 対応する拒否 |
|---|---|
| `a/../b` | 親要素 |
| `a/./b` | 途中の dot |
| `a//b` | 空要素 |
| `data/` | 余分な末尾 `/` |
| `data/*` | 末尾 `/**` 以外の wildcard |
| `~user/x` | 名前付き home |
| `{base}/a` | 未知の起点 |
| `{root}/` | 起点の後の余分な `/` |
| `{secrets}/x` | secrets の後の要素 |
| `a\b` | 逆斜線 |
| 空文字列 | 空の条件 |

`based_index_reaches_typed_effect` の4行は以下のとおりである。受理する行では `Scope.PathIn` の引数、戻り値、`Selected[range R: path] = Scope.PathIn[R]` の具体化、`File.Read` の添字を構造で比較する。

| 入力 | 期待 |
|---|---|
| `data/**` | 全てに `Based(Root, tree data)` が残る |
| `{cwd}/out/**` | 全てに `Based(Cwd, tree out)` が残る |
| `{secrets}` | 全てに `Secrets` が残る |
| `a/../b` | E0520、型検査したプログラムを返さない |

`relative_scope_annotation_is_accepted` は `Scope.PathIn["data/**"]` を取る関数へ値を渡す2行である。`./data/**` の行は受理し、宣言した効果の表示を `["{root}/data/**"]` と比較する。`{cwd}/data/**` の行は異なる起点の値型として E0401 がちょうど1件となる。

各表の行には Lean の `parsePathPatternText`・`parseBasedRest`・`pathBasePrefixes`・`parseHostPatternText`・`RangeExpr.FitsKind`・`RangeExpr.Covers` の対応する定義名をコメントに書いた。受理を加えた表には拒否の行も置いた。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   解決の公開出力が相対形を root 起点に正規化し、明示した起点と secrets を保持すること、不正な文字列と種類の不一致を E0520 で拒否すること、型検査の公開出力でも同じ添字が残ることを守る。公開入口の統合試験は同じ root を表す値型を受け、cwd の値型を区別する契約を守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   旧 `PathPattern::parse` を範囲引数へ再接続する、解析失敗を Top にする、起点を絶対形へ変換する、secrets を空列にする、種類を検査しない、型検査の4読者のいずれかで添字を失う、別名の範囲の具体化を落とす、といった退行で失敗する。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の文字列解析の試験は `ResolveOutput.scopes` への保存と診断の接続に届かず、既存の解決・型注釈の試験は絶対形が中心である。解決の試験は保存・診断を担当し、型検査の試験は保存した式を読む4箇所の接続と別名の具体化を担当する。統合試験は公開の検査入口で正規化後の値型を照合する。通常ソースから本物の段をつなぎ、類似入力を各表へまとめた。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の `resolve_files` と公開の `pipeline::check_text` を使う。今回の型検査の試験は既存の Single 署名を差し込む fixture を使わず、標準宣言と通常ソースをそのまま検査する。

変更前の失敗は、基準の本番4ファイルを `git show B_WORK:<path>` から一時的に読み出し、新しい統合試験を実行して確認した。git の状態を変えるコマンドは使っていない。実行後は保存した変更後の4ファイルを復元した。出力には `data/**` と `./data/**` の各注釈を拒否する E0520 があり、意図した解析の境界で失敗した。

```sh
cargo test -p benitoite --test scope_annotations -- --exact relative_scope_annotation_is_accepted
```

```text
test relative_scope_annotation_is_accepted ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 18 filtered out; finished in 0.07s
```

変更前の確認は終了 101、13.01 秒であった。変更後の成功は上の個別確認に記録した。

削除した試験はない。既存の拒否行数と診断の期待は減らしていない。`"not a path"` と `"relative"` は D55 では正当な相対形なので、混在の群の試験は `"data/../invalid"`、統合試験は `"relative/../invalid"` へ入力を変更した。E0520 と元位置の照合は保つ。絶対形の別名の期待値を `Absolute` で包んだ変更は、出力型の追随であり、元のパターンは同じである。

深い入れ子・長いリストの試験は追加していない。個別の新しい試験の実行部はいずれも1秒未満であり、長い試験や gc-stress 向けの大きさの分岐は要しない。今回の範囲で削除候補を探す監査は行っていない。

## 局所の検査

作業末の `scripts/check.sh --level work` は取りまとめの担当として未実施である。指定された build・clippy・fmt を実行し、その後に lib 全件と途中の検査の3コマンドを実行した。以下は最終実行の記録である。

| 内容 | コマンド | 終了 | 外側の秒 | 出力の行 |
|---|---|---:|---:|---|
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 0 | 21.28 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 21.19s`` |
| 全ターゲットの lint | `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 8.54 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.38s`` |
| 整形の検査 | `cargo fmt --all -- --check` | 0 | 3.76 | ``出力なし（rtk の案内を除く）`` |
| lib 全件 | `cargo test -p benitoite --lib` | 101 | 107.06 | ``test result: FAILED. 2013 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 106.77s`` |
| 解決の関連試験 | `cargo test -p benitoite --lib resolve::` | 0 | 1.72 | ``test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 1983 filtered out; finished in 1.57s`` |
| 型検査の関連試験 | `cargo test -p benitoite --lib typeck::` | 0 | 42.76 | ``test result: ok. 542 passed; 0 failed; 2 ignored; 0 measured; 1508 filtered out; finished in 42.63s`` |
| 範囲注釈の統合試験 | `cargo test -p benitoite --test scope_annotations` | 0 | 3.40 | ``test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.27s`` |

途中にも `cargo test -p benitoite --lib typeck::` を実行し、`test result: ok. 542 passed; 0 failed; 2 ignored; 0 measured; 1508 filtered out; finished in 43.77s`、`cargo test -p benitoite --test scope_annotations` を実行し、`test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.99s` を確認した。途中の lib 全件は `test result: FAILED. 2013 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 107.48s` であった。

再帰の枠の確認として途中に `cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack_` を実行した。出力は `test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2042 filtered out; finished in 2.78s` である。最終の lib 全件でも同じ5件の成功と5件の既定の除外を確認した。

試験の実行後に、Lean の定義名に添えた試験コメントの説明だけを日本語に直した。Rust の式と試験の入力・期待値は変えていない。`cargo fmt --all -- --check` を再実行し、終了0（出力なし、rtk の案内を除く）を確認した。この追加の整形検査の外側の時間は未記録である。

### sandbox の既知の失敗

lib 全件の HTTP の6件は sandbox の既知の失敗である。全件を除外せず実行しており、他の失敗と混ぜない。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

最終実行の失敗箇所には次の出力がある。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

ソケット操作が `Operation not permitted (os error 1)` または `PermissionDenied` で失敗する。sandbox 外での HTTP 6件の確認は取りまとめへ申し送る。既定で除外される33件の長い試験は今回の局所検査の対象外であり、後から ignore を付けた試験はない。

## 共通の指示9の grep

次のコマンドは終了0であった。

```sh
git diff 67fafd22c48b22d0c52d7240397719ed94255692 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力の全行は以下のとおりである。

```diff
+            PathPattern::parse("/data/**").unwrap()
+        let effect = &function(&load, "sample").uses.as_ref().unwrap().effects[0];
+            RangeExpr::Based(base, PathPattern::parse(stem).unwrap())
+                PathPattern::parse("/data/**").unwrap(),
+                PathPattern::parse("/out/**").unwrap(),
+        let program = checked.program.unwrap();
+            .unwrap();
+        let scheme = program.types.decl_types.get(binding).unwrap();
```

8行全てが試験のモジュールの中である。最初の3行は `resolve/tests.rs`、残りの5行は `typeck/scoped_calls_tests.rs` である。本番のコードに該当行はない。

## 計画からのずれと申し送り

- 計画の `[R: "data/**"]` という表記は現行の AST・パーサーの範囲引数にはない。新しい構文は追加せず、既存の `Selected["data/**"]` で `range R: path` を具体化する経路を確認した。表記の修正の要否は取りまとめへ申し送る。
- 完了条件が指定する `typeck/scoped_calls_tests.rs` は「触るファイル」の列挙にはないため、その指定に従って試験を追加した。それ以外の追加の読者の変更はない。
- 初回の試験追加時は、変更前の `Range` 出力との期待値の型の差と `literal::quoted` の呼び出しの誤りでコンパイルが止まった。出力型の追随と正しい引数への修正後、個別確認を全てやり直した。
- 最初の解決の関連試験は、D55 で受理する `"not a path"` を旧試験が拒否と期待していたため、68件成功・1件失敗となった。上記の理由で不正な入力を親要素のある形へ置き換え、最終の関連試験を再実行した。拒否の診断と件数は保った。
- 固定署名・Lean の判定・標準組込みの署名の追加変更、新しい受理の規則は要していない。R30.11 が指定した相対形・起点付き・secrets の範囲以外で受理を変更していない。後段の未実装の形への回避処理も追加していない。交換の書き出しなどの既存の明示的な拒否はそのままである。
- work 水準の共通検査、単位の受け入れ、コミットと取り込み、sandbox 外の既知の HTTP 6件は取りまとめの担当である。一つのコマンドが20分を超えた例はない。

コードの差分の行数（本書を除く）は、本番が追加24行・削除13行、試験が追加238行・削除5行である（空行とコメントを含む `git diff --numstat`）。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。起点付き・secrets はパスの種類だけで受け、ホストなどの位置では E0520 で断る。既存の拒否の入力のうち、D55 で受理する相対形になった `"not a path"`・`"relative"` は `..` を含む不正な入力に置き換え、拒否の行数・符号・位置の検査を保っている。受理が広がるのは D55 の決定どおりで、Lean の `parsePathPatternText` も裸の相対形を root からの形として受理する。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base 67fafd22c48b22d0c52d7240397719ed94255692`）を走らせ、終了 0、外側 601 秒だった。
