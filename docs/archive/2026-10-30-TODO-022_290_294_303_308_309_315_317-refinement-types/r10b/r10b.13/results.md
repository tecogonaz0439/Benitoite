# R10b.13 流れの分担と分解の接続 — 結果

## 1. 作業の基準と変更したファイル

- 基準のコミット（B_WORK）: `5ae09c4ed5c94d436dee1d38198585e5e3f15537`
  （`m014/r10b.13` の出発点。R10b.12 の取り込み後）。
- 変更したファイル:

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/solve.rs` | `flow_pair` を signatures.md 第8節の規則へ変え、型変数の推論を失わないための二つの例外を足した。`flow_inner` の `(Fn, Fn)` は `flow_pair` が篩を消した形を受け取るので、引数と結果の `equal` は形だけを結ぶ。 |
| `crates/benitoite/src/typeck/context.rs` | `finish_refine_obligations` の選別を出どころと行き先の両方へ広げ、`data_variances` を `check_outcome` へ渡し、`Mismatch` を既存の型の誤り（E0401・E0454）にした。同じ位置に既に型の誤りがあれば重ねない。 |
| `crates/benitoite/src/typeck/refine_check.rs` | `check_outcome` を二経路（値の項の経路の `decompose(from, b)` と `value_query`、型の経路の `decompose(from, to)`）へ完成させた。葉は分解の順に判定し、最初の `Proved` でない葉で止める。`QueryFailed` は拒否に隠さない。 |
| `crates/benitoite/src/typeck/solve/provenance.rs` | `has_binding_contract`（注釈の型を契約として結んだ変数かの読み取り）を足した。**単位の「触るファイル」の外である。第8節の 2 で報告する。** |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 完了条件の八つの試験と、`check_outcome` の二経路の組み合わせの表の試験を足した。R10b.07a の三つの試験と `results_align_with_obligations`・`value_route_needs_base_fit` の期待を直した。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | E0473 を期待していた既存の試験のうち、この単位で結果が変わるものの期待を直した。`sweep_counterexamples_use_lean_decisions` の行ごとの期待も直した。 |
| `docs/…/r10b/sweep/expected.tsv` | `now`・`now_diagnostic` の 57 行と、`moves_at`・`final_diagnostic` の一部を直した（第7節）。 |

`src/typeck/tests.rs` と `src/typeck/tests/refine_query.rs` は、E0473 を期待する
具体的な行が無かったので変えていない。ゴールデンの期待は変わらなかった。

## 2. 実装の概要

1. **`flow_pair`**: 行き先に篩が届くか、出どころに篩が届き行き先が束縛の無い変数で
   なければ、両側の篩を消す。行き先が束縛の無い変数なら、変数へ出どころの型を結ぶ
   （signatures.md 第8節）。加えて、次の二つの場合に篩を消さない。
   - 出どころが注釈の型を契約として結んだ変数（`has_binding_contract`）で、行き先が
     篩を持つ場合。消すとパターンの変数が基の型に決まり、その変数を使う後続の義務の
     出どころから篩が失われる。入れ子の篩付きの束縛と返り値がこれに当たる。
   - 行き先が未束縛の型変数を含み、出どころだけが篩を持つ場合。消すと型変数が基の型に
     決まり、呼び出しの後続の引数の推論から篩が失われる（`Reference.set` の `T` など）。
2. **`flow_inner` の `(Fn, Fn)`**: `flow_pair` が両側の篩を消した形を渡すので、引数と
   結果の `equal` は形だけを結ぶ。逆変・共変・不変・効果の被覆は義務の `decompose` が
   検査する。
3. **`finish_refine_obligations`**: 義務にしないのは、確定した `from` と `to` のどちらにも
   篩が無い流れだけにした。`data_variances` をそのまま `check_outcome` へ渡す。
4. **`check_outcome`**: 値の項の経路は `decompose(from, b)` の全ての葉と
   `value_query` の葉、型の経路は `decompose(from, to)` の全ての葉で判定する。葉は
   `decompose` の順に一つずつ `decide` へ渡し（steps の上限は葉ごと）、最初の
   `Proved` でない葉で止める。どちらかの経路が全て `Proved` なら受理する。
   `QueryFailed` は他の経路の受理・拒否に写さない。型の経路の `NotProved` を主にし、
   型の経路が分解で失敗したときは値の項の経路の結果を返す。
5. **`Mismatch`**: `Names` は E0454、`Shape`・`Invariant`・`Effect` は E0401 にした。
   同じ位置に既に型の誤りがあれば重ねない。
6. **E0473**: 構造の分解が要るだけの義務は `PendingDecomposition` を返さなくなった。
   `PendingDecomposition` は、義務の文脈に無い `ArgSlot` を参照する義務（原因 (b)）だけに
   残り、.14 で構成子ごと撤去する。

## 3. 完了条件の確かめ

すべて `cargo test -p benitoite --lib -- --exact <名前>` で実行した。出力は
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1832 filtered out` である
（各行の所要時間は省略する）。

