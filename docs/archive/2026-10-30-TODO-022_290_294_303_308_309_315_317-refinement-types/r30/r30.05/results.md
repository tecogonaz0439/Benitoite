# R30.05 の実装結果（未完了）

2026-11-17。B_WORK は `8630b268190a1d5a52e43ea09cb872c671107d94`。開始時の `git log -1 --format='%H %s'` で同じ HEAD を確認し、`git diff --stat` に出力がないことを確認した。git の書き込み操作とネットワークの操作はしていない。

## 状態と停止の理由

**未完了である。次の変更範囲と未使用関数の扱いについて設計者の回答を待っている。** 指定外のファイルを変更したり、既存の組込み番号をずらしたりする変更はしていない。

1. `src/builtins/funcs/mod.rs` の `PARTS` 末尾に `process::PATH_BASES_DECLS` を加える必要がある。同ファイルが units.md の「触るファイル」にない。既存の `ENVIRONMENT_DECLS` に追加すると後続の番号が変わるため、全体への登録は未実施である。
2. H11 を満たすには、発行を Environment の所属一覧へ含める必要がある。Lean の `PathBasesTargets.lean` の `Builtins.CoreAssumptions.pathBases_membership` と `ScopeSignatures.lean` の `pathBases_shape` がその所属を要求する。Rust の `typeck/decls.rs` の `Item::Effect` は effect 本文の操作だけを `EffectDef.ops` に登録し、`typeck/effects/handle.rs` の `selection` は全操作に節があると同名のエフェクトを差し引く。指定範囲は「sort を持たない行」なので所属登録は変更していない。これはソースと Lean の定義の照合で見つけた不足であり、発行を使うハンドラの振る舞いを実行で再現したものではない。
3. 固定署名の `read_path_bases` と専用の `option_payload` は今回の単位では試験からしか使わず、通常ビルドが `dead_code` と `build.warnings` の設定で失敗する。今回だけ `#[cfg(test)]` として後続で外すか、限定した未使用の許可を認めるかを確認中である。許可属性・仮の呼出し・公開範囲の拡大は足していない。

依頼文の写しと対象節の署名の食い違いは見つけていない。detail.md 第3.6節の本文は obligations.md 第2節へ分割されており、そちらの H11・H16・H23 を読んだ。home の Option は R30.04a の形を保った。Lean では home が必須である点は detail.md 第3.3節に記録済みの境界である。

## 変更したファイル

以下の `src/`・`tests/` は `<repo>/crates/benitoite/` の下である。

| ファイル | 変更 |
|---|---|
| `src/types/builtin.rs` | 既存最大33の次に `PATH_BASES = 34` と arity 0・Opaque の定義を追加 |
| `src/typeck/decls.rs` | sort のない分類へ追加 |
| `src/builtins/table.rs` | IO の許可リストと `Declared` の分類 |
| `src/builtins/funcs/process.rs` | `path_env()` を読む発行本体と末尾用の部分表。全体への登録は未実施 |
| `src/builtins/funcs/scope.rs` | 子モジュールの宣言 |
| `src/builtins/funcs/scope/bases.rs`（新規） | 六欄の確保と厳密な読み戻し |
| `src/bytecode/codegen/tables.rs` | 許可リストにある IO だけ操作の束縛を要求しない |
| `src/prelude/stdlib/IO/Process.bnt` | Scope の import と effect の外の発行宣言 |
| `src/prelude/stdlib/Scope.bnt` | PathBases の文書コメント |
| `src/builtins/funcs/process/tests.rs` | 発行・往復・壊れた値の拒否 |
| `src/typeck/tests.rs` | 不透明型の制約・構成子の拒否 |
| `src/typeck/effects/tests.rs` | 全操作のハンドラでも発行の効果が残る試験 |
| `src/bytecode/codegen/tests.rs` | IO の許可リストの試験 |
| `tests/runtime_builtins.rs` | ハンドラ・Lazy・閉包・GC を通る発行の実行試験 |
| `r30/r30.05/results.md`（本書） | 結果の記録 |

値は既存の ValueCtx・構成子・リストの API で作る。管理ヒープで確保する前に全欄の文字列とリストの長さを検査する。読み戻しでは六欄のタグと数、Option のタグと欄数、リストの形、パスとパターンの形式を検査する。未指定と空一覧を区別し、不正な形は `Stop::Internal` にする。値のリストの走査には既存の明示の積み重ねを使う。VM の呼出し規約やヒープの内部の層は変更していない。

## 完了条件の個別検査

コマンドは `<repo>` で実行した。実際の起動には `rtk proxy` を前置した。

