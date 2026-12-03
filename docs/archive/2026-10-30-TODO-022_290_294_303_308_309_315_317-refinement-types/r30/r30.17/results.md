# R30.17 必要な基準の収集と実行前の拒否の結果

2026-11-18。作業ディレクトリは `<repo>`、ブランチは `m014/r30.17`。基準 B_WORK と作業開始時の HEAD は `2d5b2382e2da17b3f5f98890be477de0add55f13`。作業開始時の差分は空であった。git の書き込み操作は行っていない。

## 実装した内容

`required_bases` は `LowerProgram` の入口の定義を起点にし、関数参照、操作、定数、辞書と実装、型、効果、局所変数、範囲の具体化を明示の作業リストで辿る。到達した宣言の集合で再訪を止める。data 型では使わない構成子を含む全欄型へ、型クラスでは全メソッドの契約と上位の型クラスへ進む。範囲変数は具体化が現れる参照側でも辿り、起点付きの範囲と secrets をそのまま集める。文字列の内容は範囲として解釈しない。

コード生成はトップレベル関数の原型ごとに `entry_bases` を保存する。`LowerProgram` はテストの属性を持たず、テストの実行器は後から `top_fns` の原型を選ぶため、この全原型に入口の行を用意する。各行の要求はその定義から到達する契約だけであり、実行時は選んだ入口の一行だけを読む。

`run_entry` は乱数・IO 実行器・VM の準備より先に `RequiredBases::ready` を検査する。必要な基準が未束縛なら R0302、終了状態1、`EndKind::Stopped` を返し、main・テスト関数の本体を実行しない。入口の行が無い不整合は `EndKind::Internal`、終了状態3とする。宣言・操作・型・実装の参照先が無い収集時の不整合は、既存の `InternalError`（stage は `required`）で報告する。

HOME の無い実行では home を未束縛のまま扱い、到達する契約に home がある場合だけ拒否する。J-R30-9 と detail.md の記述に従い、この未束縛の home の振る舞いを Lean の定理の適用結果とは扱わない。

## 変更したファイル

| ファイル（`crates/benitoite/` からの相対パス） | 内容・理由 |
|---|---|
| `src/ir/required.rs`（新規） | 固定署名の収集関数、宣言の到達と型・効果・IR の走査、完了条件の表形式試験 |
| `src/ir/mod.rs` | `required` モジュールの公開 |
| `src/types/scope/expr.rs` | 固定署名の `RequiredBases`、`MissingBase`、`ready` |
| `src/bytecode/program.rs` | 固定署名の `entry_bases` |
| `src/bytecode/codegen/mod.rs` | 原型ごとの収集と保存、構造体の初期化の追随 |
| `src/runtime/run.rs` | 共通の実行入口の準備の検査、完了条件4件と共通の試験準備 |
| `src/diag/codes.rs` | R0302 の符号・文面・説明 |
| `src/bytecode/asm.rs` | 試験用の組み立てで、IR の契約を持たない main に空の要求の行を明示する |
| `src/bytecode/verify.rs` | 検証器の試験入力の初期化の追随 |
| `tests/verify.rs` | コンパイル結果を写す試験で `entry_bases` も保存する |
| `skill/references/diagnostics.md` | 診断表の変更に伴う生成物の追随（R0302 の7行） |

`CompiledProgram` の実際の初期化は4箇所（codegen、asm、検証器の試験、統合試験の copy）であり、すべて追随した。`rg -n 'CompiledProgram \{' crates/benitoite --glob '*.rs'` の38箇所は、戻り値の型・構造体の宣言・impl も含む。`cargo build --all-targets` でも初期化の欠落が無いことを確かめた。

結果の文書は本ファイル、実行記録は [checks.json](checks.json) と `logs/` に保存した。パスは `<repo>` に置き換えた。

## 完了条件の結果

以下は最終のソースに対する完全名での実行である。コマンドは RTK の `proxy` を通し、出力は省略しない形で保存した。

### `required_bases_follow_lean_required`

済み。終了状態 0、外側の時間 2.44 秒。[出力](logs/required_bases_follow_lean_required.log)。

```sh
rtk proxy cargo test -p benitoite --lib -- --exact ir::required::tests::required_bases_follow_lean_required
```

