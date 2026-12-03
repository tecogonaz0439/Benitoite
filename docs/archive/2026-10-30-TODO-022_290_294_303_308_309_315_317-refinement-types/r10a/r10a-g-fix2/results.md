# R10a-G 段末レビュー（RV-R10a.G-chatgpt）の処置（2）

2026-11-16。段 R10a-G の段末の独立レビュー [RV-R10a.G-chatgpt](../../reviews/RV-R10a.G-chatgpt.md)（不可）の所見を処置した。

- 基準のコミット: `7e91f29d7aa9fbdbec759f941ffbce4fb601314a`（B_WORK）。
- 枝: `m014/r10a-g-fix2`。
- git の操作（commit・checkout・branch・stash・reset）はしていない。
- 触ったファイル: 7（処理系 6 ファイルとテスト 2 ファイル。`crates/benitoite/src/ir/check.rs` は処理系とテストの両方を含む。`crates/benitoite/src/ir/check.rs`、`crates/benitoite/src/typeck/solve.rs`、`crates/benitoite/src/typeck/calls.rs`、`crates/benitoite/src/typeck/effects/handle.rs`、`crates/benitoite/src/typeck/effects/mod.rs`、`crates/benitoite/src/typeck/tests/refinement.rs`、`crates/benitoite/src/types/builtin.rs`。本書の新規を除く）。設計書と診断の表は変えていない（段末の取りまとめに残す。第 6 節）。

## 1. 所見ごとの処置

### 所見 1（重）: 効果の推論変数を経由して、節の剛な添字が外へ逃げる

レビューの修正案のとおりにした。効果の推論変数（`EffectState`・`fresh_effect`）にも、型変数の `clauses` と同じく許される節の集合を持たせた。

- `typeck/solve.rs` の `EffectState` に `clauses: Vec<NodeId>` を足し、`fresh_effect` がその時点の `Solver::clauses` を写すようにした。
- `Solver::allow_effect_clause` を足した。ハンドラの節の効果を集める変数（`clause_effect`・`rigid_clause_effect`）は節の外で作られるので、節の本体を検査する前に、その節が束縛した範囲の変数を許す（`typeck/effects/handle.rs` の `finish`）。
- `restrict_clauses` を、一つの型を調べる `clause_scope_node` と、型変数の集合を狭める処理と、効果の変数の集合を狭める処理に分けた。関数型をたどったときに参照する効果の変数は、許される節を共通部分へ狭める。狭める前に、その変数に既に流れ込んだ名前付きの原子と失敗の型を、狭めた後の集合で確かめる。
- `propagate_effects` の失敗型の最初の流入（`sup.var` があり、期待の失敗の型がまだ無い経路）にも、型の変数と同じ `Ty::Rigid` と `Index::Clause` のスコープの検査を当てた。検査に掛かったら既存の失敗型の食い違いの符号（E0514）に移し、期待側は節の変数を Top に広げた型にして、同じ型を二度示さないようにした。
- 節の効果を外へ流す専用の境界の処理（名前付きの原子を同名の Top にする処理）はそのまま保った。失敗の型や関数型の内部まで一律に Top にする形は書いていない。

退行テストは `typeck::tests::refinement::clause_range_variable_does_not_escape_through_the_effect_variable` の表の 2 行である。レビューの再現のプログラム（範囲パラメータ版）と、`fetch[T](value: T)` に置き換えた型パラメータ版を、どちらも型検査の段で E0514 で断る。型パラメータ版は R10a-G より前からの不足であり、同じ変更で閉じた。

直す前の版では、2 行とも型検査が受理し（診断 0 件）、脱糖の後のコア IR の検査だけが `clause range variable ... is outside its binding clause` を 3 件出して拒否した（第 3 節 1）。

### 所見 2（重、IR の検査）: 未使用の型実引数の中の、未束縛の節添字を見逃す

レビューの修正案のとおりにした。`ir/check.rs` の `instantiate` で、署名へ代入する前に、各型実引数と効果実引数を検査する。

- `TypeArg::Ty` について、範囲の添字の形成（`indices_valid(caller_count)`）、節の範囲の変数のスコープ（`range_scope`）、剛な型の可視性（`rigid_scope`）を確かめる。
- 効果引数について、名前付きの原子と失敗の型の添字のスコープ（`effect_scope`・失敗の型の `rigid_scope`）と、添字の形成（`EffectSet::indices_valid(caller_count)`）を確かめる。
- 代入の後の型に対する `range_scope`・`indices_valid`・`failure_rows_valid`・`single_failure` の検査はそのまま残した。「実引数自身が適格であること」と「代入結果が適格であること」を別々に確かめる。