| # | 完了条件 | 実行したコマンドと出力の行 |
|---:|---|---|
| 1 | `typeck::tests::refine_check::source_only_parameter_refinement_is_rejected`（E0474） | `test typeck::tests::refine_check::source_only_parameter_refinement_is_rejected ... ok` / `test result: ok. 1 passed; ...` |
| 2 | `typeck::tests::refine_check::list_forget_is_accepted`（受理） | `test typeck::tests::refine_check::list_forget_is_accepted ... ok` / `test result: ok. 1 passed; ...` |
| 3 | `typeck::tests::refine_check::reference_is_invariant`（拒否・E0401） | `test typeck::tests::refine_check::reference_is_invariant ... ok` / `test result: ok. 1 passed; ...` |
| 4 | `typeck::tests::refine_check::nested_list_refinement_is_decided`（受理と E0474） | `test typeck::tests::refine_check::nested_list_refinement_is_decided ... ok` / `test result: ok. 1 passed; ...` |
| 5 | `typeck::tests::refine_check::value_route_needs_base_fit`（E0474 に直した） | `test typeck::tests::refine_check::value_route_needs_base_fit ... ok` / `test result: ok. 1 passed; ...` |
| 6 | `typeck::tests::refine_check::function_argument_contravariance_is_decided` | `test typeck::tests::refine_check::function_argument_contravariance_is_decided ... ok` / `test result: ok. 1 passed; ...` |
| 7 | `typeck::tests::refine_check::data_covariance_is_decided` | `test typeck::tests::refine_check::data_covariance_is_decided ... ok` / `test result: ok. 1 passed; ...` |
| 8 | `typeck::tests::refine_check::no_pending_for_decomposition` | `test typeck::tests::refine_check::no_pending_for_decomposition ... ok` / `test result: ok. 1 passed; ...` |
| 9 | 二経路の組み合わせの表（RV-R10b.A の所見5） | `test typeck::tests::refine_check::route_combinations_prefer_internal_failures ... ok` / `test result: ok. 1 passed; ...` |
| 10 | R10b.12 の試験の期待を直した `typeck::tests::refinement::dependent_refinement_equality_keeps_value_binding_identity` | `test ...dependent_refinement_equality_keeps_value_binding_identity ... ok` / `test result: ok. 1 passed; ...` |
| 11 | 反例の台本の行の期待を直した `typeck::tests::refinement::sweep_counterexamples_use_lean_decisions` | `test ...sweep_counterexamples_use_lean_decisions ... ok` / `test result: ok. 1 passed; ...` |
| 12 | 未接続の義務の選別の `typeck::tests::refine_check::results_align_with_obligations` | `test ...results_align_with_obligations ... ok` / `test result: ok. 1 passed; ...` |
| 13 | R10b.07a の受理・拒否の行 `typeck::tests::refine_check::nested_function_parameter_is_not_mapped_to_outer_slot` | `test ...nested_function_parameter_is_not_mapped_to_outer_slot ... ok` / `test result: ok. 1 passed; ...` |
| 14 | R10b.07a の外側の値と自分の引数 `typeck::tests::refine_check::nested_function_refers_to_outer_value_and_own_parameter` | `test ...nested_function_refers_to_outer_value_and_own_parameter ... ok` / `test result: ok. 1 passed; ...` |
| 15 | 構造の分解の義務が E0474 になる `typeck::tests::refinement::undecided_obligation_is_rejected_with_pending_code` | `test ...undecided_obligation_is_rejected_with_pending_code ... ok` / `test result: ok. 1 passed; ...` |
| 16 | `typeck::tests::refinement::external_refinements_are_rejected_by_declaration_and_caller` | `test ...external_refinements_are_rejected_by_declaration_and_caller ... ok` / `test result: ok. 1 passed; ...` |
| 17 | 篩から篩の無い型への流れ `typeck::tests::refinement::flow_to_unrefined_type_keeps_no_outcome` | `test ...flow_to_unrefined_type_keeps_no_outcome ... ok` / `test result: ok. 1 passed; ...` |

