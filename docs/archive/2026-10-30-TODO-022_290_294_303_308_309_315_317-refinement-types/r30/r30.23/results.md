# R30.23 実装結果

## 基準と範囲

- 基準 B_WORK: `cac463e413be3486af8a4c022995ed94ce416cfd`。開始時に `git log -1 --format="%H %s"` で一致を確認し、差分はなかった。
- 作業場所: `<repo>`、ブランチ `m014/r30.23`。git の書き込み操作は行っていない。
- 指示の優先順位は依頼文の取りまとめの補足、詳細計画、共通の指示の順とした。`scripts/check.sh --level work` は取りまとめの担当であり、未実施である。
- `units.md` の R30.23 は `units-de.md` へ分割されている。分割先の当該節は依頼文の写しと一致した。読む Lean の `instantiated` は `RefinementCheck.lean` ではなく `RefinementCheckResponse.lean` にあり、その定理を確認した。

## 実装

`Benitoite.Unofficial.Refinement` に `check[T, U](value: T) -> Result[U, CheckError]` と `CheckError { expected: String }`、`Trait.Show[CheckError]` を置いた。型引数の宣言は signatures.md 第8.6節の案をそのまま使えた。

型検査の許容は新しい `typeck/refinement_check.rs` にまとめた。`context.rs` の具体化で目標を必須の型として登録し、`solve.rs` の層の確定の前に、決まった目標から未決の入力の要素型を推論する。入力から目標を補う処理はない。`Body::finish` で両型を正規化し、Lean の `PublicNames.checkAdmits` に対応する基と述語の連言の先頭を照合する。未決の目標は E0407、篩の無い目標または無関係な型は E0401 とする。この検査は解決済みの標準 `Refinement.check` の束縛だけを対象とする。

脱糖の本体は新しい `ir/desugar/refinement_check.rs` に分けた。`self.types.type_args` の消去前の U と `DeclaredTypes` としての `self.types` から `outer_only: true` の計画を作り、`ValKind::RefineCheck { plan: Arc<_> }` に保存する。局所の IR 変数の型を `EnvLocal` に渡し、計画が使う環境だけを隠れた引数へ並べ直す。引数は `[value, 環境の値...]` である。関数値の参照は引数一つのラムダへ包む。再帰する入口へ大きな局所を加えず、計画の作成とラムダの作成は `#[inline(never)]` の補助へ分けた。

`PlanError`、欠落した型引数・局所、想定外の型の外形は `InternalError` へ写す。計画が不要との返り値を受けて検査を省く処理はない。コード生成と参照インタプリタの実行は、それぞれ `InternalError` と `fault` で明示的に止める。At・範囲の値の受理、起点付きの範囲、secrets の規則には手を加えていない。

## 変更したファイル

以下のパスは `crates/benitoite/` からの相対パスである。

| ファイル | 変更の理由 |
|---|---|
| `src/prelude/stdlib/Refinement.bnt`（新規）、`src/prelude/mod.rs` | 宣言、Show、非公式モジュールの登録 |
| `src/builtins/table.rs`、`src/builtins/funcs/mod.rs` | 宣言の登録。後者は登録の表の読者として末尾へ一行追加。通常の実行入口へ計画無しで届いた場合は内部誤りにする |
| `src/typeck/refinement_check.rs`（新規）、`src/typeck/context.rs`、`src/typeck/solve.rs` | 期待からの推論、必須の目標、許容の照合 |
| `src/types/mod.rs`、`src/typeck/mod.rs` | `check_plan` と `check_plan_view` を本番へ公開し、新しい型検査のモジュールを宣言 |
| `src/ir/core_ir.rs`、`src/ir/desugar.rs`、`src/ir/desugar/refinement_check.rs`（新規）、`src/ir/desugar/exprs.rs` | 計画付きの IR と環境、関数値のラムダ |
| `src/ir/check.rs`、`src/ir/decision.rs` | 計画の根・環境の番号・引数数・純粋な署名の検査と、Arc を保つ下位 IR への写し |
| `src/ir/required.rs` | 読者の追随。計画の述語と ADT の宣言も必要な宣言の収集へ渡す |
| `src/bytecode/codegen/analysis.rs`、`src/bytecode/codegen/emit.rs`、`src/refinterp/eval.rs`、`src/refinterp/index.rs` | 読者の追随。葉として走査し、実行は明示的に止める |
| `src/typeck/tests.rs`、`src/typeck/tests/refinement.rs`、`src/ir/desugar/tests.rs` | 完了条件8件と、各受理に対応する拒否の行 |
| `src/bytecode/codegen/tests.rs` | 読者の追随。既存の走査の網羅的な照合を保つ |
| `tests/desugar_export/exchange.rs` | 読者の追随。未実装の交換出力へ届いたときは明示の unsupported にする |
| `skill/references/stdlib/Refinement.md`（新規）、`skill/references/stdlib/index.md`、`src/cli/tools/skill/bundle.rs` | `cargo run -p benitoite --example gen_skill` による生成 Skill の更新。手では編集していない |