退行テストは `ir::check::tests::unused_type_argument_with_a_clause_index_outside_its_clause_is_rejected` である。レビューの `phantom[T]` の形を、`function phantom[T]() -> Unit` のスキームを手で組み、型引数を `Scope.PathIn[Clause(存在しない節, 0, path)]` に変えた IR で確かめる（正常な IR を作ってから型実引数だけを変える形）。直す前の版ではエラー 0 件で受理された。

### 所見 3（重、IR の検査）: 範囲付き操作の節で `nranges = 0` を受理する

レビューの修正案のとおりにした。`ir/check.rs` の `clause` で、操作が利用者の宣言か組み込みかを先に区別する。

- 利用者の操作では、0 を含めて無条件に `clause.nranges` と宣言の範囲パラメータの個数を照合する。
- 範囲付きの利用者の操作の節は、`nranges` の値にかかわらず、宣言された種類の列から節に固有の剛な範囲の変数を作って署名へ当てる。個数が食い違う IR でも、別の検査（囲みの検査）に委ねる。
- 「保護本体の効果から一つの閉じた範囲を選ぶ」経路は、組み込みの操作の `nranges = 0` のときだけ通る。

退行テストは `ir::check::tests::user_operation_clause_without_its_declared_ranges_is_rejected` である。`ping[range R: path]()` の節（範囲が引数・結果に現れない）の `nranges` を 0 にすると、`clause range binding count disagrees with the operation signature` で拒否する。直す前の版ではエラー 0 件で受理された。

R10a.29m の第 6 節 3 が「手で組んだ IR の既存のテストが `nranges = 0` の利用者の操作を使う」としていた `ir::check::tests::scoped_clause_signature_uses_protected_body_and_rejects_wrong_index` は、操作を組み込み（`Benitoite.IO.File.readTextIn`）にして、保護本体から閉じた範囲を選ぶ経路のテストとして残した。この変更は第 6 節 3 に書く。

### 所見 4（重、IR の検査）: 節添字の種類を、束縛元の宣言と照合していない

レビューの修正案のとおりにした。`ir/check.rs` の節の環境を、個数だけでなく宣言された種類の列を持つ `ClauseRanges { count, kinds }` に変えた。

- 節を検査するときに、操作の `range_signatures` の `kinds` を環境へ入れる。
- `range_index_scope` は、`(clause, position)` の節が囲みにあり、`position < count` であり、`kinds[position]` が `Index::Clause` の種類と一致することを確かめる。個数の外と種類の食い違いは別の文で報告する。
- 種類の照合を、呼び出し先の種類との照合（`RangeSignature::admits_indices`）より先に行う。`admits_indices` は、`Index::Clause` が持つ種類と呼び出し先の種類を比べるだけであり、束縛元の宣言は IR の環境が確かめる。

型検査の側も確かめた。`RangeIndex::clause_var` を作る 2 箇所（`typeck/effects/handle.rs` の `user_clause_signature` と `ir/desugar/effects.rs` の `clause_range_arguments`）は、どちらも操作の宣言の `RangeSignature::kinds` から種類を取っている。`admits_indices` はその種類を呼び出し先と比べる。束縛元の宣言を引かない別の経路は無かったので、型検査の側は変えていない。

退行テストは `ir::check::tests::clause_range_variable_with_the_wrong_declared_kind_is_rejected` である。`path` を束縛する節の中で、範囲付きの関数の呼び出しの範囲の実引数だけを `Clause(その節, 0, endpoint)` に変え、引数の型・関数型・効果も同じ添字にそろえた IR を、`clause range variable ... has a kind different from the operation's declared range parameter` で拒否する。直す前の版ではエラー 0 件で受理された。

### 所見 5（中）: 結果型に添字を含む操作の部分適用を誤って拒否する

レビューの修正案のとおりにした。`typeck/calls.rs` の `generate` で、範囲の具体化が要る直接の呼び出し（頭が名前で、利用者の範囲の署名を持つ束縛）では、部分適用の戻り値を宣言の `f.ret`（範囲変数 `RangeIndex::Var` を含む）と結ばない。戻り値は、`resolve_arguments` が範囲を確定した後の `expected_ret` と `Priority::Declared` の `Equal` で結ぶ既存の経路に統一した。

