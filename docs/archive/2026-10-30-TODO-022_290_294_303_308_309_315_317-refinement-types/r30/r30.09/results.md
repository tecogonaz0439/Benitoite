# R30.09 の実装結果

2026-11-17。基準 B_WORK は `acdbc05cc94c9a8aae21b2e91c0ab18477cf530e`。作業場所は `<repo>`、ブランチは `m014/r30.09`。git の書き込み操作は行っていない。

状態は **未完了（未使用の内部実装の扱いを確認中）** である。公開19型、`ScopeError.At`、固定署名どおりの内部型と公開値への変換、Show、試験を実装した。R30.14 で接続する予定の本番の呼び出し元がまだないため、通常のライブラリのビルドで26件の `dead_code` 警告が出る。Cargo の `build.warnings` と clippy の `-D warnings` により、通常のビルド・生成 Skill・統合試験の再ビルドが止まる。

一度置いたモジュール単位の `allow(dead_code)` は、AGENTS.md「`#[allow]` を書いてよい箇所」の許可一覧にないことを確認して除いた。同節の「表にない箇所で許す必要が生じたら、作業を止めて報告する」に従い、この単位だけの一時的な抑制と R30.14 での削除を認めるか、設計者へ確認している。未回答を許可として扱っていない。型の公開範囲の拡大、仮の呼び出し元、通常ビルドからコードを除く条件は足していない。

## 変更したファイル