### 3.1 release_stack

```text
$ python3 -B scripts/check/run_ignored.py --kind release-stack --configuration release
...
running 10 tests
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 1823 filtered out; finished in 35.49s
completed 10 release-stack tests
```

外側の時間は約 3 分（release のビルド 2 分 23 秒と試験 35 秒）。20 分を超えた
コマンドは無い。

### 3.2 反例の台本

```text
$ bash docs/…/r10b/sweep/run.sh <repo>/target/debug/benitoite
column=now
undecided=4
misses=0
```

`misses=0`。`undecided=4` は `b03`・`b04`・`b05`・`b06` の診断の順（E0474 と E0705 の
どちらが先か）を Lean で決めていないためである（第7節）。

## 4. 局所の検査

- `cargo build -p benitoite --all-targets`:
  `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 18.91s`
- `cargo clippy -p benitoite --all-targets -- -D warnings`:
  `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.18s`
- `cargo fmt --all -- --check`: 差なし（終了 0）。
- `cargo test -p benitoite --test golden`:
  `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 75.30s`
- 関連の統合試験（`--test declarations --test named_arguments --test checked_args
  --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export
  --test coverage_export --test random_programs`）: すべて `test result: ok`。
  内訳は checked_args 11・coverage_export 3（1 ignored）・declarations 33（1 ignored）・
  desugar_export 53（1 ignored）・named_arguments 22・random_programs 7・
  scope_annotations 18・scoped_calls 34・vm_handlers 5。終了 0。
- lib 全件: `test result: ok. 1801 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out;
  finished in 92.75s`。

## 5. test-audit の作成時の関門の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   この単位の試験は、型検査の公開の出力（`TypeckOutput.refine_results`・
   `TypeckOutput.refine_obligations`）と診断で観察できる次の契約を守る。
   `List` の要素は共変、`Reference`・`Set` の型引数と関数の引数は逆変、data の型引数は
   `data_variances` の変性、関数の結果は共変である。`Accepted` は全ての葉が `Proved` の
   ときだけ作り、`Mismatch` は受理に使わず既存の型の誤りにする。値の項の経路は
   `decompose(from, b)` の基の型への適合を省かない。構造の分解が要る義務は
   `PendingDecomposition` を返さない。二経路の組み合わせで `QueryFailed` を E0474 に
   隠さない。`flow_pair` は型変数の推論から篩を失わない。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   葉の一つが `Proved` なら残りを見ずに受理する。`Mismatch` を受理にする。
   `flow_pair` の選別を行き先だけで行う。`Reference` の不変の位置を共変として受理する。
   関数の引数を共変に、結果を逆変に比べる。data の変性を無視して全て共変にする。
   値の項の経路で基の型への適合を省く（`value_route_needs_base_fit` が落ちる）。
   `check_outcome` で型の経路の `QueryFailed` を値の項の経路の `NotProved` に隠す
   （二経路の表が落ちる）。E0473 を構造の分解の義務に戻す
   （`no_pending_for_decomposition` が落ちる）。入れ子の篩付きの束縛と返り値で
   パターンの型が基の型に決まる（`sweep_counterexamples_use_lean_decisions` の
   `nested list` と `e01` に対応する行が落ちる）。`Zero.zero()` の結果を篩型で
   辞書解決する（`b02_trait_zero_top` が E0705 になる）。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   既存の試験は `decompose` の表と `leaf_query` の表を別々に確かめており、判定の
   接続（`check_outcome`）の二経路と `flow_pair` の選別を通した受理・拒否を確かめて
   いなかった。R10b.07a の三つの試験は関数型の分解が未接続の間の E0473 を期待して
   いた。反例の台本は段階ごとの `now` を持っていたが、`.13` の行は E0473 のままで
   あった。`only_proved_accepts` は `leaf_verdict` の表だけを見ており、二経路の
   組み合わせ（値の項の経路の `NotProved` と型の経路の `QueryFailed`）を見ていなかった。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、
   注入のための引数）を要するか。**
   公開の API・フラグ・注入の引数は足していない。`combine_routes` は本番の
   `check_outcome` が使う写しを `pub(super)` にしただけで、試験のための関数ではない。
   `has_binding_contract` は本番の `flow_pair` が使う読み取り専用の補助である。
   試験の入力は既存の `test_support::check_files` と `resolve_files` を使っている。

