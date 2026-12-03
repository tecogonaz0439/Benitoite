# R30.27 実装の結果

2026-11-18。基準 B_WORK は `40bd98a2ebf8c699aadd086e6f57ec2165a1c2d6`、ブランチは `m014/r30.27`、作業の根は `<repo>` である。開始時の HEAD は B_WORK と一致し、差分はなかった。git の書き込み操作とネットワークの利用は行っていない。

## 実装と変更したファイル

R30.26 の時点で、`RuntimeError::ExternalRefinement` は `runtime/report.rs` の `stop_diagnostic` で R0602 になり、英語の本文は `diag/codes.rs` の表から作られる。`runtime/run.rs` の既存の停止処理は、実行時の誤りを `EndKind::Stopped`・終了状態 1 にする。この二つの本番の処理と `Trait.bnt` の Show の書式は変更していない。

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/runtime/report.rs` | `#[cfg(test)] mod tests` に完了条件の `external_refinement_report` を追加した。既存の外部の篩の不成立の入力と Wasm を再利用し、本物の検査・脱糖・コンパイル・実行から終了状態と文章・JSON の報告までを Direct・Request の両方で確認する。 |
| `crates/benitoite/src/prelude/stdlib/Scope.bnt` | 既存の `scopeExample` に Trait の import と At の Show の期待値を追加した。保存値の確認だけだった例に、出力の契約を加えた。読者の追随の許可に基づく変更であり、宣言と意味は変えていない。 |
| `crates/benitoite/skill/references/stdlib/Scope.md` | `cargo run -p benitoite --example gen_skill` により、上の例の変更を反映した。手では編集していない。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.27/results.md` | この記録を新規に追加した。 |

既存ファイルの差分は、Rust のテストが 90 行追加・削除 0 行、標準ソースの文書例が 2 行追加・削除 0 行、生成文書が 2 行追加・削除 0 行である。Rust と標準ソースの本番の処理の追加・削除は 0 行である。テストの削除・ignore の追加はない。

## 完了条件の検証

コマンドは全て `<repo>` で実行した。出力を省略しない `rtk proxy` を付けて実行したが、以下では Cargo に渡したコマンドを記す。外側の時間を秒で記録する。最初の個別実行は外側の時間を計測しておらず、Cargo とテストの表示時間を記録した。その後の Cargo のコマンドは 20 分で停止する計測用の実行器を通した。20 分を超えたコマンドはなかった。

### `runtime::report::tests::external_refinement_report`

済み。`cargo test -p benitoite --lib -- --exact runtime::report::tests::external_refinement_report`（終了 0、外側 1.48 秒）。

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.17s
test runtime::report::tests::external_refinement_report ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2106 filtered out; finished in 0.11s
```

入力は既存の `testdata/external/refinement-outer-failure/main.bnt` と同じディレクトリの `x.wasm` である。外部の `add(-2, 1)` が返す -1 は、宣言した `Integer{x | 0 < x}` を満たさない。行の一覧は次のとおりである。Lean の判定を場合分けする表ではなく、一つの失敗について実行方式を二通り確認する表である。

| 行 | 期待と確認した出力 |
|---|---|
| `ExecMode::Direct` | 終了状態 1、`EndKind::Stopped`、`main_error`・`die_failure` は None、報告は 1 件。文章の先頭行は下記。JSON は kind=`runtime`、severity=`error`、code=`R0602`、本文は下記の本文と同じで、主位置は `main.bnt` の外部の宣言の 3 行目。 |
| `ExecMode::Request` | Direct と同じ終了状態・終わり方・報告行・JSON の各欄。 |

```text
runtime error[R0602]: the result of external function `add` does not satisfy `Integer{x | 0 < x}`
```