```text
test ir::required::tests::required_bases_follow_lean_required ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2080 filtered out; finished in 1.03s
```

### `unbound_required_base_stops_before_main`

済み。終了状態 0、外側の時間 0.84 秒。[出力](logs/unbound_required_base_stops_before_main.log)。

```sh
rtk proxy cargo test -p benitoite --lib -- --exact runtime::run::tests::unbound_required_base_stops_before_main
```

```text
test runtime::run::tests::unbound_required_base_stops_before_main ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2080 filtered out; finished in 0.69s
```

### `missing_home_rejects_only_home_contracts`

済み。終了状態 0、外側の時間 0.35 秒。[出力](logs/missing_home_rejects_only_home_contracts.log)。

```sh
rtk proxy cargo test -p benitoite --lib -- --exact runtime::run::tests::missing_home_rejects_only_home_contracts
```

```text
test runtime::run::tests::missing_home_rejects_only_home_contracts ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2080 filtered out; finished in 0.20s
```

### `unset_home_child_process_follows_required_bases`

済み。終了状態 0、外側の時間 0.35 秒。[出力](logs/unset_home_child_process_follows_required_bases.log)。

```sh
rtk proxy cargo test -p benitoite --lib -- --exact runtime::run::tests::unset_home_child_process_follows_required_bases
```

```text
test runtime::run::tests::unset_home_child_process_follows_required_bases ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2080 filtered out; finished in 0.21s
```

### `root_cwd_are_always_ready`

済み。終了状態 0、外側の時間 0.34 秒。[出力](logs/root_cwd_are_always_ready.log)。

```sh
rtk proxy cargo test -p benitoite --lib -- --exact runtime::run::tests::root_cwd_are_always_ready
```

```text
test runtime::run::tests::root_cwd_are_always_ready ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2080 filtered out; finished in 0.21s
```

### 表形式試験の行

`ir::required::tests::required_bases_follow_lean_required` の行は次のとおりである。各行のソースに `PathEnv.Required.base`・`secrets` と `PreparationNode.Child` の対応をコメントで示した。

| 行 | 期待する要求・拒否 |
|---|---|
| called contract only | 本体は Unit だけの関数の契約にある work を main の呼び出しから集める |
| nested parameter | `List[Scope.PathIn["{tmp}/x"]]` の引数から tmp を集める |
| operation effect | `File.readTextIn` の関数値の型と具体化した操作の効果から work を集める |
| method effect | 参照した実装のメソッドの効果から secrets を集める |
| home effect | home の効果から home を集める |
| unreferenced function | 未参照の関数にしかない work は要求しない |
| dynamic pattern | 文字列にしかない work は要求しない。変数の pattern を実際に At に渡す |
| unused data constructor | 参照した再帰的 data 型の使わない構成子の欄から work を集める |
| uncalled class method | 辞書の型から呼ばないメソッドの secrets を集める。辞書パラメータを持つ汎用関数自身を入口にする照合も行い、実装の本体に頼らない枝を確かめる |
| missing entry | 存在しない入口の束縛は `Err(InternalError)` |

`runtime::run::tests::unbound_required_base_stops_before_main` は、work・tmp・secrets の契約、data 型の使わない構成子の work、辞書の呼ばないメソッドの secrets の5行を、Direct・Request の両方で実行する。未供給なら R0302 で最初の出力が無く、供給すれば `started` を出力する。secrets は明示の空一覧でも束縛済みになることを含む。別のテスト関数2本が異なる必要基準を持つ場合と、入口の行が欠ける場合も同じ試験で確かめる。

HOME の試験2件は、home を使わない状態1の実行と、home を要する状態2の R0302 を確かめる。子プロセスの試験は `Command::env_remove("HOME")` だけで子の環境を変え、子の中で公開の `run_input` を通す。親の HOME が変わっていないことも確かめる。root・cwd の試験は、home が未束縛の実行入力でも両方の基準が束縛され、出力まで実行することを確かめる。

## 局所の検査

ビルド・clippy・fmt と完全名の照合の後に、指定の lib 全件と途中の検査2本を実行した。