本書は新規の結果の記録である。`ir/desugar/decls.rs` は変更する必要がなかった。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   型検査の公開出力における一意な目標型、E0407、基の一致と、脱糖の公開出力における篩の保持・環境の引数と型・関数値の捕捉を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   T を U の既定値にする、型の消去後に計画を作る、自由変数を落とす、環境の型を Unit などで補う、T の位置を具体型として観測する、関数値をそのまま通常の builtin として残す変更で失敗する。空リストの行は、期待から入力の要素型を推論しない実装で E0401（`found List[Unit]`）となることを先に再現した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   既存の計画の試験は型検査の出力や型から構築を呼ぶ境界にあり、実際の `Refinement.check` の具体化と脱糖の消去・環境の受け渡しへ届かない。型検査の4件は型検査の出力と診断、脱糖の4件は IR の計画と引数を確かめる。別名・リスト・record は一つの表にし、既存のソースからの準備と IR の走査を使った。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。実際の読み込み・名前解決・型検査・脱糖を通す。公開範囲や引数を試験のために増やしていない。完了条件の完全名を保つためのテスト側の呼び出しは `typeck/tests.rs` に置き、試験の本体は指定された `typeck/tests/refinement.rs` に置いた。

新しい深い入れ子・長い列の試験はない。既存の試験は削除せず、ignore や拒否の期待を弱めていない。新しい試験が10秒を超えるかは下記の実測に基づき判断する。

## 完了条件と検査

最終のソースに対して以下を実行した。完全名の8件は各一件が実行されたことを出力で確認した。

```sh
cargo build -p benitoite --all-targets
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.80s
```

終了状態: `0`。実測: 20.91秒。

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.67s
```

終了状態: `0`。実測: 15.79秒。

```sh
cargo fmt --all -- --check
```

出力なし。

終了状態: `0`。実測: 3.69秒。

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_result_comes_from_expected_type
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.14s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2094 filtered out; finished in 0.56s
```

終了状態: `0`。実測: 2.02秒。

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_needs_annotation_when_ambiguous
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2094 filtered out; finished in 0.13s
```

終了状態: `0`。実測: 0.26秒。

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_through_try_and_map_error
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2094 filtered out; finished in 0.40s
```