### 固定した環境の発行と読み戻し: 済み

```text
cargo test -p benitoite --lib -- --exact builtins::funcs::process::tests::path_bases_returns_the_fixed_env

test builtins::funcs::process::tests::path_bases_returns_the_fixed_env ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.00s
```

root は `/entry`、cwd は `/` に固定し、サービスの script_directory と working_directory には異なる語を与える。各行で二度発行して同じ環境を読み戻し、直接の `read_path_bases(alloc_path_bases(env)) == env` も検査する。

| 受理の行 | home | work | tmp | secrets |
|---|---|---|---|---|
| 未束縛 | None | None | None | None |
| 空一覧 | `/home/利用者` | None | None | Some([]) |
| 全欄あり | `/home` | `/work` | `/tmp` | Some([`/**`, `/secret/**`, `/exact`]) |

拒否は整数、一欄の構成子、異なるタグ99、相対形の root、二欄の Some、secrets がリストでない、不正な secrets のパターン `/a/../b` の七行である。全て `Stop::Internal` を要求する。

### 等号・鍵・表示の拒否: 済み

```text
cargo test -p benitoite --lib -- --exact typeck::tests::path_bases_has_no_equality_key_or_show

test typeck::tests::path_bases_has_no_equality_key_or_show ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.59s
```

| 行 | 期待した診断 |
|---|---|
| `x = x` | E0406 |
| `Map.fromList([Pair(x, 1)])` | E0423 |
| 文字列補間 `${x}` | E0422 |
| `T: Trait.Show` を要求する関数へ渡す | E0705 |
| PathBases の値をそのまま返す | 診断なし |

### 構成子の拒否: 失敗（試験の診断の想定の誤り）

```text
cargo test -p benitoite --lib -- --exact typeck::tests::path_bases_has_no_constructor

test typeck::tests::path_bases_has_no_constructor ... FAILED
assertion `left == right` failed
  left: Some(E0304)
 right: Some(E0340)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.07s
```

構築自体は一件の診断で拒否されたが、試験を書いた時点で E0340 を想定したのが誤りだった。`diag/codes.rs` では E0304 は名前の種類の不一致、E0340 は不透明型の表現が非公開であることを表す。PathBases は非公開の構成子も持たないため、型名を値として使うことが E0304 で拒否される。完了条件にはこの試験の診断番号の指定がない。共通指示の期待値の書換えの禁止に従い、期待値は変更せず修正の要否を申し送る。

### 未実施の完了条件

- `cargo test -p benitoite --lib -- --exact typeck::effects::tests::environment_handler_does_not_remove_path_bases_effect`: 未実施。所属登録の範囲が未確定。
- `cargo test -p benitoite --lib -- --exact bytecode::codegen::tests::io_builtin_without_operation_is_listed`: 未実施。全体の組込み登録が未実施。
- `cargo test -p benitoite --test runtime_builtins -- --exact process_path_bases_runs_without_handler_search`: 未実施。全体の組込み登録が未実施で、通常の lib ビルドも失敗する。

## 局所の検査

| コマンド | 出力の行・結果 |
|---|---|
| `cargo test -p benitoite --lib builtins::funcs::process` | `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 2000 filtered out; finished in 0.21s` |
| `cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify builtins::funcs::process` | `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 2007 filtered out; finished in 0.08s` |
| `cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify vm::` | `test result: ok. 160 passed; 0 failed; 6 ignored; 0 measured; 1852 filtered out; finished in 13.21s` |
| `cargo build -p benitoite --all-targets` | 失敗。`warning: function read_path_bases is never used`、`warning: function option_payload is never used`、`error: warnings are denied by build.warnings configuration` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 失敗。上記二関数の `dead_code`。`error: could not compile benitoite (lib) due to 2 previous errors` |
| `cargo fmt --all -- --check` | 初回は整形差分で失敗。`cargo fmt --all` 後の再実行は出力なし、終了0 |
| `git diff --check` | 出力なし、終了0 |

全て20分未満で終了した。VM の6 ignored は既存の長い試験で、新たに ignore を加えていない。

停止理由が未解消なので、最終の `cargo test -p benitoite --lib`、最終状態での途中の検査の再実行、`cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test runtime_builtins`、`cargo test -p benitoite --test stdlib_doc_examples --test skill_docs --test skill_examples`、`cargo run -p benitoite --example gen_skill` は未実施である。sandbox の既知の失敗（lib の HTTP 6件）は未観測であり、今回の失敗を sandbox の失敗と分類していない。生成 Skill 文書は更新していない。