## 6. 共通の指示の 9 の grep

```text
$ git diff 5ae09c4ed5c94d436dee1d38198585e5e3f15537 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了 1 は一致が無いこと）
```

試験のモジュールの外に、この grep に当たる追加の行は無い。

## 7. `r10b/sweep/expected.tsv` の `now` の更新

57 行の `now`・`now_diagnostic` を直した。期待は Lean の規則と `final` の列を読み、
実装の出力をそのまま写さずに決めた。内訳は次のとおり。

| 種類 | 件数 | 件 |
|---|---:|---|
| `E0473` → 受理 | 5 | `a04_plain_list`・`a10_ref_set_ok`・`e01_nested_justified`・`e03_fn_value_nested`・`f04_handler_clause_param` |
| `E0473` → `reject E0474` | 47 | 第7.1節の表 |
| `E0473` → `reject E0442` | 1 | `c12_try` |
| `E0473` → `reject 未定` | 4 | `b03_trait_neg`・`b04_trait_neg_ref`・`b05_semigroup`・`b06_monoid` |

### 7.1 `E0474` にした 47 行

`a01`・`a02`・`a03`・`a05`・`a06`・`a07`・`a08`・`a09`・`b01`・`b07`・`b08`・`b09`・
`b10`・`b11`・`b12`・`b13`・`b14`・`b16`・`b17`・`b18`・`b20`・`c01`・`c08`・`c08b`・
`c10`・`c13`・`c16`・`c16b`・`c17`・`e02`・`e04`・`e05`・`e06`・`e07`・`f01`・`f02`・
`f03`・`f06`・`f07`・`f08`・`g01`・`g02`・`g03`・`g04`・`h02`・`h03`・`i03`。

理由: 構造の分解が判定へつながり、値の項の経路または型の経路の最初の `Proved` でない
葉が E0474 になった。多くは「要素・欄・引数の値が篩を満たさない」行である。`e02` と
`i03` は Lean の `final` が受理であるが、今の処理系は値の項の関係（`e02` のリテラル
`1` と `n=5`）と空のリストの要素型（`i03`）をまだ決められないため、狭い側の E0474 で
ある。`e02` は `.15` で受理に移る見込みであり、`i03` は Lean より狭い点として .39 に
記録する（第8節）。

### 7.2 `moves_at`・`final_diagnostic`・`reason` を直した行

- `b18_if_merge`・`c13_handle_merge`・`f07_match_merge`: 予測は `.20` だったが、実際は
  `.13` で E0474 になった（要素の型がすでに基の型で、構造の分解だけで拒否できる）。
  `moves_at` を `.13:reject E0474` にした。
- `e02_dependent_nested`: `moves_at` を `.13:reject E0474 .15:accept` にした。
- `i03_impl_ret_same`: `moves_at` を `.13:reject E0474` にし、`reason` に「空のリストの
  要素型を篩型へ決められず Lean より狭い」と足した。
- `c12_try`: 関数の誤りの型 `Integer{v | 0 < v}` と `try` の誤りの型 `Integer` の不一致を
  E0442 で先に断る。`now_diagnostic` と `final_diagnostic` を E0442 にし、`reason` に
  その理由を足した。Lean も `try` の位置で型が合わないとして断る。
- `b03`・`b04`・`b05`・`b06`: `now_diagnostic` を `未定` にした。E0474 と E0705 の
  どちらが先かは Lean で決まらない（`final_diagnostic` も `未定` のまま）。
- `b02_trait_zero_top`: いったん `flow_pair` が型変数を篩型で辞書解決して E0705 に
  なったが、`flow_pair` の型変数の扱いを直した後は `now` の E0474 に戻った。行は
  変えていない。

## 8. 計画からのずれと申し送り