退行テストは既存の `typeck::tests::refinement::user_range_partial_and_pipe_are_accepted_when_ranges_are_determined` の受理の表に 2 行を足した。レビューの `keep(p: p, n: _)` の形（結果型が `Scope.PathIn[R]`）と、同じ形をメソッド（`Store.keep(target: …, p: p, n: _)`）にしたものである。直す前の版では、関数版が `expected Scope.PathIn["/data/**"], found Scope.PathIn[rvar 0]` の E0401 で拒否された。メソッド版も同じ制約の経路を使う。

### 所見 6（情報）: 処置しない

レビューの「`Top.covers(Clause)` 自体は直ちに Lean との不一致にはならない」という整理を採る。節の規則は全ての閉じた具体化について型付けるので、Top が節の変数を覆う分岐は Lean の核と一致する。Lean の開いた表層の被覆は、LMR の段18で節が束縛した範囲変数の原子を同名の Top が覆う形を足して閉じた（RV-R10a.27n の F-2・RV-R10a.G の I-2 の申し送り）。この段ではコードも Lean も変えない。開いた構文上の被覆と「全ての閉じた具体化で成立する被覆」を API で区別する保守性の改善は、R60 の診断・API の整理の候補として残す。

## 2. 足した行

`git diff --numstat`（基準 `7e91f29d7` から）:

| ファイル | 追加 | 削除 | 内容 |
|---|---|---|---|
| `crates/benitoite/src/ir/check.rs` | 322 | 20 | 代入前の型・効果実引数の検査（所見 2）、節の環境の種類の列と種類の照合（所見 4）、利用者と組み込みの節の範囲の区別（所見 3）、退行テスト 3 件と、組み込みの節のテストの更新。 |
| `crates/benitoite/src/typeck/solve.rs` | 171 | 44 | 効果の変数の `clauses`、`fresh_effect` の写し、`allow_effect_clause`、`restrict_clauses` の分割と効果の変数の制限、`propagate_effects` の失敗型の最初の流入の検査（所見 1）。 |
| `crates/benitoite/src/typeck/calls.rs` | 9 | 0 | 範囲を具体化する直接の呼び出しで、部分適用の戻り値を宣言の `f.ret` と結ばない（所見 5）。 |
| `crates/benitoite/src/typeck/effects/handle.rs` | 5 | 1 | 節の効果の変数に節の範囲の変数を許す（所見 1）。`widen_clause_ranges` を `typeck` の中で共有する。 |
| `crates/benitoite/src/typeck/effects/mod.rs` | 1 | 0 | `widen_clause_ranges` の再輸出。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 31 | 0 | 所見 1 の表のテストと、所見 5 の受理の 2 行。 |
| `crates/benitoite/src/types/builtin.rs` | 4 | 3 | `RangeIndex::vars_in` の文書のコメントを、効果の変数へ流れる失敗の型の検査に合わせた（コメントだけ）。 |

## 3. 直す前の確かめ

一時的に直す前の検査へ戻し、加えたテストが意図した理由で失敗することを確かめてから、戻した。テストを無効にしたままにはしていない。

### 3.1 所見 1

`restrict_scope` を常に成功させ（失敗型の最初の流入と、効果の変数に既に流れた失敗の型の検査を外す）、`cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_range_variable_does_not_escape_through_the_effect_variable` を実行した。

```text
range parameter: []
test result: FAILED. 0 passed; 1 failed
```

型パラメータの行を先にすると、同じく `type parameter: []` で失敗した。型検査が受理している（診断 0 件）ことの確認である。

この状態で、脱糖の後のコア IR の検査だけが断ることも確かめた。一時的なテストから `desugar_files` にレビューのプログラムを渡すと、脱糖の検査の `assert` が次の 3 件で止まった。

```text
"clause range variable RangeIndex(Some(Clause { clause: NodeId(23), index: 0, kind: Path })) is outside its binding clause"
（同じ文が 3 件）
```

レビューの「`ir errors=3`、`clause range variable ... is outside its binding clause`」と一致する。処置の後は、同じプログラムが型検査の段で E0514 になる。

### 3.2 所見 2