`check.sh --level work` は取りまとめの担当なので実行していない。`check-heap.sh` は detail.md 第6節に従って対象外である。既存の公開の確保・保存経路を使い、物理 GC・根・障壁・epoch の不変条件を変えていない。doc_default も確保 API を変えないため対象外である。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 固定した σ の保存、不透明型に対する観測・偽造の拒否、発行のハンドラでの非代替性と効果、IO の許可リスト、ソースから実行までの接続をそれぞれ守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 環境を再取得する、Option の未指定と空一覧を混同する、等号・鍵・Show を認める、構成子を公開する、発行を操作として扱う、全 IO に操作なしを許す、値を GC 後に保持できない、といった変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 新しい型と発行の入口は既存の試験から呼ばれない。環境の内容と壊れた値は本体、不透明型の制約とハンドラの効果は型検査、操作の束縛の例外はコード生成で確かめる。統合試験は登録漏れと、値の保持・IO 方式・VM の直接実行という本体の試験では届かない接続を担当する。発行の繰返しと三つの環境は一つの表にまとめた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 新しい差し込み口は不要である。既存の CallCtx・FixedIo・RunInput・pipeline・実行環境を使う。ただし読み戻し関数は固定署名として今回置く一方、本番からの利用が後続の単位なので通常ビルドに未使用の問題が残っている。

既存の試験は削除・無効化していない。新規試験に大きな入れ子・長いリストはなく、観測済みの新規試験は一件1秒以内であり、長い試験の指定は不要である。新しい統合試験の時間は未確認である。

## 共通指示9の grep

実行したコマンド:

```sh
git diff 8630b268190a1d5a52e43ea09cb872c671107d94 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は次の28行で、全て試験のモジュール内である。試験の失敗は panic で表す既存の許可に従う。試験の外で該当する行はない。

```text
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
+    let lower = crate::ir::decision::lower_program(&core).unwrap();
+    let other = crate::builtins::lookup_builtin("Benitoite.IO.Process.workingDirectory").unwrap();
```

新規の未追跡ファイルは `git diff` に出ないため、`src/builtins/funcs/scope/bases.rs` も `rg -n '\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b'` で確認した。出力0行だった。

## 計画からのずれと申し送り

実装の範囲・署名は黙って広げていない。予定した全体の登録と H11 の所属登録が不足し、未使用の読み戻し関数でビルドが失敗する状態である。構成子拒否試験の診断の想定の誤りも未修正である。今の差分を取り込み可能な完成物として扱わないこと。

| 残りの作業 | 見込み |
|---|---|
| funcs/mod.rs と decls.rs の所属登録を対象に含める判断、読み戻し関数の扱いと構成子の診断の期待の確定 | 回答待ち。時間不明 |
| 上記が認められた場合の登録・所属の修正と完了条件の個別検査 | 15〜25分 |
| lib 全件、Process と runtime_builtins、heap-verify・gc-stress、stdlib/Skill の検査と生成、build・clippy・fmt | 15〜25分。局所の試行からの推定で、全件の実測ではない |
| results.md の確定と差分のレビュー、取りまとめの受け入れ | 担当内の記録は5〜10分。取りまとめの時間は不明 |


## 続き（2026-11-17）

B_WORK は引き続き `8630b268190a1d5a52e43ea09cb872c671107d94` である。再開時の `git log -1 --format='%H %s'` は次のとおりだった。

```text
8630b268190a1d5a52e43ea09cb872c671107d94 R30.04a: record the work run
```

前回の記録と差分を読み、取りまとめの四つの判断を反映した。前回の記録は上にそのまま残した。以下が再開後の状態である。git の書き込み操作はしていない。

### 状態: 個別の完了条件6件は済み、単位全体は未完了

**lib 全件に sandbox 以外の失敗が4件あるため、取り込み可能な完成物ではない。** うち1件は、発行を効果の所属一覧に登録すると、既存の脱糖がそれを操作として扱う問題である。修正には指定外の `src/ir/desugar/decls.rs` の変更が要る。共通指示2と今回の「詳細と食い違う形に気付いたら直さず報告する」に従い、この問題を見つけた後は実装を変更していない。起動済みの局所検査と、文書検査の失敗で未実行になった標準文書の検査を回収し、結果を記録した。

### 四つの判断と再開後の変更

| 判断・修正 | 実施した内容 |
|---|---|
| `funcs/mod.rs` を対象に追加 | `PARTS` 末尾へ `process::PATH_BASES_DECLS` を登録。既存部分の順序・項目は変えていない |
| `decls.rs` の範囲を所属登録へ拡大 | 宣言の収集後に、標準の同一性で取得した Environment の `EffectDef.ops` へ発行の束縛を登録。名前解決の束縛の種類は通常の `BuiltinFn` のままで、標準ソースの `effect Environment` の外に宣言する |
| 読み戻しの本番利用まで `#[cfg(test)]` | `read_path_bases` と専用の `option_payload`、専用 import の `CtorTag` に適用。`#[allow(dead_code)]` は使っていない。**R30.14 で `#[cfg(test)]` を外す** |
| 構成子拒否の診断 | E0340 から E0304 へ修正。構成子を持たない型の名前を値として使う誤りであり、非公開の構成子の表現を使う誤りではない。診断1件で拒否する条件は維持した |
| コード生成の拒否試験の入力 | 明示の操作引数が None でも入力の操作表から束縛を取得できていたため、試験入力から `workingDirectory` の操作行を除いた。許可リスト外で明示・暗黙の両方に束縛がない場合の内部の誤りを要求する。失敗の期待は変えていない |
| 統合試験の入力 | `lazy keep(first)` に欠けていた `end lazy` を補った。拒否・成功の期待や GC・Lazy・閉包・両 IO 方式の検査は減らしていない |
| Lean との対応のコメント | 固定環境の受理3行に `Val.pathBases` / `Comp.issuePathBases` の名前をそれぞれ記載した |
| Skill の生成物 | `cargo run -p benitoite --example gen_skill` を実行して Process と Scope の参照文書を更新。生成器は `bundle.rs` も出力したが同ファイルの差分はない |