パスの起点は `<repo>` である。

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Scope.bnt` | U02 S16 の19型と `ScopeError.At`。公開のリスト・IP の表現の注記、At を作って照合する文書の例を追加した。At の実行入口はこの単位では追加していない |
| `crates/benitoite/src/prelude/stdlib/Trait.bnt` | `ScopeError.At` の Show。失敗の種類・元の二入力・解決済み原子列と対象を表示し、secrets の一覧は件数で示す。引用後の各欄を600バイト以内にすることで完成した表示を4096バイト以内に収める |
| `crates/benitoite/src/builtins/table.rs` | At と19型の構成子タグ。標準ソースを実際に読み込んで構成子タグを照合する `scope_error_tags_match_declaration_order` を追加した |
| `crates/benitoite/src/builtins/funcs/scope/at.rs`（新規） | 固定署名の `AtFailure`・`AtOriginal`・`AtDetail`・`alloc_at_error`。公開の中間の木を作り、全葉と全リストの大きさをヒープの確保前に検査し、明示の積み重ねで値を作る。保存値は切り詰めない |
| `crates/benitoite/src/builtins/funcs/scope.rs` | 新しい `at` モジュールを宣言した。単位の触るファイル一覧にないが、新規ファイルを使用するための宣言であり、既存の組込みの意味は変えていない |
| `crates/benitoite/src/resolve/tests.rs` | 標準の宣言と既存のタグの照合へ `ScopeError.At` を追加した。読者の追随の許可による |
| `crates/benitoite/src/typeck/tests.rs` | AtFailure の六種で網羅的になること、StaticIndex の欠落と存在しない OutsideScope を拒むことを検査する |
| `crates/benitoite/tests/scoped_calls.rs` | 旧二入口の成功と三種類の失敗を両実行方式で確かめ、At を返さないことを検査する |
| `crates/benitoite/tests/runtime_builtins.rs` | Show の正確な引用、secrets の件数、通常の複数原子、None と空列、長い入力の上限と閉じ括弧を両実行方式で検査する |
| `r30/r30.09/results.md`（本書） | 実装・検査・未完了の理由を記録する |

生成 Skill は更新を試みたが、未使用警告でビルドが止まり、更新は未完了である。

## 完了条件の試験の行

`public_tree_follows_lean_detail_public_tree` は、公開値を別の簡単な木に読み戻し、Lean の構成子と欄の順に従って手で作った期待値と比べる。実行時の値を読む試験の補助も明示の積み重ねで書いた。

| 行 | Lean の定義と確かめる内容 |
|---|---|
| Unbound の Root・Cwd・Home・Work・Tmp | `atFailureTree?.unbound` と `pathBaseTree` の五腕 |
| SecretsUnbound・InvalidPattern・InvalidTarget・DynamicCondition・StaticIndex | `atFailureTree?` の残りの五腕。返す枝のない outsideScope は内部の Rust 型にも公開型にもない |
| Text・九欄の None | `Detail.publicTree`・`detailTree?`・`inputText`・`optionTree`。元の引用符と改行も保存する |
| Pattern・Based・複数のパス原子・HomePath・両起点あり | `inputPattern`・`rangeExpressionTree.based`・`rangeAtomTree.path`・`targetInputTree.homePath`・`targetTree.path`。両方の元入力で Pattern を扱える |
| Secrets と空の解決済み列 | `rangeExpressionTree.secrets` と `optionTree.some`。`Some([])` と `None` が異なることも否定の比較で確かめる |
| Top | `rangeAtomTree.top`・`rangeExpressionTree.absolute`。空列に変えない |
| ホスト名の完全一致・One・Many | `hostPatternTree.name`・`namePatternTree`。ラベルの順も保つ |
| IPv4 CIDR 10.0.0.0/8 | `ipPatternTree.cidr`・`cidrTree`・`familyTree.v4`・`networkBytes` |
| IPv6 完全一致 2001:db8::1 | `ipPatternTree.exact`・`ipAddressTree`・`familyTree.v6`・`networkBytes` |
| endpoint のホスト条件と80..443 | `endpointPatternTree`・`portRangeTree`。上下端の順 |
| ホスト名の対象・IPv4 の対象 | `targetTree.host`・`hostTargetTree.name`・`hostTargetTree.ip` |
| endpoint の対象と65535 | `targetTree.endpoint`・`endpointTree` |
| 絶対の解析済み対象 | `targetInputTree.absolute`。解決済み対象とは別の欄 |
| 相対対象と Cwd | `targetInputTree.relativePath`・`pathBaseTree.cwd` |
| 長い元入力 | `inputText`。表示上限を超える元入力も完全に保存する |
| secrets の原子2000件（gc-stress では20件） | `rangeAtomTree.path`。全原子の件数と内容を確認し、保存値を要約しない |

`at_failure_is_exhaustive` の行は、六種全件の受理、StaticIndex の欠落による E0601、OutsideScope の存在しない参照による E0303 である。

`legacy_api_never_returns_at` の行は、動的な不正 pattern（旧 InvalidPattern）、動的な不正 target（旧 InvalidTarget）、不所属（旧 OutsideScope）、成功である。各行で checkPath と checkPathIn の両方を呼び、旧六種と At を全て照合する関数で結果を分類する。両実行方式で走らせる。

Show の試験の行は、Pattern(Secrets) の正確な引用を含む表示、通常の二原子、Text(Secrets) の空列、未解決、長い多バイト文字・NUL・バックスラッシュ・引用符・改行と100原子である。上限・省略の印・別の欄の引用・最後の閉じ括弧を確かめる。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   変換の試験は Lean の九欄の公開形と保存の完全性、タグの照合は標準宣言と Rust の値を作る側との契約、型検査は閉じた六種の網羅性、旧入口の試験は O097 の互換、Show の試験は D61 と J-R30-4 の表示を守る。文書の例は実際の公開構成子と射影を通す。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   欄・タグ・IP のバイト順の取り違え、Text と Pattern の混同、None と空列の混同、原子を最初の一件だけにする処理、Show の上限で保存を切り詰める処理、OutsideScope を新しい失敗種別に足す変更、旧入口から At を返す変更、secrets の全一覧を表示する変更、エスケープ後の大きさの超過を検出する。新機能の契約の試験であり、既存不具合を修正した退行試験とはしていない。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   At の公開型と変換は新規であり、旧六種の試験では九欄の型付きの値を観測できない。変換の持ち主の一つの試験へ行を集めた。タグの照合は標準ソースを実際に解決して行い、定数だけを読み直さない。型検査の網羅性、旧入口の標準ラッパーからの実行、Trait の Show の表示は、それぞれ変換の単体試験の届かない契約である。既存の標準宣言の照合にも At の行だけを追加した。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。固定署名の alloc_at_error、通常の型検査・標準モジュールの読み込み・実行の入口を使う。現在 alloc_at_error の本番の呼び出し元がないのは、依頼が接続を R30.14 に分けたためである。警告を回避するだけの仮の呼び出し元や公開範囲の変更は足していない。

新規の試験はいずれも10秒未満であり、長い試験の印は不要である。既存の長い試験の印は変えていない。試験と本番のコードの削除・監査は行っていない。

## 計画との差と申し送り

- R30.09 の固定署名は変えていない。check_at、checkPathInAt、型検査の規則、呼び出しの規約、ヒープの内部の層は変更していない。
- 指定された既存名の `builtins::table::tests::scope_error_tags_match_declaration_order` は基準にはなかった。既存の照合は `resolve::tests::stdlib_source_and_table_contracts` 内にあるため、そこへ At を足したうえで、指定された完全名に At と19型の照合を追加した。
- 新モジュールの宣言を scope.rs に加えた。既存の標準宣言の読者を resolve/tests.rs で追随した。各理由は変更ファイルの表に記した。
- 試験用ソースで List.replicate を仮定した初稿は E0303 となったため、既存の List.range と List.map を使う形へ直した。lambda の引数名も List.map の署名の value に合わせた（初稿は E0454）。型検査の規則は変えていない。
- AtFailure の欠落の期待診断を試験作成時に E0501 と誤記したため、既存の網羅性の診断 E0601 に直した。拒否の行は残した。
- lib 全件の初回で標準ソースの整形の照合が失敗したため、`benitoite fmt` で Scope.bnt と Trait.bnt を整形した。
- gc-stress は detail.md 第6節の R30.09 の行では指定がないため対象外。heap-verify は Scope の組込みを指定して実行した。check-heap.sh はヒープの内部の層・根・障壁・epoch の不変条件を変えないため対象外。
- work は取りまとめの担当であり実行していない。push・commit などの git の書き込み操作は実行していない。
- 通常ビルドの未使用警告の扱いが決まったら、build・clippy を通し、gen_skill を実行し、stdlib_doc_examples・skill_docs・skill_examples と統合の完全名を最終状態で確認する必要がある。

## 実行した検査

コマンドの起点は `<repo>`。各コマンドは rtk proxy 経由で実行し、生の Cargo 出力の行を下に写した。一つのコマンドが20分を超えた例はない。

### 最終ソースでの完全名と局所の検査

```text
cargo test -p benitoite --lib -- --exact builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree
test builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2026 filtered out; finished in 0.08s
```

```text
cargo test -p benitoite --lib -- --exact builtins::table::tests::scope_error_tags_match_declaration_order
test builtins::table::tests::scope_error_tags_match_declaration_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2026 filtered out; finished in 0.07s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::at_failure_is_exhaustive
test typeck::tests::at_failure_is_exhaustive ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2026 filtered out; finished in 0.20s
```

```text
cargo test -p benitoite --lib builtins::funcs::scope
test builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2026 filtered out; finished in 0.05s
```

```text
cargo test -p benitoite --lib
test result: FAILED. 1988 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 94.06s
```

失敗は sandbox の既知の失敗である次の6件だけである。追加した試験と標準ソースの整形の照合を含め、他の失敗は0件である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

```text
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify builtins::funcs::scope
test builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2033 filtered out; finished in 0.11s
```

指定された Scope の試験1件。gc-stress の指定はこの単位にはない。

```text
cargo build -p benitoite --all-targets
error: `benitoite` (lib) generated 26 warnings
error: warnings are denied by `build.warnings` configuration
```

未完了。接続前の内部型・補助・alloc_at_error の dead_code が26件である。sandbox の既知の失敗とは区別する。

```text
cargo clippy -p benitoite --all-targets -- -D warnings
error: enum `AtFailure` is never used
error: could not compile `benitoite` (lib) due to 26 previous errors
```

未完了。接続前の内部型・補助・alloc_at_error の dead_code が26件である。sandbox の既知の失敗とは区別する。

```text
cargo fmt --all -- --check
終了0。差分の出力なし。
```

### 途中に確かめた統合試験とスタックの検査

次の二つの統合試験は、後で除いた一時的な dead_code 抑制がある状態で実行した。固定署名と処理の意味は最終ソースと同じだが、抑制を除いた後の通常ビルドは止まるため、最終状態の再実行は未完了である。

```text
cargo test -p benitoite --test scoped_calls -- --exact legacy_api_never_returns_at
test legacy_api_never_returns_at ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 39 filtered out; finished in 0.13s
```

```text
cargo test -p benitoite --test runtime_builtins -- --exact scope_at_show_preserves_quotes_bounds_and_secrets_summary
test scope_at_show_preserves_quotes_bounds_and_secrets_summary ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 0.31s
```

```text
cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack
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
test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2017 filtered out; finished in 1.35s
```

スタックの5件の ignored は既存の長い試験であり、この変更で追加したものではない。最終の lib 全件でも既定の5件が成功した。

### 生成 Skill と文書の例

```text
cargo run -p benitoite --example gen_skill
error: `benitoite` (lib) generated 26 warnings
error: warnings are denied by `build.warnings` configuration