最初の個別実行は、テストを書いた時点の期待値の誤りで失敗した。本番の退行ではない。接頭辞を `error[R0602]` としていたが、既存の報告規則と `testdata/external/refinement-outer-failure.text.stderr` は `runtime error[R0602]` を定めている。また、既存の同入力の JSON の期待値では、主位置は呼び出し行ではなく外部の宣言行である。これらの既存の契約を確認して期待値を訂正した。本番の出力と golden の期待値は変更していない。

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 2m 00s
test runtime::report::tests::external_refinement_report ... FAILED
  left: Some("runtime error[R0602]: the result of external function `add` does not satisfy `Integer{x | 0 < x}`")
 right: Some("error[R0602]: the result of external function `add` does not satisfy `Integer{x | 0 < x}`")
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2106 filtered out; finished in 0.16s
```

### `stdlib_doc_examples` の At の Show の例

済み。`cargo test -p benitoite --test stdlib_doc_examples -- --exact standard_doc_examples_behave_as_written`（終了 0、外側 9.23 秒）。このターゲットのテストはこの 1 件だけであり、最終の標準文書例の全件の検査も兼ねる。

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.11s
test standard_doc_examples_behave_as_written ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.12s
```

既存の 18 例（test 12、run 1、check 1、error 4）が全て成功することを、この統合テストが確認した。Scope の test の例は、At の保存値の確認に続けて、次の Show の文字列を `Assert.equal` で確認する。例を追加して件数を増やす変更はしていない。

```text
At(StaticIndex, originalPattern=Text("/data/**"), originalTarget=Text("/other"), resolvedPatterns=None, resolvedTarget=None)
```

## 局所の検査と生成

### 生成 Skill

`cargo run -p benitoite --example gen_skill`（終了 0、外側 75.57 秒）。

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 14s
wrote <repo>/crates/benitoite/skill/references/stdlib/Scope.md
```

生成器は他の文書と `src/cli/tools/skill/bundle.rs` も書き直したが、差分が生じた生成物は `skill/references/stdlib/Scope.md` だけである。診断と報告の文言は変えていない。

### 全ターゲットのビルド・clippy・fmt

`cargo build -p benitoite --all-targets`（終了 0、外側 67.44 秒。直前の生成器のビルドのロックの待ち時間を含む）。

```text
    Blocking waiting for file lock on build directory
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 07s
```

`cargo clippy -p benitoite --all-targets -- -D warnings`（終了 0、外側 25.28 秒）。

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 25.16s
```

`cargo fmt --all -- --check` の初回は、追加した Rust の use と長い期待文字列に整形差があり、終了 1（外側 13.27 秒）だった。依頼どおり `cargo fmt --all`（終了 0、外側 11.79 秒）を実行した後、`cargo fmt --all -- --check` を実行し直し、終了 0（外側 6.69 秒）を確認した。成功時の出力はない。

### 最終の lib 全件と報告テスト群

上の局所の検査の後、完了条件の個別実行、lib 全件、報告テスト群、標準文書例の順に実行した。Rust と標準ソースには、その後変更を加えていない。

`cargo test -p benitoite --lib`（終了 101、外側 101.56 秒）。

```text
test result: FAILED. 2068 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 101.36s
```

失敗の 6 件は全て sandbox の既知の失敗である。ソケットの操作で `Operation not permitted (os error 1)` または `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` となった。失敗の完全名は次のとおりであり、これ以外の失敗は 0 件である。テストを除外せず全件を実行した。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

`cargo test -p benitoite --lib runtime::report`（終了 0、外側 0.20 秒）。単位の節の途中の検査を、指定どおり最後の局所の検査として実行した。

```text
test runtime::report::tests::external_refinement_report ... ok
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 2095 filtered out; finished in 0.08s
```