所属登録前には、効果なしの関数宣言が誤って受理されることを実行で確認した。

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::environment_handler_does_not_remove_path_bases_effect
assertion `left == right` failed: []
  left: 0
 right: 1
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.19s
```

所属登録後の成功は次節に記す。途中、`BindingMap` に存在しない `get_mut` を使って E0599 になった。既存の `get(...).cloned()` と `insert` に直してコンパイルを通した。API は増やしていない。

### 変更したファイルの最終一覧

以下の `src/`・`tests/`・`skill/` は `<repo>/crates/benitoite/` の下である。前回から残る差分も含む。

| ファイル | 内容 |
|---|---|
| `src/types/builtin.rs` | `PATH_BASES = 34`、arity 0、Opaque |
| `src/typeck/decls.rs` | sort なしの分類、Environment の所属登録 |
| `src/builtins/table.rs` | 操作なし IO の許可リスト、Declared の分類 |
| `src/builtins/funcs/mod.rs` | 末尾の部分表の登録 |
| `src/builtins/funcs/process.rs` | 固定した `path_env()` の発行 |
| `src/builtins/funcs/scope.rs` | 子モジュールの宣言 |
| `src/builtins/funcs/scope/bases.rs`（新規） | 六欄の確保、形とパスを検査する読み戻し、読み戻しへの cfg(test) |
| `src/bytecode/codegen/tables.rs` | 許可リスト内の発行だけ op: None を認める |
| `src/prelude/stdlib/IO/Process.bnt` | 操作の外に pathBases を宣言、Scope の import |
| `src/prelude/stdlib/Scope.bnt` | 不透明型の文書コメント |
| `src/builtins/funcs/process/tests.rs` | 固定環境と往復、壊れた値の拒否 |
| `src/typeck/tests.rs` | 等号・鍵・補間・Show・構成子の拒否 |
| `src/typeck/effects/tests.rs` | 全操作のハンドラでも発行の効果が残る |
| `src/bytecode/codegen/tests.rs` | 許可リストの受理と、リスト外の束縛欠落の拒否 |
| `tests/runtime_builtins.rs` | ハンドラのある発行、Lazy・閉包・GC・両 IO 方式 |
| `skill/references/stdlib/IO.Process.md` | 生成した pathBases の宣言と説明 |
| `skill/references/stdlib/Scope.md` | 生成した PathBases の説明 |
| 改造の `r30/r30.05/results.md`（本書） | 前回の記録を残して本節を追記 |

Rust 本番コードは新規の bases.rs 123行を含めて追加176行・削除3行、試験コードは追加223行・削除0行である。標準の .bnt は追加8行、生成 Skill 文書は追加8行である。既存の試験の削除・無効化はない。

### 完了条件の個別検査

各コマンドは `<repo>` で、`rtk proxy` を前置して実行した。以下は最後の個別実行の出力である。その後のコードの変更は `cargo fmt --all` による改行だけである。

#### 完了条件1: 済み

```text
cargo test -p benitoite --lib -- --exact builtins::funcs::process::tests::path_bases_returns_the_fixed_env

test builtins::funcs::process::tests::path_bases_returns_the_fixed_env ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.01s
```

#### 完了条件2: 済み

```text
cargo test -p benitoite --lib -- --exact typeck::tests::path_bases_has_no_equality_key_or_show