1. **`flow_pair` に signatures.md 第8節の条件の外の二つの例外を足した。**
   (a) 出どころが注釈の型を契約として結んだ変数のときは、行き先の篩を消さない。
   (b) 行き先が未束縛の型変数を含み、出どころだけが篩を持つときは、篩を消さない。
   どちらも、篩を消すと型変数が基の型に決まり、後続の義務の出どころや呼び出しの
   引数の推論から篩が失われるためである。実際に (a) が無いと、`bind ys:
   List[Integer{v | 0 < v}] <- xs` と `return ys` の形が E0401 の処理系の不具合になった。
   (b) が無いと、`Reference.set(reference: r, value: -x)` の `T` が `Integer` に決まり、
   値の E0474 ではなく参照の不変の E0401 になった。どちらも受理を広げず、Lean の
   推論に近づける向きである。署名（`flow_pair` の引数と戻り値）は変えていない。
2. **`crates/benitoite/src/typeck/solve/provenance.rs` を触った。** 単位の「触るファイル」の
   外である。`flow_pair` が「注釈の型を契約として結んだ変数か」を読むために、
   `has_binding_contract`（`pub(super)`、読み取り専用）を足した。`binding_contracts` は
   `provenance` モジュールの非公開の欄で、`solve.rs` からは読めない。既存の
   `known_value_part` ではパターンの変数を識別できず（キャッシュの時点で偽になる）、
   この単位の受理と E0474 の両立ができなかった。型・署名・既存の振る舞いは変えて
   いない。取り込みの前に、このファイルの変更を認めるか、`solve.rs` の中で完結する
   別の形へ直すかを判断してほしい。
3. **`Mismatch` の符号**: `Names` は E0454、`Shape`・`Invariant`・`Effect` は E0401 に
   した。signatures.md 第7節は「既存の型の誤りの符号」とだけ定めており、E0402 は引数の
   個数の文言を要求するため、この段では使っていない。`Shape` のうち関数の引数の個数の
   不一致は、型の流れの検査が同じ位置に E0402 を出していれば重ねない。
4. **二経路の選択は Lean の `coerceExpr` と違う。** この単位は signatures.md 第7節の
   とおり、値の項の経路が `Proved` でなければ型の経路を試す。Lean は値の項があり
   行き先の頂上が篩なら値の項の経路だけを作り、型の経路へ戻らない。RV-R10b.A の所見3 は
   「そろえるか、同値の論証を .39 の対応表に記録する」としている。この単位では
   signatures の指定を優先し、同値の論証は書いていない。二つの経路が同じ結果を返す
   ことの論証を .39 の対応表に足す必要がある。受理が広がる入力は、レビューの時点でも
   この単位の試験でも見つかっていない。
5. **R10b.12 の申し送り（`Bound` の番号と値の文脈）**: `flow_pair` は、どちらかの側に
   届く篩があれば両側を消す。例外は、出どころが注釈の契約を結んだ変数の場合と、
   行き先が未束縛の型変数を含み出どころだけが篩を持つ場合だけで、どちらも `equal` は
   `(Var, Refined)` または `(Refined, base)` を見て変数を結ぶ。`(Refined, Refined)` の
   正規化後の等号へ、`Bound` の番号が同じでも別の値の文脈で読まれる二つの型を渡す経路は
   無い。このことは `nested_function_parameter_is_not_mapped_to_outer_slot`・
   `nested_function_result_is_not_mapped_to_last_slot`・
   `nested_function_refers_to_outer_value_and_own_parameter` の三つの試験で番号の移しを
   確かめた。`Refined` どうしの等号は、`bind` の注釈とパターンのように同じ値の文脈で
   読まれる `Constraint::Equal` だけに残る。
6. **`e02_dependent_nested` と `i03_impl_ret_same` は Lean より狭い。** `e02` は
   リテラル `1` と `n=5` の値の関係が .15 まで無いため E0474、`i03` は空のリストの
   要素型を篩型へ決められず E0474 である。Lean の `final` はどちらも受理であり、
   `e02` は .15 で受理に移る見込み、`i03` は .39 の「Lean より狭い点」に記録する。
7. **`c12_try` の `final_diagnostic` を E0474 から E0442 に直した。** 関数の誤りの型と
   `try` の誤りの型の不一致は、篩の義務より先に型の検査で決まる。Lean も `try` の位置で
   型が合わないとして断る。`final` の受理・拒否は変えていない。
8. **release_stack をこの単位で実行した。** 依頼の補足では作業末の work は取りまとめが
   実行するが、完了条件に「release_stack 10 件」があるので、局所の確認として
   `run_ignored.py --kind release-stack --configuration release` を一度だけ実行した。
   10 件すべて通った。取りまとめが work でもう一度実行してよい。