cargo test -p benitoite --test stdlib_doc_examples --test skill_docs --test skill_examples
error: `benitoite` (lib) generated 26 warnings
error: warnings are denied by `build.warnings` configuration
```

生成 Skill の更新と、At の例を含む三つの文書の試験は未完了（ビルドで停止し、試験そのものは未実施）である。At の文書の例を追加する前には `cargo test -p benitoite --test stdlib_doc_examples` が終了0になったが、新しい例の完了の根拠には数えていない。

### 追加の確認

作成途中に `cargo check -p benitoite --lib` を一度実行し、仮の dead_code 抑制がある時点で終了0を確認した。現在の build の成功を意味しない。`benitoite fmt` で標準ソースを整形し、`git diff --check` は終了0である。

## 共通の指示9の grep

次の指定どおりのコマンドを実行した。終了0、該当3行であり、全て table.rs の tests モジュール内である。本番のコードの unwrap・expect・該当する as の追加は0行である。

```sh
git diff acdbc05cc94c9a8aae21b2e91c0ab18477cf530e -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```text
+        let resolved = checked.program.unwrap().resolved;
+            let id = resolved.stdlib(&format!("Benitoite.{name}")).expect(name);
+            let kind = resolved.bindings.get(id).unwrap().kind;
```

git の書き込み操作を行っていないため、新規の at.rs は通常の git diff の出力に含まれない。見落とさないよう、同じ式で新規ファイル全体も照合した。次の該当行も全て tests モジュール内であり、本番のコードの追加は0行である。

