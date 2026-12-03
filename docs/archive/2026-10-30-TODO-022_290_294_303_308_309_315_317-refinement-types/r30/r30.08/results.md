# R30.08 実装結果

2026-11-17。基準 B_WORK は `2f526ae21b0dc40e1a217321b9e3085d58d2e29b`（`m014/r30.08`）。作業場所は `<repo>`。git の書き込み操作は行っていない。

## 指示との対応と変更したファイル

`detail.md` 第5.0節、`units.md` の冒頭と R30.08、`signatures.md` 第4.2節を読んだ。R30.08 の依頼文の写しと文書の対象・署名・完了条件に相違はなかった。ただし、「7入力」という表記に対し、取り込み済みの R30.06・.07 の観測試験は10行ある。試験の実際の10行をすべて用いた。`private/AGENTS.md` は worktree に存在しなかった。

| ファイル（リポジトリの根から） | 変更と理由 |
|---|---|
| `crates/benitoite/src/refinterp/eval.rs` | 枠の範囲の環境を追加し、TopFn・Builtin・Op・メソッドの開いた列を現在の束縛で閉じる。宣言順の範囲の個数を検査し、操作の節には節の番号・添字・種類を鍵として束縛する。ラムダ・Lazy・継続に範囲の環境を保持する。新しい診断文を同ファイルの `text` に置く |
| `crates/benitoite/src/refinterp/value.rs` | 閉じた式の列と節の束縛の表を持つ非公開の `RangeEnv` を追加し、閉包が `Rc` で保持する。既存のテスト内の初期化も追随する |
| `crates/benitoite/src/refinterp/convert.rs` | 既存のテストが作る閉包の初期化に範囲の環境を追加する。本番の `call_scoped` と、待つ IO の完了時に `with_ranges` を渡す処理は既存のまま使う |
| `crates/benitoite/src/refinterp/tests.rs` | 範囲の文字列・出力全体・終了状態を VM の両実行方式と比較する試験、前単位の実ファイルの6入力の比較、不正な範囲の束縛の拒否を追加する |
| この `results.md` | 完了条件・検査・作成時の関門・差分の監査を記録する |

すべて許可されたファイル内の変更である。`index.rs` は変更していない。範囲の環境全体を不変の `Rc` で保持するので、自由な値変数の既存の索引とは独立して範囲を捕捉できる。固定署名、型検査の規則、標準の署名、ヒープの内部の層、VM の呼び出しの規約は変更していない。

## 実装の扱い

関数の宣言順の範囲は `RangeEnv.params`、節に固有の範囲は `RangeEnv.clauses` に保つ。後者の鍵は `RangeIndex::clause_var` であり、同じ添字でも節のノードや種類が違えば別の束縛である。節の束縛を加えても、外側の関数の範囲は残す。継続の枠の写しと再開は既存の Env の保存を通じて同じ環境を保持する。

閉じた式はそのまま保持する。開いた番号は `get` で検査し、未束縛なら `Stop::Internal("unbound reference range variable")` にする。関数・メソッドへの範囲引数の個数、節の `nranges`、利用者の操作の範囲の署名の個数と種類も検査する。空の初期環境は範囲パラメータを持たない入口のためだけに使い、未束縛の解決の代わりにはしない。組込みの操作は IR の契約どおり節の範囲パラメータを持たないので、既存の組込みのハンドラ呼び出しには空の範囲引数を渡す。

再帰する値の評価へ大きな局所を加えないため、名前付きの関数値の構築と範囲の解決を `#[inline(never)]` の補助へ分けた。範囲の環境自体も Env と閉包が `Rc` で共有する。途中の clippy で、環境を値として加える形では `Frame::Guard` とほかの枠とのサイズ差が閾値を超えたため、共有する形へ直した。誤りを作る `fault` は `#[cold]` と `#[inline(never)]` にした。

## 完了条件と表の行

`refinterp::tests::open_ranges_match_vm` は、参照インタプリタの既存の `cfg(test)` の差し替えと VM の `builtin_overrides` を用いる。外部の読み取りを、到着した `ctx.ranges()` の各要素の `suffix` を連結した文字列を返す本体に置き換える。書き込みでは同じ列を標準出力へ書く。待つ読み取りでは開始時と完了時を独立に観測する。VM は Direct と Request の両方式で実行し、ストリームの区別と全バイト列を含む出力全体、`MainOutcome` 全体を比較する。