9. **見込みと時間**: 見込みは 60〜120 分だった。`flow_pair` の型変数の扱いで
   入れ子の篩付きの束縛・返り値が E0401 になる原因を調べるのに時間を使い、見込みの
   上端を超えた。1 コマンドが 20 分を超えたものは無い（release_stack のビルドが
   2 分 23 秒、試験が 35 秒）。外側の時間は測っていない。
10. **走らせていない検査**: 作業末の `scripts/check.sh --level work`（固定集合の全体）と
    `check-formal.sh` は走らせていない。依頼の補足のとおり、build・clippy・fmt、
    完了条件の個別の試験、途中の検査（golden）、関連の統合試験、release_stack、
    反例の台本だけを走らせた。lib 全件は追加で一度走らせた。

## 9. 取りまとめの work の失敗と直し

### 9.1 失敗

取りまとめが作業末の work を走らせたところ、統合試験 `declarations` の
`diagnosed_recovery_preserves_partial_structure`（`crates/benitoite/tests/declarations.rs`
の 1547 行）が落ちた。入力の要点は次の形である。

```text
function main() -> Unit
 bind xs <- [SourceLocation.here, 1]
 bind wrong: List[String] <- xs
end function
```

- 期待: 2 件（`E0467: SourceLocation.here requires a direct call` と、`xs` の位置の E0401）。
- 実際: 1 件（E0467 だけ）。基準の版（`5ae09c4ed`）では E0401 も出ていた。
- lib 1,801 件と反例の台本（`misses=0`）は通っていた。

### 9.2 原因

**`flow_pair` の規則そのものが原因ではない。** `flow_pair` が「注釈の型を契約として
結んだ変数か」を読むために `has_binding_contract` を足したとき、その直前の試行で
`known_value_part(v.0, &[])` を `has_binding_contract(*v)` へ置き換えた文字列の置換が、
`flow_pair` だけでなく **誤りからの回復の二箇所**（`equal_after_zonk` と `flow_inner` の
`Error` の腕）にも当たっていた。`has_binding_contract` はパターンや注釈の変数だけを
真にするので、リストの要素の型変数のように「値の由来はあるが契約は無い」変数が
`Error` に固定されるようになった。

`[SourceLocation.here, 1]` の解き方は次のとおりである。

1. `generate::list` は要素の型変数 `elem` を作り、要素ごとに
   `record_value(&elem, &ty)` を呼んでから `flow(ty, elem)` を積む。
2. 誤りの要素 `SourceLocation.here` では `record_value(elem, Error)` が記録され、
   `elem` は `known_value_part` が真になる「値の由来を持つ変数」になる。基準の版の
   誤りからの回復は `known_value_part` を見て、この変数を `Error` に固定しない。
   これが「誤りから回復しても部分的な構造を残す」という試験の契約である。
3. 置換の後は `has_binding_contract(elem)` が偽なので、`flow_inner` の `Error` の腕が
   `elem` を `Error` に固定した。次の要素 `1` は `Error` へ流れ、`Error` の腕は
   相手を検査せずに受理する。
4. その結果、`xs` の型は `List[elem]` の `elem` が `Error` のままになり、
   `List[String]` への流れは `List[Error]` と `List[String]` の比較になる。
   `equal_after_zonk` は `Error` を未知の部分として扱い、E0401 を出さない。
   E0401 は「要素の型が `Integer` である」という部分的な構造から出ていたので、
   その構造が消えたことで診断も消えた。
5. 二箇所を `known_value_part(v.0, &[])` に戻すと、`elem` は誤りの要素では固定されず、
   次の要素 `1` が `elem` を `Integer` に決める。`List[Integer]` と `List[String]` の
   比較になり、E0401 が出る。

`flow_pair` の篩の無い型どうしの扱いは、この失敗の前後で変わっていない。篩の無い
流れは `flow_pair` の先頭の「両側に篩が無ければ元の組を返す」でそのまま返り、
`equal` が形を比べる。直したのは、`Error` を含む流れの回復の条件だけである。

### 9.3 直した箇所

- `crates/benitoite/src/typeck/solve.rs` の `equal_after_zonk` と `flow_inner` の
  `Error` の腕の条件を `known_value_part(v.0, &[])` に戻した。