```sh
rg -n '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)' crates/benitoite/src/builtins/funcs/scope/at.rs
```

```text
334:                                let (_, tag) = ctx.fields_header(value).unwrap();
337:                                    (0..ctx.fields_len(value).unwrap())
338:                                        .map(|i| ctx.field(value, i).unwrap())
342:                                (None, crate::runtime::list::to_vec(ctx, value).unwrap())
351:        out.pop().unwrap()
385:            let tree = PathPattern::parse("/a/**").unwrap();
386:            let exact = PathPattern::parse("/b").unwrap();
410:                    observe(ctx, alloc_at_error(ctx, &d).unwrap()),
439:                resolved_target: Some(Target::Path(Path::parse("/home/x").unwrap())),
444:                observe(ctx, alloc_at_error(ctx, &d).unwrap()),
473:            let observed = observe(ctx, alloc_at_error(ctx, &d).unwrap());
483:                    Range::Host(HostPattern::parse("example.com").unwrap()),
494:                    Range::Host(HostPattern::parse("*.example.com").unwrap()),
505:                    Range::Host(HostPattern::parse("**.example.com").unwrap()),
516:                    Range::Host(HostPattern::parse("10.0.0.0/8").unwrap()),
533:                    Range::Host(HostPattern::parse("2001:db8::1").unwrap()),
554:                        host: HostPattern::parse("example.com").unwrap(),
559:                        .unwrap(),
582:                let observed = observe(ctx, alloc_at_error(ctx, &d).unwrap());
595:                    Target::Host(HostTarget::parse("example.com").unwrap()),
603:                    Target::Host(HostTarget::parse("192.0.2.1").unwrap()),
615:                        host: HostTarget::parse("example.com").unwrap(),
637:                let observed = observe(ctx, alloc_at_error(ctx, &d).unwrap());
650:            let observed = observe(ctx, alloc_at_error(ctx, &d).unwrap());
662:            let observed = observe(ctx, alloc_at_error(ctx, &d).unwrap());
676:                    Range::Path(PathPattern::parse("/secret/**").unwrap());
681:            let observed = observe(ctx, alloc_at_error(ctx, &d).unwrap());
684:                .unwrap();
```