`instantiate` の代入前の 2 つの検査を外して、`cargo test -p benitoite --lib -- --exact ir::check::tests::unused_type_argument_with_a_clause_index_outside_its_clause_is_rejected` を実行した。`check_program` のエラーが 0 件のままで、テストは `[]` を出して失敗した。処置の後は通る。

### 3.3 所見 3

`clause` の個数の照合を `clause.nranges > 0` の条件に戻し、利用者の操作でも `nranges = 0` を組み込みの経路へ通す形に戻して、`cargo test -p benitoite --lib -- --exact ir::check::tests::user_operation_clause_without_its_declared_ranges_is_rejected` を実行した。エラー 0 件で `[]` となり、失敗した。処置の後は通る。

### 3.4 所見 4

`range_index_scope` の種類の照合を外し、個数だけを調べる形に戻して、`cargo test -p benitoite --lib -- --exact ir::check::tests::clause_range_variable_with_the_wrong_declared_kind_is_rejected` を実行した。エラー 0 件で `[]` となり、失敗した。処置の後は通る。

### 3.5 所見 5

`generate` の早期の `Equal` の条件を直す前の形に戻して、`cargo test -p benitoite --lib -- --exact typeck::tests::refinement::user_range_partial_and_pipe_are_accepted_when_ranges_are_determined` を実行した。受理の表の関数版で次の診断が出て、失敗した。