test typeck::tests::path_bases_has_no_equality_key_or_show ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.59s
```

#### 完了条件3: 済み

```text
cargo test -p benitoite --lib -- --exact typeck::tests::path_bases_has_no_constructor

test typeck::tests::path_bases_has_no_constructor ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.04s
```

#### 完了条件4: 済み

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::environment_handler_does_not_remove_path_bases_effect

test typeck::effects::tests::environment_handler_does_not_remove_path_bases_effect ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.15s
```

#### 完了条件5: 済み

```text
cargo test -p benitoite --lib -- --exact bytecode::codegen::tests::io_builtin_without_operation_is_listed

test bytecode::codegen::tests::io_builtin_without_operation_is_listed ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.20s
```

#### 完了条件6: 済み

```text
cargo test -p benitoite --test runtime_builtins -- --exact process_path_bases_runs_without_handler_search

test process_path_bases_runs_without_handler_search ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out; finished in 0.12s
```

表の行は前回の記録のものを全て保った。再開後の入力と期待を次に再掲する。

| 表・試験 | 受理の行 | 拒否の行 |
|---|---|---|
| 固定環境の発行と読み戻し | home/work/tmp/secrets 全て None、home=`/home/利用者` で secrets=Some([])、home=`/home`・work=`/work`・tmp=`/tmp`・secrets=Some([`/**`,`/secret/**`,`/exact`])。各行で root=`/entry`・cwd=`/` を固定し二度発行、直接の確保→読み戻しも照合 | 整数、一欄の構成子、タグ99、相対形 root、二欄の Some、secrets が整数、不正な secrets パターン `/a/../b`。全7行が Stop::Internal |
| 不透明型の制約 | 値を受け取ってそのまま返す | `x = x`: E0406、Map の鍵: E0423、補間: E0422、`T: Trait.Show` の関数への引数: E0705 |
| 構成子 | なし | `Scope.PathBases()` を診断1件 E0304 で拒否 |
| Environment のハンドラ | 全4操作を扱うが `uses Process.Environment` を残した関数 | 同じ関数から uses を除くと診断1件 E0501 |
| 操作なし IO の許可リスト | pathBases の op が None で bytecode verify 成功 | リスト外の workingDirectory に明示・暗黙の束縛がない場合、`builtin operation has no binding` の内部の誤り |
| 実行の接続 | Direct と Request の両方式で、全4操作のハンドラ内の発行と、GC を有効にした Lazy・閉包・再発行を通し stdout=`issued\ndone\n` | 内部の表の欠落は上のコード生成境界、値の壊れた形は発行本体の境界で検査 |

不透明型の制約のうち、明示の `Trait.Show` 制約の不足は既存の E0705 である。単位の節が列挙する E0406・E0423・E0422 は、それぞれ等号・鍵・補間で確認した。診断の規則は変更していない。

### 局所の検査