## 再開後に残る手順

| 手順 | 見込み |
|---|---|
| 未接続の内部実装の扱いを設計者が決める | 不明 |
| 許可した場合、At の局所的な警告抑制を置き、R30.14 の削除対象を記録する | 5分 |
| build・clippy・fmt、生成 Skill、三つの文書の試験と統合の二つの完全名を再実行する | 5〜10分 |
| 局所の変更に応じて lib・Scope・heap-verify の既存の結果を再確認し、本書を更新する | 2〜5分 |
| 取りまとめの work・レビュー・取り込み・受け入れ | 不明（取りまとめの担当） |

## 行数の増減

基準からの追加・削除は次のとおりである。新規の at.rs も含め、Rust の tests モジュールは試験として分けた。生成 Skill と本書の行は含めない。

| 区分 | 追加 | 削除 |
|---|---:|---:|
| Rust本体 | 389 | 0 |
| Rust試験 | 686 | 0 |
| 標準の .bnt | 276 | 1 |


## 続き（2026-11-17 19:55 の取りまとめの判断による再開）

2026-11-17。基準 B_WORK は引き続き `acdbc05cc94c9a8aae21b2e91c0ab18477cf530e` であり、`git log -1` の HEAD とも一致した。前の節は停止した時点の記録として残す。以下を最終状態の記録とする。

状態は **実装完了、担当の sandbox で実行可能な局所検査は完了** である。通常の build・clippy、生成 Skill、完了条件の完全名5件、stdlib_doc_examples・skill_docs、Scope の heap-verify と保存値の gc-stress は成功した。lib 全件の既知の HTTP 6件に加え、skill_examples の既存の HTTP サーバの例1件がソケットの操作を拒まれた。これらを「sandbox の既知の失敗」として区別し、失敗0とは報告しない。sandbox 外でのこの確認と work・レビュー・受け入れは取りまとめへ申し送る。

### 続きで変更したファイルと一時的な cfg

| ファイル（`<repo>` 起点） | 変更と理由 |
|---|---|
| `crates/benitoite/src/builtins/funcs/scope/at.rs` | 取りまとめの判断どおり、未接続の内部実装26項目と、それらだけが使う5行の use に `#[cfg(test)]` を付けた。処理の本体・型の欄・引数・戻り値は変えていない |
| `crates/benitoite/skill/references/stdlib/Scope.md` | `cargo run -p benitoite --example gen_skill` により19型・At・文書の例を反映した。手では編集していない |
| `r30/r30.09/results.md`（本書） | 前の記録を残して、続きの実装・検査・申し送りを追記した |

基準からの全変更ファイルは、上の「変更したファイル」の10ファイルと、今回生成した `crates/benitoite/skill/references/stdlib/Scope.md` の計11ファイルである。公開宣言、タグ、標準宣言の照合は通常のビルドに残した。`#[allow(dead_code)]` は足していない。

**R30.14 で、今回付けた `#[cfg(test)]` を外す。** 対象は次のとおりである。元からある tests モジュールの `#[cfg(test)]` は残す。