終了状態: `0`。実測: 0.55秒。

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refinement_check_rejects_unrelated_target
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2094 filtered out; finished in 0.13s
```

終了状態: `0`。実測: 0.26秒。

```sh
cargo test -p benitoite --lib -- --exact ir::desugar::tests::refine_check_plan_keeps_layers
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2094 filtered out; finished in 0.86s
```

終了状態: `0`。実測: 0.96秒。

```sh
cargo test -p benitoite --lib -- --exact ir::desugar::tests::refine_check_passes_environment_values
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2094 filtered out; finished in 0.21s
```

終了状態: `0`。実測: 0.32秒。

```sh
cargo test -p benitoite --lib -- --exact ir::desugar::tests::refine_check_polymorphic_environment_is_unobserved
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2094 filtered out; finished in 0.29s
```

終了状態: `0`。実測: 0.38秒。

```sh
cargo test -p benitoite --lib -- --exact ir::desugar::tests::refine_check_environment_carries_types
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2094 filtered out; finished in 0.28s
```

終了状態: `0`。実測: 0.38秒。

```sh
cargo test -p benitoite --lib
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
test result: FAILED. 2056 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 100.48s
error: test failed, to rerun pass `-p benitoite --lib`
```

終了状態: `101`。実測: 100.64秒。 sandbox の既知の失敗（下記6件）。

```sh
cargo test -p benitoite --lib typeck::tests
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 346 passed; 0 failed; 1 ignored; 0 measured; 1748 filtered out; finished in 24.61s
```

終了状態: `0`。実測: 24.75秒。

```sh
cargo test -p benitoite --lib ir::
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 103 passed; 0 failed; 0 ignored; 0 measured; 1992 filtered out; finished in 2.92s
```

終了状態: `0`。実測: 3.03秒。

失敗した HTTP の完全名は次の6件である。全て `Operation not permitted (os error 1)` または `PermissionDenied` であり、sandbox の既知の失敗である。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

この6件を除く失敗は0件である。lib 全件に含まれる `pipeline::tests::stages_fit_the_measured_stack_*` は、通常実行の5件が成功し、既存の長い5件は元の ignore のままである。途中にも lib 全件を一度実行し、同じ6件以外の失敗がないことを確認した（2056 passed、6 failed、33 ignored、108.77秒）。

新しい8件のテスト本体の実測は0.13〜0.86秒である。10秒を超える試験はなく、長い試験への変更と新しい gc-stress の大きさの調整は不要である。

生成 Skill の更新も実行した。

```sh
cargo run -p benitoite --example gen_skill
```

変更された出力の行（絶対パスを `<repo>` に置換）:

```text
wrote <repo>/crates/benitoite/skill/references/stdlib/Refinement.md
wrote <repo>/crates/benitoite/skill/references/stdlib/index.md
wrote <repo>/crates/benitoite/src/cli/tools/skill/bundle.rs
```

最初の clippy では、新しい型引数の照合のワイルドカード2箇所が `wildcard_enum_match_arm` により拒否された。構成子の列挙へ直してから上記の局所の検査を実行し直し、成功した。`cargo fmt --all` で整形し、その後の `cargo fmt --all -- --check` も成功した。


## 試験の行

| 試験 | 行と確認内容 |
|---|---|
| `refinement_check_result_comes_from_expected_type` | alias（Pos）、list（非空）、empty list（要素型を期待から推論）を受理。bare（篩無し）を E0401 で拒否 |
| `refinement_check_needs_annotation_when_ambiguous` | 期待型の無い呼び出しを E0407 一件で拒否 |
| `refinement_check_through_try_and_map_error` | try の成功値への Pos の注釈、mapError 越しの Result[Pos, String] の期待を受理。mapError 越しでも入力 Integer と対象 String の不一致を拒否 |
| `refinement_check_rejects_unrelated_target` | 入力 Integer と対象の非空 List[Integer] の不一致を E0401 一件で拒否 |
| `refine_check_plan_keeps_layers` | alias、list、record の各受理と、同じ入力で裸の対象へ変えた拒否。受理では消去後の IR に篩が無いこと、計画の根に Refined があること、下位 IR への変換も通ることを確認 |
| `refine_check_passes_environment_values` | 直接呼び出しと関数値の参照。両方で n を Hidden(0) として value の後ろへ渡し、関数値は引数一つのラムダになる。未定義の環境変数は拒否 |
| `refine_check_polymorphic_environment_is_unobserved` | List[T] の環境の形が List(Unobserved)。型パラメータの欄を整数として読む述語は E0469 で拒否 |
| `refine_check_environment_carries_types` | List[Shape] の環境の形の Data が、引数の Shape と同じ宣言の行を指す。Integer の環境を List として観測する述語は拒否 |

各行の Lean の定義名は試験のコメントに記した。

## 共通の指示9の grep

実行したコマンド:

```sh
git diff cac463e413be3486af8a4c022995ed94ce416cfd -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力の7行はすべて `src/ir/desugar/tests.rs` の試験モジュール内である。本番のコードに該当する行はない。