| コマンド | 実際の出力の行・結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.17s`。終了0、18.30秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.46s`。終了0、8.58秒 |
| `cargo test -p benitoite --lib builtins::funcs::process` | `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 2000 filtered out; finished in 0.09s`。終了0、8.97秒 |
| `cargo test -p benitoite --test runtime_builtins -- --exact process_path_bases_runs_without_handler_search` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out; finished in 0.18s`。終了0、0.35秒 |
| `cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify builtins::funcs::process` | `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 2007 filtered out; finished in 0.09s`。終了0、21.10秒 |
| `cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify vm::` | `test result: ok. 160 passed; 0 failed; 6 ignored; 0 measured; 1852 filtered out; finished in 13.14s`。終了0、13.30秒 |
| `cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test runtime_builtins` | `test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.68s`。終了0、33.27秒 |
| `cargo test -p benitoite --lib` | `test result: FAILED. 1968 passed; 10 failed; 33 ignored; 0 measured; 0 filtered out; finished in 113.79s`。終了101、114.01秒 |
| `cargo fmt --all -- --check` | 初回はコード生成の試験の retain の改行差分で終了1。`cargo fmt --all` 後の再実行は整形差分なし、終了0 |
| `git diff --check` | 出力なし、終了0 |
| `cargo run -p benitoite --example gen_skill` | 終了0。`wrote <repo>/crates/benitoite/skill/references/stdlib/IO.Process.md`、`wrote <repo>/crates/benitoite/skill/references/stdlib/Scope.md` を含む |

いずれも20分以内で終了した。VM の ignored 6件と lib の ignored 33件は既存のもので、新たに ignore を加えていない。新規試験は通常・gc-stress を通じ一件が10秒を超えていない。gc-stress の runtime_builtins 全30件は実行部分3.68秒である。

`check.sh --level work` は取りまとめの担当であり実行していない。`check-heap.sh` と doc_default は detail.md 第6節の .05 の割り当てにより対象外である。既存の構成子・リストの確保 API を使い、物理 GC・根・障壁・epoch の不変条件と確保 API を変えていない。

### lib 全件の失敗の分類と停止の根拠

```text
cargo test -p benitoite --lib
test result: FAILED. 1968 passed; 10 failed; 33 ignored; 0 measured; 0 filtered out; finished in 113.79s
```

sandbox の既知の失敗は次の6件で、いずれもソケット操作に対する `Operation not permitted` である。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

残る4件は sandbox の失敗ではない。

| 完全名 | 実行で確認した失敗と原因 | 未実施の修正候補 |
|---|---|---|
| `builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent` | `table.rs:1120` の部分表の長さの照合。実際には末尾に1が増え、期待の一覧は従来の61部分のまま。後続にも総数・Declared の名前規則の旧期待がある | 新しい末尾部分と発行専用の例外を、既存の番号・名前・能力の検査を保って契約表へ反映する。現在の値だけに合わせた書換えはしていない |
| `resolve::tests::stdlib_source_and_table_contracts` | `resolve/tests.rs:409`。通常の関数に `Benitoite.` prefix と IO 能力がないことを一律に要求する旧契約が pathBases を拒否 | 許可リストの発行だけを別行として分類し、それ以外の旧制約を保つ |
| `typeck::tests::refine_check::builtin_variances_match_d14` | `typeck/tests/refine_check.rs:770`、`missing row for PathBases`。新しい arity 0 の型の行がない | Lean の型の形に対応する PathBases の0引数の行を追加する |
| `exchange_tests::typed_try_exchange_matches_independent_corpus_ten` | `tests/desugar_export/exchange.rs:3186`、`core operation binding is not an operation` | 以下の、所属一覧と実行の操作表を分ける対応が必要。指定外の本番ファイルなので未変更 |

最後の問題は、`src/ir/desugar/decls.rs:108`〜146 が `types.effects` の `effect.ops` 全件を `OpDef` にすることで起きる。今回承認された所属登録により、`BindingKind::BuiltinFn` の pathBases も `CoreProgram.ops` に入る。これは「Environment の操作にはしない」という依頼と合わない。名前解決と VM の直接実行は操作にしていないので個別試験は通るが、コアの操作表と交換器の既存の不変条件が破れる。

修正の候補は、発行の効果の所属を保ちつつ、脱糖で発行を実行の操作表から分離することである。`tests/desugar_export/exchange.rs:3243` も所属一覧の全要素が core.ops にあることを要求するため、脱糖だけを直すと `missing core operation` が残る。この交換器も、発行の所属と操作の対応を分ける必要がある。発行を操作として受け入れたり、このアサーションを消したり、交換の対象から無言で除いたりする変更はしていない。`src/ir/desugar/decls.rs` は今回許可された対象にないので未変更である。

交換器と変性の失敗は、全件実行でビルドした既存の lib 試験バイナリでもそれぞれ個別に再現した。

```text
<lib-test-binary> --exact exchange_tests::typed_try_exchange_matches_independent_corpus_ten --nocapture
core operation binding is not an operation
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.38s

<lib-test-binary> --exact typeck::tests::refine_check::builtin_variances_match_d14 --nocapture
missing row for PathBases
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2010 filtered out; finished in 0.00s
```

### 標準文書と Skill

```text
cargo test -p benitoite --test stdlib_doc_examples --test skill_docs --test skill_examples
```

出力は次のとおりである。後者の失敗により、この一括コマンドは stdlib_doc_examples を実行する前に終了101になった。

```text
     Running tests/skill_docs.rs (target/debug/deps/skill_docs-9c72be25e47a9a80)
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
     Running tests/skill_examples.rs (target/debug/deps/skill_examples-e784715af9d0d45e)