| コマンド（いずれも `rtk proxy` 経由） | 終了状態 | 外側の時間 | 出力の行 |
|---|---:|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | 27.53 秒 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 27.43s`。[記録](logs/build.log) |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 7.72 秒 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.57s`。[記録](logs/clippy.log) |
| `cargo fmt --all -- --check` | 0 | 3.81 秒 | 出力なし（成功）。[記録](logs/fmt.log) |
| `cargo test -p benitoite --lib` | 101 | 108.05 秒 | `Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s` / `test result: FAILED. 2042 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 107.91s`。[記録](logs/lib.log) |
| `cargo test -p benitoite --lib ir::required` | 0 | 1.11 秒 | `Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2080 filtered out; finished in 0.98s`。[記録](logs/ir-required.log) |
| `cargo test -p benitoite --lib runtime::run` | 0 | 1.16 秒 | `Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s` / `test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 2055 filtered out; finished in 1.05s`。[記録](logs/runtime-run.log) |

lib の最終結果は **2042 passed / 6 failed / 33 ignored** である。失敗した6件は、すべて **sandbox の既知の失敗**（ソケット操作の `Operation not permitted`）である。次の完全名以外に失敗は無い。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

途中にも lib 全件を実行し、2042 passed / 6 failed / 33 ignored、試験時間125.12秒で同じ6件だけが失敗した（[記録](logs/intermediate-lib-intermediate.log)）。最終の lib では、既定で実行する `pipeline::tests::stages_fit_the_measured_stack_*` の次の5件が成功した。長い試験として既存の指定で ignored の5件には、この単位で変更を加えていない。

- `pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences`
- `pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks`
- `pipeline::tests::stages_fit_the_measured_stack_through_deep_operators`
- `pipeline::tests::stages_fit_the_measured_stack_through_recursive_types`
- `pipeline::tests::stages_fit_the_measured_stack_through_deep_branches`

診断の生成物は `rtk proxy cargo run -p benitoite --example gen_skill`（終了0）で作り直した。[生成の記録](logs/intermediate-gen-skill.log)。`cargo fmt --all` で整形してから、上表の `--check` を通した。作業末の `scripts/check.sh --level work` は補足の指定どおり取りまとめが担当するため、担当では未実施である。

20分を超えたコマンドは無い。最終の検査にはコマンドごとに1200秒の打ち切りを設定した。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   収集の境界では、入口から到達する既知の契約だけが要求する基準と、data・型クラスの全契約への到達を守る。実行の境界では、保存した要求と実行入力の照合、出力より前の R0302、入口ごとの分離、未束縛 home を使わない実行、root・cwd の束縛を守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   全定義からの過剰な収集、入れ子の型や使わない構成子・メソッドを飛ばす収集、動的な文字列を静的な要求とする収集、コード生成での保存の欠落、別の入口の要求の流用、VM を始めた後の照合、未束縛を別の基準で代用する処理、HOME 不在を一律に起動失敗にする処理、親の環境を書き換える試験準備を検出する。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の PathEnv・At の試験は基準の束縛・解決と動的な At の結果を確かめるが、新しい収集関数と `entry_bases` の保存、実行前の拒否は扱わない。収集の主たる試験は `required_bases` の表一つにまとめた。runtime の試験は、型検査・脱糖・コード生成・実行を本物でつなぎ、保存や入口選択を間違える危険を別に確かめる。実行の出力と診断の確認は `assert_prepared_run`、契約だけを変える準備は `contract_source` にまとめた。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の `RunEnv` の出力先、`run_input`、`run_program`、`run_test` と固定署名の `required_bases` を用いる。子の起動を分ける環境変数と準備の補助関数は試験モジュールの中だけに置いた。本番向けのフラグや注入の引数は足していない。

既存の試験の削除・期待の緩和・ignore の追加は無い。新規は表形式の収集1件と実行4件であり、深い入力や長い列の試験は足していない。最終の完全名実行では新規の各試験は試験時間1.03秒以下であったため、長い試験にはしていない。Rust の追加は本番631行・試験428行、削除はいずれも0行である（新規 `required.rs` を含み、試験専用の asm・verify 入力の追随は試験に数えた）。

## 共通指示9の grep

次のコマンドを実行した。16行が一致し、すべて `runtime/run.rs` の既存の `#[cfg(test)] mod tests` 内の追加である。本番の行の一致は0行であり、数値の `as` と `expect` の追加も無い。