```diff
+                plan.nodes[usize::try_from(plan.root.0).unwrap()],
+        let lower = crate::ir::decision::lower_program(&core).unwrap();
+    let CheckNode::List(element) = plan.nodes[usize::try_from(plan.env[0].shape.0).unwrap()] else {
+        plan.nodes[usize::try_from(element.0).unwrap()],
+    let CheckNode::List(element) = plan.nodes[usize::try_from(plan.env[0].shape.0).unwrap()] else {
+    let CheckNode::Data { decl, .. } = plan.nodes[usize::try_from(element.0).unwrap()] else {
+    assert_eq!(plan.decls[usize::try_from(decl.0).unwrap()].adt, shape);
```

新規の本番の Rust ファイルも別に同じ禁止形を検索し、一致がないことを確認した。`git diff` は未追跡の新規ファイルを含まないためである。

## 計画からのずれと申し送り

- 署名の変更、新しい誤りの構成子の追加、受理の規則の他の形への変更はない。
- 依頼文で許可された読者の追随として、登録の表の `builtins/funcs/mod.rs`、計画の述語と宣言を収集する `ir/required.rs`、試験の走査と交換出力、生成 Skill の bundle も変更した。理由は変更ファイルの表に記した。
- 空のリストの入力で期待される要素型を推論するため、型検査の補助を `solve.rs` の層の確定の前へ接続した。目標型が未決のときは接続せず、入力から目標型を補わない。
- `RefinementCheckPlan` の構築と宣言の読み口を本番へ有効にした。dead_code の許可は追加していない。新たに後の単位まで `#[cfg(test)]` を付けた型・関数はない。
- 登録の番号は既存を保ち、`Refinement.check` を末尾へ追加した。R30.24 では `table.rs` の仮の本体と `funcs/mod.rs` の末尾の登録を実行本体へ差し替え、二重に登録しないこと。コード生成の停止も同じ単位で外す。
- R30.25 では参照インタプリタの明示的な停止を実行の処理へ差し替える。交換出力は現在 unsupported であり、その読者を実装する単位で扱う。
- R30.23b への分割は行っていない。20分を超えたコマンドはない。群 C の所見1の対象である At の由来と範囲の受理は変更していない。
- 取りまとめは work 水準の検査、sandbox の外の HTTP 6件、単位のレビューと受け入れを行う必要がある。

## 行数と最終の確認

- 本番のソース（Rust と標準の `.bnt`）: 追加373行、削除5行（差し引き+368行）。
- 試験と試験の読者: 追加324行、削除5行（差し引き+319行）。
- 生成した Rust の bundle: 追加4行、削除0行（差し引き+4行）。

既存の試験の削除はない。登録の表の件数は、末尾の宣言を一つ追加した分だけ更新した。本番の簡素化を目的とする変更は行っていない。`git diff --check` は終了0であり、禁止形の grep の7行はすべて試験内である。新規の本番の Rust ファイル2個も `rg -n` で同じ禁止形を検索し、一致はなかった。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。`Refinement.check` の対象型の許容（`typeck/refinement_check.rs` の `admits`）は、Lean の `PublicNames.checkAdmits`（`∃ p, U.norm = (refined T p).norm`。`Pred.truth` の連言は空なので U = T も入る）以下である（U が篩の型でないときは処理系だけが断る。少なく受理する側）。sandbox の外で、自動の選択の work（`scripts/check.sh --level work --base cac463e413be3486af8a4c022995ed94ce416cfd`。統合テストの全てを含む）を走らせ、外側 560 秒、終了 1 だった。失敗は `random_programs::random_differential` の時間の予算（60 秒）の超過一件だけで、反例は 0 件（300 本、83.3 秒）だった。同じ機械で Lean の全体のビルド（R30 の Lean L1）が並んで走っていた。別機（開発機より遅い arm64）で、R30.23 の前（`cac463e41`）と後（`21adf243c`）の同じ試験を続けて走らせると、71.4 秒と 71.8 秒（どちらも反例 0）で差が無かった。この単位による遅れは無いと判断し、開発機が空いたときに予算内であることを確かめ直す（申し送り）。ほかの選択した検査は全て成功した。