test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.43s
```

`skill_examples::code_examples_in_hand_written_documents_behave_as_written` の63例のうち、`skill/references/idioms.md:505` の HTTP の待受けを行う1例だけが失敗した。出力の要点は次のとおりである。

```text
1 of 63 examples failed:
with listener = try Http.listen(host: "127.0.0.1", port: 0) or die,
= note: cause: Operation not permitted (os error 1)
```

これは sandbox のソケット制限による失敗である。lib の既知の6件とは別に記録する。Skill の試験の期待や例は変更していない。標準文書は別コマンドで実行した。

```text
cargo test -p benitoite --test stdlib_doc_examples
test standard_doc_examples_behave_as_written ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.74s
```

### test-audit の作成時の関門（再開後）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 前回の6件の契約を保つ。今回直した試験入力は、操作の束縛が明示にも暗黙にもないときのコード生成の拒否と、ソースから Lazy・閉包・GC を通した発行の実行を確かめる。構成子拒否では型の名前を値に使えない契約を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 許可リスト外の IO を操作なしで登録する変更、発行をハンドラに渡す変更、GC で保持値を失う変更、構成子の公開で失敗する。効果の試験は所属登録前に失敗し、登録後に成功することを実行で確認した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 前回の6件をそのまま使い、別の重複試験は増やしていない。コード生成の負の入力は、本体の発行試験では届かない操作表の欠落を扱う。統合は構文から VM までの接続を扱う。lib 全件は、個別試験の契約の外だったコア操作表との接続の不整合を捕まえた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 差し込み口を追加していない。読み戻しと専用補助を test 構成に限る扱いは取りまとめの明示指示であり、R30.14 の本番の読者が実装されたら cfg(test) を外す。通常の本体と登録は本番から使う。

### 共通指示9の最終 grep

```sh
git diff 8630b268190a1d5a52e43ea09cb872c671107d94 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

28行で全て試験のモジュール内である。試験外に理由の必要な該当行はない。

```text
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
```

新規で git diff に出ない `src/builtins/funcs/scope/bases.rs` も同じ式で `rg -n` を実行し、0行を確認した。`unsafe`・大域の可変状態・`todo!()`・許可属性は足していない。

### 計画からのずれと申し送り

- 前回の停止理由4点は、今回の指示に従って全て処置した。固定署名は変更していない。
- Lean の σ を発行する規則と、今回の6件の個別完了条件は照合できた。ただし、効果の所属を実行の操作として出力する既存の脱糖の前提は、単位の「操作にはしない」という条件と食い違う。指定外ファイルを直さず、上記の実行による反例を残した。
- `src/ir/desugar/decls.rs` の対象追加と、交換器を含めた所属・操作表の対応の修正が必要である。既存の契約表3件も新しい型・発行への対応が必要で、失敗の期待は現在未変更である。取りまとめによる範囲と処置の確定後に再開する。
- **R30.14 で read_path_bases・option_payload・専用 import の `#[cfg(test)]` を外す。**
- sandbox の外では、lib の HTTP 6件に加え、Skill の手書き例の待受け1例も実行する必要がある。

| 残りの手順 | 見込み時間 |
|---|---|
| 指定外の脱糖の修正と交換器への対応の範囲を取りまとめが確定 | 判断待ち、時間不明 |
| 所属と操作の分離、交換器と契約表3件の修正・個別検査 | 範囲が未確定のため不明 |
| 変更後に必要な build・clippy・fmt、lib 全件・関係する局所検査の再確認 | 今回の実測は build 約18秒、clippy 約9秒、lib 約114秒、heap VM 約13秒、stress 統合はビルド込み約33秒。交換器の修正量による |
| 差分レビュー、結果の追記 | 5〜10分 |
| 取りまとめの work 検査、sandbox の外での HTTP と文書例、受け入れ | 担当外、時間不明 |


## 続き（2）（2026-11-17、R30.05b と同じ作業）

基準は `0cad948339d1bd2020baa3431a6873b49f6c64a3` である。R30.05b の詳細に従って、R30.05 の持ち越しの上で所属を EffectDef.issuers へ分け、旧4件の失敗を解消した。git の書き込み操作はしていない。今回の変更したファイル、定義の棚卸し、grep と test-audit、途中と最終の検査は [R30.05b の結果](../r30.05b/results.md) に記録した。

### 個別の完了条件6件の再確認: 済み

```text
cargo test -p benitoite --lib -- --exact builtins::funcs::process::tests::path_bases_returns_the_fixed_env
    Finished `test` profile [unoptimized + debuginfo] target(s) in 7.30s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.01s
```

終了0、コマンド全体8.52秒。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::path_bases_has_no_equality_key_or_show
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.57s
```

終了0、コマンド全体0.71秒。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::path_bases_has_no_constructor
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.04s
```

終了0、コマンド全体0.15秒。

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::environment_handler_does_not_remove_path_bases_effect
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.15s
```

終了0、コマンド全体0.26秒。

```text
cargo test -p benitoite --lib -- --exact bytecode::codegen::tests::io_builtin_without_operation_is_listed
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.19s
```

終了0、コマンド全体0.32秒。

```text
cargo test -p benitoite --test runtime_builtins -- --exact process_path_bases_runs_without_handler_search
    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out; finished in 0.12s