- 内部型: `AtFailure`、`AtOriginal`、`AtDetail`、`Tree`。
- 定数と文言: `FUNCTION`、`text` モジュール（その中の `TREE` を含む）。
- 関数: `con`、`atom`、`optional`、`words`、`base`、`path`、`address_parts`、`address`、`host_target`、`host_pattern`、`range`、`target`、`expression`、`target_input`、`original`、`failure`、`alloc_at_error`、`validate_size`、`allocate`、`invalid`。
- 上記だけが使う use の5行: `tags`、`Stop`、`CheckedLen/FieldsKind/Value/ValueCtx`、`PathBase/RangeExpr/TargetInput`、`HostPattern/HostTarget/IpAddress/NameKind/PathKind/Range/Target`。

### 続きでの検査結果

コマンドの起点は `<repo>` である。rtk proxy 経由で生の出力を取得した。試験のコマンドごとに20分の上限を設け、超えた場合は停止する形で実行した。今回、20分を超えたコマンドはない。

```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 30.78s
```

終了0。前の停止原因だった未使用警告は0件。

```text
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.15s
```

終了0。試験の構成で使う内部実装も含めて検査した。

```text
cargo run -p benitoite --example gen_skill
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.15s
     Running `target/debug/examples/gen_skill`
wrote <repo>/crates/benitoite/skill/references/stdlib/Scope.md
```

終了0。全生成先のうち、基準との差が生じたのは Scope.md だけである。

```text
cargo fmt --all -- --check
```

終了0、差分の出力なし。最終の生成 Skill を含む状態で確かめた。

#### 九欄の公開値（完了条件）

```text
cargo test -p benitoite --lib -- --exact builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree
test builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2026 filtered out; finished in 0.07s
```

終了値 0。コマンド全体は 7.96 秒。

#### 標準宣言とタグ（完了条件）

```text
cargo test -p benitoite --lib -- --exact builtins::table::tests::scope_error_tags_match_declaration_order
test builtins::table::tests::scope_error_tags_match_declaration_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2026 filtered out; finished in 0.07s
```

終了値 0。コマンド全体は 0.2 秒。

#### 六種の網羅性（完了条件）

```text
cargo test -p benitoite --lib -- --exact typeck::tests::at_failure_is_exhaustive
test typeck::tests::at_failure_is_exhaustive ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2026 filtered out; finished in 0.24s
```

終了値 0。コマンド全体は 0.38 秒。

#### 旧二入口の互換（完了条件）

```text
cargo test -p benitoite --test scoped_calls -- --exact legacy_api_never_returns_at
test legacy_api_never_returns_at ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 39 filtered out; finished in 0.13s
```

終了値 0。コマンド全体は 7.13 秒。

#### Show の引用・上限・secrets

```text
cargo test -p benitoite --test runtime_builtins -- --exact scope_at_show_preserves_quotes_bounds_and_secrets_summary
test scope_at_show_preserves_quotes_bounds_and_secrets_summary ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 0.31s
```

終了値 0。コマンド全体は 2.12 秒。

#### 指定された三つの文書ターゲット（最初の実行）

```text
cargo test -p benitoite --test stdlib_doc_examples --test skill_docs --test skill_examples
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test code_examples_in_hand_written_documents_behave_as_written ... FAILED
test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.44s
```

終了値 101。コマンド全体は 8.58 秒。

skill_docs は8件成功。skill_examples の既存の HTTP の例が失敗し、Cargo が stdlib_doc_examples の前で停止したため、次の --no-fail-fast で全ターゲットを実行した。

#### 三つの文書ターゲットを最後まで実行

```text
cargo test -p benitoite --test stdlib_doc_examples --test skill_docs --test skill_examples --no-fail-fast
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test code_examples_in_hand_written_documents_behave_as_written ... FAILED
test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.34s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.84s
```

終了値 101。コマンド全体は 9.37 秒。

skill_docs は8件成功、skill_examples は3件成功・1件失敗、stdlib_doc_examples は1件成功である。stdlib_doc_examples は Scope.bnt の追加した At の照合例も実行した。skill_examples の失敗は「sandbox の既知の失敗」であり、出力は次のとおりである。63例中、失敗したのはこの1例だけであった。