| 行 | 終了時の文字列（`MainOutcome::Error`） | 標準出力 |
|---|---|---|
| same call site（.06） | `["/a/**"]["/b/**"]` | 空 |
| two parameters（.06） | `["/a/**"]["/b/**"]` | `["/b/**"]["/a/**"]` |
| function values reversed（.06） | `["/b/**"]["/a/**"]` | 空 |
| builtin values reversed（.06） | `["/b/**"]["/a/**"]` | 空 |
| lambda captures（.06） | `["/b/**"]["/a/**"]` | 空 |
| IO wait（.06） | `["/a/**"]/["/a/**"]["/b/**"]/["/b/**"]` | 空 |
| clause ranges（.07） | `["/a/**"]["/b/**"]` | `["/b/**"]["/a/**"]` |
| method ranges（.07） | `["/a/**"]["/b/**"]` | `["/b/**"]["/a/**"]` |
| closure reverse calls / Top の操作の値（.07） | `["/b/**"]["/a/**"]<>` | 空 |
| resume（.07） | `["/a/**"]["/b/**"]` | `["/b/**"]["/a/**"]` |
| Lazy から組込みの値を返し、逆順で呼ぶ（追加） | `["/b/**"]["/a/**"]` | 空 |
| 範囲外の対象の拒否（追加） | `scope a` | 空 |
| 外側の範囲と節の範囲を同時に使う（追加） | `["/a/**"]["/b/**"]` | `["/b/**"]["/a/**"]` |

`refinterp::tests::range_parameter_execution_matches_vm` は、R30.06・.07 の実行試験と同じスクリプトの形で、実ファイルを読み、参照インタプリタと VM の両方式を比較する。行は direct、value、nested、method、lambda、clause の6行である。すべて `MainOutcome::Error("range parameter content")`、出力は空で一致する。

`refinterp::tests::range_bindings_are_checked_at_execution` の表は、受理する行と拒否する行を同じ実行入口で確かめる。行は次のとおりである。

| 行 | 期待 |
|---|---|
| valid open argument | `Finished(MainOutcome::Ok)` |
| unbound parameter（`u32::MAX`） | `Stop::Internal("unbound reference range variable")` |
| unbound clause（存在しない節の番号） | 同上 |
| missing argument | `Stop::Internal("function range argument count mismatch")` |
| excess arguments | 同上 |

これらは Lean の定義を列挙して移す表ではなく、実行の受け渡しと不正な IR の拒否を確かめる表である。新しい Lean の判定は実装していない。

### 修正前の失敗

観測試験を先に加え、本体を B_WORK の状態にして次を実行し、必ず本体を復元した。git の読み取りは `git show` だけである。

```console
cargo test -p benitoite --lib -- --exact refinterp::tests::open_ranges_match_vm
  left: Stopped { stop: Internal("open range reached the reference interpreter"), origin: Some(Span { file: FileId(0), start: BytePos(353), end: BytePos(374) }), release_failures: [] }
 right: Finished(Error("[\"/a/**\"][\"/b/**\"]"))
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2022 filtered out; finished in 0.33s
```

最初の実行準備ではテスト補助から VM の非公開の heap を読もうとしてコンパイルの誤りになったため、その不要な読み取りを除いた。その後、上記の実行時の失敗を確認した。

## 作成時の関門（test-audit）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 範囲の列が呼び出しごとの具体化を保つこと、参照インタプリタと VM の出力・終了状態の一致、未束縛や個数の不一致を `Stop::Internal` にする契約を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 範囲の順序を逆にする、最初の具体化を再利用する、関数・組込み・操作の値から範囲を落とす、外側の範囲と節の添字を取り違える、Lazy や継続の環境から範囲を落とす、待つ IO の完了時に違う列を使う、未束縛を Top や空の列で埋める退行で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の VM の観測試験は参照インタプリタを通らず、従来の実ファイルの入力は範囲の列自体を観測しない。参照インタプリタとの差分という持ち主の境界に主試験を置き、観測と実ファイルの入力は共通の比較補助を使う。個数と未束縛は同じ拒否の表にまとめた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の試験だけの IO の差し替えを使い、本番への差し込み口は追加していない。構文解析・型検査・脱糖・コード生成・評価は実物を使う。不正な IR の行は、公開の実行入口へ渡す IR を試験内で変更する。