- `flow_pair` の規則（第8節の 1 の例外 (a)・(b) を含む）は変えていない。原因が
  `flow_pair` の変更ではないため、篩の無い流れを基準の版へ戻す必要は無かった。
  篩の無い型どうしの流れは基準の版と同じく `equal` で形を比べる。
- 試験の期待は書き換えていない。`diagnosed_recovery_preserves_partial_structure` は
  基準の版の 2 件（E0467 と E0401）のまま通る。

### 9.4 受理を広げていないことの確認

誤りの無い入力で、同じ解き方の変化によって型の不一致を見落とさないかを五通り
確かめた。すべて `target/debug/benitoite check` で、終了状態 2 と E0401 を出す。

| 入力の要点 | 結果 |
|---|---|
| `bind xs <- [1]` の後の `bind wrong: List[String] <- xs` | `error[E0401]: mismatched types`、終了 2 |
| `bind xs <- [n, 1]`（`n <- 1`）の後の `bind wrong: List[String] <- xs` | `error[E0401]`、終了 2 |
| `bind xs <- []` を `List[Integer]` へ流した後の `bind wrong: List[String] <- xs` | `error[E0401]`、終了 2 |
| `p: Integer{v | 0 < v}` の `List[Integer{v | 0 < v}]` を経て `List[String]` へ流す形 | `error[E0401]`、終了 2 |
| `[SourceLocation.here, 1]` の後の `List[String]`（失敗した入力） | `E0467` と `E0401` の 2 件、終了 2 |

いずれも、誤りの要素を含まない入力では要素の型が `Integer` に決まり、
`List[Integer]` と `List[String]` の不一致が E0401 になる。誤りの要素を含む入力でも、
回復の後に `elem` が `Integer` に決まるので、E0401 が残る。受理に変わる入力は
見つからなかった。

### 9.5 直した後の検査

```text
$ cargo test -p benitoite --test declarations
...
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 21.97s
```

```text
$ cargo test -p benitoite --lib
...
test result: ok. 1801 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 92.75s
```

- `diagnosed_recovery_preserves_partial_structure` を単独で実行:
  `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out`。
- 反例の台本: `column=now`・`undecided=4`・`misses=0`（直す前と同じ）。
- 関連の統合試験（`golden`・`named_arguments`・`checked_args`・`scoped_calls`・
  `scope_annotations`・`vm_handlers`・`desugar_export`・`coverage_export`・
  `random_programs`）: すべて `test result: ok`、終了 0。
- `cargo clippy -p benitoite --all-targets -- -D warnings`: 成功。
- `cargo fmt --all -- --check`: 差なし。

## 取りまとめの確かめ（2026-11-14）

- 第8節のずれを読んだ。1（`flow_pair` の例外 (a)・(b)）、2（`solve/provenance.rs` に読み取りの関数 `has_binding_contract` を足した。触るファイルの外）、4（二経路の選び方が Lean の `coerceExpr` と違う。同値の論証を .39 の対応表に書く）は、群 B の独立レビューで確かめる。3・5〜8 は受け入れる。
- 一回目の作業末の work（`--only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack` と Rust の単位の 10 の `--test`）は終了 1 だった。`declarations` の `diagnosed_recovery_preserves_partial_structure` が、誤りから回復した後の E0401 を出さなくなっていた。取りまとめが誤りの無い形を四通り試し、どれも E0401 が出ることを確かめたうえで、同じ担当に原因の調べと直しを頼んだ（第9節）。原因は回復の二箇所への誤った置換で、元に戻した。試験の期待は変えていない。
- 二回目の work（同じ指定）: 終了 1、333 秒。lib 1,801 件と `declarations` は通った。`random_programs` の `random_differential` だけが 60 秒の上限を超えた（68.0 秒、300 件、反例 0 件。Lean の段 A3 の build と重なり load average 15〜17）。同じ負荷のもとで取り込み前の版 `5ae09c4ed` とこの単位の版を交互に二回ずつ測ると、取り込み前は 77.7 秒・66.1 秒、この単位は 61.0 秒・56.0 秒で、この単位は遅くなっていない。負荷による失敗と判断した。`check.sh` は `tests_related` の失敗で止まったので、その後の検査を別に走らせた: `--only release_stack` は 10 件が通り（終了 0）、`--only source_rules,skill_generated,spec_tally` も通った（終了 0）。`cargo test -p benitoite --test random_programs` も負荷の下がった時に走らせ直し、7 件が通った（56.6 秒）。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