```text
1 of 63 examples failed:
skill/references/idioms.md:505: run: expected exit 0
28 |   with listener = try Http.listen(host: "127.0.0.1", port: 0) or die,
   = note: cause: Operation not permitted (os error 1)
```

上の例の行と cause は出力から抜粋した。試験・例の削除や ignore の追加はしていない。sandbox 外で `cargo test -p benitoite --test skill_examples` を実行する必要がある。

#### 再帰のスタックの検査

```text
cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack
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
test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2017 filtered out; finished in 1.31s
```

終了値 0。コマンド全体は 1.46 秒。

#### lib 全件

```text
cargo test -p benitoite --lib
test builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree ... ok
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
test result: FAILED. 1988 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 93.73s
```

終了値 101。コマンド全体は 93.89 秒。

上記6件はいずれもソケット操作が `Operation not permitted (os error 1)` / `PermissionDenied` になった「sandbox の既知の失敗」である。それ以外の失敗は0件。33件の ignored は既存の長い試験であり、この単位では変更していない。

#### 途中の検査: Scope

```text
cargo test -p benitoite --lib builtins::funcs::scope
test builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2026 filtered out; finished in 0.05s
```

終了値 0。コマンド全体は 0.21 秒。

#### 途中の検査: 標準文書の例（完了条件）

```text
cargo test -p benitoite --test stdlib_doc_examples
test standard_doc_examples_behave_as_written ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.94s
```

終了値 0。コマンド全体は 3.1 秒。

#### Scope の heap-verify

```text
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify builtins::funcs::scope
test builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2033 filtered out; finished in 0.11s
```

終了値 0。コマンド全体は 8.82 秒。

#### 保存値の gc-stress

```text
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify,gc-stress -- --exact builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree
test builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2033 filtered out; finished in 0.02s
```

終了値 0。コマンド全体は 39.84 秒。

第6節の .09 の行に gc-stress の指定はないが、長い保存値の試験を同構成で一度実行する共通の指示に従って追加した。原子数は通常2000件から20件へ下げ、内容と件数の保存を同じ試験で確認した。試験自体は0.02秒であり、長い試験にする必要はない。

### 完了条件の行と test-audit

試験の本体・行・期待値は前のセッションから変更していない。「完了条件の試験の行」に記録した六種の失敗、Text と Pattern、複数原子、両起点、None と空列の区別、IP と endpoint、切り詰めない保存の各行を、そのまま最終状態で実行した。`at_failure_is_exhaustive` の受理1行と拒否2行、旧入口の4行、Show の5行も同じである。タグの試験は ScopeError の7構成子と19型の全構成子を照合する。test-audit の四つの問いと答えは、上の「test-audit の作成時の関門」に記したとおりである。

今回の cfg は、取りまとめが明示した、後の本番の入口へ接続するまでのビルド構成の扱いである。試験を通すための差し込み口や仮の呼び出し元は追加していない。試験の削除・無効化・期待値の変更もない。

### 続きでの共通の指示9の grep

次のコマンドを再実行した。該当3行は全て table.rs の tests モジュール内である。