続けて、上記の `stdlib_doc_examples` の 1 件を完全名で実行し、18 例の全ての成功を確認した。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   報告テストは、外部の結果の篩の不成立が `RunEnd` で通常の実行時の停止として分類され、終了状態 1 と R0602 の文章・JSON・宣言の位置を持つことを守る。文書例の追加の確認は、公開の `Trait.Show.show(Scope.ScopeError.At(detail))` の文字列を守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   ExternalRefinement を内部の不具合・main の Error・明示の失敗終了として扱う、報告の符号を trap と混同する、関数名と期待型を取り違える、宣言の主位置を失う、文章と JSON の報告を食い違わせる変更で、報告テストが失敗する。At の Show の分岐や入力・未解決の欄の書式を誤ると、既存の文書例が失敗する。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   外部呼び出しと VM の既存の試験は `Stop` までの確認であり、`RunEnd.end`・`main_error`・`die_failure` への分類を確認しない。既存の golden も終了状態と報告の最終出力を確認するが、これらの構造化した実行結果の区別は観測しない。指定された完了条件の報告テストは、この実行の公開境界を主とし、同じ準備を Direct・Request の二行で共有する。At の引用・上限・secrets の要約は既存の `runtime_builtins` の試験に委ね、新しい統合テストを増やさず、既存の文書例へ期待値を一つ加えた。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の `pipeline::check_files`・`desugar_checked`・`compile`・`runtime::run::run_program` と診断の文章・JSON の描画を使う。外部のコンポーネントも既存の実物を使い、内部の段を置き換えない。文書例も既存の抽出・実行器で確認する。

新しい報告テストの本体は 0.11 秒であり、10 秒を超えない。深い入れ子・長いリストは追加していないので、大きさの調整と長い試験への分類は不要である。

## 共通の指示 9 の grep

`git diff 40bd98a2ebf8c699aadd086e6f57ec2165a1c2d6 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'`（終了 0、7 行）。

```text
+        let typed = checked.program.unwrap();
+        let core = pipeline::desugar_checked(&typed).unwrap();
+            pipeline::compile(&core, Arc::clone(&checked.sources), &typed.types.narrowed).unwrap();
+                            Path::parse("/scripts").unwrap(),
+                            Path::parse("/work").unwrap(),
+                        .unwrap(),
+                serde_json::from_str(&render_json_line(diagnostic, &checked.sources)).unwrap();
```

全て `runtime/report.rs` の `#[cfg(test)] mod tests` 内であり、本番の処理に該当する行は 0 行である。`.expect(` と数値の `as` の追加は 0 行である。

## 計画からのずれと申し送り

- R30.27 の節は `units.md` から `units-de.md` へ分割されている。依頼文の写しと該当節の内容は一致した。
- `src/cli/text.rs` は存在しない。補足の指示どおり、実際の報告の置き場 `src/runtime/report.rs` と文言の表 `src/diag/codes.rs` を確認した。前単位の実装が既存の報告規則に従っているため、この単位では本番の報告と文言を変えず、指定された完了条件をテストで確かめた。
- At の文書例は保存値を確認していたが、Show の期待値を持っていなかった。許可された読者の追随として `Scope.bnt` の既存の例を補い、生成 Skill を作り直した。`Trait.bnt` の書式は変更していない。型検査の受理規則、At・範囲の値の受理規則、固定署名、Lean は変更していない。
- `scripts/check.sh --level work` は補足の指示により未実施であり、取りまとめが行う。R60 の文言の照合、群 D のレビューと `external-result` の終了 0 の受け入れ確認も取りまとめの担当である。
- 最終の差分レビューで、本番の処理と署名に変更がないこと、生成文書が元の例と一致すること、grep の 7 行が全てテスト内であることを確認した。`git diff --check` は終了 0 だった。取りまとめでの HTTP の 6 件の再実行と、通常の work・受け入れ確認にこの記録を渡す。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。本番の処理は変わらず、報告の試験と At の Show の文書の例を補った。work は別機で走らせた: `scripts/check.sh --level work --base 454dedf848799b316b2a86e75b6dc7bf1fa0bbd6`（自動の選択、統合テストの全て）、外側 616 秒、終了 1。失敗は `random_programs::random_differential` の 60 秒の予算の超過一件だけで、反例は 0 件（300 本、72.7 秒。同じ別機の R30.23 の前は 71.4 秒）だった。群 D の完了条件の残り（R10b.39 の対応表第3.1節の最小入力 `external-result` が受理になること）は、取りまとめが R30.27 の版の CLI で `check` が終了 0 になることを確かめた（R10b.39 では終了 2、E0821）。