```sh
git diff 2d5b2382e2da17b3f5f98890be477de0add55f13 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```text
+            assert!(out.lock().unwrap().is_empty());
+            assert_eq!(out.lock().unwrap().as_slice(), b"started");
+            let required = &program.entry_bases[&program.main.unwrap()];
+                let path = Path::parse("/bound").unwrap();
+                .unwrap();
+                assert!(out.lock().unwrap().is_empty());
+                assert_eq!(out.lock().unwrap().as_slice(), b"started");
+        assert!(out.lock().unwrap().is_empty());
+            std::fs::write(&entry.path, &source).unwrap();
+            let input = run_input_with_home(&entry, vec![], fixture.0.clone(), None).unwrap();
+                std::fs::write(&entry.path, &source).unwrap();
+                let input = run_input(&entry, vec![], fixture.0.clone()).unwrap();
+        let output = std::process::Command::new(std::env::current_exe().unwrap())
+            .unwrap();
+            std::fs::write(&entry.path, &source).unwrap();
+            let input = run_input_with_home(&entry, vec![], fixture.0.clone(), None).unwrap();
```

`required.rs` は新規で、git の書き込み操作をしていないため上記の `git diff` には出ない。同じ正規表現で新規の全行も別に照合した。4行が一致し、すべて `#[cfg(test)] mod tests` 内である。[補足の照合](grep-new-required-lines.txt)。

```text
+        crate::ir::decision::lower_program(&core).unwrap()
+                let generic = program.defs.iter().find(|d| d.name == "needs").unwrap();
+                assert!(required_bases(&program, generic.binding).unwrap().secrets);
+            let actual = required_bases(&program, program.main.unwrap()).unwrap();
```

`git diff --check` は終了0、出力なし。新規の `required.rs` の `unsafe`・`allow(dead_code)`・`todo!`・本番への作業IDの残りは0件である。

## 計画からのずれと申し送り

- 読者の追随として、構造体の初期化3箇所と写し1箇所を上記のとおり直した。診断表を変えたときに同梱 Skill の診断文書を再生成する AGENTS.md の規約に従い、生成物の R0302 も追随した。
- 操作の効果の行は、利用者の操作宣言に `uses` を書く形が既存の E0510 で断られるため、範囲を具体化した標準操作 `File.readTextIn` の関数値を使った。型検査の受理の規則は変えていない。
- 署名の型・構成子・引数・戻り値の変更、既存の誤りの構成子の追加、後の単位まで `#[cfg(test)]` で置く項目は無い。再帰する既存の変換・型検査の関数には局所や欄を追加していない。
- 取りまとめは work の検査、sandbox の外での HTTP 6件の確認、群 B の集約・レビュー・受け入れを担当する。群 B の表には、本ファイルの完了条件5件の完全名を引用できる。
- 指定の完了条件で未実施の項目は無い。担当の局所検査には、上記の sandbox の既知の失敗6件が残る。

## 取りまとめの確かめと work

一回目の work（基準 `dc0d3adc2` の後の R30.16 の記録のコミット）では、統合の `scoped_calls` の 2 件（`at_unbound_work_is_error`・`at_secrets_unbound_and_bound`）が落ちた。R30.14 の試験は、リテラルの pattern `"{work}/**"`・`"{secrets}"` で At が実行時に `Unbound` を返すことを期待していた。R30.17 の後は、リテラルの pattern が R30.13 の規則で静的な添字になり、契約に `{work}`・`{secrets}` が現れるので、main の前に R0302 で断る。これは J-R30-5 の案 A と Lean の `PathEnv.Required`・`Ready` のとおりの振る舞いである。担当は lib だけを走らせたので、この 2 件に気付かなかった。

取りまとめが試験を直した（`tests/scoped_calls/at.rs`）。リテラルの行は R0302（終了状態 1、main の誤り無し、報告に R0302 と起点の名前）を期待する補助 `rejected_before_main` で確かめる。実行時の `Unbound(Work)`・`SecretsUnbound` は、動的な pattern（`probe` の関数を経る形）の行で確かめる。束縛済みの secrets の行は変えていない。直した後の `cargo test -p benitoite --test scoped_calls` は 52 件成功、clippy は通った。