旧 `open_topfn_range_stops_the_reference_interpreter` は、この単位が明示的に実行可能にする形を拒否する試験だった。未束縛と個数の不一致を拒否する表へ置き換え、同じ表に有効な開いた参照の受理も含めた。テストへ ignore を追加していない。既存の閉じた呼び出しの試験と深い値の解放の試験は残した。新しい個別試験は既定・gc-stress とも10秒を超えず、長い試験への分離や入力の縮小は不要だった。

## 実行した検査

各コマンドは1200秒を上限にして実行した。以下は最終の関係変更後の実行である。終了コード0だけで完了とせず、個別試験は `1 passed` を確認した。

```console
cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.61s
```

終了コード 0。コマンド全体は 15.71 秒。

```console
cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.43s
```

終了コード 0。コマンド全体は 15.59 秒。

```console
cargo fmt --all -- --check
出力なし（終了コード0）。
```

終了コード 0。コマンド全体は 3.63 秒。

```console
cargo test -p benitoite --lib -- --exact refinterp::tests::open_ranges_match_vm
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.15s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2023 filtered out; finished in 3.80s
```

終了コード 0。コマンド全体は 5.29 秒。

```console
cargo test -p benitoite --lib -- --exact refinterp::tests::range_parameter_execution_matches_vm
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2023 filtered out; finished in 1.09s
```

終了コード 0。コマンド全体は 1.25 秒。

```console
cargo test -p benitoite --lib -- --exact refinterp::tests::range_bindings_are_checked_at_execution
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2023 filtered out; finished in 0.41s
```

終了コード 0。コマンド全体は 0.58 秒。

```console
cargo test -p benitoite --lib refinterp::
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s
test result: ok. 41 passed; 0 failed; 1 ignored; 0 measured; 1982 filtered out; finished in 4.60s
```

終了コード 0。コマンド全体は 4.76 秒。

```console
cargo test -p benitoite --lib
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: FAILED. 1985 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 91.58s
```

終了コード 101。コマンド全体は 91.76 秒。

```console
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify refinterp::
Finished `test` profile [unoptimized + debuginfo] target(s) in 33.62s
test result: ok. 41 passed; 0 failed; 1 ignored; 0 measured; 1989 filtered out; finished in 4.73s
```

終了コード 0。コマンド全体は 39.69 秒。

```console
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify vm::
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 166 passed; 0 failed; 6 ignored; 0 measured; 1859 filtered out; finished in 13.18s
```

終了コード 0。コマンド全体は 13.35 秒。

```console
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify,gc-stress refinterp::
Finished `test` profile [unoptimized + debuginfo] target(s) in 34.67s
test result: ok. 41 passed; 0 failed; 1 ignored; 0 measured; 1989 filtered out; finished in 4.75s
```

終了コード 0。コマンド全体は 40.74 秒。

```console
cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test vm_handlers
Finished `test` profile [unoptimized + debuginfo] target(s) in 19.76s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.21s
```

終了コード 0。コマンド全体は 28.05 秒。

```console
cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test scoped_calls
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.85s
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.08s
```

終了コード 0。コマンド全体は 4.97 秒。

```console
cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify,gc-stress -- --exact vm::tests::hidden_ranges_survive_io_wait
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2030 filtered out; finished in 0.16s
```

終了コード 0。コマンド全体は 0.29 秒。

### lib 全件の sandbox の既知の失敗

途中の lib 全件は `1985 passed; 6 failed; 33 ignored`（93.16秒）だった。失敗はすべて次の HTTP の6件であり、ソケット操作の `Operation not permitted (os error 1)` による sandbox の既知の失敗である。最終の lib 全件も同じ6件のみである。これらを成功として扱っていない。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

通常実行される `pipeline::tests::stages_fit_the_measured_stack_*` はすべて成功した。既存の長い試験の ignore は変更していない。