```

終了0、コマンド全体6.15秒。

環境の表の3行と不正値の拒否、等号 E0406・Map 鍵 E0423・補間 E0422・Show 要求 E0705・恒等関数の受理、構成子 E0304 の拒否、許可表外の IO の拒否、VM の直接実行の確認を保持した。

### 旧4件の失敗: 解消を個別に確認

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

### 全体の状態: 未完了

```text
cargo test -p benitoite --lib
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: FAILED. 1974 passed; 7 failed; 33 ignored; 0 measured; 0 filtered out; finished in 90.59s
```

終了101、コマンド全体90.75秒。

失敗7件は sandbox の HTTP 6件と、追加の `ir::check::tests::environment_handler_keeps_issuer_effect` 1件である。後者は `Program.issuer_effects` の接続前なので、IR 検査器だけが Environment を差し引く不整合を検出する。触るファイルにない `src/ir/decision.rs` の Program の初期化2箇所の変更が必要になり、共通指示2に従って未変更のまま報告し、回答を待っている。固定署名の変更は不要である。R30.05b を含む依頼全体を完了とはしない。

build・clippy・fmt は終了0、通常と gc-stress の runtime_builtins は各30件、heap-verify の vm:: は160件、Process は11件が成功した。vm_handlers は5件成功。golden の差分は sandbox の network 10入力のみ、Skill の失敗は HTTP 待ち受けの1例のみ、skill_docs は8件、stdlib_doc_examples は1件成功した。各コマンドと出力の行は上記の R30.05b の結果に集めた。`check.sh --level work` は取りまとめの担当なので未実施である。


### 続き（2）の再開（2026-11-17、IR の接続の完了）

同じ基準 `0cad948339d1bd2020baa3431a6873b49f6c64a3` の未コミットの差分を保ち、取りまとめが許可した `decision.rs` の初期化2箇所を含めて、`Program.issuer_effects` の追加・脱糖・IR の独立した検査を接続した。今回の変更5ファイル、検査の全出力、test-audit の四つの問い、最終 grep の38行、計画からのずれと申し送りは [R30.05b の「続き」](../r30.05b/results.md) に記録した。git の書き込み操作はしていない。

R30.05 の個別の完了条件6件を完全名で再実行した。

```text
cargo test -p benitoite --lib -- --exact builtins::funcs::process::tests::path_bases_returns_the_fixed_env
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.00s
```

終了0、コマンド全体0.13秒。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::path_bases_has_no_equality_key_or_show
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.54s
```

終了0、コマンド全体0.67秒。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::path_bases_has_no_constructor
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.03s
```

終了0、コマンド全体0.18秒。

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::environment_handler_does_not_remove_path_bases_effect
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.15s
```

終了0、コマンド全体0.29秒。

```text
cargo test -p benitoite --lib -- --exact bytecode::codegen::tests::io_builtin_without_operation_is_listed
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2013 filtered out; finished in 0.19s
```

終了0、コマンド全体0.3秒。

```text
cargo test -p benitoite --test runtime_builtins -- --exact process_path_bases_runs_without_handler_search
    Finished `test` profile [unoptimized + debuginfo] target(s) in 12.20s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out; finished in 0.12s
```

終了0、コマンド全体13.29秒。

全6件が `test result: ok. 1 passed` である。環境の3行と不正値の拒否、等号・Map 鍵・補間・Show 要求・構成子の拒否、許可表外の IO の拒否、直接実行の契約を保った。R30.05b の全個別条件も成功し、旧4件に加え前回残った IR 検査の失敗も解消した。

```text
cargo test -p benitoite --lib
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: FAILED. 1975 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 95.57s
```

終了101、コマンド全体95.71秒。

lib 全件は sandbox の既知の HTTP 6件だけが失敗し、それ以外の失敗は0件である。build・clippy・fmt は終了0。heap-verify の `vm::` は160件、Process は11件、通常と gc-stress の `runtime_builtins` は各30件、`vm_handlers` は5件、`skill_docs` は8件、`stdlib_doc_examples` は1件成功した。golden の差分は network の10入力だけ、`skill_examples` の失敗は HTTP 待ち受け1例だけであり、いずれも sandbox の既知の失敗である。最終の結果と担当範囲は R30.05b の追記を正とし、前段落の「未完了」は前回の状態の記録として残す。

取りまとめが行う work 検査と sandbox 外での確認は未実施である。R30.14 の読み戻し関数等の `#[cfg(test)]` の解除、および R50 の所属・発行を持つ効果・差し引きの交換への反映の申し送りを保持する。