```text
text: "expected `Scope.PathIn[\"/data/**\"]`, found `Scope.PathIn[rvar 0]`"
```

レビューの再現と同じ診断である。処置の後は通る。

## 4. コマンドと出力

すべて `<repo>` の根で実行した。20 分を超えたコマンドは無い（最も長いものは指定の統合テストで、外側の時間が 3 分 40 秒）。

完了条件と退行テスト（`cargo test -p benitoite --lib -- --exact <完全名>`）:

```text
typeck::tests::refinement::clause_range_variable_does_not_escape_through_the_effect_variable
  test result: ok. 1 passed; 0 failed; 0 ignored
typeck::tests::refinement::user_range_partial_and_pipe_are_accepted_when_ranges_are_determined
  test result: ok. 1 passed; 0 failed; 0 ignored
ir::check::tests::unused_type_argument_with_a_clause_index_outside_its_clause_is_rejected
  test result: ok. 1 passed; 0 failed; 0 ignored
ir::check::tests::user_operation_clause_without_its_declared_ranges_is_rejected
  test result: ok. 1 passed; 0 failed; 0 ignored
ir::check::tests::clause_range_variable_with_the_wrong_declared_kind_is_rejected
  test result: ok. 1 passed; 0 failed; 0 ignored
ir::check::tests::scoped_clause_signature_uses_protected_body_and_rejects_wrong_index
  test result: ok. 1 passed; 0 failed; 0 ignored
```

関係する範囲（`cargo test -p benitoite --lib -- typeck::tests::refinement:: ir::check::tests:: ir::desugar::tests::`）:

```text
test result: ok. 165 passed; 0 failed; 0 ignored; 0 measured; 1543 filtered out
```

R10a.27n・R10a-G の各単位の完了条件と、これまでの処置の退行テスト（14 件。完全名は下のとおり）:

```text
typeck::tests::refinement::clause_range_parameter_is_rigid_in_clause_body
typeck::tests::refinement::clause_range_effect_is_covered_only_by_top
typeck::tests::refinement::clause_inside_range_function_keeps_both_contexts
typeck::tests::refinement::clause_resume_type_uses_operation_range_parameter
typeck::tests::refinement::clause_range_variable_does_not_leak_into_handler_type
typeck::tests::refinement::clause_range_variable_does_not_escape_the_clause
typeck::tests::refinement::clause_range_effect_is_widened_to_top_outside_the_clause
typeck::tests::refinement::range_parameter_value_inside_call_head_uses_one_closed_range
ir::desugar::tests::value_inside_call_head_carries_its_top_range_column
ir::desugar::tests::clause_range_effect_is_widened_to_top_on_the_handle
ir::desugar::tests::method_call_carries_range_arguments
ir::desugar::tests::clause_binds_operation_range_parameters
ir::check::tests::clause_range_variables_outside_their_binding_count_are_rejected
ir::check::tests::clause_range_atom_in_computation_effect_outside_the_clause_is_rejected
  test result: ok. 14 passed; 0 failed; 0 ignored
```

残りの完了条件の 2 件（`bytecode::codegen::tests::open_method_and_operation_ranges_reach_codegen`・`ir::check::tests::operation_clause_dictionary_count_order_type_and_scope_are_checked`）:

```text
test result: ok. 2 passed; 0 failed; 0 ignored
```

lib 全件:

```text
cargo test -p benitoite --lib
  test result: ok. 1677 passed; 0 failed; 31 ignored; 0 measured; 0 filtered out; finished in 97.89s
  （外側の時間 1 分 38 秒。R10a-G の段末の処置の 1673 件から、この処置の 4 件が増えた。所見 5 は既存の表の行を足したので件数は増えていない）
```

指定の統合テスト:

```text
cargo test -p benitoite --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify
  coverage_export: 3 passed; 0 failed; 1 ignored
  declarations: 33 passed; 0 failed; 1 ignored
  desugar_export: 53 passed; 0 failed; 1 ignored
  golden: 2 passed; 0 failed
  scope_annotations: 18 passed; 0 failed
  scoped_calls: 34 passed; 0 failed
  verify: 3 passed; 0 failed
  （外側の時間 3 分 40 秒）
```

ビルド・静的検査・生成物:

```text
cargo build -p benitoite --all-targets                  終了 0（17.30 秒）
cargo clippy -p benitoite --all-targets -- -D warnings  終了 0、警告なし（6.75 秒）
cargo fmt --all -- --check                              差なし（終了 0）
```

診断の文言と `diag::codes` の表は変えていないので、`cargo run -p benitoite --example gen_skill` は実行していない。足した文はコア IR の検査器の処理系の不具合の報告（`type argument has invalid scope indices` など）であり、利用者向けの診断の型板ではない。

禁止した書き方の混入:

```text
git diff 7e91f29d7aa9fbdbec759f941ffbce4fb601314a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は無い（一致 0 件、終了状態 1）。テストの準備は `unwrap_or_else`・`panic!`・添字（テストのモジュールの中）で書き、本番のコードでは `u32::try_from`・`usize::try_from` と `let ... else` を使った。

`scripts/check.sh --level work`・heap の検査・`check-formal.sh`・release_stack は実行していない。この処置は型検査・脱糖・コア IR の検査とそのテストに限られ、`runtime/heap`・`vm`・`builtins/iface.rs`・Lean を変えない。作業末の work の水準は取りまとめが実行する。

## 5. test-audit の作成時の関門

問いの文は `r10a/detail.md` の第 4.0 節のとおりに写す。

### 5.1 `typeck::tests::refinement::clause_range_variable_does_not_escape_through_the_effect_variable`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。節が束縛した範囲の変数（`Index::Clause`）と剛な型パラメータ（`Ty::Rigid`）を含む失敗の型が、効果の推論変数を経て、その節の外のラムダの潜在効果へ残らないこと。範囲パラメータ版と型パラメータ版の両方を、型検査の段で既存の符号（E0514）で断ること。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。失敗型の最初の流入のスコープ検査を消す（直す前の状態。受理される）、`EffectState` に `fresh_effect` の節を写さない、`restrict_clauses` が関数型の効果の変数を狭めない、失敗の型を Top に広げて流す（受理される）、E0514 への変換を消して別の符号になる、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。`clause_range_variable_does_not_escape_the_clause` の失敗型の行は、外側のハンドラの失敗の型（`upper.failures` の期待）との単一化を通る経路で、空の効果の変数へ最初に流れる経路ではない。`clause_range_effect_is_widened_to_top_outside_the_clause` は名前付きの原子の丸めを見て、失敗の型を見ない。`clause_range_variable_does_not_leak_into_handler_type` はハンドラの結果の型だけを見る。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。クレート内の公開の入口 `check_files` と、その診断だけを使う。

### 5.2 `ir::check::tests::unused_type_argument_with_a_clause_index_outside_its_clause_is_rejected`

1. 守る契約: 型実引数の添字の形成と節のスコープを、署名へ代入する前に確かめること。署名で使われない型パラメータ（`phantom[T]`）でも、存在しない節の範囲の変数を含む型実引数を拒否すること。
2. 現実的な退行: 代入前の検査を消す（直す前の状態。受理される）、`range_scope` だけを掛けて `rigid_scope` を掛けない、具体化の後の型だけを調べる、型引数を `TypeArg::Ty` 以外として読み飛ばす、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。`type_arguments` は型引数のカインドと組み込みの制約だけを調べ、添字のスコープを見ない。代入の後の `range_scope` は、署名に現れない型引数を見ない。未使用の型引数を持つ呼び出しの IR を壊すテストが無かった。
4. 差し込み口: なし。テストの中で正常な IR を組み、公開の `check_program` に渡す。テストのための入口は足していない。

### 5.3 `ir::check::tests::user_operation_clause_without_its_declared_ranges_is_rejected`

1. 守る契約: 利用者の操作の節は、範囲パラメータが引数・結果に現れず 0 個の束縛でも、宣言した個数と一致しなければならないこと。範囲付きの利用者の操作が、組み込みの「保護本体の効果から一つ選ぶ」経路へ入らないこと。
2. 現実的な退行: 個数の照合を `nranges > 0` の条件に戻す（直す前の状態。受理される）、利用者の操作を組み込みの経路へ通す、組み込みの操作まで無条件の照合に含める（既存の `scoped_clause_signature_...` が落ちる）、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。`clause_range_variables_outside_their_binding_count_are_rejected` は `nranges` を 0 に変えるが、結果型が節の変数を含むため、個数の文ではなく囲みの文で拒否されても通る。範囲パラメータが引数・結果に現れない操作の節のテストが無かった。
4. 差し込み口: なし。公開の `desugar_files` の出力の `Clause::nranges` を変え、公開の `check_program` に渡す。

### 5.4 `ir::check::tests::clause_range_variable_with_the_wrong_declared_kind_is_rejected`

1. 守る契約: 節の剛な範囲の変数の種類を、呼び出し先の種類ではなく、その変数を束縛する節の操作が宣言した種類と照合すること。
2. 現実的な退行: 種類の照合を外して個数だけを調べる（直す前の状態。受理される）、節の環境に種類の列を持たせず呼び出し先の種類を使う、種類の照合を個数の照合より先に行い、囲みの外の誤りを種類の誤りとして報告する、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。`clause_range_variables_outside_their_binding_count_are_rejected` は個数だけを壊す。`scoped_clause_signature_uses_protected_body_and_rejects_wrong_index` は組み込みの閉じた範囲の選択を見る。種類を変えた節の変数を持つ IR を壊すテストが無かった。
4. 差し込み口: なし。公開の `desugar_files` の出力の範囲の実引数・型・効果を書き換え、公開の `check_program` に渡す。

### 5.5 `typeck::tests::refinement::user_range_partial_and_pipe_are_accepted_when_ranges_are_determined` に足した 2 行

1. 守る契約: 範囲が固定した引数から決まり、結果型にもその範囲が現れる直接の呼び出しの部分適用を受理すること。関数とメソッドの両方で、具体化の後の結果型と部分適用の戻り値を結ぶこと。
2. 現実的な退行: 早期の `Equal` を宣言の `f.ret`（範囲変数を含む）と結ぶ（直す前の状態。E0401 で拒否する）、範囲を具体化しない、`expected_ret` との `Equal` を消す、メソッドだけ別の経路にする、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。この表の既存の 2 行は結果型が `Integer` で範囲の添字を含まず、宣言の `f.ret` と結んでも範囲変数が現れない。メソッドの部分適用で結果型に範囲を含む行が無かった。
4. 差し込み口: なし。`check_files` の診断だけを使う。

### 5.6 変更した既存のテスト `ir::check::tests::scoped_clause_signature_uses_protected_body_and_rejects_wrong_index`

1. 守る契約: 組み込みの操作の節が、保護本体の効果から選んだ一つの閉じた範囲で署名を具体化すること（と、その具体化に合わない節の引数を拒否すること）。
2. 現実的な退行: 保護本体からの範囲の選択を消す、組み込みの操作にも節の束縛の個数を要求する、具体化の後の節の引数の照合を消す、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。このテスト自身がその契約の主のテストである。所見 3 の変更で、手で組んだ利用者の操作の `nranges = 0` が規則に合わなくなったため、操作を組み込みにして契約を保った。
4. 差し込み口: なし。`check_program` と IR の構成子だけを使う。

## 6. 計画からのずれと申し送り

1. **所見 1 の失敗型の最初の流入は E0514 で報告する。** 失敗の型の食い違いの既存の変換（E0401 から E0514）にそろえた。型パラメータ版の文面は `incompatible failure types \`T\` and \`T\`` のようになり、節の範囲パラメータの注記（`escaped_range`）は付かない。E0514 の型板が注記を持たないためである。型パラメータの逃げ出しの説明を失敗の型にも付けるかは、R60 の診断の整理の候補にする（RV-R10a.G の F-4 と同じ種類の残り）。
2. **名前付きの原子は、効果の変数の制限ではなく、節の境界の Top 化で扱う。** 効果の変数に既に流れた名前付きの原子は、狭めた節の集合の外にあれば断る。後から流入する名前付きの原子は、ハンドラの節の効果の境界（`rigid_clause_effect` から外への Cover）で Top に広げる既存の経路が扱う。失敗の型は Top に広げず、最初の流入で断る。レビューの「名前付きの原子の Top 化を保つ」に沿う。（処置その3で訂正: 後から流入する名前付きの原子が、ハンドラの節の効果の境界を通らずに関数型の中の効果の変数として外へ出る経路があり、上の「既存の経路が扱う」は成り立たない。`propagate_effects` が効果の変数へ原子を入れるときにも節の集合と照らして断り、`restrict_scope` が関数型の効果の変数も狭めるようにした。`r10a/r10a-g-fix3/results.md` の所見 N-1 を見る。）
3. **`R10a.29m` の第 6 節 3 の前提を更新した。** 手で組んだ IR の `scoped_clause_signature_uses_protected_body_and_rejects_wrong_index` は、利用者の操作の `nranges = 0` を使っていた。所見 3 の規則では利用者の操作の `nranges = 0` は誤りなので、操作を組み込みにして保護本体からの範囲の選択のテストとして残した。R10a.31 の対応表には、組み込みの操作だけがこの経路を使うと書く。
4. **所見 2 で `rigid_scope` も掛けた。** レビューの修正案は「添字の形成と節のスコープ」であり、型実引数の `Ty::Rigid` の可視性も節のスコープに含まれるので、`range_scope` に加えて `rigid_scope` を掛けた。効果引数の失敗の型にも同じ検査を掛けた。
5. **効果引数の退行テストは足していない。** 所見 2 のコードは効果引数（名前付きの原子と失敗の型）も検査するが、呼び出しの効果引数に任意の型を書く表層の形が無く、IR を手で組んで正常な効果引数を作るテストは、この処置の範囲では過剰になる。型実引数の行が同じ `instantiate` の入口を守る。効果引数の専用の行は、効果多相の呼び出しの IR を組む作業（R50 の交換の形）と一緒に考える。
6. **設計書は変えていない。** RV-R10a.G の I-6 と本処置の所見 1〜4 の規則（効果の変数の節の集合、失敗の型の最初の流入、型・効果実引数の代入前の検査、節の環境の種類の列、利用者の操作の節の個数の無条件の照合、部分適用の結果型の結び方）は、改造を閉じる前の段末の改訂（01-02・01-06・02-04・02-05・02-06・01-12・用語集）に入れる。02-10 の生成物（`skill/references/diagnostics.md`）は診断の表を変えていないので更新していない。
7. **`Escape::Range` の注記の対象が増える。** `restrict_effect_clauses` の節の変数の原子・失敗の型の逃げ出しでも `Escape::Range` を立てるので、既に `clause_range_params` を持つ経路では注記が付く。表を持たない経路では名前が `_` になる（R10a-G の段末の処置の申し送り 8 と同じ）。
8. **処置の範囲外のまま残したもの。** 所見 6 の開いた被覆の API の区別、RV-R10a.G の F-5（値の位置は期待型を見ず Top）、I-5（開いた列の既存の制限）、I-6（設計書の段末の改訂）は、この処置では変えていない。取りまとめの判断のとおりである。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `7e91f29d7`（ChatGPT Pro のレビューの記録を置いた点） |
| コマンド | `scripts/check.sh --level work --base 7e91f29d7aa9fbdbec759f941ffbce4fb601314a --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally,release_stack,tests_related --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify` |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1677 件成功・31 件 ignored。統合テスト 7 本は全て成功。release_stack 10 件成功 |
| 外側の時間 | 472 秒 |
| DeepSeek の所要 | 2,295 秒、出力 142,308 トークン（キャッシュの読み 47,247,744） |