第6節の割り当ての表には R30.08 の独立した行がない。取りまとめの補足に従い、R30.06・.07 が指定する heap-verify の `vm::`、gc-stress の `scoped_calls`・`vm_handlers`・待つ IO の完全名を実行し、変更した参照インタプリタの `refinterp::` も両構成で実行した。`check-heap.sh` は、内部の層・確保・根・障壁・epoch の不変条件を変えないため、第6節の扱いどおり対象外である。`scripts/check.sh --level work` は依頼の分担どおり取りまとめが行う。

## 作業末の検索と差分の監査

```console
git grep -n open range reached the reference interpreter -- crates/benitoite/src
出力なし。
```

```console
git diff --check
出力なし。
```

検索は実際のクレートの配置に合わせて `crates/benitoite/src` を指定した。旧停止文の一致は0件である。

共通の指示9の検索は、リポジトリの配置に合わせた次のコマンドで確認した。一致する全行を下に写す。

```sh
git diff 2f526ae21b0dc40e1a217321b9e3085d58d2e29b -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```diff
+        let def = p.defs.iter_mut().find(|def| def.name == "caller").unwrap();
+    let mut machine = Machine::new(&core).unwrap();
+            .insert(crate::builtins::lookup_builtin(decl.name).unwrap(), decl);
+    crate::bytecode::verify::verify(&program).unwrap();
+            vm.start_main().unwrap();
+                    crate::types::scope::Path::parse("/scripts").unwrap(),
+                    crate::types::scope::Path::parse("/work").unwrap(),
+                    Some(crate::types::scope::Path::parse("/home").unwrap()),
+                .unwrap(),
+                    .insert(crate::builtins::lookup_builtin(decl.name).unwrap(), decl);
+                        break (step, String::from_utf8(text).unwrap());
+    std::fs::create_dir_all(&directory).unwrap();
+    std::fs::write(&file, "range parameter content").unwrap();
+    let path = std::fs::canonicalize(&file).unwrap();
+    let path = path.to_str().unwrap();
+    std::fs::remove_dir_all(directory).unwrap();
```

一致は16行で、すべて `src/refinterp/tests.rs` の試験内である。本番のコードの該当行は0行で、追加した数値の `as` 変換も0行である。

差分の行数は次のとおりである（追加・削除の順）。

```text
1	0	crates/benitoite/src/refinterp/convert.rs
158	54	crates/benitoite/src/refinterp/eval.rs
609	14	crates/benitoite/src/refinterp/tests.rs
14	0	crates/benitoite/src/refinterp/value.rs
```

本番のコードは +170/−54 行、試験は +612/−14 行である。`value.rs` の試験内の初期化2行と `convert.rs` の試験内の初期化1行は試験として数えた。

## 計画からのずれと申し送り

- 「7入力」の表記に対し、前単位の実際の観測10行をすべて比較し、Lazy・外側と節の同時使用・拒否の3行を追加した。
- 追加する拒否の入力を最初は範囲外の文字列リテラルで書いたところ、既存の静的検査 E0462 が先に拒否した。対象文字列を関数から返す形へ変え、実行時の所属検査を確かめた。型検査は変更していない。
- 外側と節の同時使用の入力で、節の書き込みを外側の `File.Write[S]` と宣言すると E0519 が拒否した。節に固有の剛な範囲は外側の S では覆えないため、試験の効果宣言を `File.Write` にした。操作に渡す具体的な範囲は保持し、出力の観測で二つを区別する。実装による Top への置き換えではない。
- 範囲の環境の追加で clippy の `large_enum_variant` が出たため、Env の範囲の環境を `Rc` で共有する形にした。固定署名の変更は不要だった。
- 20分を超えたコマンドはなかった。完了条件の実装と局所の検査は済みであり、未実施の work と sandbox 外での HTTP の再実行は取りまとめへ申し送る。R10b の反例の台本の final 列も、共通の指示4どおり取りまとめの担当である。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。参照インタプリタは、未束縛の範囲の番号と範囲引数の個数の食い違いを `Stop::Internal` にし、Top や空の列で埋めない。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base 2f526ae21b0dc40e1a217321b9e3085d58d2e29b`）を走らせ、終了 0、外側 562 秒だった。