```sh
git diff acdbc05cc94c9a8aae21b2e91c0ab18477cf530e -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```text
+        let resolved = checked.program.unwrap().resolved;
+            let id = resolved.stdlib(&format!("Benitoite.{name}")).expect(name);
+            let kind = resolved.bindings.get(id).unwrap().kind;
```

新規の at.rs は git の書き込み操作をしていないため、通常の diff に入らない。読み取りだけの次の diff でも確かめた。該当28行は全て tests モジュール内であり、本番のコードに該当する追加は0行である。

```sh
git diff --no-index -- /dev/null crates/benitoite/src/builtins/funcs/scope/at.rs | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```text
+                                let (_, tag) = ctx.fields_header(value).unwrap();
+                                    (0..ctx.fields_len(value).unwrap())
+                                        .map(|i| ctx.field(value, i).unwrap())
+                                (None, crate::runtime::list::to_vec(ctx, value).unwrap())
+        out.pop().unwrap()
+            let tree = PathPattern::parse("/a/**").unwrap();
+            let exact = PathPattern::parse("/b").unwrap();
+                    observe(ctx, alloc_at_error(ctx, &d).unwrap()),
+                resolved_target: Some(Target::Path(Path::parse("/home/x").unwrap())),
+                observe(ctx, alloc_at_error(ctx, &d).unwrap()),
+            let observed = observe(ctx, alloc_at_error(ctx, &d).unwrap());
+                    Range::Host(HostPattern::parse("example.com").unwrap()),
+                    Range::Host(HostPattern::parse("*.example.com").unwrap()),
+                    Range::Host(HostPattern::parse("**.example.com").unwrap()),
+                    Range::Host(HostPattern::parse("10.0.0.0/8").unwrap()),
+                    Range::Host(HostPattern::parse("2001:db8::1").unwrap()),
+                        host: HostPattern::parse("example.com").unwrap(),
+                        .unwrap(),
+                let observed = observe(ctx, alloc_at_error(ctx, &d).unwrap());
+                    Target::Host(HostTarget::parse("example.com").unwrap()),
+                    Target::Host(HostTarget::parse("192.0.2.1").unwrap()),
+                        host: HostTarget::parse("example.com").unwrap(),
+                let observed = observe(ctx, alloc_at_error(ctx, &d).unwrap());
+            let observed = observe(ctx, alloc_at_error(ctx, &d).unwrap());
+            let observed = observe(ctx, alloc_at_error(ctx, &d).unwrap());
+                    Range::Path(PathPattern::parse("/secret/**").unwrap());
+            let observed = observe(ctx, alloc_at_error(ctx, &d).unwrap());
+                .unwrap();
```

### 計画との差と申し送り（最終）

- 取りまとめの19:55の判断に従い、未使用の内部実装を cfg(test) にした。R30.14 で外す項目は上に全て列挙した。公開宣言・タグ・宣言の照合は通常のビルドに残る。
- 生成 Skill を更新した。固定署名、型検査の規則、実行時の範囲の意味、ヒープの内部の層、VM の呼び出しの規約は変えていない。check_at と At の実行入口の接続は R30.14 の担当である。
- skill_examples の既存の HTTP サーバの例も、この sandbox ではソケットを作れないことを確認した。lib の既知の6件と分けて記録した。全ての試験は実行し、権限の拒否を回避する変更や試験の弱め方は加えていない。
- heap-verify は第6節の指定どおり Scope を検査した。gc-stress は長い保存値の試験のために局所実行を追加した。check-heap.sh と doc_default は第6節の .09 の行で対象外であり、確保・回収・根・障壁・epoch の不変条件と公開の確保 API を変えないため実行していない。
- 共通の指示の写しと detail.md 第5.0節、units.md の冒頭・R30.09 の節には、この単位の実装を変える食い違いはなかった。今回の work の委譲と cfg の扱いは、依頼文の優先する補足に従った。
- git の書き込み操作は一度も行っていない。work は取りまとめの担当であり、ここでは実行していない。

基準との差の行数は、Rust 本体が追加423・削除0、Rust 試験が追加686・削除0、標準の .bnt が追加276・削除1、生成 Skill が追加167・削除2である。本書の行は含めない。

| 取りまとめに残る確認 | 見込み |
|---|---|
| sandbox 外で lib の HTTP 6件と skill_examples の HTTP の例を確認する | 不明 |
| 計画どおり work の検査・レビュー・取り込み・受け入れを行う | 不明 |

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。保存値は切り詰めず、Show だけが上限と secrets の件数の要約を持つ（J-R30-4 の案 A）。未使用の内部の項目は `#[cfg(test)]` で置き、`#[allow]` は足していない。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base acdbc05cc94c9a8aae21b2e91c0ab18477cf530e`）を走らせ、終了 0、外側 691 秒（作業ツリーの target を消した後の全体のビルドを含む）だった。担当の環境で落ちた `skill_examples` の HTTP の待ち受けの例と lib の HTTP 6 件もここで成功した。

申し送り: R30.14 で `src/builtins/funcs/scope/at.rs` の `#[cfg(test)]`（上の「続き」の一覧）を外す。
